//! Marks answers and describes solutions.

mod solution;
pub(crate) mod text;

#[cfg(test)]
pub(crate) mod fixtures;
#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, HashSet};

use crate::model::*;

pub use solution::solution;
pub use text::normalise_answer;

/// Longest answer a short answer question takes, in characters.
pub const SHORT_ANSWER_MAX_CHARS: usize = 500;

/// Absorbs binary floating point error so that `0.3 ± 0` accepts `0.1 + 0.2`.
const NUMERIC_EPSILON: f64 = 1e-9;

/// Marks an answer. `None` is `Verdict::Blank` with 0 points.
pub fn grade(question: &Question, answer: Option<&Answer>) -> Grade {
    let max_points = match question.kind {
        QuestionKind::Poll { .. } => 0.0,
        _ => round2(question.points),
    };
    let marked = |verdict, points| Grade { verdict, points, max_points };
    let Some(answer) = answer.filter(|answer| !is_blank(answer)) else {
        return marked(Verdict::Blank, 0.0);
    };
    match question.kind {
        QuestionKind::Poll { .. } => marked(Verdict::Ungraded, 0.0),
        QuestionKind::OpenText { .. } => marked(Verdict::Pending, 0.0),
        _ => match share(&question.kind, answer) {
            share if share >= 1.0 => marked(Verdict::Correct, max_points),
            share if share > 0.0 => marked(Verdict::Partial, round2(max_points * share)),
            _ => marked(Verdict::Incorrect, 0.0),
        },
    }
}

/// True when the answer has the right shape and only uses ids from the question.
pub fn accepts(question: &Question, answer: &Answer) -> bool {
    match (&question.kind, answer) {
        (QuestionKind::SingleChoice { options, .. }, Answer::Choice { id })
        | (QuestionKind::Poll { options, multiple: false }, Answer::Choice { id }) => {
            options.iter().any(|option| option.id == *id)
        }
        (QuestionKind::MultipleChoice { options, .. }, Answer::Choices { ids })
        | (QuestionKind::Poll { options, multiple: true }, Answer::Choices { ids }) => {
            distinct_and_known(ids.iter(), options.iter())
        }
        (QuestionKind::TrueFalse { .. }, Answer::Bool { .. }) => true,
        (QuestionKind::ShortAnswer { .. }, Answer::Text { value }) => {
            fits(value, SHORT_ANSWER_MAX_CHARS)
        }
        (QuestionKind::OpenText { max_chars, .. }, Answer::Text { value }) => {
            fits(value, *max_chars as usize)
        }
        (QuestionKind::Numeric { .. }, Answer::Number { value }) => value.is_finite(),
        (QuestionKind::Ordering { items, .. }, Answer::Order { ids }) => {
            ids.len() == items.len() && distinct_and_known(ids.iter(), items.iter())
        }
        (QuestionKind::Matching { pairs, .. }, Answer::Pairs { pairs: given }) => {
            distinct_and_known(given.iter().map(|(left, _)| left), pairs.iter().map(|p| &p.left))
                && distinct_and_known(
                    given.iter().map(|(_, right)| right),
                    pairs.iter().map(|p| &p.right),
                )
        }
        _ => false,
    }
}

pub(crate) fn round2(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}

/// Whether two choices look the same to a participant.
pub(crate) fn same_content(a: &Choice, b: &Choice) -> bool {
    a.text == b.text && a.image.as_ref().map(|i| &i.id) == b.image.as_ref().map(|i| &i.id)
}

fn fits(value: &str, max_chars: usize) -> bool {
    value.chars().nth(max_chars).is_none()
}

fn distinct_and_known<'a>(
    ids: impl Iterator<Item = &'a String>,
    choices: impl Iterator<Item = &'a Choice>,
) -> bool {
    let known: HashSet<&str> = choices.map(|choice| choice.id.as_str()).collect();
    let mut seen = HashSet::new();
    ids.into_iter().all(|id| known.contains(id.as_str()) && seen.insert(id.as_str()))
}

