//! Invented quizzes and results, for screenshots and for trying AirQuiz out.

use std::collections::BTreeMap;
use std::net::{Ipv4Addr, SocketAddr};
use std::path::PathBuf;

use airquiz_core::grading::solution;
use airquiz_core::model::{ImageRef, JoinField, QuestionKind, Quiz, Session, SessionSettings};
use airquiz_core::protocol::{GradeRequest, ServerMode, SessionAction};
use airquiz_server::Config;
use anyhow::{Context, Result, bail, ensure};
use rand::RngExt;
use tokio::task::JoinSet;

use crate::class::{Phone, guess};
use crate::client::Teacher;

macro_rules! quiz_file {
    ($name:literal) => {
        ($name, include_bytes!(concat!("../../../fixtures/demo/", $name)) as &'static [u8])
    };
}

pub const QUIZZES: [(&str, &[u8]); 4] = [
    quiz_file!("biology.json"),
    quiz_file!("revolution-francaise.json"),
    quiz_file!("fractions-ar.json"),
    quiz_file!("first-aid.json"),
];

macro_rules! picture {
    ($name:literal) => {
        include_bytes!(concat!("../../../fixtures/demo/pictures/", $name)) as &'static [u8]
    };
}

const CELL: &[u8] = picture!("cell.png");
const BARS: [&[u8]; 4] =
    [picture!("bar-3-4.png"), picture!("bar-2-4.png"), picture!("bar-3-5.png"), picture!("bar-4-5.png")];

/// Invented people. Any resemblance to a real class is a coincidence.
const NAMES: [&str; 28] = [
    "Amina Benali",
    "Lucas Moreau",
    "Yasmine Ziani",
    "Mateo Vidal",
    "Sofia Toumi",
    "Ibrahim Saidi",
    "Chloé Laurent",
    "Omar Kaci",
    "Elena Ruiz",
    "Noah Petit",
    "Lina Haddad",
    "Daniel Okafor",
    "Sara Mansouri",
    "Hugo Lefèvre",
    "Nour Belkacem",
    "Mei Chen",
    "Karim Djebar",
    "Emma Novak",
    "Rania Cherif",
    "Tomás Herrera",
    "Ines Brahimi",
    "Adam Kowalski",
    "Meriem Hamdi",
    "Leo Fischer",
    "Salma Rahmani",
    "Jonas Berg",
    "Aya Meziane",
    "Victor Almeida",
];

pub async fn run(data_dir: PathBuf) -> Result<()> {
    ensure!(
        !data_dir.join("airquiz-v2.db").exists(),
        "{} already holds AirQuiz data; choose an empty folder",
        data_dir.display()
    );
    let server = airquiz_server::start(Config {
        mode: ServerMode::Local,
        data_dir: data_dir.clone(),
        listen: SocketAddr::from((Ipv4Addr::LOCALHOST, 0)),
        public_url: None,
        trust_proxy: false,
    })
    .await?;
    let base = format!("http://{}", server.address);
    let teacher = Teacher::sign_in(base.clone()).await?;
    teacher.set_organisation("Northfield Secondary School").await?;

    let mut quizzes = Vec::new();
    for (filename, bytes) in QUIZZES {
        quizzes.push(teacher.import(filename, bytes).await?);
    }
    quizzes[0] = add_cell_picture(&teacher, quizzes[0].clone()).await?;
    quizzes[2] = add_bars(&teacher, quizzes[2].clone()).await?;
    hold_exam(&teacher, &base, &quizzes[0], "Biology, class 10A and 10B", &NAMES).await?;
    hold_exam(&teacher, &base, &quizzes[3], "First aid refresher, spring", &NAMES[..14]).await?;
    server.shutdown().await;
    println!("Demo data is ready in {}", data_dir.display());
    Ok(())
}

async fn add_cell_picture(teacher: &Teacher, mut quiz: Quiz) -> Result<Quiz> {
    let question = quiz.questions.first_mut().context("the quiz has no questions")?;
    let alt = "Drawing of an animal cell. An arrow marked X points to the large round part.".to_owned();
    question.image = Some(ImageRef { alt, ..teacher.upload(CELL).await? });
    teacher.update(&quiz).await
}

/// The options are the pictures; their text becomes the description.
async fn add_bars(teacher: &Teacher, mut quiz: Quiz) -> Result<Quiz> {
    let question = quiz.questions.first_mut().context("the quiz has no questions")?;
    let QuestionKind::SingleChoice { options, .. } = &mut question.kind else {
        bail!("the first fractions question should have options");
    };
    for (option, bar) in options.iter_mut().zip(BARS) {
        let alt = std::mem::take(&mut option.text);
        option.image = Some(ImageRef { alt, ..teacher.upload(bar).await? });
    }
    teacher.update(&quiz).await
}

/// Marks every written answer but the last three, so the report has some left.
async fn mark_written_answers(teacher: &Teacher, session: &Session, quiz: &Quiz) -> Result<()> {
    let rows = teacher.detail(session).await?.rows;
    for question in quiz.questions.iter().filter(|q| matches!(q.kind, QuestionKind::OpenText { .. })) {
        for row in rows.iter().rev().skip(3) {
            let share = [0.0, 0.5, 0.5, 1.0, 1.0][rand::rng().random_range(0..5)];
            let grade = GradeRequest {
                participant_id: row.participant.id.clone(),
                question_id: question.id.clone(),
                points: question.points * share,
                comment: String::new(),
            };
            teacher.grade(session, &grade).await?;
        }
    }
    Ok(())
}

async fn hold_exam(
    teacher: &Teacher,
    base: &str,
    quiz: &Quiz,
    title: &str,
    names: &[&'static str],
) -> Result<()> {
    let settings = SessionSettings {
        join_fields: vec![JoinField {
            id: "group".into(),
            label: "Group".into(),
            required: true,
            choices: vec!["A".into(), "B".into()],
        }],
        pass_percent: Some(50),
        ..SessionSettings::default()
    };
    let session: Session = teacher.open_session(quiz, title, settings).await?;
    let http = reqwest::Client::new();
    let mut phones = Vec::new();
    for (index, name) in names.iter().enumerate() {
        let group = if index % 2 == 0 { "A" } else { "B" };
        let fields = BTreeMap::from([("group".to_owned(), group.to_owned())]);
        phones.push(Phone::join(&http, base, &session.code, name, fields).await?);
    }
    teacher.act(&session, SessionAction::Start).await?;

    let mut exams = JoinSet::new();
    for mut phone in phones {
        let quiz = quiz.clone();
        exams.spawn(async move {
            // Some people know the subject better, and later questions are harder.
            let skill = rand::rng().random_range(0.45..0.95);
            for question in phone.paper().await? {
                let position = quiz.questions.iter().position(|known| known.id == question.id).unwrap_or(0);
                let difficulty = 0.35 * position as f64 / quiz.questions.len() as f64;
                let knows = rand::rng().random_bool((skill - difficulty).clamp(0.05, 0.98));
                let correct = quiz.questions.get(position).and_then(|known| solution(known).answer);
                let answer = correct.filter(|_| knows).unwrap_or_else(|| guess(&question));
                phone.answer(&question.id, answer).await?;
            }
            phone.submit().await
        });
    }
    while let Some(exam) = exams.join_next().await {
        exam??;
    }
    teacher.act(&session, SessionAction::End).await?;
    mark_written_answers(teacher, &session, quiz).await?;
    teacher.act(&session, SessionAction::Release).await?;
    Ok(())
}
