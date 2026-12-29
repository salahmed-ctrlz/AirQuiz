//! Checks and tidies quizzes, session settings and join details.

use std::collections::BTreeMap;

use crate::model::*;
use crate::protocol::Issue;

/// Trims text, fills in missing ids, and replaces every choice id with a random
/// one when `fresh_ids` is set (used on import, where ids may give answers away).
pub fn tidy_quiz(_quiz: &mut Quiz, _fresh_ids: bool) {
    todo!()
}

pub fn check_quiz(_quiz: &Quiz) -> Result<(), Vec<Issue>> {
    todo!()
}

pub fn check_settings(_settings: &SessionSettings, _question_count: usize) -> Result<(), Vec<Issue>> {
    todo!()
}

/// Returns the cleaned name and field values.
pub fn check_join(
    _fields: &[JoinField],
    _name: &str,
    _values: &BTreeMap<String, String>,
) -> Result<(String, BTreeMap<String, String>), Vec<Issue>> {
    todo!()
}

/// Two joins with the same key are the same participant.
pub fn identity_key(_name: &str, _values: &BTreeMap<String, String>) -> String {
    todo!()
}
