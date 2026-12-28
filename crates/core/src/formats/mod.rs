//! Reads and writes quiz files.
//!
//! Imports are best effort: a question that cannot be read becomes a warning,
//! and only a file that yields no question at all is an error.

mod aiken;
mod airquiz;
mod archive;
mod decode;
mod detect;
pub(crate) mod fold;
mod gift;
pub(crate) mod html;
mod json;
mod media;
mod moodle;
mod sink;
mod table;
mod v1;

use crate::model::*;
use crate::protocol::ImportWarning;

pub(crate) use table::write::guard as table_guard;

/// Largest file accepted by [`import`].
const MAX_INPUT_BYTES: usize = 20 * 1024 * 1024;

#[derive(Debug, Clone)]
pub struct ExportFile {
    pub filename: String,
    pub content_type: &'static str,
    pub bytes: Vec<u8>,
}

/// `media` holds images found in the file, keyed by the placeholder id used in the
/// quizzes' `ImageRef`s; the caller stores them and rewrites the ids.
#[derive(Debug, Clone)]
pub struct Imported {
    pub format: &'static str,
    pub quizzes: Vec<Quiz>,
    pub warnings: Vec<ImportWarning>,
    pub media: Vec<(String, Vec<u8>)>,
}

#[derive(Debug, thiserror::Error)]
pub enum FormatError {
    #[error("this file type is not supported")]
    Unknown,
    #[error("the file could not be read: {0}")]
    Malformed(String),
    #[error("no questions were found in the file")]
    Empty,
    #[error("the file is too large")]
    TooLarge,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuizFormat {
    AirQuiz,
    Json,
    Csv,
    Gift,
    Aiken,
    Moodle,
}

/// Works out the format from the content first and the file name second.
pub fn import(filename: &str, bytes: &[u8]) -> Result<Imported, FormatError> {
    if bytes.len() > MAX_INPUT_BYTES {
        return Err(FormatError::TooLarge);
    }
    let mut sink = sink::Sink::default();
    let title = title_from_filename(filename);
    let (format, quiz) = match detect::detect(filename, bytes)? {
        detect::Detected::AirQuiz => ("airquiz", airquiz::read(bytes, &title, &mut sink)?),
        detect::Detected::Xlsx => ("xlsx", table::xlsx::read(bytes, &title, &mut sink)?),
        detect::Detected::Json(text) => ("json", json::read(&text, &title, &mut sink)?),
        detect::Detected::Csv(text) => ("csv", table::csv::read(&text, &title, &mut sink)?),
        detect::Detected::Gift(text) => ("gift", gift::parse::read(&text, &title, &mut sink)?),
        detect::Detected::Aiken(text) => ("aiken", aiken::read(&text, &title, &mut sink)?),
        detect::Detected::Moodle(text) => ("moodle", moodle::read::read(&text, &title, &mut sink)?),
    };
    if quiz.questions.is_empty() {
        return Err(FormatError::Empty);
    }
    let (warnings, media) = sink.finish();
    Ok(Imported { format, quizzes: vec![quiz], warnings, media })
}

/// `load_image` returns the bytes for an image id. Questions a format cannot
/// express are left out and reported.
pub fn export(
    quiz: &Quiz,
    format: QuizFormat,
    load_image: &dyn Fn(&str) -> Option<Vec<u8>>,
) -> Result<(ExportFile, Vec<ImportWarning>), FormatError> {
    let mut sink = sink::Sink::default();
    let (bytes, extension, content_type) = match format {
        QuizFormat::AirQuiz => (airquiz::write(quiz, load_image, &mut sink)?, "airquiz", "application/zip"),
        QuizFormat::Json => (json::write(quiz, &mut sink)?, "json", "application/json"),
        QuizFormat::Csv => (table::write::write(quiz, &mut sink)?, "csv", "text/csv; charset=utf-8"),
        QuizFormat::Gift => (gift::write::write(quiz, &mut sink), "gift.txt", TEXT),
        QuizFormat::Aiken => (aiken::write(quiz, &mut sink), "aiken.txt", TEXT),
        QuizFormat::Moodle => (moodle::write::write(quiz, load_image, &mut sink), "xml", "application/xml"),
    };
    let filename = format!("{}.{extension}", file_stem(&quiz.title, "quiz"));
    let (warnings, _) = sink.finish();
    Ok((ExportFile { filename, content_type, bytes }, warnings))
}

const TEXT: &str = "text/plain; charset=utf-8";

fn title_from_filename(filename: &str) -> String {
    let base = filename.rsplit(['/', '\\']).next().unwrap_or(filename);
    let mut stem = base.rsplit_once('.').map_or(base, |(stem, _)| stem);
    for suffix in [".gift", ".aiken"] {
        stem = stem.strip_suffix(suffix).unwrap_or(stem);
    }
    let title = stem.replace('_', " ").trim().to_string();
    if title.is_empty() { "Imported quiz".to_string() } else { title }
}

/// A file name that is safe on every operating system, keeping non-Latin letters.
pub(crate) fn file_stem(title: &str, fallback: &str) -> String {
    let cleaned: String =
        title.chars().map(|c| if c.is_alphanumeric() || c == '-' || c == '_' { c } else { ' ' }).collect();
    let stem: String = cleaned.split_whitespace().collect::<Vec<_>>().join("-").chars().take(60).collect();
    if stem.is_empty() { fallback.to_string() } else { stem }
}
