//! GIFT export. Multiple choice carries weights so Moodle reads it too.

use super::SPECIAL;
use crate::formats::sink::{OPEN_TEXT_CHARS, Sink};
use crate::model::*;

fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '\r' => {}
            '\n' => out.push_str("\\n"),
            c if c == '\\' || SPECIAL.contains(&c) => {
                out.push('\\');
                out.push(c);
            }
            c => out.push(c),
        }
    }
    out
}

/// An option starting with `%` would be read as a weight, so give it one.
fn answer(marker: char, weight: Option<String>, text: &str) -> String {
    let weight = weight.or_else(|| {
        text.starts_with('%').then(|| if marker == '=' { "100" } else { "0" }.to_string())
    });
    let weight = weight.map(|w| format!("%{w}%")).unwrap_or_default();
    format!("\t{marker}{weight}{}\n", escape(text))
}

/// The block between the braces, and whether anything was lost on the way.
fn body(kind: &QuestionKind) -> Result<(String, bool), &'static str> {
    use QuestionKind::*;
    Ok(match kind {
        SingleChoice { options, correct } => {
            let lines = options.iter().map(|o| {
                answer(if &o.id == correct { '=' } else { '~' }, None, &o.text)
            });
            (format!("\n{}", lines.collect::<String>()), false)
        }
        MultipleChoice { options, correct, partial_credit } => {
            let share = format!("{:.5}", 100.0 / correct.len().max(1) as f64);
            let share = share.trim_end_matches('0').trim_end_matches('.');
            let wrong = (!partial_credit).then(|| "-100".to_string());
            let lines = options.iter().map(|o| {
                if correct.contains(&o.id) {
                    answer('~', Some(share.to_string()), &o.text)
                } else {
                    answer('~', wrong.clone(), &o.text)
                }
            });
            // With one correct answer a 100% weight would read as single choice.
            if correct.len() < 2 {
                let lines = options
                    .iter()
                    .map(|o| answer(if correct.contains(&o.id) { '=' } else { '~' }, None, &o.text));
                (format!("\n{}", lines.collect::<String>()), true)
            } else {
                (format!("\n{}", lines.collect::<String>()), false)
            }
        }
        TrueFalse { correct } => ((if *correct { "TRUE" } else { "FALSE" }).to_string(), false),
        ShortAnswer { accepted, case_sensitive, accent_sensitive } => {
            if accepted.iter().all(|a| a.contains("->")) {
                return Err("GIFT reads \"->\" as a matching question");
            }
            let lines: String = accepted.iter().map(|a| answer('=', None, a)).collect();
            (format!("\n{lines}"), *case_sensitive || *accent_sensitive)
        }
        Numeric { value, tolerance, unit } => (format!("#{value}:{tolerance}"), !unit.is_empty()),
        Matching { pairs, partial_credit } => {
            if pairs.iter().any(|p| p.left.text.contains("->")) {
                return Err("a left-hand text contains \"->\"");
            }
            let lines: String = pairs
                .iter()
                .map(|p| format!("\t={} -> {}\n", escape(&p.left.text), escape(&p.right.text)))
                .collect();
            (format!("\n{lines}"), !partial_credit)
        }
        OpenText { max_chars, guidance } => {
            (String::new(), *max_chars != OPEN_TEXT_CHARS || !guidance.is_empty())
        }
        Ordering { .. } => return Err("GIFT has no ordering questions"),
        Poll { .. } => return Err("GIFT has no polls"),
    })
}

pub(in crate::formats) fn write(quiz: &Quiz, sink: &mut Sink) -> Vec<u8> {
    let mut out = String::new();
    let mut category = None;
    for (at, question) in (1..).zip(&quiz.questions) {
        let (body, lossy) = match body(&question.kind) {
            Ok(found) => found,
            Err(why) => {
                sink.warn(at, format!("question left out: {why}"));
                continue;
            }
        };
        let tag = question.tags.first();
        if tag != category {
            let name = tag.map_or("$course$/top".to_string(), |t| escape(t));
            out.push_str(&format!("$CATEGORY: {name}\n\n"));
            category = tag;
        }
        let pictures = question.image.is_some() || pictured_options(&question.kind);
        if lossy
            || pictures
            || question.points != 1.0
            || question.time_limit_s.is_some()
            || question.tags.len() > 1
        {
            sink.warn(at, "pictures, points, time or some marking settings are not kept in GIFT");
        }
        let marker = if question.prompt.starts_with('[') { "[plain]" } else { "" };
        let general = if question.explanation.is_empty() {
            String::new()
        } else {
            format!("####{}", escape(&question.explanation))
        };
        out.push_str(&format!("::Q{at}::{marker}{}{{{body}{general}}}\n\n", escape(&question.prompt)));
    }
    out.into_bytes()
}

fn pictured_options(kind: &QuestionKind) -> bool {
    use QuestionKind::*;
    match kind {
        SingleChoice { options, .. } | MultipleChoice { options, .. } => {
            options.iter().any(|o| o.image.is_some())
        }
        Matching { pairs, .. } => pairs.iter().any(|p| p.left.image.is_some() || p.right.image.is_some()),
        _ => false,
    }
}
