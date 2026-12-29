//! How the room looks from outside. Nothing built for a participant contains a
//! correct answer unless the teacher has revealed or released it.

use airquiz_core::protocol::{
    ParticipantResult, PlayServerMessage, PlayState, ResultItem, SessionDetail, SheetCell, SheetRow,
};
use airquiz_core::{
    Answer, Millis, Participant, ParticipantStatus, Response, SessionStatus, Verdict, grading,
};

use super::room::{Person, Room};

impl Room {
    /// When this participant's time runs out, if a clock is running.
    pub(super) fn deadline(&self, person: &Person) -> Option<Millis> {
        let extra = Millis::from(person.record.extra_minutes) * 60_000;
        self.session.ends_at.map(|ends_at| ends_at + extra)
    }

    /// True when this participant's clock has not run out, or there is none.
    pub(super) fn has_time_left(&self, person: &Person) -> bool {
        if self.is_live() {
            return true;
        }
        if self.session.status == SessionStatus::Paused {
            let extra = Millis::from(person.record.extra_minutes) * 60_000;
            return self.session.paused_remaining_ms.is_none_or(|left| left + extra > 0);
        }
        self.deadline(person).is_none_or(|deadline| deadline > self.now())
    }

    pub(super) fn play_state(&self, person: &Person) -> PlayState {
        let session = &self.session;
        let extra = Millis::from(person.record.extra_minutes) * 60_000;
        PlayState {
            title: session.title.clone(),
            organisation: self.organisation.clone(),
            code: session.code.clone(),
            mode: session.settings.mode,
            status: session.status,
            ends_at: if session.status == SessionStatus::Running && !self.is_live() {
                self.deadline(person)
            } else {
                None
            },
            paused_remaining_ms: session.paused_remaining_ms.map(|left| (left + extra).max(0)),
            allow_back: session.settings.allow_back,
            track_focus: session.settings.track_focus,
            released: session.released,
            submitted: person.record.status == ParticipantStatus::Submitted,
        }
    }

    pub(super) fn send_state(&mut self, participant_id: &str) {
        let Some(person) = self.people.get(participant_id) else { return };
        let message = PlayServerMessage::State { state: self.play_state(person), server_time: self.now() };
        self.tell(participant_id, &message);
    }

    /// Everything a participant needs after connecting or after the session
    /// changed shape: state, then results, paper or live question.
    pub(super) fn send_welcome(&mut self, participant_id: &str) {
        let Some(person) = self.people.get(participant_id) else { return };
        let answers = person
            .responses
            .values()
            .filter_map(|r| Some((r.question_id.clone(), r.answer.clone()?)))
            .collect();
        let message = PlayServerMessage::Welcome {
            participant_id: participant_id.to_owned(),
            name: person.record.name.clone(),
            state: self.play_state(person),
            answers,
            server_time: self.now(),
        };
        self.tell(participant_id, &message);
        self.send_content(participant_id);
    }

    pub(super) fn send_content(&mut self, participant_id: &str) {
        if self.session.released {
            self.send_results(participant_id);
            return;
        }
        if !matches!(self.session.status, SessionStatus::Running | SessionStatus::Paused) {
            return;
        }
        if self.is_live() {
            self.send_live(participant_id);
            return;
        }
        let working =
            self.people.get(participant_id).is_some_and(|p| p.record.status == ParticipantStatus::Working);
        if working && let Some((_, message)) = self.paper(participant_id) {
            self.tell_raw(participant_id, message);
        }
    }

    pub(super) fn send_results(&mut self, participant_id: &str) {
        if !self.session.released {
            return;
        }
        if let Some(result) = self.result(participant_id) {
            self.tell(participant_id, &PlayServerMessage::Results { result });
        }
    }

