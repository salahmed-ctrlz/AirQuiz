//! Counts attempts per key in a sliding window.

use std::collections::{HashMap, VecDeque};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

/// Forget idle keys once this many have piled up.
const SWEEP_AT: usize = 4_096;
const LONGEST_WINDOW: Duration = Duration::from_secs(10 * 60);

#[derive(Debug, Clone, Copy)]
pub(crate) struct Limit {
    pub attempts: usize,
    pub window: Duration,
}

impl Limit {
    pub const LOGIN_PER_ADDRESS: Self = Self { attempts: 8, window: Duration::from_secs(300) };
    /// Higher than per address, so one device cannot lock a teacher out.
    pub const LOGIN_PER_NAME: Self = Self { attempts: 20, window: Duration::from_secs(300) };
    /// Only wrong join codes count. A class sharing one address mistypes a few
    /// dozen times; guessing six digits needs hundreds of thousands.
    pub const WRONG_CODES: Self = Self { attempts: 60, window: LONGEST_WINDOW };
}

#[derive(Default)]
pub(crate) struct Throttle {
    seen: Mutex<HashMap<String, VecDeque<Instant>>>,
}

impl Throttle {
    fn seen(&self) -> MutexGuard<'_, HashMap<String, VecDeque<Instant>>> {
        self.seen.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn is_blocked(&self, key: &str, limit: Limit) -> bool {
        let now = Instant::now();
        self.seen().get(key).is_some_and(|times| {
            times.iter().filter(|at| now.duration_since(**at) < limit.window).count() >= limit.attempts
        })
    }

    pub fn record(&self, key: &str) {
        let now = Instant::now();
        let mut seen = self.seen();
        if seen.len() >= SWEEP_AT {
            seen.retain(|_, times| times.back().is_some_and(|at| now.duration_since(*at) < LONGEST_WINDOW));
        }
        let times = seen.entry(key.to_owned()).or_default();
        times.retain(|at| now.duration_since(*at) < LONGEST_WINDOW);
        times.push_back(now);
    }

    /// Counts an attempt unless the key is already over its limit. Counting
    /// before the check finishes stops parallel guesses from slipping through.
    pub fn try_attempt(&self, key: &str, limit: Limit) -> bool {
        if self.is_blocked(key, limit) {
            return false;
        }
        self.record(key);
        true
    }

    /// Takes back one attempt that turned out to be legitimate.
    pub fn succeeded(&self, key: &str) {
        if let Some(times) = self.seen().get_mut(key) {
            times.pop_back();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TWICE: Limit = Limit { attempts: 2, window: Duration::from_secs(60) };

    #[test]
    fn blocks_after_the_limit_and_only_for_that_key() {
        let throttle = Throttle::default();
        assert!(throttle.try_attempt("a", TWICE));
        assert!(throttle.try_attempt("a", TWICE));
        assert!(!throttle.try_attempt("a", TWICE));
        assert!(throttle.try_attempt("b", TWICE));
    }

    #[test]
    fn successful_attempts_do_not_count() {
        let throttle = Throttle::default();
        for _ in 0..10 {
            assert!(throttle.try_attempt("a", TWICE));
            throttle.succeeded("a");
        }
    }
}
