//! Exam files from AirQuiz 1: `{"title", "questions": [{"text", "options",
//! "correct" or "correct_index", "time", "image"}]}`.

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use serde::Deserialize;
use serde_json::Value;

use super::FormatError;
use super::sink::{self, Sink};
use crate::model::*;

#[derive(Deserialize)]
struct Entry {
    text: String,
    options: Vec<String>,
    #[serde(default)]
    correct: Option<String>,
    #[serde(default)]
    correct_index: Option<usize>,
    #[serde(default)]
    time: Option<u32>,
    #[serde(default)]
    image: Option<String>,
}

pub(super) fn read(root: &Value, title: &str, sink: &mut Sink) -> Result<Quiz, FormatError> {
    let Some(entries) = root.get("questions").and_then(Value::as_array) else {
        return Err(FormatError::Malformed("there is no list of questions".into()));
    };
    let mut questions = Vec::new();
    for (at, entry) in (1..).zip(entries) {
        match Entry::deserialize(entry) {
            Ok(entry) => {
                let question = convert(entry, at, sink);
                sink.push(&mut questions, at, question);
            }
            Err(error) => sink.warn(at, format!("question left out: {error}")),
        }
    }
    let title = root.get("title").and_then(Value::as_str).unwrap_or(title);
    Ok(sink::quiz(title, questions))
}

fn convert(entry: Entry, at: u32, sink: &mut Sink) -> Question {
    let options: Vec<Choice> = entry.options.iter().map(|o| sink::choice(o.trim())).collect();
    let by_text = entry
        .correct
        .as_deref()
        .map(str::trim)
        .filter(|c| !c.is_empty())
        .and_then(|c| options.iter().find(|o| o.text == c));
    let by_index = entry.correct_index.and_then(|i| options.get(i));
    // An unknown answer leaves the id empty, which `Sink::push` reports.
    let correct = by_text.or(by_index).map(|o| o.id.clone()).unwrap_or_default();
    let mut question = sink::question(entry.text.trim(), QuestionKind::SingleChoice { options, correct });
    question.time_limit_s = entry.time.filter(|&t| t > 0);
    if let Some(image) = entry.image.filter(|i| !i.is_empty()) {
        match data_url(&image) {
            Some(bytes) => question.image = sink.add_image(at, bytes, ""),
            None => sink.warn(at, "image left out: only pictures stored inside the file can be imported"),
        }
    }
    question
}

fn data_url(url: &str) -> Option<Vec<u8>> {
    let (header, payload) = url.strip_prefix("data:")?.split_once(',')?;
    if !header.ends_with(";base64") {
        return None;
    }
    STANDARD.decode(payload.trim()).ok()
}
