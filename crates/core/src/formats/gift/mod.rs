//! Moodle's GIFT text format.

mod answers;
pub(super) mod parse;
pub(super) mod write;

/// Characters that carry meaning in GIFT and need a backslash in text.
const SPECIAL: [char; 6] = ['~', '=', '#', '{', '}', ':'];
