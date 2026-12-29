//! AirQuiz domain logic. No I/O, no clock and no network: everything here is
//! a plain function of its inputs, which keeps it easy to test.

pub mod formats;
pub mod grading;
pub mod image;
pub mod live;
pub mod model;
pub mod paper;
pub mod protocol;
pub mod report;
pub mod validate;

pub use model::*;
