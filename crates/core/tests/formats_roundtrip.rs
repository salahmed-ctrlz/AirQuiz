mod common;

use airquiz_core::formats::{self, QuizFormat};
use airquiz_core::{ImageRef, Question, QuestionKind};
use common::*;

fn picture(alt: &str) -> ImageRef {
    ImageRef { id: "abc.png".into(), alt: alt.into(), width: 1, height: 1 }
}

/// Exports, imports again and expects the same questions.
fn assert_round_trip(format: QuizFormat, questions: Vec<Question>) -> Vec<String> {
    let original = quiz(questions);
    let (file, warnings) = export(&original, format);
    let imported = import(&file.filename, &file.bytes);
    assert_eq!(canonical(&imported.quizzes[0]), canonical(&original), "{format:?}");
    assert!(imported.warnings.is_empty(), "{:?}", imported.warnings);
    warnings.into_iter().map(|w| w.message).collect()
}

fn awkward_text() -> Question {
    let mut q = question(
        "1",
        "[x] Is 1+1 = {2}? ~ # : \\ <b> & \"quotes\"\nsecond line",
        QuestionKind::SingleChoice {
            options: choices(&["=SUM(A1)", "-5", "%50 off", "a -> b", "@home", "قسنطينة"]),
            correct: "c0".into(),
        },
    );
    q.explanation = "Because: {x} = #1 ~ <ok>".into();
    q
}

fn detailed() -> Vec<Question> {
    let mut questions = every_kind();
    for q in &mut questions {
        q.tags = vec!["unit 1".into()];
        q.explanation = "See chapter 2.".into();
    }
    questions[0].points = 2.5;
    questions
}

#[test]
fn airquiz_keeps_everything_including_pictures() {
    let mut questions = detailed();
    questions[0].time_limit_s = Some(45);
    questions[0].image = Some(picture("A map"));
    let QuestionKind::SingleChoice { options, .. } = &mut questions[0].kind else { panic!() };
    options[0].image = Some(picture("A flag"));

    let original = quiz(questions);
    let (file, warnings) = export(&original, QuizFormat::AirQuiz);
    assert!(warnings.is_empty());
    assert_eq!(file.filename, "Round-trip.airquiz");
    let imported = import(&file.filename, &file.bytes);
    assert_eq!(imported.format, "airquiz");
    // The picture is shared, stored once, and keeps each place's description.
    assert_eq!(imported.media, [("media-1".to_string(), PNG.to_vec())]);
    assert_eq!(canonical(&imported.quizzes[0]), canonical(&original));
}

#[test]
fn json_keeps_everything_but_pictures() {
    assert!(assert_round_trip(QuizFormat::Json, detailed()).is_empty());
    let mut with_picture = quiz(every_kind());
    with_picture.questions[0].image = Some(picture(""));
    let (file, warnings) = export(&with_picture, QuizFormat::Json);
    assert_eq!(warnings.len(), 1);
    assert!(import(&file.filename, &file.bytes).warnings.is_empty());
}

#[test]
fn csv() {
    let mut questions = detailed();
    questions[1].time_limit_s = Some(20);
    let mut awkward = awkward_text();
    awkward.tags = vec!["a".into(), "b".into()];
    questions.push(awkward);
    assert!(assert_round_trip(QuizFormat::Csv, questions).is_empty());
}

#[test]
fn csv_neutralises_formulas() {
    let (file, _) = export(&quiz(vec![awkward_text()]), QuizFormat::Csv);
    let text = String::from_utf8(file.bytes).unwrap();
    assert!(text.starts_with('\u{feff}'));
    assert!(text.contains("'=SUM(A1)") && text.contains("'@home") && text.contains(",-5,"));
}

#[test]
fn gift() {
    let mut questions: Vec<_> = every_kind()
        .into_iter()
        .filter(|q| !matches!(q.kind, QuestionKind::Ordering { .. } | QuestionKind::Poll { .. }))
        .collect();
    questions.push(awkward_text());
    // What GIFT cannot carry.
    for q in &mut questions {
        match &mut q.kind {
            QuestionKind::Matching { partial_credit, .. } => *partial_credit = true,
            QuestionKind::OpenText { guidance, .. } => guidance.clear(),
            _ => {}
        }
        q.tags = vec!["unit: 1".into()];
    }
    assert!(assert_round_trip(QuizFormat::Gift, questions).is_empty());

    let (_, warnings) = export(&quiz(every_kind()), QuizFormat::Gift);
    let left_out: Vec<_> = warnings.iter().filter(|w| w.message.contains("left out")).map(|w| w.at).collect();
    assert_eq!(left_out, [Some(6), Some(9)]);
}

#[test]
fn aiken() {
    assert!(assert_round_trip(QuizFormat::Aiken, vec![every_kind().remove(0)]).is_empty());
    let (file, warnings) = export(&quiz(every_kind()), QuizFormat::Aiken);
    // Single choice and true/false are written; true/false says how.
    assert_eq!(questions(&import("a.txt", &file.bytes)).len(), 2);
    assert_eq!(warnings.len(), 8);
}

#[test]
fn moodle() {
    let mut questions: Vec<_> =
        detailed().into_iter().filter(|q| !matches!(q.kind, QuestionKind::Poll { .. })).collect();
    for q in &mut questions {
        if let QuestionKind::Matching { partial_credit, .. } = &mut q.kind {
            *partial_credit = true;
        }
    }
    questions[0].image = Some(picture("A <map>"));
    let QuestionKind::Numeric { unit, .. } = &mut questions[4].kind else { panic!() };
    *unit = "rad".into();
    assert!(assert_round_trip(QuizFormat::Moodle, questions).is_empty());

    let (_, warnings) = export(&quiz(every_kind()), QuizFormat::Moodle);
    assert!(warnings.iter().any(|w| w.at == Some(9)));
}

#[test]
fn missing_pictures_are_reported_not_fatal() {
    let mut original = quiz(every_kind());
    original.questions[0].image = Some(picture(""));
    for format in [QuizFormat::AirQuiz, QuizFormat::Moodle] {
        let (file, warnings) = formats::export(&original, format, &|_| None).unwrap();
        assert!(warnings.iter().any(|w| w.at == Some(1)), "{format:?}");
        assert!(import(&file.filename, &file.bytes).quizzes[0].questions[0].image.is_none());
    }
}

#[test]
fn filenames_are_safe() {
    let mut original = quiz(every_kind());
    original.title = "../..\\Chimie: « acides » ؟/x".into();
    let (file, _) = export(&original, QuizFormat::Json);
    assert_eq!(file.filename, "Chimie-acides-x.json");
}
