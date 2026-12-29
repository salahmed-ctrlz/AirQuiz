//! JSON: the v2 envelope, a bare quiz, or a v1 exam file.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::sink::{self, Sink};
use super::{FormatError, v1};
use crate::model::*;

pub(super) const VERSION: u64 = 2;

#[derive(Serialize)]
struct Envelope<'a> {
    airquiz: u64,
    quiz: &'a Quiz,
}

/// Quiz-level fields, read apart from the questions so one bad question does not
/// sink the file.
#[derive(Deserialize, Default)]
#[serde(default)]
struct Header {
    title: String,
    description: String,
    tags: Vec<String>,
}

pub(super) fn serialize(quiz: &Quiz) -> Result<Vec<u8>, FormatError> {
    serde_json::to_vec_pretty(&Envelope { airquiz: VERSION, quiz })
        .map_err(|e| FormatError::Malformed(e.to_string()))
}

pub(super) fn parse(text: &str) -> Result<Value, FormatError> {
    serde_json::from_str(text.trim_start()).map_err(|e| FormatError::Malformed(e.to_string()))
}

pub(super) fn read(text: &str, title: &str, sink: &mut Sink) -> Result<Quiz, FormatError> {
    let mut root = parse(text)?;
    if root.get("airquiz").is_some() {
        root = unwrap_envelope(root)?;
    }
    let first = root.get("questions").and_then(Value::as_array).and_then(|q| q.first());
    let is_v2 = first.is_some_and(|q| q.get("prompt").is_some() || q.get("type").is_some());
    let mut quiz = if is_v2 {
        // Without the archive there are no picture files to go with the references.
        read_quiz(root, title, sink, &mut |_, _, sink, at| {
            sink.warn(at, "image left out: a .json file does not carry pictures");
            None
        })?
    } else {
        v1::read(&root, title, sink)?
    };
    if quiz.title.trim().is_empty() {
        quiz.title = title.to_string();
    }
    Ok(quiz)
}

pub(super) fn unwrap_envelope(mut root: Value) -> Result<Value, FormatError> {
    match root.get("airquiz").and_then(Value::as_u64) {
        Some(VERSION) => Ok(root.get_mut("quiz").map(Value::take).unwrap_or(Value::Null)),
        Some(v) if v > VERSION => {
            Err(FormatError::Malformed("it was made by a newer version of AirQuiz".into()))
        }
        _ => Err(FormatError::Malformed("unknown AirQuiz file version".into())),
    }
}

/// Turns the name used in the file into an image of this import.
pub(super) type Resolve<'a> = dyn FnMut(&str, &str, &mut Sink, u32) -> Option<ImageRef> + 'a;

pub(super) fn read_quiz(
    mut root: Value,
    title: &str,
    sink: &mut Sink,
    resolve: &mut Resolve,
) -> Result<Quiz, FormatError> {
    let Some(Value::Array(entries)) = root.get_mut("questions").map(Value::take) else {
        return Err(FormatError::Malformed("there is no list of questions".into()));
    };
    let header: Header = serde_json::from_value(root).unwrap_or_default();
    let mut questions = Vec::new();
    for (at, entry) in (1..).zip(entries) {
        match serde_json::from_value::<Question>(entry) {
            Ok(mut question) => {
                renew_ids(&mut question);
                let points = question.points;
                question.points = if matches!(question.kind, QuestionKind::Poll { .. }) { 0.0 } else { 1.0 };
                sink::set_points(&mut question, points);
                for image in images_mut(&mut question) {
                    if let Some(old) = image.take() {
                        *image = resolve(&old.id, &old.alt, sink, at);
                    }
                }
                sink.push(&mut questions, at, question);
            }
            Err(error) => sink.warn(at, format!("question left out: {error}")),
        }
    }
    let mut quiz = sink::quiz(if header.title.is_empty() { title } else { &header.title }, questions);
    quiz.description = header.description;
    quiz.tags = header.tags;
    Ok(quiz)
}

/// Fresh ids, keeping the correct answers pointing at the same options. A
/// reference to an option that does not exist stays unknown and is reported.
fn renew_ids(question: &mut Question) {
    use QuestionKind::*;
    question.id = sink::new_id();
    let renew = |choices: &mut Vec<Choice>| -> Vec<(String, String)> {
        choices
            .iter_mut()
            .map(|c| {
                let new = sink::new_id();
                (std::mem::replace(&mut c.id, new.clone()), new)
            })
            .collect()
    };
    let lookup = |map: &[(String, String)], id: &mut String| {
        *id = map.iter().find(|(old, _)| old == id).map(|(_, new)| new.clone()).unwrap_or_default();
    };
    match &mut question.kind {
        SingleChoice { options, correct } => {
            let map = renew(options);
            lookup(&map, correct);
        }
        MultipleChoice { options, correct, .. } => {
            let map = renew(options);
            correct.iter_mut().for_each(|id| lookup(&map, id));
        }
        Poll { options, .. } => drop(renew(options)),
        Ordering { items, .. } => drop(renew(items)),
        Matching { pairs, .. } => {
            for pair in pairs {
                pair.left.id = sink::new_id();
                pair.right.id = sink::new_id();
            }
        }
        TrueFalse { .. } | ShortAnswer { .. } | Numeric { .. } | OpenText { .. } => {}
    }
}

/// Every place a question can hold a picture.
pub(super) fn images_mut(question: &mut Question) -> Vec<&mut Option<ImageRef>> {
    use QuestionKind::*;
    let mut images = vec![&mut question.image];
    match &mut question.kind {
        SingleChoice { options, .. } | MultipleChoice { options, .. } | Poll { options, .. } => {
            images.extend(options.iter_mut().map(|c| &mut c.image));
        }
        Ordering { items, .. } => images.extend(items.iter_mut().map(|c| &mut c.image)),
        Matching { pairs, .. } => {
            for pair in pairs {
                images.push(&mut pair.left.image);
                images.push(&mut pair.right.image);
            }
        }
        TrueFalse { .. } | ShortAnswer { .. } | Numeric { .. } | OpenText { .. } => {}
    }
    images
}

pub(super) fn write(quiz: &Quiz, sink: &mut Sink) -> Result<Vec<u8>, FormatError> {
    let mut quiz = quiz.clone();
    for (at, question) in (1..).zip(&mut quiz.questions) {
        let mut dropped = false;
        for image in images_mut(question) {
            dropped |= image.take().is_some();
        }
        if dropped {
            sink.warn(at, "image not included: export as .airquiz to keep pictures");
        }
    }
    serialize(&quiz)
}
