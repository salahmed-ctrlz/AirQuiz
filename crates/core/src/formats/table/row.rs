//! One spreadsheet row to one question.

use super::Row;
use crate::formats::fold::{fold, is_any};
use crate::formats::sink::{self, Sink};
use crate::grading::normalise_answer;
use crate::model::*;

#[derive(Clone, Copy)]
enum Kind {
    Single,
    Multiple,
    TrueFalse,
    Short,
    Numeric,
    Ordering,
    Matching,
    Open,
    Poll,
}

const KINDS: [(Kind, &[&str]); 9] = [
    (Kind::Single, &["single", "single choice", "choice", "mcq", "qcm", "qcu", "unique", "اختيار"]),
    (Kind::Multiple, &["multiple", "multiple choice", "multi", "multiple answers", "متعدد"]),
    (
        Kind::TrueFalse,
        &["truefalse", "true false", "tf", "boolean", "vrai faux", "verdadero falso", "صح خطأ"],
    ),
    (Kind::Short, &["short", "short answer", "text", "réponse courte", "respuesta corta"]),
    (Kind::Numeric, &["numeric", "number", "numerical", "numérique", "numérico", "رقمي"]),
    (Kind::Ordering, &["ordering", "order", "sequence", "ordre", "ترتيب"]),
    (Kind::Matching, &["matching", "match", "pairs", "appariement", "توصيل"]),
    (Kind::Open, &["open", "open text", "essay", "long", "rédaction", "مقالي"]),
    (Kind::Poll, &["poll", "survey", "sondage", "encuesta", "استطلاع"]),
];

fn kind_named(name: &str) -> Option<Kind> {
    let name = name.replace(['_', '-', '/'], " ");
    KINDS.iter().find(|(_, names)| is_any(&name, names)).map(|&(kind, _)| kind)
}

fn truth(text: &str) -> Option<bool> {
    const YES: &[&str] = &["true", "t", "yes", "vrai", "v", "oui", "verdadero", "sí", "صح", "صحيح", "نعم"];
    const NO: &[&str] = &["false", "f", "no", "faux", "non", "falso", "خطأ", "خاطئ", "لا"];
    if is_any(text, YES) { Some(true) } else { is_any(text, NO).then_some(false) }
}

/// Case and spacing do not matter when the cell repeats an option.
fn same_text(a: &str, b: &str) -> bool {
    normalise_answer(a, false, true) == normalise_answer(b, false, true)
}

/// Accepts a decimal comma, as French spreadsheets write it.
pub(super) fn number(text: &str) -> Option<f64> {
    let compact: String = text.chars().filter(|c| !c.is_whitespace()).collect();
    let dotted = if compact.contains('.') { compact } else { compact.replacen(',', ".", 1) };
    dotted.parse().ok().filter(|n: &f64| n.is_finite())
}

/// Which options the `correct` cell names: the exact text, letters, or numbers.
fn picks(correct: &str, options: &[String]) -> Option<Vec<usize>> {
    let by_text = |wanted: &str| options.iter().position(|o| same_text(o, wanted));
    if let Some(index) = by_text(correct) {
        return Some(vec![index]);
    }
    let by_label = |label: &str| {
        let mut chars = label.chars();
        let index = match (chars.next(), chars.next()) {
            (Some(letter), None) if letter.is_ascii_alphabetic() => {
                usize::from(letter.to_ascii_uppercase() as u8 - b'A')
            }
            _ => label.parse::<usize>().ok()?.checked_sub(1)?,
        };
        (index < options.len()).then_some(index)
    };
    let separator = if correct.contains([';', '|']) { [';', '|'] } else { [',', '،'] };
    let mut found = Vec::new();
    for part in correct.split(separator).map(str::trim).filter(|p| !p.is_empty()) {
        let index = by_text(part).or_else(|| by_label(part))?;
        if !found.contains(&index) {
            found.push(index);
        }
    }
    (!found.is_empty()).then_some(found)
}

fn infer(row: &Row) -> Kind {
    if row.options.is_empty() {
        match () {
            () if truth(&row.correct).is_some() => Kind::TrueFalse,
            () if row.correct.is_empty() => Kind::Open,
            () => Kind::Short,
        }
    } else if picks(&row.correct, &row.options).is_some_and(|p| p.len() > 1) {
        Kind::Multiple
    } else {
        Kind::Single
    }
}

