//! The in-memory state of one session. It is only ever touched by its actor, so
//! every method here is a plain synchronous function: changes are applied to
//! memory and queued for the store, and the actor waits for the commit before
//! anyone is told they happened.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use airquiz_core::protocol::{PlayServerMessage, RejoinRequest};
use airquiz_core::{
    Millis, PaperPlan, PaperQuestion, ParticipantStatus, Question, Session, SessionMode, SessionStatus,
};
use airquiz_store::{
    Db, DeviceRecord, DeviceState, ParticipantRecord, Pending, ResponseRecord, SessionRecord, Store,
};
use axum::extract::ws::Utf8Bytes;

use super::conn::{Conn, encode};
use crate::activity::Activity;
use crate::clock::Clock;

/// Answers are accepted this long after a deadline, for slow networks.
pub(crate) const GRACE_MS: Millis = 3_000;

pub(crate) struct Person {
    pub record: ParticipantRecord,
    pub responses: HashMap<String, ResponseRecord>,
    /// The rendered paper, kept so that reconnects cost nothing.
    paper: Option<(Arc<Vec<PaperQuestion>>, Utf8Bytes)>,
}

impl Person {
    pub fn new(record: ParticipantRecord) -> Self {
        Self { record, responses: HashMap::new(), paper: None }
    }

    pub fn is_present(&self) -> bool {
        self.record.status != ParticipantStatus::Removed
    }

    pub fn set_plan(&mut self, plan: Option<PaperPlan>) {
        self.record.plan = plan;
        self.paper = None;
    }
}

/// What the actor still has to do after a change: wait for these writes, then
/// send these messages.
#[derive(Default)]
pub(crate) struct Outcome {
    pub writes: Vec<Pending<()>>,
    pub replies: Vec<(tokio::sync::mpsc::WeakSender<Utf8Bytes>, Utf8Bytes)>,
}

pub(crate) struct Room {
    pub(super) store: Store,
    pub(super) clock: Clock,
    activity: Arc<Activity>,
    pub(super) owner_id: String,
    pub(super) organisation: String,
    pub(super) session: Session,
    pub(super) questions: Arc<Vec<Question>>,
    pub(super) people: HashMap<String, Person>,
    pub(super) devices: HashMap<[u8; 32], DeviceRecord>,
    pub(super) players: HashMap<String, Conn>,
    /// Devices waiting for the teacher's approval.
    pub(super) waiting: HashMap<[u8; 32], Conn>,
    pub(super) watchers: Vec<Conn>,
    /// Participants whose sheet row changed since the last delta.
    pub(super) dirty: HashSet<String>,
    pub(super) removed_since: Vec<String>,
    pub(super) teacher_stale: bool,
    pub(super) flushed_at: Millis,
    /// The time `tick` last acted on; anything due later still needs a wake-up.
    pub(super) ticked_at: Millis,
    /// Set when the session was deleted or the data replaced under it.
    pub(super) closed: bool,
    pub(super) outcome: Outcome,
}

/// Everything read from the store to build a room.
pub(crate) struct Loaded {
    pub record: SessionRecord,
    pub organisation: String,
    pub participants: Vec<ParticipantRecord>,
    pub devices: Vec<DeviceRecord>,
    pub responses: Vec<ResponseRecord>,
}

impl Loaded {
    pub fn read(db: &Db, id: &str) -> airquiz_store::Result<Option<Self>> {
        let Some(record) = db.session(id)? else { return Ok(None) };
        Ok(Some(Self {
            organisation: db.settings(&record.owner_id)?.organisation,
            participants: db.participants(id)?,
            devices: db.devices(id)?,
            responses: db.responses(id)?,
            record,
        }))
    }
}

impl Room {
    pub fn new(store: Store, clock: Clock, activity: Arc<Activity>, loaded: Loaded) -> Self {
        let mut room = Self {
            store,
            clock,
            activity,
            owner_id: loaded.record.owner_id.clone(),
            organisation: String::new(),
            session: loaded.record.session.clone(),
            questions: Arc::default(),
            people: HashMap::new(),
            devices: HashMap::new(),
            players: HashMap::new(),
            waiting: HashMap::new(),
            watchers: Vec::new(),
            dirty: HashSet::new(),
            removed_since: Vec::new(),
            teacher_stale: false,
            flushed_at: 0,
            ticked_at: 0,
            closed: false,
            outcome: Outcome::default(),
        };
        room.replace_data(loaded);
        room
    }

    fn replace_data(&mut self, loaded: Loaded) {
        self.owner_id = loaded.record.owner_id;
        self.session = loaded.record.session;
        self.questions = Arc::new(loaded.record.questions);
        self.organisation = loaded.organisation;
        self.people =
            loaded.participants.into_iter().map(|record| (record.id.clone(), Person::new(record))).collect();
        for response in loaded.responses {
            if let Some(person) = self.people.get_mut(&response.participant_id) {
                person.responses.insert(response.question_id.clone(), response);
            }
        }
        self.devices = loaded.devices.into_iter().map(|device| (device.token_hash, device)).collect();
        self.note_activity();
    }

    pub(super) fn note_activity(&self) {
        let in_progress =
            !self.closed && matches!(self.session.status, SessionStatus::Running | SessionStatus::Paused);
        self.activity.set_session(&self.session.id, in_progress);
    }

