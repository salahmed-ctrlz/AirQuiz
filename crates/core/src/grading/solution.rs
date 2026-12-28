//! The correct answer, ready to show once results are released.

use crate::model::*;
use crate::protocol::Solution;

/// The correct answer as text, and as an `Answer` when one exists. Open text and
/// polls have neither: marking notes are for the teacher only.
pub fn solution(question: &Question) -> Solution {
    let found = |answer, text| Solution { answer: Some(answer), text };
    match &question.kind {
        QuestionKind::SingleChoice { options, correct } => found(
            Answer::Choice { id: correct.clone() },
            options.iter().find(|o| o.id == *correct).map(label).unwrap_or_default(),
        ),
        QuestionKind::MultipleChoice { options, correct, .. } => {
            let right: Vec<&Choice> = options.iter().filter(|o| correct.contains(&o.id)).collect();
            found(
                Answer::Choices { ids: right.iter().map(|o| o.id.clone()).collect() },
                right.iter().map(|o| label(o)).collect::<Vec<_>>().join(", "),
            )
        }
        QuestionKind::TrueFalse { correct } => found(
            Answer::Bool { value: *correct },
            String::from(if *correct { "True" } else { "False" }),
        ),
        QuestionKind::ShortAnswer { accepted, .. } => Solution {
            answer: accepted.first().map(|value| Answer::Text { value: value.clone() }),
            text: accepted.join(" / "),
        },
        QuestionKind::Numeric { value, tolerance, unit } => {
            let mut text = value.to_string();
            if *tolerance > 0.0 {
                text.push_str(&format!(" ± {tolerance}"));
            }
            if !unit.is_empty() {
                text.push(' ');
                text.push_str(unit);
            }
            found(Answer::Number { value: *value }, text)
        }
        QuestionKind::Ordering { items, .. } => found(
            Answer::Order { ids: items.iter().map(|i| i.id.clone()).collect() },
            items.iter().map(label).collect::<Vec<_>>().join(" → "),
        ),
        QuestionKind::Matching { pairs, .. } => found(
            Answer::Pairs {
                pairs: pairs.iter().map(|p| (p.left.id.clone(), p.right.id.clone())).collect(),
            },
            pairs
                .iter()
                .map(|p| format!("{} – {}", label(&p.left), label(&p.right)))
                .collect::<Vec<_>>()
                .join("; "),
        ),
        QuestionKind::OpenText { .. } | QuestionKind::Poll { .. } => {
            Solution { answer: None, text: String::new() }
        }
    }
}

/// A picture-only choice is named by its description.
fn label(choice: &Choice) -> String {
    if !choice.text.is_empty() {
        return choice.text.clone();
    }
    match choice.image.as_ref() {
        Some(image) if !image.alt.is_empty() => image.alt.clone(),
        _ => String::from("(picture)"),
    }
}
