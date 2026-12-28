//! Teacher actions on one participant, settings and marking.

use airquiz_core::protocol::{ByeReason, ErrorCode, GradeRequest, ParticipantAction, PlayServerMessage};
use airquiz_core::{
    Grade, ParticipantStatus, QuestionKind, Response, SessionSettings, SessionStatus, Verdict, validate,
};
use airquiz_store::DeviceState;

use super::lifecycle::minutes_ms;
use super::room::Room;
use super::views::as_response;
use crate::error::{Failure, Result};

const MAX_COMMENT_CHARS: usize = 2_000;

impl Room {
    pub fn change_settings(&mut self, settings: SessionSettings) -> Result<()> {
        if self.session.status != SessionStatus::Lobby {
            return Err(Failure::conflict("Settings can only change before the session starts."));
        }
        validate::check_settings(&settings, self.questions.len()).map_err(Failure::invalid)?;
        self.session.settings = settings;
        self.save_session();
        for id in self.connected() {
            self.send_state(&id);
        }
        Ok(())
    }

    pub fn participant_action(&mut self, id: &str, action: ParticipantAction) -> Result<()> {
        let person = self.people.get(id).ok_or_else(Failure::not_found)?;
        let status = person.record.status;
        let removed = status == ParticipantStatus::Removed;
        match action {
            ParticipantAction::ApproveRejoin => return self.approve(id),
            ParticipantAction::DenyRejoin => return self.deny(id),
            _ if removed => return Err(Failure::not_found()),
            ParticipantAction::AddTime { minutes } => self.add_personal_time(id, minutes)?,
            ParticipantAction::Remove => self.remove(id),
            ParticipantAction::Rename { name } => self.rename(id, &name)?,
            ParticipantAction::ForceSubmit if status == ParticipantStatus::Working => {
                self.force_submit(id);
            }
            ParticipantAction::Unsubmit if status == ParticipantStatus::Submitted => {
                self.unsubmit(id)?;
            }
            ParticipantAction::ForceSubmit | ParticipantAction::Unsubmit => {
                return Err(Failure::conflict("That participant is not in a state for this."));
            }
        }
        Ok(())
    }

    fn add_personal_time(&mut self, id: &str, minutes: u32) -> Result<()> {
        minutes_ms(minutes)?;
        if self.session.status == SessionStatus::Ended || self.is_live() {
            return Err(Failure::conflict("Extra time applies to an exam that has not ended."));
        }
        if let Some(person) = self.people.get_mut(id) {
            person.record.extra_minutes = person.record.extra_minutes.saturating_add(minutes);
        }
        self.save_person(id);
        self.revive_timed_out();
        self.send_state(id);
        Ok(())
    }

    fn remove(&mut self, id: &str) {
        if let Some(conn) = self.players.remove(id) {
            conn.send(&PlayServerMessage::Bye { reason: ByeReason::Removed });
        }
        for state in [DeviceState::Active, DeviceState::Pending, DeviceState::Denied] {
            for hash in self.devices_of(id, state) {
                self.forget_device(hash);
                if let Some(conn) = self.waiting.remove(&hash) {
                    conn.send(&PlayServerMessage::Bye { reason: ByeReason::Removed });
                }
            }
        }
        if let Some(person) = self.people.get_mut(id) {
            person.record.status = ParticipantStatus::Removed;
        }
        self.save_person(id);
        self.dirty.remove(id);
        self.removed_since.push(id.to_owned());
        self.teacher_stale = true;
    }

    fn rename(&mut self, id: &str, name: &str) -> Result<()> {
        let fields = self.people.get(id).map(|p| p.record.fields.clone()).unwrap_or_default();
        // Join fields are checked against what the participant already gave.
        let (name, _) = validate::check_join(&[], name, &Default::default()).map_err(Failure::invalid)?;
        let identity = validate::identity_key(&name, &fields);
        if self.people.values().any(|p| p.record.identity == identity && p.record.id != id) {
            return Err(Failure::new(ErrorCode::NameTaken, "Someone else already has that name."));
        }
        if let Some(person) = self.people.get_mut(id) {
            person.record.name = name;
            person.record.identity = identity;
        }
        self.save_person(id);
        self.send_welcome(id);
        Ok(())
    }

