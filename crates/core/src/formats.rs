//! Reads and writes quiz files.

use crate::model::*;
use crate::protocol::ImportWarning;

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
pub fn import(_filename: &str, _bytes: &[u8]) -> Result<Imported, FormatError> {
    todo!()
}

/// `load_image` returns the bytes for an image id. Questions a format cannot
/// express are left out and reported.
pub fn export(
    _quiz: &Quiz,
    _format: QuizFormat,
    _load_image: &dyn Fn(&str) -> Option<Vec<u8>>,
) -> Result<(ExportFile, Vec<ImportWarning>), FormatError> {
    todo!()
}
