//! Test helpers, always compiled so other crates' tests can use them. Owned by task #19.

use std::cell::Cell;
use std::future::Future;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

use crate::ports::{Clock, IdSource};
use crate::record::{RecordId, Timestamp};

/// Clock that returns a settable time.
#[derive(Debug, Default)]
pub struct FixedClock(Cell<Timestamp>);

impl FixedClock {
    pub fn new(now: Timestamp) -> Self {
        Self(Cell::new(now))
    }

    pub fn set(&self, now: Timestamp) {
        self.0.set(now);
    }
}

impl Clock for FixedClock {
    fn now(&self) -> Timestamp {
        self.0.get()
    }
}

/// Id source that returns `id-1`, `id-2`, ...
#[derive(Debug, Default)]
pub struct SeqIdSource(Cell<u64>);

impl SeqIdSource {
    pub fn new() -> Self {
        Self::default()
    }
}

impl IdSource for SeqIdSource {
    fn new_id(&self) -> RecordId {
        let n = self.0.get() + 1;
        self.0.set(n);
        RecordId(format!("id-{n}"))
    }
}

/// Runs a future that completes without waiting (such as the in-memory repository's).
///
/// Panics if the future is still pending after a poll loop of 1000 polls.
pub fn block_on<F: Future>(fut: F) -> F::Output {
    let mut fut = pin!(fut);
    let mut cx = Context::from_waker(Waker::noop());
    for _ in 0..1000 {
        if let Poll::Ready(v) = fut.as_mut().poll(&mut cx) {
            return v;
        }
    }
    panic!("block_on: future did not complete");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seq_ids_and_fixed_clock() {
        let ids = SeqIdSource::new();
        assert_eq!(ids.new_id(), RecordId::new("id-1"));
        assert_eq!(ids.new_id(), RecordId::new("id-2"));
        let clock = FixedClock::new(Timestamp(42));
        assert_eq!(clock.now(), Timestamp(42));
        clock.set(Timestamp(99));
        assert_eq!(clock.now(), Timestamp(99));
        assert_eq!(clock.now(), Timestamp(99));
    }

    #[test]
    fn block_on_runs_ready_future() {
        assert_eq!(block_on(async { 3 }), 3);
    }
}
