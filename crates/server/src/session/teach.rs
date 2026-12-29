//! The teacher socket: a full snapshot, then coalesced changes.

use airquiz_core::Millis;
use airquiz_core::protocol::TeachServerMessage;

use super::conn::{Conn, encode};
use super::room::Room;

/// Changes are gathered for this long, so a busy class costs the teacher's
/// browser about two messages a second.
const FLUSH_EVERY_MS: Millis = 500;

impl Room {
    pub fn watch(&mut self, conn: Conn) {
        if self.closed {
            conn.send(&TeachServerMessage::Gone);
            return;
        }
        // Send pending changes first, so the new watcher's snapshot is not
        // followed by a delta that the others never needed twice.
        self.flush_teacher(self.now());
        let snapshot = TeachServerMessage::Snapshot { detail: self.detail(), server_time: self.now() };
        let live = self.teacher_live();
        if conn.send(&snapshot) && live.is_none_or(|message| conn.send(&message)) {
            self.watchers.push(conn);
        }
    }

    pub fn unwatch(&mut self, conn_id: u64) {
        self.watchers.retain(|watcher| watcher.id != conn_id);
    }

    fn has_news(&self) -> bool {
        self.teacher_stale || !self.dirty.is_empty() || !self.removed_since.is_empty()
    }

    pub(super) fn teacher_due_at(&self) -> Option<Millis> {
        (self.has_news() && !self.watchers.is_empty()).then(|| self.flushed_at + FLUSH_EVERY_MS)
    }

    pub(super) fn teacher_is_due(&self, now: Millis) -> bool {
        self.has_news() && (self.watchers.is_empty() || now >= self.flushed_at + FLUSH_EVERY_MS)
    }

    pub(super) fn flush_teacher(&mut self, now: Millis) {
        if !self.has_news() {
            return;
        }
        let rows = self
            .dirty
            .drain()
            .collect::<Vec<_>>()
            .iter()
            .filter_map(|id| self.people.get(id).filter(|p| p.is_present()))
            .map(|person| self.row(person))
            .collect();
        let removed = std::mem::take(&mut self.removed_since);
        self.teacher_stale = false;
        self.flushed_at = now;
        if self.watchers.is_empty() {
            return;
        }
        let delta = encode(&TeachServerMessage::Delta {
            session: self.session.clone(),
            rows,
            removed,
            rejoin_requests: self.rejoin_requests(),
            server_time: now,
        });
        self.watchers.retain(|watcher| watcher.send_raw(delta.clone()));
        if self.is_live() {
            self.send_teacher_live();
        }
    }
}
