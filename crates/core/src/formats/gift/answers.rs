//! The part between the braces. Escaped characters are already hidden behind
//! private-use characters, so every `=`, `~` and `#` seen here is syntax.

use super::parse::restore;
use crate::formats::sink::{self, OPEN_TEXT_CHARS};
use crate::model::*;

pub(super) struct Parsed {
    pub kind: QuestionKind,
    /// Feedback of the correct answer, used when there is no general feedback.
    pub feedback: String,
    pub note: Option<&'static str>,
}

fn parsed(kind: QuestionKind) -> Parsed {
    Parsed { kind, feedback: String::new(), note: None }
}

struct Item {
    right: bool,
    weight: Option<f64>,
    text: String,
    feedback: String,
}

fn number(text: &str) -> Option<f64> {
    text.trim().parse().ok().filter(|n: &f64| n.is_finite())
}

/// Splits at each `=` or `~`.
fn items(body: &str) -> Option<Vec<Item>> {
    let starts: Vec<usize> = body.match_indices(['=', '~']).map(|(at, _)| at).collect();
    if !body[..*starts.first()?].trim().is_empty() {
        return None;
    }
    let ends = starts.iter().skip(1).copied().chain([body.len()]);
    starts
        .iter()
        .zip(ends)
        .map(|(&start, end)| {
            let mut rest = body[start + 1..end].trim();
            let mut weight = None;
            if let Some((value, after)) = rest.strip_prefix('%').and_then(|r| r.split_once('%'))
                && let Some(value) = number(value)
            {
                weight = Some(value);
                rest = after.trim_start();
            }
            let (text, feedback) = rest.split_once('#').unwrap_or((rest, ""));
            Some(Item {
                right: body[start..].starts_with('='),
                weight,
                text: text.trim().to_string(),
                feedback: restore(feedback.trim()),
            })
        })
        .collect()
}

pub(super) fn read(body: &str) -> Result<Parsed, &'static str> {
    let body = body.trim();
    if body.is_empty() {
        return Ok(parsed(QuestionKind::OpenText { max_chars: OPEN_TEXT_CHARS, guidance: String::new() }));
    }
    if let Some(numeric) = body.strip_prefix('#') {
        return numeric_answer(numeric);
    }
    let head = body.split('#').next().unwrap_or_default().trim().to_ascii_uppercase();
    match head.as_str() {
        "T" | "TRUE" => return Ok(parsed(QuestionKind::TrueFalse { correct: true })),
        "F" | "FALSE" => return Ok(parsed(QuestionKind::TrueFalse { correct: false })),
        _ => {}
    }
    let items = items(body).ok_or("the answers are not understood")?;
    if items.iter().all(|i| i.right) {
        if items.iter().all(|i| i.text.contains("->")) {
            return Ok(matching(&items));
        }
        return Ok(short(&items));
    }
    Ok(choice(&items))
}

fn matching(items: &[Item]) -> Parsed {
    let pairs = items
        .iter()
        .filter_map(|i| i.text.split_once("->"))
        // A pair without a left side is a distractor, which has no place here.
        .filter(|(left, _)| !left.trim().is_empty())
        .map(|(left, right)| MatchPair {
            left: sink::choice(restore(left.trim())),
            right: sink::choice(restore(right.trim())),
        })
        .collect::<Vec<_>>();
    let dropped = pairs.len() < items.len();
    Parsed {
        note: dropped.then_some("extra right-hand answers were left out"),
        ..parsed(QuestionKind::Matching { pairs, partial_credit: true })
    }
}

fn short(items: &[Item]) -> Parsed {
    let full = |i: &&Item| i.weight.is_none_or(|w| w >= 100.0);
    let accepted: Vec<String> = items.iter().filter(full).map(|i| restore(&i.text)).collect();
    let partial = accepted.len() < items.len();
    Parsed {
        feedback: items.first().map(|i| i.feedback.clone()).unwrap_or_default(),
        note: partial.then_some("answers worth partial credit were left out"),
        kind: QuestionKind::ShortAnswer { accepted, case_sensitive: false, accent_sensitive: false },
    }
}

/// One full-credit answer makes a single choice. Several `=`, or shared
/// positive weights, make a multiple choice. In our files and Moodle's, wrong
/// answers weighted -100% mean all or nothing.
fn choice(items: &[Item]) -> Parsed {
    let options: Vec<Choice> = items.iter().map(|i| sink::choice(restore(&i.text))).collect();
    let is_right = |i: &Item| i.weight.map_or(i.right, |w| w > 0.0);
    let right: Vec<usize> = (0..items.len()).filter(|&i| is_right(&items[i])).collect();
    let weighted = right.iter().any(|&i| items[i].weight.is_some_and(|w| w < 100.0));
    let feedback = right.first().map(|&i| items[i].feedback.clone()).unwrap_or_default();
    let kind = match right.as_slice() {
        [only] if !weighted => {
            QuestionKind::SingleChoice { correct: options[*only].id.clone(), options }
        }
        _ => {
            let all_or_nothing = items
                .iter()
                .filter(|i| !is_right(i))
                .all(|i| i.weight.is_some_and(|w| w <= -100.0));
            QuestionKind::MultipleChoice {
                correct: right.iter().map(|&i| options[i].id.clone()).collect(),
                partial_credit: weighted && !all_or_nothing,
                options,
            }
        }
    };
    Parsed { kind, feedback, note: None }
}

/// `#value:tolerance`, `#low..high`, or `#=value:tolerance =%50%value:wider`.
fn numeric_answer(body: &str) -> Result<Parsed, &'static str> {
    let mut note = None;
    let mut feedback = String::new();
    let answer = if body.trim_start().starts_with('=') {
        let all = items(body.trim()).ok_or("the number is not understood")?;
        if all.len() > 1 {
            note = Some("only the full-credit number was kept");
        }
        let best = all
            .into_iter()
            .find(|i| i.weight.is_none_or(|w| w >= 100.0))
            .ok_or("there is no full-credit number")?;
        feedback = best.feedback;
        best.text
    } else {
        let (answer, comment) = body.split_once('#').unwrap_or((body, ""));
        feedback.push_str(&restore(comment.trim()));
        answer.to_string()
    };
    // ':' is never escaped here in practice, so restore before splitting.
    let answer = restore(&answer);
    let (value, tolerance) = if let Some((low, high)) = answer.split_once("..") {
        let (low, high) = number(low).zip(number(high)).ok_or("the range is not understood")?;
        ((low + high) / 2.0, (high - low).abs() / 2.0)
    } else {
        let (value, tolerance) = answer.split_once(':').unwrap_or((&answer, "0"));
        let (value, tolerance) =
            number(value).zip(number(tolerance)).ok_or("the number is not understood")?;
        (value, tolerance.abs())
    };
    Ok(Parsed { kind: QuestionKind::Numeric { value, tolerance, unit: String::new() }, feedback, note })
}
