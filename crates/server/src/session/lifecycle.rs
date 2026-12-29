//! Teacher actions on the whole session, and the clock.

use airquiz_core::protocol::{ByeReason, PlayServerMessage, SessionAction, TeachServerMessage};
use airquiz_core::{LivePhase, Millis, ParticipantStatus, SessionStatus};

use super::room::{GRACE_MS, Room};
use crate::error::{Failure, Result};

/// The longest a teacher can add or reopen in one go.
pub(super) const MAX_MINUTES: u32 = 600;

pub(super) fn minutes_ms(minutes: u32) -> Result<Millis> {
    if (1..=MAX_MINUTES).contains(&minutes) {
        Ok(Millis::from(minutes) * 60_000)
    } else {
        Err(Failure::bad_request("Minutes must be between 1 and 600."))
    }
}

impl Room {
    pub fn action(&mut self, action: SessionAction) -> Result<()> {
        use SessionStatus::{Ended, Lobby, Paused, Running};
        let status = self.session.status;
        match action {
            SessionAction::Start if status == Lobby => self.start(),
            SessionAction::Pause if status == Running => self.pause(),
            SessionAction::Resume if status == Paused => self.resume(),
            SessionAction::End if status != Ended => self.end(self.now()),
            SessionAction::Reopen { minutes } if status == Ended => self.reopen(minutes_ms(minutes)?),
            SessionAction::AddTime { minutes } if status != Ended => {
                self.add_time(minutes_ms(minutes)?)?;
            }
            SessionAction::Release if status == Ended => self.set_released(true),
            SessionAction::Unrelease if status == Ended => self.set_released(false),
            SessionAction::Reset => self.reset(),
            SessionAction::LiveNext if status == Running && self.is_live() => self.live_next(),
            SessionAction::LiveReveal if status == Running && self.is_live() => self.live_reveal()?,
            SessionAction::LiveLeaderboard if status == Running && self.is_live() => {
                self.live_leaderboard();
            }
            _ => return Err(Failure::conflict("That is not possible in the session's current state.")),
        }
        Ok(())
    }

    fn start(&mut self) {
        let now = self.now();
        self.session.status = SessionStatus::Running;
        self.session.started_at = Some(now);
        if self.is_live() {
            self.open_question(0);
        } else {
            self.session.ends_at =
                self.session.settings.duration_minutes.map(|minutes| now + Millis::from(minutes) * 60_000);
        }
        self.save_session();
        for id in self.present_ids() {
            self.begin_work(&id);
        }
        self.announce();
    }

    /// Gives a participant a paper if they need one and marks them as working.
    pub(super) fn begin_work(&mut self, id: &str) {
        let Some(person) = self.people.get(id) else { return };
        if person.record.plan.is_none() {
            self.assign_paper(id);
        }
        if let Some(person) = self.people.get_mut(id) {
            person.record.status = ParticipantStatus::Working;
            person.record.auto_submitted = false;
            person.record.submitted_at = None;
        }
        self.save_person(id);
    }

    fn pause(&mut self) {
        let now = self.now();
        self.session.status = SessionStatus::Paused;
        if self.is_live() {
            if let Some(live) = &mut self.session.live {
                self.session.paused_remaining_ms = live.closes_at.take().map(|at| (at - now).max(0));
            }
        } else {
            self.session.paused_remaining_ms = self.session.ends_at.take().map(|at| at - now);
        }
        self.save_session();
        self.announce();
    }

    fn resume(&mut self) {
        let now = self.now();
        self.session.status = SessionStatus::Running;
        let remaining = self.session.paused_remaining_ms.take();
        if self.is_live() {
            self.resume_question(now, remaining);
        } else {
            self.session.ends_at = remaining.map(|left| now + left);
        }
        self.save_session();
        self.announce();
    }

    /// Ends the session. Anyone still working is submitted for them.
    pub(super) fn end(&mut self, at: Millis) {
        self.session.status = SessionStatus::Ended;
        self.session.ended_at = Some(at);
        self.session.paused_remaining_ms = None;
        self.session.released = self.session.settings.auto_release;
        if let Some(live) = &mut self.session.live {
            live.phase = LivePhase::Revealed;
            live.closes_at = None;
        }
        self.save_session();
        for id in self.present_ids() {
            let Some(person) = self.people.get_mut(&id) else { continue };
            if person.record.status != ParticipantStatus::Submitted {
                person.record.status = ParticipantStatus::Submitted;
                person.record.auto_submitted = true;
                person.record.submitted_at = Some(at);
                self.save_person(&id);
            }
        }
        self.announce();
    }

    fn reopen(&mut self, by: Millis) {
        let now = self.now();
        self.session.status = SessionStatus::Running;
        self.session.ended_at = None;
        self.session.released = false;
        self.session.ends_at = (!self.is_live()).then_some(now + by);
        if self.session.started_at.is_none() {
            self.session.started_at = Some(now);
        }
        if self.is_live() && self.session.live.is_none() {
            self.open_question(0);
        }
        self.save_session();
        for id in self.present_ids() {
            let automatic =
                self.people.get(&id).is_some_and(|p| p.record.auto_submitted || p.record.plan.is_none());
            if automatic {
                self.begin_work(&id);
            }
        }
        self.announce();
    }

