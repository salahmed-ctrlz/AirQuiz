//! Live mode scoring.

use crate::grading::round2;
use crate::model::*;
use crate::protocol::LeaderboardEntry;

/// The share of the points that answering instantly adds.
const SPEED_BONUS: f64 = 0.5;

/// Leaderboard score for one answer. With the speed bonus a correct answer earns
/// up to 50% extra, falling linearly to nothing at the deadline.
pub fn score(
    grade: &Grade,
    answered_after_ms: Millis,
    allowed_ms: Option<Millis>,
    speed_bonus: bool,
) -> f64 {
    let points = if grade.points.is_finite() { grade.points.max(0.0) } else { 0.0 };
    let bonus = match allowed_ms {
        Some(allowed) if speed_bonus && allowed > 0 && grade.verdict == Verdict::Correct => {
            let left = 1.0 - answered_after_ms as f64 / allowed as f64;
            SPEED_BONUS * left.clamp(0.0, 1.0)
        }
        _ => 0.0,
    };
    round2(points * (1.0 + bonus))
}

/// Ranks `(participant id, name, score)`; ties share a rank (1, 2, 2, 4).
/// Returns the first `top` plus the row for `you` when it falls outside them.
pub fn leaderboard(
    scores: &[(String, String, f64)],
    you: Option<&str>,
    top: usize,
) -> Vec<LeaderboardEntry> {
    // Rounded first, so that sums differing only by float error still tie.
    let mut ranked: Vec<(&str, &str, f64)> = scores
        .iter()
        .map(|(id, name, score)| {
            let score = if score.is_finite() { round2(*score) } else { 0.0 };
            (id.as_str(), name.as_str(), score)
        })
        .collect();
    ranked.sort_by(|a, b| {
        b.2.total_cmp(&a.2)
            .then_with(|| a.1.to_lowercase().cmp(&b.1.to_lowercase()))
            .then_with(|| a.0.cmp(b.0))
    });
    let mut rank = 0;
    let mut above = None;
    let mut board = Vec::new();
    for (position, (id, name, score)) in (1u32..).zip(ranked) {
        if above != Some(score) {
            rank = position;
            above = Some(score);
        }
        let is_you = you == Some(id);
        if (position as usize) <= top || is_you {
            board.push(LeaderboardEntry { rank, name: name.to_owned(), score, you: is_you });
        }
    }
    board
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grade(verdict: Verdict, points: f64) -> Grade {
        Grade { verdict, points, max_points: 2.0 }
    }

    fn scores(list: &[(&str, f64)]) -> Vec<(String, String, f64)> {
        list.iter().map(|(name, s)| (format!("id-{name}"), name.to_string(), *s)).collect()
    }

    fn rows(board: &[LeaderboardEntry]) -> Vec<(u32, &str, bool)> {
        board.iter().map(|e| (e.rank, e.name.as_str(), e.you)).collect()
    }

    #[test]
    fn the_speed_bonus_falls_linearly_to_nothing() {
        let right = grade(Verdict::Correct, 2.0);
        let at = |after| score(&right, after, Some(20_000), true);
        assert_eq!(at(0), 3.0);
        assert_eq!(at(10_000), 2.5);
        assert_eq!(at(20_000), 2.0);
        assert_eq!(at(23_000), 2.0);
        assert_eq!(at(-500), 3.0);
    }

    #[test]
    fn only_correct_answers_with_a_deadline_earn_a_bonus() {
        let right = grade(Verdict::Correct, 2.0);
        assert_eq!(score(&right, 0, Some(20_000), false), 2.0);
        assert_eq!(score(&right, 0, None, true), 2.0);
        assert_eq!(score(&right, 0, Some(0), true), 2.0);
        assert_eq!(score(&grade(Verdict::Partial, 1.0), 0, Some(20_000), true), 1.0);
        assert_eq!(score(&grade(Verdict::Incorrect, 0.0), 0, Some(20_000), true), 0.0);
    }

    #[test]
    fn ties_share_a_rank() {
        let board = leaderboard(
            &scores(&[("dina", 1.0), ("Bo", 0.3), ("al", 0.1 + 0.2), ("cy", 1.0), ("ed", 0.0)]),
            None,
            10,
        );
        assert_eq!(
            rows(&board),
            [(1, "cy", false), (1, "dina", false), (3, "al", false), (3, "Bo", false), (5, "ed", false)]
        );
    }

    #[test]
    fn you_are_always_on_your_own_board_once() {
        let all = scores(&[("a", 3.0), ("b", 2.0), ("c", 1.0), ("d", 1.0)]);
        let outside = leaderboard(&all, Some("id-d"), 2);
        assert_eq!(rows(&outside), [(1, "a", false), (2, "b", false), (3, "d", true)]);
        let inside = leaderboard(&all, Some("id-a"), 2);
        assert_eq!(rows(&inside), [(1, "a", true), (2, "b", false)]);
        assert!(leaderboard(&all, Some("gone"), 0).is_empty());
    }
}
