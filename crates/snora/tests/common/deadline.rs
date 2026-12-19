//! **One deadline for a test that waits, and does not count a pause** (RFC-155 P-4, A-4).
//!
//! A test that waits for a draw, a child process or a line of output, and fails after a number of seconds, measures those seconds on
//! the wall clock. Time can stop in two places that are not the code under test: the **heat guard** (`.git-exclude/tools/heat-guard.sh`)
//! stops the whole test process with `SIGSTOP` at 85 °C and continues it at 70 °C, which can be minutes, and a **CI runner** can be
//! suspended or starved the same way. A wall-clock deadline then fails a test that has no defect: Unit 0 reproduced it eight times in
//! `bad_numbers_tokens` ("2 of the draws failed"), each with a pause of 30 s or more inside the test, and never without one.
//!
//! So the wait is cut into **slices of about 100 ms**, and **a slice counts only up to twice its length**: a slice in which the whole
//! process was stopped adds at most 200 ms to the time that has run, however long it was stopped. A hang is not forgiven: the waiting
//! thread keeps running while the drawing thread spins or blocks, every slice counts in full, and the wait ends at its limit of
//! **running time**. The limit's number is each test's own and has not changed. (A wait that is starved of CPU, so that a slice really
//! takes more than 200 ms, is judged late and not early.)
//!
//! [`Deadline::recv`] is the wait on a channel; [`Deadline::poll`] is the same rule for a condition that is polled (a socket that
//! appears), so there is no second helper. One `Deadline` can be used for several waits that share a limit.
#![allow(dead_code)]

use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::time::{Duration, Instant};

/// How long one slice of a channel wait is.
pub const SLICE: Duration = Duration::from_millis(100);
/// How long one slice of a polled wait is.
pub const POLL: Duration = Duration::from_millis(20);

/// What a slice that was meant to last `slice` and took `elapsed` adds to the running time: its length, up to **twice** the slice.
/// A pause of any length is therefore worth at most `2 x slice`.
pub fn counted(slice: Duration, elapsed: Duration) -> Duration {
    elapsed.min(slice * 2)
}

/// The words every failure of a wait uses, so that a failure says what it is.
pub fn timed_out(limit: Duration) -> String {
    format!("timed out after {} s of running time", limit.as_secs())
}

/// A limit of **running** time, spent in slices (see the module documentation).
pub struct Deadline {
    limit: Duration,
    running: Duration,
}

impl Deadline {
    pub fn new(limit: Duration) -> Self {
        Self {
            limit,
            running: Duration::ZERO,
        }
    }

    /// The time that has run so far.
    pub fn running(&self) -> Duration {
        self.running
    }

    pub fn expired(&self) -> bool {
        self.running >= self.limit
    }

    /// `rx.recv_timeout(limit)` that does not count a pause. `Err(Timeout)` is the limit of running time; `Err(Disconnected)` is the
    /// sender gone, as `recv_timeout` says it.
    pub fn recv<T>(&mut self, rx: &Receiver<T>) -> Result<T, RecvTimeoutError> {
        // A limit that has run out is the end of the wait, whatever is queued: a stream of lines, one every 50 ms, ends at it too.
        if self.expired() {
            return Err(RecvTimeoutError::Timeout);
        }
        loop {
            let started = Instant::now();
            let got = rx.recv_timeout(SLICE);
            // A slice that returned a value counts too: a stream that sends a line every 50 ms still ends at the limit.
            self.running += counted(SLICE, started.elapsed());
            match got {
                Ok(v) => return Ok(v),
                Err(RecvTimeoutError::Disconnected) => return Err(RecvTimeoutError::Disconnected),
                Err(RecvTimeoutError::Timeout) if self.expired() => {
                    return Err(RecvTimeoutError::Timeout);
                }
                Err(RecvTimeoutError::Timeout) => {}
            }
        }
    }

    /// The same rule for a condition that is polled every [`POLL`]: `true` as soon as `done()` is, `false` at the limit.
    pub fn poll(&mut self, mut done: impl FnMut() -> bool) -> bool {
        loop {
            if done() {
                return true;
            }
            if self.expired() {
                return false;
            }
            let started = Instant::now();
            std::thread::sleep(POLL);
            self.running += counted(POLL, started.elapsed());
        }
    }
}

/// `rx.recv_timeout(limit)` that does not count a pause, for a wait that is one call.
pub fn recv_running<T>(rx: &Receiver<T>, limit: Duration) -> Result<T, RecvTimeoutError> {
    Deadline::new(limit).recv(rx)
}
