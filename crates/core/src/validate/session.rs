//! Limits on the settings of a session.

use std::collections::HashSet;

use super::Issues;
use super::quiz::SECONDS;
use crate::model::*;
use crate::protocol::{Issue, IssueCode};

const JOIN_FIELDS_MAX: usize = 6;
const CHOICES_MAX: usize = 100;
const LABEL_MAX: usize = 80;

pub fn check_settings(
    settings: &SessionSettings,
    question_count: usize,
) -> Result<(), Vec<Issue>> {
    let mut issues = Issues::default();
    let mut range = |ok: bool, path: &str| issues.check(ok, path, IssueCode::OutOfRange);
    range(settings.duration_minutes.is_none_or(|m| (1..=1440).contains(&m)), "duration_minutes");
    range((1..=2000).contains(&settings.capacity), "capacity");
    range(SECONDS.contains(&settings.live_seconds), "live_seconds");
    range(settings.pass_percent.is_none_or(|p| (1..=100).contains(&p)), "pass_percent");
    if settings.mode == SessionMode::Exam {
        let fits = |n: u32| n >= 1 && n as usize <= question_count;
        range(settings.questions_per_participant.is_none_or(fits), "questions_per_participant");
    }
    check_join_fields(&mut issues, &settings.join_fields);
    issues.finish()
}

fn check_join_fields(issues: &mut Issues, fields: &[JoinField]) {
    issues.check(fields.len() <= JOIN_FIELDS_MAX, "join_fields", IssueCode::TooMany);
    let mut ids = HashSet::new();
    for (i, field) in fields.iter().enumerate() {
        let path = format!("join_fields.{i}");
        if field.id.is_empty() {
            issues.add(format!("{path}.id"), IssueCode::Required);
        } else if !ids.insert(&field.id) {
            issues.add(format!("{path}.id"), IssueCode::Duplicate);
        }
        issues.text(&field.label, LABEL_MAX, format!("{path}.label"));
        let path = format!("{path}.choices");
        issues.check(field.choices.len() <= CHOICES_MAX, path.clone(), IssueCode::TooMany);
        let mut seen = HashSet::new();
        for (j, choice) in field.choices.iter().enumerate() {
            issues.text(choice, LABEL_MAX, format!("{path}.{j}"));
            issues.check(seen.insert(choice.trim()), format!("{path}.{j}"), IssueCode::Duplicate);
        }
    }
}
