//! Live mode scoring.

use crate::model::*;
use crate::protocol::LeaderboardEntry;

/// Leaderboard score for one answer. With the speed bonus a correct answer earns
/// up to 50% extra, falling linearly to nothing at the deadline.
pub fn score(_grade: &Grade, _answered_after_ms: Millis, _allowed_ms: Option<Millis>, _speed_bonus: bool) -> f64 {
    todo!()
}

/// Ranks `(participant id, name, score)`; ties share a rank (1, 2, 2, 4).
/// Returns the first `top` plus the row for `you` when it falls outside them.
pub fn leaderboard(_scores: &[(String, String, f64)], _you: Option<&str>, _top: usize) -> Vec<LeaderboardEntry> {
    todo!()
}
