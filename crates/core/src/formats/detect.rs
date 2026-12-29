//! Content first, file name second.

use super::{FormatError, archive, decode, table};

pub(super) enum Detected {
    AirQuiz,
    Xlsx,
    Json(String),
    Csv(String),
    Gift(String),
    Aiken(String),
    Moodle(String),
}

pub(super) fn detect(filename: &str, bytes: &[u8]) -> Result<Detected, FormatError> {
    if bytes.starts_with(b"PK\x03\x04") {
        let zip = archive::open(bytes)?;
        let has = |name| zip.index_for_name(name).is_some();
        return if has("quiz.json") {
            Ok(Detected::AirQuiz)
        } else if has("xl/workbook.xml") {
            Ok(Detected::Xlsx)
        } else {
            Err(FormatError::Unknown)
        };
    }
    let text = decode::decode(bytes).ok_or(FormatError::Unknown)?;
    let start = text.trim_start();
    if start.is_empty() {
        return Err(FormatError::Empty);
    }
    let extension = filename.rsplit_once('.').map_or_else(String::new, |(_, e)| e.to_ascii_lowercase());

    let json_like = start.starts_with(['{', '[']);
    if json_like && (extension == "json" || serde_json::from_str::<serde::de::IgnoredAny>(start).is_ok()) {
        return Ok(Detected::Json(text));
    }
    if start.starts_with('<') {
        return if start.contains("<quiz") { Ok(Detected::Moodle(text)) } else { Err(FormatError::Unknown) };
    }
    if table::csv::has_header(&text) {
        return Ok(Detected::Csv(text));
    }
    if is_aiken(&text) {
        return Ok(Detected::Aiken(text));
    }
    if extension == "gift" || (extension != "csv" && extension != "tsv" && is_gift(&text)) {
        return Ok(Detected::Gift(text));
    }
    match extension.as_str() {
        "csv" | "tsv" => Ok(Detected::Csv(text)),
        "aiken" => Ok(Detected::Aiken(text)),
        _ => Err(FormatError::Unknown),
    }
}

fn is_aiken(text: &str) -> bool {
    let answer = text.lines().any(|line| super::aiken::answer_letter(line).is_some());
    let option = text.lines().any(|line| super::aiken::option_line(line).is_some_and(|(l, _)| l == 'A'));
    answer && option
}

fn is_gift(text: &str) -> bool {
    let code = text.lines().filter(|line| !line.trim_start().starts_with("//"));
    let (mut open, mut closed) = (false, false);
    for line in code {
        if line.trim_start().starts_with("::") {
            return true;
        }
        open |= line.contains('{');
        closed |= open && line.contains('}');
    }
    closed
}
