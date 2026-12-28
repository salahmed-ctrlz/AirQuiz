//! Marks answers and describes solutions.

use crate::model::*;
use crate::protocol::Solution;

/// Marks an answer. `None` is `Verdict::Blank` with 0 points.
pub fn grade(_question: &Question, _answer: Option<&Answer>) -> Grade {
    todo!()
}

/// True when the answer has the right shape and only uses ids from the question.
pub fn accepts(_question: &Question, _answer: &Answer) -> bool {
    todo!()
}

pub fn solution(_question: &Question) -> Solution {
    todo!()
}
