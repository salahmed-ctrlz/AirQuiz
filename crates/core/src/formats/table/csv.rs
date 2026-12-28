//! Delimited text. The delimiter is whichever makes the header row readable,
//! because French and Spanish spreadsheets write semicolons.

use csv::ReaderBuilder;

use super::Layout;
use crate::formats::FormatError;
use crate::formats::sink::{MAX_QUESTIONS, Sink};
use crate::model::Quiz;

fn reader(text: &str, delimiter: u8) -> csv::Reader<&[u8]> {
    ReaderBuilder::new().delimiter(delimiter).has_headers(false).flexible(true).from_reader(text.as_bytes())
}

/// Drops the `sep=;` line some spreadsheets put first.
fn body(text: &str) -> &str {
    let trimmed = text.trim_start();
    if trimmed.get(..4).is_some_and(|p| p.eq_ignore_ascii_case("sep=")) {
        trimmed.split_once('\n').map_or("", |(_, rest)| rest)
    } else {
        trimmed
    }
}

fn delimiter(text: &str) -> Option<u8> {
    b",;\t"
        .iter()
        .copied()
        .filter_map(|d| {
            let header = reader(text, d).records().next()?.ok()?;
            let layout = Layout::from_header(&header.iter().collect::<Vec<_>>())?;
            Some((layout.recognised(), d))
        })
        .max_by_key(|&(recognised, _)| recognised)
        .map(|(_, d)| d)
}

pub(in crate::formats) fn has_header(text: &str) -> bool {
    delimiter(body(text)).is_some()
}

pub(in crate::formats) fn read(text: &str, title: &str, sink: &mut Sink) -> Result<Quiz, FormatError> {
    let text = body(text);
    let records = reader(text, delimiter(text).unwrap_or(b',')).into_records();
    // Bounded, but read past the question cap so that the cut is reported.
    let rows = records.take(MAX_QUESTIONS * 2).map_while(Result::ok);
    super::build(rows.map(|r| r.iter().map(String::from).collect()), title, sink)
}
