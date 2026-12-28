//! Checks and tidies quizzes, session settings and join details.

mod join;
mod quiz;
mod session;
mod tidy;

#[cfg(test)]
mod tests;

use crate::protocol::{Issue, IssueCode};

pub use join::{check_join, identity_key};
pub use quiz::check_quiz;
pub use session::check_settings;
pub use tidy::tidy_quiz;

/// Problems found so far, with the path of each.
#[derive(Default)]
struct Issues(Vec<Issue>);

impl Issues {
    fn add(&mut self, path: impl Into<String>, code: IssueCode) {
        self.0.push(Issue { path: path.into(), code });
    }

    fn check(&mut self, ok: bool, path: impl Into<String>, code: IssueCode) {
        if !ok {
            self.add(path, code);
        }
    }

    /// Text of at most `max` characters.
    fn optional_text(&mut self, value: &str, max: usize, path: impl Into<String>) {
        self.check(value.chars().nth(max).is_none(), path, IssueCode::TooLong);
    }

    /// Text that must say something, in at most `max` characters.
    fn text(&mut self, value: &str, max: usize, path: impl Into<String>) {
        if value.trim().is_empty() {
            self.add(path, IssueCode::Required);
        } else {
            self.optional_text(value, max, path);
        }
    }

    fn count(&mut self, len: usize, min: usize, max: usize, path: &str) {
        self.check(len >= min, path, IssueCode::TooFew);
        self.check(len <= max, path, IssueCode::TooMany);
    }

    fn finish(self) -> Result<(), Vec<Issue>> {
        if self.0.is_empty() { Ok(()) } else { Err(self.0) }
    }
}