    fn add_time(&mut self, by: Millis) -> Result<()> {
        let untimed = || Failure::conflict("There is no timer to extend.");
        match (self.session.status, self.is_live()) {
            (SessionStatus::Running, false) => {
                let ends_at = self.session.ends_at.ok_or_else(untimed)?;
                self.session.ends_at = Some(ends_at.max(self.now()) + by);
            }
            (SessionStatus::Paused, _) => {
                let left = self.session.paused_remaining_ms.ok_or_else(untimed)?;
                self.session.paused_remaining_ms = Some(left.max(0) + by);
            }
            (SessionStatus::Running, true) => {
                let live = self.session.live.as_mut().ok_or_else(untimed)?;
                live.closes_at = Some(live.closes_at.ok_or_else(untimed)? + by);
            }
            _ => return Err(untimed()),
        }
        self.save_session();
        self.revive_timed_out();
        if self.is_live() {
            self.broadcast_live();
        }
        self.announce_state();
        Ok(())
    }

    /// People the clock submitted continue if they now have time left.
    pub(super) fn revive_timed_out(&mut self) {
        if self.session.status == SessionStatus::Ended {
            return;
        }
        let revived: Vec<String> = self
            .people
            .values()
            .filter(|p| p.is_present() && p.record.auto_submitted && self.has_time_left(p))
            .map(|p| p.record.id.clone())
            .collect();
        for id in revived {
            self.begin_work(&id);
            self.send_state(&id);
            self.send_content(&id);
        }
    }

    fn set_released(&mut self, released: bool) {
        self.session.released = released;
        self.save_session();
        self.announce();
    }

    fn reset(&mut self) {
        self.disconnect_all(ByeReason::Reset);
        for person in self.people.keys() {
            self.removed_since.push(person.clone());
        }
        self.people.clear();
        self.devices.clear();
        self.dirty.clear();
        let session_id = self.session.id.clone();
        self.write(move |db| db.delete_participants(&session_id));
        let session = &mut self.session;
        session.status = SessionStatus::Lobby;
        session.started_at = None;
        session.ends_at = None;
        session.ended_at = None;
        session.paused_remaining_ms = None;
        session.released = false;
        session.live = None;
        self.save_session();
    }

    pub(super) fn disconnect_all(&mut self, reason: ByeReason) {
        let bye = PlayServerMessage::Bye { reason };
        for (_, conn) in self.players.drain() {
            conn.send(&bye);
        }
        for (_, conn) in self.waiting.drain() {
            conn.send(&bye);
        }
    }

    /// Stops the room for good: its session is gone or the data was replaced.
    pub fn close(&mut self) {
        if self.closed {
            return;
        }
        self.closed = true;
        self.note_activity();
        self.disconnect_all(ByeReason::Reset);
        for watcher in self.watchers.drain(..) {
            watcher.send(&TeachServerMessage::Gone);
        }
    }

    pub fn delete(&mut self) {
        let id = self.session.id.clone();
        self.close();
        self.write(move |db| db.delete_session(&id));
    }

    pub(super) fn present_ids(&self) -> Vec<String> {
        self.present().into_iter().map(|p| p.record.id.clone()).collect()
    }

    fn announce_state(&mut self) {
        for id in self.connected() {
            self.send_state(&id);
        }
    }

    /// New state for everyone, followed by whatever that state shows.
    fn announce(&mut self) {
        for id in self.connected() {
            self.send_state(&id);
            self.send_content(&id);
        }
        self.send_teacher_live();
    }

    /// Applies everything the clock has made due.
    pub fn tick(&mut self) {
        if self.closed {
            return;
        }
        let now = self.now();
        self.ticked_at = now;
        if self.session.status == SessionStatus::Running {
            if self.is_live() {
                self.close_due_question(now);
            } else {
                self.expire_timers(now);
            }
        }
        if self.teacher_is_due(now) {
            self.flush_teacher(now);
        }
    }

    fn expire_timers(&mut self, now: Millis) {
        let Some(ends_at) = self.session.ends_at else { return };
        let expired: Vec<(String, Millis)> = self
            .people
            .values()
            .filter(|p| p.record.status == ParticipantStatus::Working)
            .filter_map(|p| Some((p.record.id.clone(), self.deadline(p)?)))
            .filter(|(_, deadline)| now >= deadline + GRACE_MS)
            .collect();
        for (id, deadline) in expired {
            if let Some(person) = self.people.get_mut(&id) {
                person.record.status = ParticipantStatus::Submitted;
                person.record.auto_submitted = true;
                person.record.submitted_at = Some(deadline);
            }
            self.save_person(&id);
            self.send_state(&id);
        }
        let someone_working = self.people.values().any(|p| p.record.status == ParticipantStatus::Working);
        if now >= ends_at + GRACE_MS && !someone_working {
            self.end(ends_at);
        }
    }

    /// The next moment `tick` has something to do.
    pub fn next_wake(&self) -> Option<Millis> {
        if self.closed {
            return None;
        }
        let mut due = Vec::new();
        if self.session.status == SessionStatus::Running {
            if let Some(closes_at) = self.session.live.as_ref().and_then(|live| live.closes_at) {
                due.push(closes_at + GRACE_MS);
            }
            due.extend(self.session.ends_at.map(|ends_at| ends_at + GRACE_MS));
            due.extend(
                self.people
                    .values()
                    .filter(|p| p.record.status == ParticipantStatus::Working)
                    .filter_map(|p| Some(self.deadline(p)? + GRACE_MS)),
            );
        }
        due.retain(|at| *at > self.ticked_at);
        due.extend(self.teacher_due_at());
        due.into_iter().min()
    }
}
