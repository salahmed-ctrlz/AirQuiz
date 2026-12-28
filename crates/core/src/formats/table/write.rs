//! CSV export, with a byte order mark so Excel reads Arabic and accents.

use super::MAX_OPTIONS;
use crate::formats::FormatError;
use crate::formats::sink::{OPEN_TEXT_CHARS, Sink};
use crate::model::*;

/// Stops a spreadsheet from running a cell as a formula. Plain numbers such as
/// `-5` are left alone.
pub(crate) fn guard(cell: &str) -> String {
    let risky = cell.starts_with(['=', '+', '-', '@', '\t', '\r']) && cell.parse::<f64>().is_err();
    if risky { format!("'{cell}") } else { cell.to_string() }
}

struct Cells {
    kind: &'static str,
    options: Vec<String>,
    correct: String,
    /// Settings this layout cannot hold.
    lossy: bool,
}

fn cells(kind: &QuestionKind) -> Option<Cells> {
    use QuestionKind::*;
    let texts = |choices: &[Choice]| choices.iter().map(|c| c.text.clone()).collect::<Vec<_>>();
    let letter = |options: &[Choice], id: &str| {
        let index = options.iter().position(|o| o.id == id)?;
        ('A'..='Z').nth(index).map(String::from)
    };
    let out = |kind, options, correct, lossy| Some(Cells { kind, options, correct, lossy });
    match kind {
        SingleChoice { options, correct } => {
            out("single", texts(options), letter(options, correct)?, false)
        }
        MultipleChoice { options, correct, partial_credit } => {
            let letters: Option<Vec<_>> = correct.iter().map(|id| letter(options, id)).collect();
            out("multiple", texts(options), letters?.join(";"), *partial_credit)
        }
        TrueFalse { correct } => out("truefalse", Vec::new(), correct.to_string(), false),
        ShortAnswer { accepted, case_sensitive, accent_sensitive } => {
            let split = accepted.iter().any(|a| a.contains([';', '|']));
            out("short", Vec::new(), accepted.join(";"), *case_sensitive || *accent_sensitive || split)
        }
        Numeric { value, tolerance, unit } => {
            let correct =
                if *tolerance == 0.0 { value.to_string() } else { format!("{value}±{tolerance}") };
            let unit = if unit.is_empty() { Vec::new() } else { vec![unit.clone()] };
            out("numeric", unit, correct, false)
        }
        Ordering { items, partial_credit } => {
            out("ordering", texts(items), String::new(), *partial_credit)
        }
        Matching { pairs, partial_credit } => {
            let ambiguous = pairs.iter().any(|p| p.left.text.contains("->"));
            let options = pairs.iter().map(|p| format!("{} -> {}", p.left.text, p.right.text)).collect();
            out("matching", options, String::new(), *partial_credit || ambiguous)
        }
        OpenText { max_chars, guidance } => {
            let limit = (*max_chars != OPEN_TEXT_CHARS).then(|| max_chars.to_string());
            out("open", limit.into_iter().collect(), guidance.clone(), false)
        }
        Poll { options, multiple } => {
            let correct = if *multiple { "multiple" } else { "" };
            out("poll", texts(options), correct.to_string(), false)
        }
    }
}

fn has_pictures(question: &Question) -> bool {
    use QuestionKind::*;
    let any = |choices: &[Choice]| choices.iter().any(|c| c.image.is_some());
    question.image.is_some()
        || match &question.kind {
            SingleChoice { options, .. } | MultipleChoice { options, .. } | Poll { options, .. } => {
                any(options)
            }
            Ordering { items, .. } => any(items),
            Matching { pairs, .. } => {
                pairs.iter().any(|p| p.left.image.is_some() || p.right.image.is_some())
            }
            _ => false,
        }
}

pub(in crate::formats) fn write(quiz: &Quiz, sink: &mut Sink) -> Result<Vec<u8>, FormatError> {
    let failed = |e: csv::Error| FormatError::Malformed(e.to_string());
    let mut writer = csv::Writer::from_writer(vec![0xEF, 0xBB, 0xBF]);
    let mut header: Vec<String> = vec!["type".into(), "question".into()];
    header.extend((1..=MAX_OPTIONS).map(|i| format!("option{i}")));
    header.extend(["correct", "points", "explanation", "tags", "time"].map(String::from));
    writer.write_record(&header).map_err(failed)?;

    for (at, question) in (1..).zip(&quiz.questions) {
        let Some(mut cells) = cells(&question.kind).filter(|c| c.options.len() <= MAX_OPTIONS) else {
            sink.warn(at, "question left out: CSV holds at most 10 options and needs a correct answer");
            continue;
        };
        if has_pictures(question) {
            sink.warn(at, "pictures are not included in CSV");
        }
        if cells.lossy {
            sink.warn(at, "some marking settings are not kept in CSV");
        }
        cells.options.resize(MAX_OPTIONS, String::new());
        let mut record = vec![cells.kind.to_string(), guard(&question.prompt)];
        record.extend(cells.options.iter().map(|o| guard(o)));
        record.push(guard(&cells.correct));
        record.push(question.points.to_string());
        record.push(guard(&question.explanation));
        record.push(guard(&question.tags.join(";")));
        record.push(question.time_limit_s.map(|s| s.to_string()).unwrap_or_default());
        writer.write_record(&record).map_err(failed)?;
    }
    writer.into_inner().map_err(|e| FormatError::Malformed(e.to_string()))
}
