//! Helpers shared by the format tests.
#![allow(dead_code)]

use airquiz_core::formats::{self, Imported, QuizFormat};
use airquiz_core::protocol::ImportWarning;
use airquiz_core::*;

/// A one pixel picture.
pub const PNG: &[u8] = &[
    0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0, 0, 0, 0x0D, 0x49, 0x48, 0x44, 0x52, 0, 0, 0, 1, 0, 0,
    0, 1, 8, 6, 0, 0, 0, 0x1F, 0x15, 0xC4, 0x89,
];

pub fn fixture(name: &str) -> Vec<u8> {
    let path = format!("{}/../../fixtures/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

pub fn import(name: &str, bytes: &[u8]) -> Imported {
    formats::import(name, bytes).unwrap_or_else(|e| panic!("{name}: {e}"))
}

pub fn import_text(name: &str, text: &str) -> Imported {
    import(name, text.as_bytes())
}

pub fn questions(imported: &Imported) -> &[Question] {
    &imported.quizzes[0].questions
}

pub fn export(quiz: &Quiz, format: QuizFormat) -> (formats::ExportFile, Vec<ImportWarning>) {
    let load = |_: &str| Some(PNG.to_vec());
    formats::export(quiz, format, &load).unwrap_or_else(|e| panic!("{format:?}: {e}"))
}

pub fn choice(id: &str, text: &str) -> Choice {
    Choice { id: id.into(), text: text.into(), image: None }
}

pub fn choices(texts: &[&str]) -> Vec<Choice> {
    texts.iter().enumerate().map(|(i, t)| choice(&format!("c{i}"), t)).collect()
}

pub fn question(id: &str, prompt: &str, kind: QuestionKind) -> Question {
    let points = if matches!(kind, QuestionKind::Poll { .. }) { 0.0 } else { 1.0 };
    Question {
        id: id.into(),
        prompt: prompt.into(),
        image: None,
        points,
        explanation: String::new(),
        tags: Vec::new(),
        time_limit_s: None,
        kind,
    }
}

pub fn quiz(questions: Vec<Question>) -> Quiz {
    Quiz {
        id: "quiz".into(),
        title: "Round trip".into(),
        description: String::new(),
        tags: Vec::new(),
        questions,
        created_at: 0,
        updated_at: 0,
    }
}

/// Pictures get new ids on import; only their presence and description matter.
fn forget_picture(image: &mut Option<ImageRef>) {
    if let Some(image) = image {
        (image.id, image.width, image.height) = ("image".into(), 0, 0);
    }
}

/// The questions with ids replaced by positions, so two imports can be
/// compared. A correct answer that points nowhere would show up as `?`.
pub fn canonical(quiz: &Quiz) -> Vec<Question> {
    use QuestionKind::*;
    let renumber = |list: &mut Vec<Choice>, references: Vec<&mut String>| {
        for reference in references {
            let found = list.iter().position(|c| c.id == *reference);
            *reference = found.map_or("?".into(), |i| i.to_string());
        }
        for (i, c) in list.iter_mut().enumerate() {
            c.id = i.to_string();
            forget_picture(&mut c.image);
        }
    };
    let mut questions = quiz.questions.clone();
    for (n, q) in questions.iter_mut().enumerate() {
        q.id = n.to_string();
        forget_picture(&mut q.image);
        match &mut q.kind {
            SingleChoice { options, correct } => renumber(options, vec![correct]),
            MultipleChoice { options, correct, .. } => renumber(options, correct.iter_mut().collect()),
            Poll { options, .. } => renumber(options, vec![]),
            Ordering { items, .. } => renumber(items, vec![]),
            Matching { pairs, .. } => {
                for (i, p) in pairs.iter_mut().enumerate() {
                    p.left.id = format!("l{i}");
                    p.right.id = format!("r{i}");
                }
            }
            TrueFalse { .. } | ShortAnswer { .. } | Numeric { .. } | OpenText { .. } => {}
        }
    }
    questions
}

/// One question of every kind, using only what every rich format can hold.
pub fn every_kind() -> Vec<Question> {
    use QuestionKind::*;
    let pair = |l: &str, r: &str| MatchPair { left: choice(l, l), right: choice(r, r) };
    vec![
        question(
            "1",
            "Capital of Algeria?",
            SingleChoice { options: choices(&["Oran", "Algiers", "Annaba"]), correct: "c1".into() },
        ),
        question(
            "2",
            "Which are prime?",
            MultipleChoice {
                options: choices(&["2", "4", "7"]),
                correct: vec!["c0".into(), "c2".into()],
                partial_credit: false,
            },
        ),
        question("3", "The Earth is flat.", TrueFalse { correct: false }),
        question(
            "4",
            "Gas plants absorb?",
            ShortAnswer {
                accepted: vec!["carbon dioxide".into(), "CO2".into()],
                case_sensitive: false,
                accent_sensitive: false,
            },
        ),
        question("5", "Nine divided by four?", Numeric { value: 2.25, tolerance: 0.01, unit: String::new() }),
        question(
            "6",
            "Smallest first.",
            Ordering { items: choices(&["byte", "kilobyte"]), partial_credit: false },
        ),
        question(
            "7",
            "Match capitals.",
            Matching { pairs: vec![pair("France", "Paris"), pair("Egypt", "Cairo")], partial_credit: false },
        ),
        question("8", "Why is the sky blue?", OpenText { max_chars: 2000, guidance: "Scattering".into() }),
        question("9", "Which day?", Poll { options: choices(&["Monday", "Tuesday"]), multiple: true }),
    ]
}
