//! The participant socket: connecting, answering, submitting.

use airquiz_core::protocol::{ByeReason, PlayClientMessage, PlayServerMessage, RejectReason};
use airquiz_core::{Answer, Millis, ParticipantStatus, SessionStatus, grading};
use airquiz_store::{DeviceState, ResponseRecord};

use super::conn::Conn;
use super::room::{GRACE_MS, Room};

/// Which socket is speaking.
#[derive(Debug, Clone, Copy)]
pub(crate) struct PlayerKey {
    pub token_hash: [u8; 32],
    pub conn_id: u64,
}

/// The most one report of being away can add, to keep nonsense out of reports.
const MAX_AWAY_MS: Millis = 4 * 60 * 60 * 1_000;

impl Room {
    pub fn connect(&mut self, token_hash: [u8; 32], conn: Conn) {
        if self.closed {
            // Dropping the socket makes the device try again; the store then
            // decides whether its token still exists.
            return;
        }
        let Some(device) = self.devices.get(&token_hash).cloned() else {
            conn.send(&PlayServerMessage::Bye { reason: ByeReason::UnknownToken });
            return;
        };
        match device.state {
            DeviceState::Active => self.attach_player(&device.participant_id, conn),
            DeviceState::Pending => {
                conn.send(&PlayServerMessage::Pending);
                self.waiting.insert(token_hash, conn);
            }
            DeviceState::Denied => {
                conn.send(&PlayServerMessage::Bye { reason: ByeReason::ApprovalDenied });
                self.forget_device(token_hash);
            }
        }
    }

    pub(super) fn attach_player(&mut self, participant_id: &str, conn: Conn) {
        if let Some(previous) = self.players.insert(participant_id.to_owned(), conn) {
            previous.send(&PlayServerMessage::Bye { reason: ByeReason::Replaced });
        }
        self.dirty.insert(participant_id.to_owned());
        self.send_welcome(participant_id);
    }

    fn participant_of(&self, key: PlayerKey) -> Option<String> {
        let id = &self.devices.get(&key.token_hash)?.participant_id;
        let current = self.players.get(id)?;
        (current.id == key.conn_id).then(|| id.clone())
    }

    pub fn disconnect(&mut self, key: PlayerKey) {
        if self.waiting.get(&key.token_hash).is_some_and(|conn| conn.id == key.conn_id) {
            self.waiting.remove(&key.token_hash);
        }
        if let Some(id) = self.participant_of(key) {
            self.players.remove(&id);
            self.dirty.insert(id);
        }
    }

    pub fn receive(&mut self, key: PlayerKey, message: PlayClientMessage) {
        if let PlayClientMessage::Ping = message {
            let pong = PlayServerMessage::Pong { server_time: self.now() };
            match self.participant_of(key) {
                Some(id) => self.tell(&id, &pong),
                None => {
                    if let Some(conn) = self.waiting.get(&key.token_hash) {
                        conn.send(&pong);
                    }
                }
            }
            return;
        }
        let Some(id) = self.participant_of(key) else { return };
        // Deadlines that passed since the last message apply first.
        self.tick();
        match message {
            PlayClientMessage::Answer { question_id, answer, seq } => {
                self.answer(&id, question_id, answer, seq);
            }
            PlayClientMessage::Submit => self.submit(&id),
            PlayClientMessage::Focus { away_ms } => self.focus_lost(&id, away_ms),
            PlayClientMessage::Hello { .. } | PlayClientMessage::Ping => {}
        }
    }

    fn answer(&mut self, id: &str, question_id: String, answer: Option<Answer>, seq: u32) {
        let Some(person) = self.people.get(id) else { return };
        // A repeat of something already accepted is written again (harmlessly)
        // so that the acknowledgement still means "on disk".
        if let Some(stored) = person.responses.get(&question_id).filter(|r| r.seq >= seq) {
            let record = stored.clone();
            self.write(move |db| db.save_answer(&record));
            self.tell_after_commit(id, &PlayServerMessage::Ack { question_id, seq });
            return;
        }
        match self.judge(id, &question_id, answer, seq) {
            Ok(record) => {
                if let Some(person) = self.people.get_mut(id) {
                    person.responses.insert(question_id.clone(), record.clone());
                }
                self.dirty.insert(id.to_owned());
                self.write(move |db| db.save_answer(&record));
                self.tell_after_commit(id, &PlayServerMessage::Ack { question_id, seq });
            }
            Err(reason) => self.tell(id, &PlayServerMessage::Reject { question_id, seq, reason }),
        }
    }

    /// Whether a new answer is allowed right now, and if so what to store.
    fn judge(
        &self,
        id: &str,
        question_id: &str,
        answer: Option<Answer>,
        seq: u32,
    ) -> Result<ResponseRecord, RejectReason> {
        let person = self.people.get(id).ok_or(RejectReason::Closed)?;
        match person.record.status {
            ParticipantStatus::Working => {}
            ParticipantStatus::Submitted if !person.record.auto_submitted => {
                return Err(RejectReason::AlreadySubmitted);
            }
            _ => return Err(RejectReason::Closed),
        }
        if self.session.status != SessionStatus::Running {
            return Err(RejectReason::Closed);
        }
        let now = self.now();
        let assigned = person
            .record
            .plan
            .as_ref()
            .is_some_and(|plan| plan.items.iter().any(|item| item.question_id == question_id));
        let question = self.question(question_id).filter(|_| assigned).ok_or(RejectReason::Invalid)?;
        let elapsed_ms = if self.is_live() {
            self.live_elapsed(question_id, now).ok_or(RejectReason::Closed)?
        } else if self.deadline(person).is_some_and(|deadline| now > deadline + GRACE_MS) {
            return Err(RejectReason::Closed);
        } else {
            0
        };
        if answer.as_ref().is_some_and(|answer| !grading::accepts(question, answer)) {
            return Err(RejectReason::Invalid);
        }
        Ok(ResponseRecord {
            participant_id: id.to_owned(),
            question_id: question_id.to_owned(),
            grade: grading::grade(question, answer.as_ref()),
            answer,
            seq,
            manual: false,
            comment: String::new(),
            answered_at: now,
            elapsed_ms,
        })
    }

    fn submit(&mut self, id: &str) {
        let now = self.now();
        if self.session.status != SessionStatus::Running || self.is_live() {
            self.send_state(id);
            return;
        }
        let Some(person) = self.people.get_mut(id) else { return };
        if person.record.status == ParticipantStatus::Working {
            person.record.status = ParticipantStatus::Submitted;
            person.record.submitted_at = Some(now);
            self.save_person(id);
            self.send_state(id);
            self.tick();
        }
    }

    fn focus_lost(&mut self, id: &str, away_ms: Millis) {
        let tracked = self.session.settings.track_focus && self.session.status == SessionStatus::Running;
        let Some(person) = self.people.get_mut(id) else { return };
        if tracked && person.record.status == ParticipantStatus::Working {
            person.record.focus_losses = person.record.focus_losses.saturating_add(1);
            let away = away_ms.clamp(0, MAX_AWAY_MS);
            person.record.away_ms = person.record.away_ms.saturating_add(away);
            self.save_person(id);
        }
    }
}
