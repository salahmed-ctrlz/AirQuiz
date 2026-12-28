//! Joining, and coming back on the same or another device.

use airquiz_core::protocol::{ByeReason, ErrorCode, JoinInfo, JoinRequest, JoinResponse, PlayServerMessage};
use airquiz_core::{ParticipantStatus, RejoinPolicy, SessionStatus, validate};
use airquiz_store::{DeviceRecord, DeviceState, ParticipantRecord};

use super::room::{Person, Room};
use crate::error::{Failure, Result};
use crate::ids;

impl Room {
    pub fn join_info(&self) -> Result<JoinInfo> {
        self.check_open()?;
        Ok(JoinInfo {
            code: self.session.code.clone(),
            title: self.session.title.clone(),
            organisation: self.organisation.clone(),
            mode: self.session.settings.mode,
            status: self.session.status,
            fields: self.session.settings.join_fields.clone(),
        })
    }

    fn check_open(&self) -> Result<()> {
        if self.closed { Err(Failure::not_found()) } else { Ok(()) }
    }

    pub fn join(&mut self, request: &JoinRequest) -> Result<JoinResponse> {
        self.check_open()?;
        let (name, fields) =
            validate::check_join(&self.session.settings.join_fields, &request.name, &request.fields)
                .map_err(Failure::invalid)?;
        let identity = validate::identity_key(&name, &fields);
        let known = self
            .people
            .values()
            .find(|p| p.record.identity == identity)
            .map(|p| (p.record.id.clone(), p.record.status));

        let returning = known.is_some();
        let (participant_id, pending) = match known {
            Some((id, status)) => {
                // Someone the teacher removed only returns with their consent.
                let pending = status == ParticipantStatus::Removed
                    || self.session.settings.rejoin == RejoinPolicy::Approve;
                (id, pending)
            }
            None => (self.add_participant(name, identity, fields)?, false),
        };

        let token = ids::new_token();
        if returning {
            if pending {
                self.drop_requests(&participant_id);
            } else {
                self.replace_devices(&participant_id);
            }
        }
        self.save_device(DeviceRecord {
            token_hash: ids::token_hash(&token),
            participant_id: participant_id.clone(),
            state: if pending { DeviceState::Pending } else { DeviceState::Active },
            requested_at: self.now(),
        });
        self.teacher_stale = true;
        Ok(JoinResponse { participant_id, token, pending })
    }

    fn add_participant(
        &mut self,
        name: String,
        identity: String,
        fields: std::collections::BTreeMap<String, String>,
    ) -> Result<String> {
        let settings = &self.session.settings;
        let started = self.session.status != SessionStatus::Lobby;
        if self.session.status == SessionStatus::Ended {
            return Err(Failure::new(ErrorCode::SessionEnded, "This session has ended."));
        }
        let time_up = !self.is_live() && self.session.ends_at.is_some_and(|at| at <= self.now());
        if started && (!settings.allow_late_join || time_up) {
            return Err(Failure::new(ErrorCode::SessionLocked, "This session no longer takes new people."));
        }
        if self.people.values().filter(|p| p.is_present()).count() >= settings.capacity as usize {
            return Err(Failure::new(ErrorCode::SessionFull, "This session is full."));
        }
        let id = ids::new_id();
        self.people.insert(
            id.clone(),
            Person::new(ParticipantRecord {
                id: id.clone(),
                session_id: self.session.id.clone(),
                identity,
                name,
                fields,
                status: ParticipantStatus::Waiting,
                auto_submitted: false,
                extra_minutes: 0,
                focus_losses: 0,
                away_ms: 0,
                joined_at: self.now(),
                submitted_at: None,
                max_points: 0.0,
                plan: None,
            }),
        );
        if started {
            self.begin_work(&id);
        } else {
            self.save_person(&id);
        }
        Ok(id)
    }

    /// Only the newest request for a participant waits for the teacher.
    fn drop_requests(&mut self, participant_id: &str) {
        for hash in self.devices_of(participant_id, DeviceState::Pending) {
            self.forget_device(hash);
            if let Some(conn) = self.waiting.remove(&hash) {
                conn.send(&PlayServerMessage::Bye { reason: ByeReason::Replaced });
            }
        }
    }

    /// A new device takes over: the old ones stop working.
    pub(super) fn replace_devices(&mut self, participant_id: &str) {
        for state in [DeviceState::Active, DeviceState::Pending, DeviceState::Denied] {
            for hash in self.devices_of(participant_id, state) {
                self.forget_device(hash);
            }
        }
        if let Some(conn) = self.players.remove(participant_id) {
            conn.send(&PlayServerMessage::Bye { reason: ByeReason::Replaced });
        }
        // The new device numbers its changes from the start.
        if let Some(person) = self.people.get_mut(participant_id) {
            person.responses.values_mut().for_each(|response| response.seq = 0);
        }
        let id = participant_id.to_owned();
        self.write(move |db| db.reset_sequences(&id));
    }
}
