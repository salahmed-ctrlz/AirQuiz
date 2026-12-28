//! Limits a quiz must respect before it is saved or run.

use std::collections::HashSet;

use super::Issues;
use crate::model::*;
use crate::protocol::{Issue, IssueCode};

const TITLE_MAX: usize = 200;
const LONG_TEXT_MAX: usize = 4000;
const SHORT_TEXT_MAX: usize = 500;
const UNIT_MAX: usize = 40;
const TAGS_MAX: usize = 20;
const TAG_MAX: usize = 40;
const QUESTIONS_MAX: usize = 500;
const OPTIONS_MAX: usize = 10;
const LIST_MAX: usize = 12;
const ACCEPTED_MAX: usize = 50;
const POINTS_MAX: f64 = 1000.0;
const OPEN_TEXT_MAX_CHARS: u32 = 10_000;
pub(super) const SECONDS: std::ops::RangeInclusive<u32> = 5..=3600;

pub fn check_quiz(quiz: &Quiz) -> Result<(), Vec<Issue>> {
    let mut issues = Issues::default();
    issues.text(&quiz.title, TITLE_MAX, "title");
    issues.optional_text(&quiz.description, LONG_TEXT_MAX, "description");
    check_tags(&mut issues, &quiz.tags, "tags");
    issues.count(quiz.questions.len(), 1, QUESTIONS_MAX, "questions");
    let mut ids = HashSet::new();
    for (i, question) in quiz.questions.iter().enumerate() {
        let path = format!("questions.{i}");
        check_id(&mut issues, &mut ids, &question.id, &path);
        check_question(&mut issues, question, &path);
    }
    issues.finish()
}

fn check_question(issues: &mut Issues, question: &Question, path: &str) {
    issues.text(&question.prompt, LONG_TEXT_MAX, format!("{path}.prompt"));
    issues.optional_text(&question.explanation, LONG_TEXT_MAX, format!("{path}.explanation"));
    check_tags(issues, &question.tags, &format!("{path}.tags"));
    check_image(issues, question.image.as_ref(), path);
    issues.check(
        (0.0..=POINTS_MAX).contains(&question.points),
        format!("{path}.points"),
        IssueCode::OutOfRange,
    );
    issues.check(
        question.time_limit_s.is_none_or(|s| SECONDS.contains(&s)),
        format!("{path}.time_limit_s"),
        IssueCode::OutOfRange,
    );
    check_kind(issues, &question.kind, path);
}

fn check_kind(issues: &mut Issues, kind: &QuestionKind, path: &str) {
    match kind {
        QuestionKind::SingleChoice { options, correct } => {
            check_options(issues, options, path);
            check_correct(issues, options, std::slice::from_ref(correct), path);
        }
        QuestionKind::MultipleChoice { options, correct, .. } => {
            check_options(issues, options, path);
            check_correct(issues, options, correct, path);
        }
        QuestionKind::Poll { options, .. } => check_options(issues, options, path),
        QuestionKind::TrueFalse { .. } => {}
        QuestionKind::ShortAnswer { accepted, .. } => {
            let path = format!("{path}.accepted");
            issues.check(!accepted.is_empty(), path.clone(), IssueCode::NoCorrectAnswer);
            issues.check(accepted.len() <= ACCEPTED_MAX, path.clone(), IssueCode::TooMany);
            for (i, answer) in accepted.iter().enumerate() {
                issues.text(answer, SHORT_TEXT_MAX, format!("{path}.{i}"));
            }
        }
        QuestionKind::Numeric { value, tolerance, unit } => {
            let finite = value.is_finite();
            issues.check(finite, format!("{path}.value"), IssueCode::OutOfRange);
            let usable = tolerance.is_finite() && *tolerance >= 0.0;
            issues.check(usable, format!("{path}.tolerance"), IssueCode::OutOfRange);
            issues.optional_text(unit, UNIT_MAX, format!("{path}.unit"));
        }
        QuestionKind::Ordering { items, .. } => {
            let path = format!("{path}.items");
            issues.count(items.len(), 2, LIST_MAX, &path);
            check_choices(issues, items.iter(), &path, "", &mut HashSet::new());
        }
        QuestionKind::Matching { pairs, .. } => {
            let path = format!("{path}.pairs");
            issues.count(pairs.len(), 2, LIST_MAX, &path);
            let lefts = pairs.iter().map(|p| &p.left);
            check_choices(issues, lefts.clone(), &path, ".left", &mut HashSet::new());
            check_distinct(issues, lefts, &path, ".left");
            // Several items may share a match, so right-hand repeats are allowed.
            let rights = pairs.iter().map(|p| &p.right);
            check_choices(issues, rights, &path, ".right", &mut HashSet::new());
        }
        QuestionKind::OpenText { max_chars, guidance } => {
            let usable = (1..=OPEN_TEXT_MAX_CHARS).contains(max_chars);
            issues.check(usable, format!("{path}.max_chars"), IssueCode::OutOfRange);
            issues.optional_text(guidance, LONG_TEXT_MAX, format!("{path}.guidance"));
        }
    }
}

