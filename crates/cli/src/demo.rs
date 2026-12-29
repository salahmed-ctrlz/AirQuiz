//! Invented quizzes and results, for screenshots and for trying AirQuiz out.

use std::collections::BTreeMap;
use std::net::{Ipv4Addr, SocketAddr};
use std::path::PathBuf;

use airquiz_core::grading::solution;
use airquiz_core::model::{JoinField, Quiz, Session, SessionSettings};
use airquiz_core::protocol::{ServerMode, SessionAction};
use airquiz_server::Config;
use anyhow::{Result, ensure};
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
    hold_exam(&teacher, &base, &quizzes[0], "Biology, class 10A and 10B", &NAMES).await?;
    hold_exam(&teacher, &base, &quizzes[3], "First aid refresher, spring", &NAMES[..14]).await?;
    server.shutdown().await;
    println!("Demo data is ready in {}", data_dir.display());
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
    teacher.act(&session, SessionAction::Release).await?;
    Ok(())
}
