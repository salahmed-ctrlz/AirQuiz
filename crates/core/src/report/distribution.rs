//! How the class answered one question.

use std::collections::HashMap;

use crate::formats::fold::{squash, unaccent};
use crate::model::*;
use crate::protocol::AnswerCount;

/// Typed answers can all differ, so only the common ones are listed.
const TOP_GROUPS: usize = 20;

fn row(key: impl Into<String>, label: impl Into<String>, count: u32, correct: bool) -> AnswerCount {
    AnswerCount { key: key.into(), label: label.into(), count, correct }
}

/// Answers of the wrong shape are ignored. Option questions list every option,
/// even those nobody chose; open text has nothing to count.
pub fn distribution(question: &Question, answers: &[&Answer]) -> Vec<AnswerCount> {
    use QuestionKind::*;
    match &question.kind {
        SingleChoice { options, correct } => choices(options, answers, |id| id == correct),
        MultipleChoice { options, correct, .. } => choices(options, answers, |id| correct.contains(id)),
        Poll { options, .. } => choices(options, answers, |_| false),
        TrueFalse { correct } => [true, false]
            .into_iter()
            .map(|value| {
                let count = answers.iter().filter(|a| matches!(a, Answer::Bool { value: v } if *v == value));
                let label = if value { "True" } else { "False" };
                row(value.to_string(), label, count.count() as u32, value == *correct)
            })
            .collect(),
        ShortAnswer { accepted, case_sensitive, accent_sensitive } => {
            let normalise = |text: &str| {
                let text = if *accent_sensitive { text.to_string() } else { unaccent(text) };
                if *case_sensitive {
                    text.split_whitespace().collect::<Vec<_>>().join(" ")
                } else {
                    squash(&text)
                }
            };
            let accepted: Vec<String> = accepted.iter().map(|a| normalise(a)).collect();
            grouped(answers.iter().filter_map(|answer| {
                let Answer::Text { value } = answer else { return None };
                let key = normalise(value);
                let correct = accepted.contains(&key);
                (!key.is_empty()).then(|| (key, value.trim().to_string(), correct))
            }))
        }
        Numeric { value, tolerance, .. } => grouped(answers.iter().filter_map(|answer| {
            let Answer::Number { value: given } = answer else { return None };
            // Adding zero turns -0 into 0, so both land in one group.
            let text = (given + 0.0).to_string();
            let correct = (given - value).abs() <= tolerance.abs() + 1e-9;
            Some((text.clone(), text, correct))
        })),
        Ordering { items, .. } => {
            // Items with the same text are interchangeable.
            let text = |id: &String| items.iter().find(|i| &i.id == id).map(|i| (&i.text, &i.image));
            let wanted: Vec<_> = items.iter().map(|i| Some((&i.text, &i.image))).collect();
            right_or_wrong(answers.iter().filter_map(|answer| {
                let Answer::Order { ids } = answer else { return None };
                Some(ids.iter().map(text).eq(wanted.iter().copied()))
            }))
        }
        Matching { pairs, .. } => right_or_wrong(answers.iter().filter_map(|answer| {
            let Answer::Pairs { pairs: given } = answer else { return None };
            let right_text = |id: &String| pairs.iter().find(|p| &p.right.id == id).map(|p| &p.right.text);
            Some(pairs.iter().all(|pair| {
                given
                    .iter()
                    .find(|(left, _)| *left == pair.left.id)
                    .is_some_and(|(_, right)| right_text(right) == Some(&pair.right.text))
            }))
        })),
        OpenText { .. } => Vec::new(),
    }
}

fn choices(options: &[Choice], answers: &[&Answer], correct: impl Fn(&String) -> bool) -> Vec<AnswerCount> {
    options
        .iter()
        .zip(1..)
        .map(|(option, position)| {
            let count = answers
                .iter()
                .filter(|answer| match answer {
                    Answer::Choice { id } => *id == option.id,
                    Answer::Choices { ids } => ids.contains(&option.id),
                    _ => false,
                })
                .count();
            // A picture-only option still needs a name in tables.
            let label = if option.text.is_empty() {
                format!("Option {position}")
            } else {
                option.text.clone()
            };
            row(option.id.clone(), label, count as u32, correct(&option.id))
        })
        .collect()
}

/// `(key, label, correct)` per answer, most common first, the tail summed up.
fn grouped(answers: impl Iterator<Item = (String, String, bool)>) -> Vec<AnswerCount> {
    let mut groups: HashMap<String, AnswerCount> = HashMap::new();
    for (key, label, correct) in answers {
        groups.entry(key.clone()).or_insert_with(|| row(key, label, 0, correct)).count += 1;
    }
    let mut groups: Vec<_> = groups.into_values().collect();
    groups.sort_by(|a, b| b.count.cmp(&a.count).then_with(|| a.key.cmp(&b.key)));
    if groups.len() > TOP_GROUPS {
        let rest = groups.split_off(TOP_GROUPS).iter().map(|g| g.count).sum();
        // An empty key cannot collide with a typed answer: blanks are not grouped.
        groups.push(row("", "Other answers", rest, false));
    }
    groups
}

fn right_or_wrong(results: impl Iterator<Item = bool>) -> Vec<AnswerCount> {
    let (mut right, mut wrong) = (0, 0);
    for correct in results {
        if correct { right += 1 } else { wrong += 1 }
    }
    vec![row("correct", "Correct", right, true), row("incorrect", "Incorrect", wrong, false)]
}
