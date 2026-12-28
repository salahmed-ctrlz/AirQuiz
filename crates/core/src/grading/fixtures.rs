//! Small quizzes for the tests of this crate.

use crate::model::*;

pub(crate) fn choice(id: &str, text: &str) -> Choice {
    Choice { id: id.into(), text: text.into(), image: None }
}

pub(crate) fn choices(texts: &[&str]) -> Vec<Choice> {
    texts.iter().enumerate().map(|(i, text)| choice(&format!("o{i}"), text)).collect()
}

pub(crate) fn pairs(texts: &[(&str, &str)]) -> Vec<MatchPair> {
    texts
        .iter()
        .enumerate()
        .map(|(i, (left, right))| MatchPair {
            left: choice(&format!("l{i}"), left),
            right: choice(&format!("r{i}"), right),
        })
        .collect()
}

pub(crate) fn question(id: &str, kind: QuestionKind) -> Question {
    Question {
        id: id.into(),
        prompt: format!("Prompt {id}"),
        image: None,
        points: 2.0,
        explanation: String::new(),
        tags: Vec::new(),
        time_limit_s: None,
        kind,
    }
}

/// One question of every kind.
pub(crate) fn every_kind() -> Vec<Question> {
    let kinds = [
        QuestionKind::SingleChoice {
            options: choices(&["Paris", "Lyon", "Nice"]),
            correct: "o0".into(),
        },
        QuestionKind::MultipleChoice {
            options: choices(&["2", "3", "4", "5"]),
            correct: vec!["o0".into(), "o1".into(), "o3".into()],
            partial_credit: true,
        },
        QuestionKind::TrueFalse { correct: true },
        QuestionKind::ShortAnswer {
            accepted: vec!["École".into(), "school".into()],
            case_sensitive: false,
            accent_sensitive: false,
        },
        QuestionKind::Numeric { value: 3.14, tolerance: 0.01, unit: "m".into() },
        QuestionKind::Ordering { items: choices(&["A", "B", "C", "D"]), partial_credit: true },
        QuestionKind::Matching {
            pairs: pairs(&[("France", "Paris"), ("Spain", "Madrid"), ("Italy", "Rome")]),
            partial_credit: true,
        },
        QuestionKind::OpenText { max_chars: 20, guidance: "Mention gravity".into() },
        QuestionKind::Poll { options: choices(&["Yes", "No"]), multiple: false },
    ];
    kinds.into_iter().enumerate().map(|(i, kind)| question(&format!("q{i}"), kind)).collect()
}