    fn force_submit(&mut self, id: &str) {
        let now = self.now();
        if let Some(person) = self.people.get_mut(id) {
            person.record.status = ParticipantStatus::Submitted;
            person.record.auto_submitted = false;
            person.record.submitted_at = Some(now);
        }
        self.save_person(id);
        self.send_state(id);
    }

    fn unsubmit(&mut self, id: &str) -> Result<()> {
        if self.session.status == SessionStatus::Ended {
            return Err(Failure::conflict("Reopen the session first."));
        }
        let time_left = self
            .people
            .get(id)
            .and_then(|person| self.deadline(person))
            .is_none_or(|deadline| deadline > self.now());
        if !time_left {
            return Err(Failure::conflict("Their time is over. Add time first."));
        }
        self.begin_work(id);
        self.send_state(id);
        self.send_content(id);
        Ok(())
    }

    fn approve(&mut self, id: &str) -> Result<()> {
        let hash = *self.devices_of(id, DeviceState::Pending).first().ok_or_else(Failure::not_found)?;
        let Some(mut device) = self.devices.get(&hash).cloned() else {
            return Err(Failure::not_found());
        };
        self.devices.remove(&hash);
        self.replace_devices(id);
        device.state = DeviceState::Active;
        self.save_device(device);
        self.readmit(id);
        if let Some(conn) = self.waiting.remove(&hash) {
            self.attach_player(id, conn);
        }
        self.teacher_stale = true;
        Ok(())
    }

    /// Lets a removed participant back into whatever the session is doing now.
    fn readmit(&mut self, id: &str) {
        let Some(person) = self.people.get_mut(id) else { return };
        if person.record.status != ParticipantStatus::Removed {
            return;
        }
        self.removed_since.retain(|removed| removed != id);
        match self.session.status {
            SessionStatus::Lobby => person.record.status = ParticipantStatus::Waiting,
            SessionStatus::Running | SessionStatus::Paused => return self.begin_work(id),
            SessionStatus::Ended => {
                person.record.status = ParticipantStatus::Submitted;
                person.record.auto_submitted = true;
            }
        }
        self.save_person(id);
    }

    fn deny(&mut self, id: &str) -> Result<()> {
        let pending = self.devices_of(id, DeviceState::Pending);
        if pending.is_empty() {
            return Err(Failure::not_found());
        }
        for hash in pending {
            match self.waiting.remove(&hash) {
                Some(conn) => {
                    conn.send(&PlayServerMessage::Bye { reason: ByeReason::ApprovalDenied });
                    self.forget_device(hash);
                }
                // Kept so the device learns the answer when it connects.
                None => {
                    if let Some(mut device) = self.devices.get(&hash).cloned() {
                        device.state = DeviceState::Denied;
                        self.save_device(device);
                    }
                }
            }
        }
        self.teacher_stale = true;
        Ok(())
    }

    pub fn grade(&mut self, request: &GradeRequest) -> Result<Response> {
        let question = self.question(&request.question_id).ok_or_else(Failure::not_found)?;
        if matches!(question.kind, QuestionKind::Poll { .. }) {
            return Err(Failure::bad_request("Polls are not marked."));
        }
        let person = self.people.get_mut(&request.participant_id).ok_or_else(Failure::not_found)?;
        let record = person
            .responses
            .get_mut(&request.question_id)
            .filter(|record| record.answer.is_some())
            .ok_or_else(Failure::not_found)?;
        let max_points = record.grade.max_points;
        if !request.points.is_finite() || request.points < 0.0 || request.points > max_points {
            return Err(Failure::bad_request("Points must be between 0 and the question's points."));
        }
        let verdict = if request.points >= max_points {
            Verdict::Correct
        } else if request.points <= 0.0 {
            Verdict::Incorrect
        } else {
            Verdict::Partial
        };
        record.grade = Grade { verdict, points: request.points, max_points };
        record.manual = true;
        record.comment = request.comment.trim().chars().take(MAX_COMMENT_CHARS).collect();
        let record = record.clone();
        let response = as_response(&record).ok_or_else(Failure::not_found)?;
        self.dirty.insert(request.participant_id.clone());
        self.write(move |db| db.save_grade(&record));
        self.send_results(&request.participant_id);
        Ok(response)
    }
}
