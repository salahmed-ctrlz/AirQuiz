//! `.airquiz`: a zip holding `quiz.json` and its pictures under `media/`.

use std::collections::{BTreeMap, HashMap};

use super::sink::{self, Sink};
use super::{FormatError, archive, decode, json};
use crate::image;
use crate::model::*;

const MAX_JSON_BYTES: u64 = 10 * 1024 * 1024;
const MAX_PICTURE_BYTES: u64 = 10 * 1024 * 1024;

pub(super) fn read(bytes: &[u8], title: &str, sink: &mut Sink) -> Result<Quiz, FormatError> {
    let mut zip = archive::open(bytes)?;
    let text = archive::read(&mut zip, "quiz.json", MAX_JSON_BYTES)?
        .and_then(|raw| decode::decode(&raw))
        .ok_or_else(|| FormatError::Malformed("quiz.json is missing or not text".into()))?;
    let root = json::unwrap_envelope(json::parse(&text)?)?;
    // The same picture used twice is stored once.
    let mut loaded: HashMap<String, Option<ImageRef>> = HashMap::new();
    json::read_quiz(root, title, sink, &mut |name, alt, sink, at| {
        let image = loaded.entry(name.to_string()).or_insert_with(|| {
            let safe = !name.is_empty() && !name.contains(['/', '\\']) && !name.contains("..");
            let found = safe
                .then(|| archive::read(&mut zip, &format!("media/{name}"), MAX_PICTURE_BYTES))
                .and_then(Result::ok)
                .flatten();
            match found {
                Some(bytes) => sink.add_image(at, bytes, ""),
                None => {
                    sink.warn(at, "image left out: the picture file is missing or unreadable");
                    None
                }
            }
        });
        image.clone().map(|i| ImageRef { alt: alt.to_string(), ..i })
    })
}

pub(super) fn write(
    quiz: &Quiz,
    load_image: &dyn Fn(&str) -> Option<Vec<u8>>,
    sink: &mut Sink,
) -> Result<Vec<u8>, FormatError> {
    let mut quiz = quiz.clone();
    let mut pictures: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    for (at, question) in (1..).zip(&mut quiz.questions) {
        for slot in json::images_mut(question) {
            let Some(image) = slot else { continue };
            if pictures.contains_key(&image.id) {
                continue;
            }
            match load_image(&image.id).filter(|b| image::probe(b).is_some()) {
                Some(bytes) => {
                    pictures.insert(image.id.clone(), bytes);
                }
                None => {
                    sink.warn(at, "image not included: the picture could not be loaded");
                    *slot = None;
                }
            }
        }
    }
    let mut entries = vec![("quiz.json".to_string(), json::serialize(&quiz)?)];
    entries.extend(pictures.into_iter().map(|(id, bytes)| (format!("media/{id}"), bytes)));
    if quiz.questions.len() > sink::MAX_QUESTIONS {
        sink.warn(None, "only the first 2000 questions can be imported again");
    }
    archive::write(&entries)
}
