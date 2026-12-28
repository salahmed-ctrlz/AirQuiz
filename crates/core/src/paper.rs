//! Builds each participant's own paper.

use rand::Rng;

use crate::model::*;

/// Picks and orders questions and options for one participant.
/// Ordering and matching items are always shuffled, whatever the settings.
pub fn plan<R: Rng + ?Sized>(_questions: &[Question], _settings: &SessionSettings, _rng: &mut R) -> PaperPlan {
    todo!()
}

/// Turns a plan into what the participant sees. Never includes answers.
pub fn render(_questions: &[Question], _plan: &PaperPlan) -> Vec<PaperQuestion> {
    todo!()
}