    fn result(&mut self, participant_id: &str) -> Option<ParticipantResult> {
        let paper = self.paper(participant_id).map(|(questions, _)| questions);
        let person = self.people.get(participant_id)?;
        let points = score_of(person);
        let max_points = person.record.max_points;
        let percent = (max_points > 0.0).then_some(100.0 * points / max_points);
        let settings = &self.session.settings;
        let items = match paper {
            Some(paper) if settings.release_answers => paper
                .iter()
                .filter_map(|shown| {
                    let question = self.question(&shown.id)?;
                    let response = person.responses.get(&shown.id);
                    let answer: Option<Answer> = response.and_then(|r| r.answer.clone());
                    Some(ResultItem {
                        grade: response.map(|r| r.grade).unwrap_or_else(|| grading::grade(question, None)),
                        question: shown.clone(),
                        answer,
                        solution: grading::solution(question),
                        explanation: question.explanation.clone(),
                        comment: response.map(|r| r.comment.clone()).unwrap_or_default(),
                    })
                })
                .collect(),
            _ => Vec::new(),
        };
        Some(ParticipantResult {
            points,
            max_points,
            percent,
            passed: percent.zip(settings.pass_percent).map(|(got, pass)| got >= f64::from(pass)),
            pending: pending_of(person),
            items,
        })
    }

    pub(super) fn row(&self, person: &Person) -> SheetRow {
        let record = &person.record;
        let plan = record.plan.as_ref().map(|plan| plan.items.as_slice()).unwrap_or_default();
        let cells: Vec<SheetCell> = plan
            .iter()
            .map(|item| SheetCell {
                question_id: item.question_id.clone(),
                verdict: person.responses.get(&item.question_id).map_or(Verdict::Blank, |r| r.grade.verdict),
            })
            .collect();
        let answered = plan
            .iter()
            .filter(|item| person.responses.get(&item.question_id).is_some_and(|r| r.answer.is_some()))
            .count();
        SheetRow {
            participant: Participant {
                id: record.id.clone(),
                name: record.name.clone(),
                fields: record.fields.clone(),
                status: record.status,
                online: self.players.contains_key(&record.id),
                assigned: plan.len() as u32,
                answered: answered as u32,
                points: score_of(person),
                max_points: record.max_points,
                pending: pending_of(person),
                extra_minutes: record.extra_minutes,
                focus_losses: record.focus_losses,
                away_ms: record.away_ms,
                joined_at: record.joined_at,
                submitted_at: record.submitted_at,
            },
            cells,
        }
    }

    pub(super) fn present(&self) -> Vec<&Person> {
        let mut people: Vec<&Person> = self.people.values().filter(|p| p.is_present()).collect();
        people.sort_by(|a, b| (a.record.joined_at, &a.record.id).cmp(&(b.record.joined_at, &b.record.id)));
        people
    }

    pub fn rows(&self) -> Vec<SheetRow> {
        self.present().into_iter().map(|person| self.row(person)).collect()
    }

    /// Stored answers of everyone still in the session.
    pub fn responses(&self) -> Vec<Response> {
        self.present()
            .into_iter()
            .flat_map(|person| {
                let mut responses: Vec<_> = person.responses.values().collect();
                responses.sort_by(|a, b| a.question_id.cmp(&b.question_id));
                responses.into_iter().filter_map(as_response)
            })
            .collect()
    }

    pub fn detail(&self) -> SessionDetail {
        SessionDetail {
            session: self.session.clone(),
            questions: self.questions.to_vec(),
            rows: self.rows(),
            rejoin_requests: self.rejoin_requests(),
        }
    }

    pub fn report(&self) -> airquiz_core::protocol::SessionReport {
        airquiz_core::report::build(
            self.session.clone(),
            self.organisation.clone(),
            &self.questions,
            self.rows(),
            self.responses(),
        )
    }
}

pub(super) fn as_response(record: &airquiz_store::ResponseRecord) -> Option<Response> {
    Some(Response {
        participant_id: record.participant_id.clone(),
        question_id: record.question_id.clone(),
        answer: record.answer.clone()?,
        grade: record.grade,
        manual: record.manual,
        comment: record.comment.clone(),
        answered_at: record.answered_at,
    })
}

fn score_of(person: &Person) -> f64 {
    // An empty sum of floats is -0.0; adding 0.0 keeps it from reaching the screen.
    person.responses.values().map(|r| r.grade.points).sum::<f64>() + 0.0
}

fn pending_of(person: &Person) -> u32 {
    person.responses.values().filter(|r| r.grade.verdict == Verdict::Pending).count() as u32
}