fn alternatives(text: &str) -> impl Iterator<Item = String> {
    text.split([';', '|']).map(str::trim).filter(|a| !a.is_empty()).map(String::from)
}

fn matching_pair(option: &str) -> Option<MatchPair> {
    let (left, right) = option.split_once("->").or_else(|| option.split_once('='))?;
    Some(MatchPair { left: sink::choice(left.trim()), right: sink::choice(right.trim()) })
}

/// `3.14`, `3.14±0.01`, `3.14 +- 0.01` or `3.14:0.01`.
fn numeric(correct: &str, unit: &str) -> Option<QuestionKind> {
    let (value, tolerance) = match ["±", "+-", "+/-", ":"].iter().find_map(|s| correct.split_once(s)) {
        Some((value, tolerance)) => (number(value)?, number(tolerance)?.abs()),
        None => (number(correct)?, 0.0),
    };
    Some(QuestionKind::Numeric { value, tolerance, unit: unit.to_string() })
}

fn kind(row: &Row, wanted: Kind) -> Result<QuestionKind, &'static str> {
    let choices = || row.options.iter().map(sink::choice).collect::<Vec<_>>();
    Ok(match wanted {
        Kind::Single | Kind::Multiple => {
            let options = choices();
            let picked = picks(&row.correct, &row.options).ok_or("the correct answer matches no option")?;
            let ids: Vec<String> = picked.iter().map(|&i| options[i].id.clone()).collect();
            match (wanted, <[String; 1]>::try_from(ids.clone())) {
                (Kind::Single, Ok([correct])) => QuestionKind::SingleChoice { options, correct },
                (Kind::Single, Err(_)) => return Err("a single choice question has one correct answer"),
                _ => QuestionKind::MultipleChoice { options, correct: ids, partial_credit: false },
            }
        }
        Kind::TrueFalse => {
            QuestionKind::TrueFalse { correct: truth(&row.correct).ok_or("expected true or false")? }
        }
        Kind::Short => {
            let mut accepted: Vec<String> = alternatives(&row.correct).collect();
            if accepted.is_empty() {
                accepted.clone_from(&row.options);
            }
            QuestionKind::ShortAnswer { accepted, case_sensitive: false, accent_sensitive: false }
        }
        Kind::Numeric => {
            let unit = row.options.first().map_or("", String::as_str);
            numeric(&row.correct, unit).ok_or("the correct answer is not a number")?
        }
        Kind::Ordering => QuestionKind::Ordering { items: choices(), partial_credit: false },
        Kind::Matching => QuestionKind::Matching {
            pairs: row
                .options
                .iter()
                .map(|o| matching_pair(o))
                .collect::<Option<_>>()
                .ok_or("write each pair as left -> right")?,
            partial_credit: false,
        },
        Kind::Open => {
            let max_chars = row.options.first().and_then(|o| o.parse().ok()).filter(|&n| n > 0);
            QuestionKind::OpenText {
                max_chars: max_chars.unwrap_or(sink::OPEN_TEXT_CHARS),
                guidance: row.correct.clone(),
            }
        }
        Kind::Poll => QuestionKind::Poll { options: choices(), multiple: fold(&row.correct) == "multiple" },
    })
}

pub(super) fn question(row: Row, at: u32, sink: &mut Sink) -> Result<Question, &'static str> {
    let wanted = match row.kind.as_str() {
        "" => infer(&row),
        name => kind_named(name).ok_or("unknown question type")?,
    };
    let mut question = sink::question(row.question.clone(), kind(&row, wanted)?);
    if !row.points.is_empty() {
        match number(&row.points).filter(|&p| p >= 0.0) {
            Some(points) => sink::set_points(&mut question, points),
            None => sink.warn(at, "points not understood, 1 used"),
        }
    }
    if !row.time.is_empty() {
        let seconds = number(&row.time).filter(|&s| s >= 1.0 && s <= f64::from(u32::MAX));
        match seconds {
            Some(seconds) => question.time_limit_s = Some(seconds as u32),
            None => sink.warn(at, "time not understood"),
        }
    }
    question.explanation = row.explanation;
    question.tags =
        row.tags.split([';', ',', '،']).map(str::trim).filter(|t| !t.is_empty()).map(String::from).collect();
    Ok(question)
}
