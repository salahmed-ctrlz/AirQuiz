//! The session engine. Each session in use is a `Room` owned by one task;
//! everyone else sends it closures to run, so its state needs no locks.

mod conn;
mod join;
mod lifecycle;
mod live;
mod manage;
mod play;
mod registry;
mod room;
mod teach;
mod views;

pub(crate) use conn::{Conn, OUTBOX, encode};
pub(crate) use play::PlayerKey;
pub(crate) use registry::{Handle, Sessions};
pub(crate) use room::Room;
