//! Live mode: the class moves through the questions together.

use airquiz_core::protocol::{LiveQuestionView, LiveReveal, PlayServerMessage, TeachServerMessage};
use airquiz_core::{
    Answer, LivePhase, LiveState, Millis, PaperPlan, Question, SessionStatus, grading, live, report,
};
use rand::SeedableRng;
use rand::rngs::StdRng;
use sha2::{Digest, Sha256};

use super::conn::encode;
use super::room::{GRACE_MS, Person, Room};
use crate::error::{Failure, Result};

const LEADERBOARD_TOP: usize = 5;

/// The parts of a live view that are the same for everyone.
struct Shared {
    state: LiveState,
    reveal: Option<LiveReveal>,
    scores: Vec<(String, String, f64)>,
}

impl Room {
    fn allowed_ms(&self, question: &Question) -> Millis {
        let seconds = question.time_limit_s.unwrap_or(self.session.settings.live_seconds);
        Millis::from(seconds) * 1_000
    }

    fn current_question(&self) -> Option<&Question> {
        let index = self.session.live.as_ref()?.index;
        self.questions.get(index as usize)
    }

    pub(super) fn open_question(&mut self, index: u32) {
        let Some(question) = self.questions.get(index as usize) else { return };
        let now = self.now();
        let closes_at = now + self.allowed_ms(question);
        self.session.live =
            Some(LiveState { index, phase: LivePhase::Open, opened_at: now, closes_at: Some(closes_at) });
    }

    /// Shifts the question's start so that time spent paused does not count
    /// against anyone's speed.
    pub(super) fn resume_question(&mut self, now: Millis, remaining: Option<Millis>) {
        let allowed = self.current_question().map(|question| self.allowed_ms(question));
        let (Some(live), Some(allowed), Some(remaining)) = (self.session.live.as_mut(), allowed, remaining)
        else {
            return;
        };
        live.closes_at = Some(now + remaining);
        live.opened_at = now - (allowed - remaining).max(0);
    }

    /// How long the open question had been open, if it still takes answers.
    pub(super) fn live_elapsed(&self, question_id: &str, now: Millis) -> Option<Millis> {
        let live = self.session.live.as_ref()?;
        let current = self.current_question()?.id == question_id;
        let open = live.phase == LivePhase::Open && live.closes_at.is_some_and(|at| now <= at + GRACE_MS);
        (current && open).then(|| (now - live.opened_at).max(0))
    }

    pub(super) fn live_next(&mut self) {
        let next = self.session.live.as_ref().map_or(0, |live| live.index + 1);
        if next as usize >= self.questions.len() {
            self.end(self.now());
            return;
        }
        self.open_question(next);
        self.changed_question();
    }

    pub(super) fn live_reveal(&mut self) -> Result<()> {
        match self.session.live.as_mut() {
            Some(live) if live.phase == LivePhase::Open => {
                live.phase = LivePhase::Revealed;
                live.closes_at = None;
                self.changed_question();
                Ok(())
            }
            _ => Err(Failure::conflict("The answer is already shown.")),
        }
    }

    pub(super) fn live_leaderboard(&mut self) {
        if let Some(live) = self.session.live.as_mut() {
            live.phase = LivePhase::Leaderboard;
            live.closes_at = None;
        }
        self.changed_question();
    }

    pub(super) fn close_due_question(&mut self, now: Millis) {
        let due = self
            .session
            .live
            .as_ref()
            .is_some_and(|live| live.closes_at.is_some_and(|at| now >= at + GRACE_MS));
        if due && self.live_reveal().is_err() {
            tracing::warn!("a question with a deadline was not open");
        }
    }

    fn changed_question(&mut self) {
        self.save_session();
        self.broadcast_live();
    }

    pub(super) fn broadcast_live(&mut self) {
        let Some(shared) = self.shared_view() else { return };
        for id in self.connected() {
            self.send_view(&id, &shared);
        }
        self.send_teacher_live();
    }

    pub(super) fn send_live(&mut self, participant_id: &str) {
        if let Some(shared) = self.shared_view() {
            self.send_view(participant_id, &shared);
        }
    }