fn is_blank(answer: &Answer) -> bool {
    match answer {
        Answer::Choices { ids } | Answer::Order { ids } => ids.is_empty(),
        Answer::Text { value } => text::is_blank(value),
        Answer::Pairs { pairs } => pairs.is_empty(),
        Answer::Choice { .. } | Answer::Bool { .. } | Answer::Number { .. } => false,
    }
}

/// Share of the points an answer earns, from 0 to 1.
fn share(kind: &QuestionKind, answer: &Answer) -> f64 {
    let all_or_nothing = |right: bool| if right { 1.0 } else { 0.0 };
    match (kind, answer) {
        (QuestionKind::SingleChoice { correct, .. }, Answer::Choice { id }) => {
            all_or_nothing(id == correct)
        }
        (QuestionKind::MultipleChoice { correct, partial_credit, .. }, Answer::Choices { ids }) => {
            multiple_choice_share(correct, ids, *partial_credit)
        }
        (QuestionKind::TrueFalse { correct }, Answer::Bool { value }) => {
            all_or_nothing(value == correct)
        }
        (
            QuestionKind::ShortAnswer { accepted, case_sensitive, accent_sensitive },
            Answer::Text { value },
        ) => {
            let normalise = |s: &str| normalise_answer(s, *case_sensitive, *accent_sensitive);
            let given = normalise(value);
            all_or_nothing(!given.is_empty() && accepted.iter().any(|a| normalise(a) == given))
        }
        (QuestionKind::Numeric { value, tolerance, .. }, Answer::Number { value: given }) => {
            let slack = tolerance + NUMERIC_EPSILON * value.abs().max(1.0);
            all_or_nothing(given.is_finite() && (given - value).abs() <= slack)
        }
        (QuestionKind::Ordering { items, partial_credit }, Answer::Order { ids }) => {
            only_full_unless(*partial_credit, ordering_share(items, ids))
        }
        (QuestionKind::Matching { pairs, partial_credit }, Answer::Pairs { pairs: given }) => {
            only_full_unless(*partial_credit, matching_share(pairs, given))
        }
        _ => 0.0,
    }
}

fn only_full_unless(partial_credit: bool, share: f64) -> f64 {
    if partial_credit || share >= 1.0 { share } else { 0.0 }
}

fn multiple_choice_share(correct: &[String], picked: &[String], partial_credit: bool) -> f64 {
    let correct: HashSet<&String> = correct.iter().collect();
    let picked: HashSet<&String> = picked.iter().collect();
    if correct.is_empty() {
        return 0.0;
    }
    if picked == correct {
        return 1.0;
    }
    if !partial_credit {
        return 0.0;
    }
    let right = picked.intersection(&correct).count();
    let wrong = picked.len() - right;
    right.saturating_sub(wrong) as f64 / correct.len() as f64
}

/// Share of positions holding the right item. Identical items are
/// interchangeable, since a participant cannot tell them apart.
fn ordering_share(items: &[Choice], ids: &[String]) -> f64 {
    if items.is_empty() || ids.len() > items.len() {
        return 0.0;
    }
    let by_id: BTreeMap<&str, &Choice> = items.iter().map(|c| (c.id.as_str(), c)).collect();
    let mut used = HashSet::new();
    let placed = items
        .iter()
        .zip(ids)
        .filter(|(expected, id)| {
            by_id.get(id.as_str()).is_some_and(|given| same_content(expected, given))
                && used.insert(id.as_str())
        })
        .count();
    placed as f64 / items.len() as f64
}

fn matching_share(pairs: &[MatchPair], given: &[(String, String)]) -> f64 {
    let rights: BTreeMap<&str, &Choice> =
        pairs.iter().map(|p| (p.right.id.as_str(), &p.right)).collect();
    let mut chosen: BTreeMap<&str, &str> = BTreeMap::new();
    for (left, right) in given {
        chosen.entry(left).or_insert(right);
    }
    let mut used = HashSet::new();
    let matched = pairs
        .iter()
        .filter(|pair| {
            chosen.get(pair.left.id.as_str()).is_some_and(|id| {
                rights.get(id).is_some_and(|right| same_content(&pair.right, right))
                    && used.insert(*id)
            })
        })
        .count();
    if pairs.is_empty() { 0.0 } else { matched as f64 / pairs.len() as f64 }
}