fn check_options(issues: &mut Issues, options: &[Choice], path: &str) {
    let path = format!("{path}.options");
    issues.count(options.len(), 2, OPTIONS_MAX, &path);
    check_choices(issues, options.iter(), &path, "", &mut HashSet::new());
    check_distinct(issues, options.iter(), &path, "");
}

/// Every choice needs a unique id and either text or a picture.
fn check_choices<'a>(
    issues: &mut Issues,
    choices: impl Iterator<Item = &'a Choice>,
    path: &str,
    side: &str,
    ids: &mut HashSet<&'a str>,
) {
    for (i, choice) in choices.enumerate() {
        let path = format!("{path}.{i}{side}");
        check_id(issues, ids, &choice.id, &path);
        check_image(issues, choice.image.as_ref(), &path);
        if choice.image.is_none() {
            issues.text(&choice.text, SHORT_TEXT_MAX, format!("{path}.text"));
        } else {
            issues.optional_text(&choice.text, SHORT_TEXT_MAX, format!("{path}.text"));
        }
    }
}

/// Two choices a participant cannot tell apart make the question unanswerable.
fn check_distinct<'a>(
    issues: &mut Issues,
    choices: impl Iterator<Item = &'a Choice>,
    path: &str,
    side: &str,
) {
    let mut seen = HashSet::new();
    for (i, choice) in choices.enumerate() {
        let content = (choice.text.trim(), choice.image.as_ref().map(|image| image.id.as_str()));
        if content != ("", None) && !seen.insert(content) {
            issues.add(format!("{path}.{i}{side}.text"), IssueCode::Duplicate);
        }
    }
}

fn check_correct(issues: &mut Issues, options: &[Choice], correct: &[String], path: &str) {
    let path = format!("{path}.correct");
    if correct.iter().all(|id| id.is_empty()) {
        issues.add(path, IssueCode::NoCorrectAnswer);
        return;
    }
    let mut seen = HashSet::new();
    for id in correct {
        if !options.iter().any(|option| option.id == *id) {
            issues.add(path.clone(), IssueCode::UnknownReference);
        } else if !seen.insert(id) {
            issues.add(path.clone(), IssueCode::Duplicate);
        }
    }
}

fn check_id<'a>(issues: &mut Issues, seen: &mut HashSet<&'a str>, id: &'a str, path: &str) {
    if id.is_empty() {
        issues.add(format!("{path}.id"), IssueCode::Required);
    } else if !seen.insert(id) {
        issues.add(format!("{path}.id"), IssueCode::Duplicate);
    }
}

fn check_image(issues: &mut Issues, image: Option<&ImageRef>, path: &str) {
    if let Some(image) = image {
        issues.check(!image.id.is_empty(), format!("{path}.image.id"), IssueCode::Required);
        issues.optional_text(&image.alt, SHORT_TEXT_MAX, format!("{path}.image.alt"));
    }
}

fn check_tags(issues: &mut Issues, tags: &[String], path: &str) {
    issues.check(tags.len() <= TAGS_MAX, path, IssueCode::TooMany);
    for (i, tag) in tags.iter().enumerate() {
        issues.text(tag, TAG_MAX, format!("{path}.{i}"));
    }
}
