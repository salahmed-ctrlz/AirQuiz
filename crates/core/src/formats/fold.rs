//! Loose text comparison for header names and typed words, using the same
//! rules as answer marking.

use crate::grading::normalise_answer;

/// Ignores case, accents and Arabic diacritics, so "Ecole" meets "école".
pub(crate) fn fold(text: &str) -> String {
    normalise_answer(text, false, false)
}

pub(super) fn is_any(text: &str, names: &[&str]) -> bool {
    let text = fold(text);
    names.iter().any(|name| fold(name) == text)
}
