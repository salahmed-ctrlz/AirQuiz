//! What a participant types to join, which is entirely untrusted.

use std::collections::BTreeMap;

use unicode_normalization::UnicodeNormalization;

use super::Issues;
use crate::grading::normalise_answer;
use crate::grading::text::{collapse_spaces, is_blank, is_invisible};
use crate::model::JoinField;
use crate::protocol::{Issue, IssueCode};

const NAME_MAX: usize = 80;
const VALUE_MAX: usize = 80;

/// Returns the cleaned name and field values.
pub fn check_join(
    fields: &[JoinField],
    name: &str,
    values: &BTreeMap<String, String>,
) -> Result<(String, BTreeMap<String, String>), Vec<Issue>> {
    let mut issues = Issues::default();
    let name = clean(name);
    issues.text(&name, NAME_MAX, "name");
    let mut cleaned = BTreeMap::new();
    for field in fields {
        let value = values.get(&field.id).map(|v| clean(v)).unwrap_or_default();
        let path = format!("fields.{}", field.id);
        if value.is_empty() {
            issues.check(!field.required, path, IssueCode::Required);
        } else if field.choices.is_empty() {
            issues.optional_text(&value, VALUE_MAX, path);
            cleaned.insert(field.id.clone(), value);
        } else if let Some(choice) = field.choices.iter().find(|c| clean(c) == value) {
            cleaned.insert(field.id.clone(), choice.clone());
        } else {
            issues.add(path, IssueCode::UnknownReference);
        }
    }
    issues.finish().map(|()| (name, cleaned))
}

/// Two joins with the same key are the same participant.
pub fn identity_key(name: &str, values: &BTreeMap<String, String>) -> String {
    // Accents are kept: "Zoe" and "Zoé" may be two people.
    let fold = |value: &str| {
        let folded = normalise_answer(value, false, true);
        folded.chars().filter(|c| !matches!(c, '\u{200C}' | '\u{200D}')).collect::<String>()
    };
    let fields: Vec<(&str, String)> = values
        .iter()
        .map(|(id, value)| (id.as_str(), fold(value)))
        .filter(|(_, value)| !value.is_empty())
        .collect();
    // JSON quoting keeps the parts apart whatever characters they contain.
    serde_json::json!([fold(name), fields]).to_string()
}

/// One line of NFC text without control or direction override characters.
/// Empty when nothing visible is left.
fn clean(value: &str) -> String {
    let printable: String = value
        .chars()
        .map(|c| if c.is_whitespace() { ' ' } else { c })
        .filter(|c| !c.is_control() && !is_invisible(*c))
        .collect();
    if is_blank(&printable) {
        return String::new();
    }
    collapse_spaces(&printable).nfc().collect()
}