    /// After a failed write memory is ahead of the disk: go back to the disk.
    /// Sockets are closed so that clients reconnect and resend.
    pub fn reload(&mut self) {
        let id = self.session.id.clone();
        match self.store.read_blocking(|db| Loaded::read(db, &id)) {
            Ok(Some(loaded)) => self.replace_data(loaded),
            Ok(None) => self.closed = true,
            Err(error) => tracing::error!(%error, "could not reload a session"),
        }
        self.players.clear();
        self.waiting.clear();
        self.teacher_stale = true;
    }

    pub fn set_organisation(&mut self, organisation: String) {
        self.organisation = organisation;
    }

    /// The server is stopping: let go of every socket without a goodbye.
    pub fn suspend(&mut self) {
        self.closed = true;
        self.note_activity();
        self.players.clear();
        self.waiting.clear();
        self.watchers.clear();
    }

    pub fn owner_id(&self) -> &str {
        &self.owner_id
    }

    pub fn session(&self) -> &Session {
        &self.session
    }

    pub(super) fn now(&self) -> Millis {
        self.clock.now()
    }

    pub(super) fn is_live(&self) -> bool {
        self.session.settings.mode == SessionMode::Live
    }

    pub(super) fn question(&self, id: &str) -> Option<&Question> {
        self.questions.iter().find(|question| question.id == id)
    }

    // --------------------------------------------------------------- writes ---

    pub(super) fn write(&mut self, job: impl FnOnce(&Db) -> airquiz_store::Result<()> + Send + 'static) {
        self.outcome.writes.push(self.store.submit(job));
    }

    pub(super) fn save_session(&mut self) {
        let session = self.session.clone();
        self.teacher_stale = true;
        self.note_activity();
        self.write(move |db| db.save_session(&session));
    }

    pub(super) fn save_person(&mut self, participant_id: &str) {
        let Some(person) = self.people.get(participant_id) else { return };
        let record = person.record.clone();
        self.dirty.insert(participant_id.to_owned());
        self.write(move |db| db.save_participant(&record));
    }

    pub(super) fn save_device(&mut self, device: DeviceRecord) {
        self.devices.insert(device.token_hash, device.clone());
        self.write(move |db| db.save_device(&device));
    }

    pub(super) fn forget_device(&mut self, token_hash: [u8; 32]) {
        self.devices.remove(&token_hash);
        self.write(move |db| db.delete_device(&token_hash));
    }

    pub(super) fn devices_of(&self, participant_id: &str, state: DeviceState) -> Vec<[u8; 32]> {
        self.devices
            .values()
            .filter(|device| device.participant_id == participant_id && device.state == state)
            .map(|device| device.token_hash)
            .collect()
    }

    // ------------------------------------------------------------- messages ---

    /// Sends to a connected participant, dropping them if they cannot keep up.
    pub(super) fn tell(&mut self, participant_id: &str, message: &PlayServerMessage) {
        self.tell_raw(participant_id, encode(message));
    }

    pub(super) fn tell_raw(&mut self, participant_id: &str, text: Utf8Bytes) {
        if let Some(conn) = self.players.get(participant_id)
            && !conn.send_raw(text)
        {
            self.players.remove(participant_id);
            self.dirty.insert(participant_id.to_owned());
        }
    }

    /// Sends once the writes made so far are on disk.
    pub(super) fn tell_after_commit(&mut self, participant_id: &str, message: &PlayServerMessage) {
        if let Some(conn) = self.players.get(participant_id) {
            self.outcome.replies.push((conn.tx.downgrade(), encode(message)));
        }
    }

    pub(super) fn connected(&self) -> Vec<String> {
        self.players.keys().cloned().collect()
    }

    // ---------------------------------------------------------------- papers ---

    /// A new plan for one participant. The largest possible score goes with it.
    pub(super) fn assign_paper(&mut self, participant_id: &str) {
        let plan = airquiz_core::paper::plan(&self.questions, &self.session.settings, &mut rand::rng());
        let max_points = plan
            .items
            .iter()
            .filter_map(|item| self.question(&item.question_id))
            .map(|question| airquiz_core::grading::grade(question, None).max_points)
            .sum();
        if let Some(person) = self.people.get_mut(participant_id) {
            person.record.max_points = max_points;
            person.set_plan(Some(plan));
        }
    }

    pub(super) fn paper(&mut self, participant_id: &str) -> Option<(Arc<Vec<PaperQuestion>>, Utf8Bytes)> {
        let person = self.people.get_mut(participant_id)?;
        if person.paper.is_none() {
            let plan = person.record.plan.as_ref()?;
            let questions = airquiz_core::paper::render(&self.questions, plan);
            let message = encode(&PlayServerMessage::Paper { questions: questions.clone() });
            person.paper = Some((Arc::new(questions), message));
        }
        person.paper.clone()
    }

    pub(super) fn rejoin_requests(&self) -> Vec<RejoinRequest> {
        let mut requests: Vec<_> = self
            .devices
            .values()
            .filter(|device| device.state == DeviceState::Pending)
            .filter_map(|device| {
                let person = self.people.get(&device.participant_id)?;
                Some(RejoinRequest {
                    participant_id: device.participant_id.clone(),
                    name: person.record.name.clone(),
                    at: device.requested_at,
                })
            })
            .collect();
        requests.sort_by(|a, b| (a.at, &a.participant_id).cmp(&(b.at, &b.participant_id)));
        requests
    }
}