    fn shared_view(&self) -> Option<Shared> {
        let state = self.session.live.clone()?;
        let question = self.current_question()?;
        let reveal = (state.phase != LivePhase::Open).then(|| {
            let answers: Vec<&Answer> = self
                .present()
                .into_iter()
                .filter_map(|p| p.responses.get(&question.id)?.answer.as_ref())
                .collect();
            LiveReveal {
                solution: grading::solution(question),
                distribution: report::distribution(question, &answers),
                answered: answers.len() as u32,
                your_grade: None,
                explanation: question.explanation.clone(),
            }
        });
        let scores = if state.phase == LivePhase::Leaderboard { self.scores() } else { Vec::new() };
        Some(Shared { state, reveal, scores })
    }

    fn scores(&self) -> Vec<(String, String, f64)> {
        let bonus = self.session.settings.live_speed_bonus;
        self.present()
            .into_iter()
            .map(|person| {
                let total = self.score_of_person(person, bonus);
                (person.record.id.clone(), person.record.name.clone(), total)
            })
            .collect()
    }

    fn score_of_person(&self, person: &Person, speed_bonus: bool) -> f64 {
        person
            .responses
            .values()
            .filter_map(|response| {
                let question = self.question(&response.question_id)?;
                let allowed = Some(self.allowed_ms(question));
                Some(live::score(&response.grade, response.elapsed_ms, allowed, speed_bonus))
            })
            .sum::<f64>()
            + 0.0
    }

    fn view(&self, shared: &Shared, question: airquiz_core::PaperQuestion) -> LiveQuestionView {
        LiveQuestionView {
            index: shared.state.index,
            total: self.questions.len() as u32,
            phase: shared.state.phase,
            closes_at: shared.state.closes_at,
            question,
            reveal: shared.reveal.clone(),
            leaderboard: Vec::new(),
        }
    }

    fn send_view(&mut self, participant_id: &str, shared: &Shared) {
        let Some((paper, _)) = self.paper(participant_id) else { return };
        let Some(current) = self.current_question() else { return };
        let Some(question) = paper.iter().find(|q| q.id == current.id).cloned() else { return };
        let grade = self.people.get(participant_id).map(|person| {
            person
                .responses
                .get(&current.id)
                .map(|r| r.grade)
                .unwrap_or_else(|| grading::grade(current, None))
        });
        let mut view = self.view(shared, question);
        if let Some(reveal) = view.reveal.as_mut() {
            reveal.your_grade = grade;
        }
        if shared.state.phase == LivePhase::Leaderboard {
            view.leaderboard = live::leaderboard(&shared.scores, Some(participant_id), LEADERBOARD_TOP);
        }
        let message = PlayServerMessage::Live { view, server_time: self.now() };
        self.tell(participant_id, &message);
    }

    /// The projector shows one shuffled order for the whole class. It is derived
    /// from the session id so that it survives a restart. The stored order is
    /// never used: for ordering and matching it is the answer.
    fn projector_question(&self) -> Option<airquiz_core::PaperQuestion> {
        let seed: [u8; 32] = Sha256::digest(self.session.id.as_bytes()).into();
        let plan: PaperPlan =
            airquiz_core::paper::plan(&self.questions, &self.session.settings, &mut StdRng::from_seed(seed));
        let index = self.session.live.as_ref()?.index as usize;
        let item = plan.items.into_iter().nth(index)?;
        airquiz_core::paper::render(&self.questions, &PaperPlan { items: vec![item] }).pop()
    }

    pub(super) fn teacher_live(&self) -> Option<airquiz_core::protocol::TeachServerMessage> {
        if !self.is_live() || self.session.status == SessionStatus::Lobby {
            return None;
        }
        let shared = self.shared_view()?;
        let mut view = self.view(&shared, self.projector_question()?);
        view.leaderboard = live::leaderboard(&shared.scores, None, LEADERBOARD_TOP);
        let current = &self.current_question()?.id;
        let answered = self
            .present()
            .into_iter()
            .filter(|p| p.responses.get(current).is_some_and(|r| r.answer.is_some()))
            .count() as u32;
        let online = self.players.len() as u32;
        Some(TeachServerMessage::Live { view, answered, online })
    }

    pub(super) fn send_teacher_live(&mut self) {
        if self.watchers.is_empty() {
            return;
        }
        if let Some(message) = self.teacher_live() {
            let text = encode(&message);
            self.watchers.retain(|watcher| watcher.send_raw(text.clone()));
        }
    }
}
