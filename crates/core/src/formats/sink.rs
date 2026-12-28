//! What every importer and exporter collects along the way, plus the small
//! constructors they share.

use std::collections::HashSet;

use crate::image;
use crate::model::*;
use crate::protocol::ImportWarning;

/// Keeps a hostile file from producing an unbounded quiz.
pub(super) const MAX_QUESTIONS: usize = 2_000;
const MAX_WARNINGS: usize = 200;
const MAX_IMAGE_BYTES: usize = 5 * 1024 * 1024;
const MAX_MEDIA_BYTES: usize = 60 * 1024 * 1024;

#[derive(Default)]
pub(super) struct Sink {
    warnings: Vec<ImportWarning>,
    media: Vec<(String, Vec<u8>)>,
    media_bytes: usize,
}

impl Sink {
    pub fn warn(&mut self, at: impl Into<Option<u32>>, message: impl Into<String>) {
        if self.warnings.len() < MAX_WARNINGS {
            self.warnings.push(ImportWarning { at: at.into(), message: message.into() });
        }
    }

    /// Keeps an imported image and returns the reference to put in the quiz.
    pub fn add_image(&mut self, at: u32, bytes: Vec<u8>, alt: &str) -> Option<ImageRef> {
        let Some(probe) = image::probe(&bytes) else {
            self.warn(at, "image left out: not a usable PNG, JPEG, GIF or WebP picture");
            return None;
        };
        if bytes.len() > MAX_IMAGE_BYTES || self.media_bytes + bytes.len() > MAX_MEDIA_BYTES {
            self.warn(at, "image left out: too large");
            return None;
        }
        self.media_bytes += bytes.len();
        let id = format!("media-{}", self.media.len() + 1);
        self.media.push((id.clone(), bytes));
        Some(ImageRef { id, alt: alt.to_string(), width: probe.width, height: probe.height })
    }

    /// Adds the question if it can be answered and marked, otherwise says why not.
    pub fn push(&mut self, questions: &mut Vec<Question>, at: u32, question: Question) {
        if questions.len() >= MAX_QUESTIONS {
            if questions.len() == MAX_QUESTIONS && !self.warnings.iter().any(|w| w.message == TRUNCATED) {
                self.warn(at, TRUNCATED);
            }
            return;
        }
        match problem(&question) {
            Some(why) => self.warn(at, format!("question left out: {why}")),
            None => questions.push(question),
        }
    }

    pub fn finish(self) -> (Vec<ImportWarning>, Vec<(String, Vec<u8>)>) {
        (self.warnings, self.media)
    }
}

const TRUNCATED: &str = "only the first 2000 questions were read";

fn problem(q: &Question) -> Option<&'static str> {
    use QuestionKind::*;
    if q.prompt.trim().is_empty() && q.image.is_none() {
        return Some("it has no text");
    }
    let empty = |c: &Choice| c.text.trim().is_empty() && c.image.is_none();
    let few_or_blank = |choices: &[Choice]| {
        if choices.len() < 2 {
            Some("it needs at least two options")
        } else if choices.iter().any(empty) {
            Some("it has an empty option")
        } else {
            None
        }
    };
    let known = |options: &[Choice], id: &str| options.iter().any(|o| o.id == id);
    match &q.kind {
        SingleChoice { options, correct } => {
            few_or_blank(options).or_else(|| (!known(options, correct)).then_some("it has no correct answer"))
        }
        MultipleChoice { options, correct, .. } => few_or_blank(options).or_else(|| {
            let distinct: HashSet<_> = correct.iter().collect();
            (correct.is_empty()
                || distinct.len() != correct.len()
                || !correct.iter().all(|c| known(options, c)))
            .then_some("it has no correct answer")
        }),
        Poll { options, .. } => few_or_blank(options),
        Ordering { items, .. } => few_or_blank(items),
        Matching { pairs, .. } => (pairs.len() < 2
            || pairs.iter().any(|p| empty(&p.left) || empty(&p.right)))
        .then_some("matching needs at least two complete pairs"),
        ShortAnswer { accepted, .. } => {
            (!accepted.iter().any(|a| !a.trim().is_empty())).then_some("it has no accepted answer")
        }
        Numeric { value, tolerance, .. } => {
            (!value.is_finite() || !tolerance.is_finite()).then_some("the number is not valid")
        }
        TrueFalse { .. } | OpenText { .. } => None,
    }
}

/// Characters allowed in an open answer when the source format does not say.
pub(super) const OPEN_TEXT_CHARS: u32 = 2_000;

/// Random, so an id says nothing about which option is right.
pub(super) fn new_id() -> String {
    format!("{:016x}", rand::random::<u64>())
}

pub(super) fn choice(text: impl Into<String>) -> Choice {
    Choice { id: new_id(), text: text.into(), image: None }
}

/// A question with the defaults an import starts from.
pub(super) fn question(prompt: impl Into<String>, kind: QuestionKind) -> Question {
    let points = if matches!(kind, QuestionKind::Poll { .. }) { 0.0 } else { 1.0 };
    Question {
        id: new_id(),
        prompt: prompt.into(),
        image: None,
        points,
        explanation: String::new(),
        tags: Vec::new(),
        time_limit_s: None,
        kind,
    }
}

/// Replaces the default points when the source gives a usable value.
pub(super) fn set_points(question: &mut Question, points: f64) {
    if !matches!(question.kind, QuestionKind::Poll { .. }) && points.is_finite() && points >= 0.0 {
        question.points = points;
    }
}

pub(super) fn quiz(title: &str, questions: Vec<Question>) -> Quiz {
    Quiz {
        id: new_id(),
        title: title.to_string(),
        description: String::new(),
        tags: Vec::new(),
        questions,
        created_at: 0,
        updated_at: 0,
    }
}
