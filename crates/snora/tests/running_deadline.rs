//! **The one deadline for a test that waits** (RFC-155 P-4, A-4): `common/deadline.rs` counts running time and not a pause, and every
//! wait in the tests goes through it.
//!
//! **What these hold.**
//! - A pause is worth at most two slices (`counted`), however long it was: the rule that keeps a stopped process (the heat guard's
//!   `SIGSTOP`, a suspended CI runner) from failing a test that has no defect.
//! - A hang still fails, at its limit of running time and not before: a channel nothing is sent on, a stream that never ends, a
//!   condition that never comes true.
//! - A value that is there is returned at once, and a closed channel says so.
//! - The failure's own words (`timed_out`).
//! - **No test waits with `recv_timeout` outside the helper**, so a fifth copy cannot appear (a source guard, with its plant).
//!
//! **What they would not catch.** A real `SIGSTOP` of a real test process: the helper's arithmetic is held here, and the whole-process
//! pause was shown on each of the four files that use it, in RFC-155 Unit 1's request. A wait that is starved of CPU (a slice that
//! really takes 300 ms) counts as 200 ms: judged late, not early. An elapsed-time assertion (`bad_numbers_tokens.rs`,
//! `a_step_is_drawn_well_inside_the_deadline`) is not a wait and does not use the helper.
#![cfg(all(feature = "widgets", feature = "design"))]
mod common;

use std::sync::mpsc;
use std::time::{Duration, Instant};

use common::deadline::{Deadline, POLL, SLICE, counted, recv_running, timed_out};

/// **A pause is worth two slices at most.** An hour of stopped process adds 200 ms to a channel wait and 40 ms to a polled one; a
/// slice that took what it was meant to is counted as it took.
#[test]
fn a_pause_of_any_length_is_worth_two_slices_at_most() {
    assert_eq!(
        counted(SLICE, Duration::from_secs(3600)),
        Duration::from_millis(200)
    );
    assert_eq!(
        counted(SLICE, Duration::from_secs(60)),
        Duration::from_millis(200)
    );
    assert_eq!(
        counted(POLL, Duration::from_secs(3600)),
        Duration::from_millis(40)
    );
    assert_eq!(
        counted(SLICE, Duration::from_millis(30)),
        Duration::from_millis(30)
    );
    assert_eq!(counted(SLICE, SLICE), SLICE);
    // The premise of the tests below: a limit of 30 s is 150 paused slices, and not one.
    assert!(Duration::from_secs(30) > counted(SLICE, Duration::from_secs(60)) * 100);
}

/// **A hang fails at its limit of running time, and not before.** Nothing is sent, and the sender stays alive (a dropped sender is
/// `Disconnected`, which is another failure).
#[test]
fn a_channel_nothing_is_sent_on_fails_at_its_limit() {
    let (tx, rx) = mpsc::channel::<u8>();
    let started = Instant::now();
    let mut deadline = Deadline::new(Duration::from_secs(1));
    let got = deadline.recv(&rx);
    let took = started.elapsed();
    assert_eq!(got, Err(mpsc::RecvTimeoutError::Timeout));
    // Not "took < 2.5 s": a pause of this whole process (the heat guard's) would fail it, which is the defect the helper removes.
    assert!(
        took >= Duration::from_secs(1) && deadline.running() < Duration::from_secs(1) + SLICE * 2,
        "failed after {took:?} ({:?} counted), not near its limit of 1 s",
        deadline.running()
    );
    assert!(deadline.expired() && deadline.running() >= Duration::from_secs(1));
    drop(tx);
}

/// **A stream that never ends ends at the limit too.** A line every 50 ms returns at once each time, so only the running time
/// counted over the calls can end it (the wait for READY in `system_appearance_portal.rs` is one such loop).
#[test]
fn a_stream_that_never_ends_still_ends_at_the_limit() {
    let (tx, rx) = mpsc::channel::<u8>();
    let sender = std::thread::spawn(move || {
        while tx.send(1).is_ok() {
            std::thread::sleep(Duration::from_millis(50));
        }
    });
    let started = Instant::now();
    let mut deadline = Deadline::new(Duration::from_secs(1));
    let mut lines = 0;
    let ended = loop {
        match deadline.recv(&rx) {
            Ok(_) => lines += 1,
            Err(e) => break e,
        }
    };
    let took = started.elapsed();
    drop(rx);
    sender.join().unwrap();
    assert_eq!(ended, mpsc::RecvTimeoutError::Timeout);
    assert!(
        lines >= 5,
        "premise: the stream sent lines before it ended ({lines})"
    );
    assert!(
        took >= Duration::from_secs(1) && deadline.running() < Duration::from_secs(1) + SLICE * 2,
        "ended after {took:?} ({:?} counted), not near its limit of 1 s",
        deadline.running()
    );
}

/// A value that is there comes at once, and a closed channel says it is closed (not that time ran out).
#[test]
fn a_value_comes_at_once_and_a_closed_channel_says_so() {
    let (tx, rx) = mpsc::channel::<u8>();
    tx.send(7).unwrap();
    assert_eq!(recv_running(&rx, Duration::from_secs(30)), Ok(7));
    drop(tx);
    assert_eq!(
        recv_running(&rx, Duration::from_secs(30)),
        Err(mpsc::RecvTimeoutError::Disconnected)
    );
}

/// The polled form: a condition that comes true is seen at once, one that never does fails at the limit.
#[test]
fn a_polled_condition_is_seen_and_one_that_never_comes_true_fails_at_its_limit() {
    let up = Instant::now() + Duration::from_millis(200);
    let mut seen = Deadline::new(Duration::from_secs(5));
    assert!(seen.poll(|| Instant::now() >= up));
    assert!(
        seen.running() < Duration::from_secs(2),
        "{:?}",
        seen.running()
    );
    let started = Instant::now();
    let mut never = Deadline::new(Duration::from_secs(1));
    assert!(!never.poll(|| false));
    let took = started.elapsed();
    assert!(
        took >= Duration::from_secs(1) && never.running() < Duration::from_secs(1) + SLICE * 2,
        "gave up after {took:?} ({:?} counted), not near its limit of 1 s",
        never.running()
    );
}

/// A failure says what it is: running time, and the number of seconds.
#[test]
fn the_failure_says_how_long_it_waited_in_running_time() {
    assert_eq!(
        timed_out(Duration::from_secs(30)),
        "timed out after 30 s of running time"
    );
}

/// **Every wait on a channel in the tests goes through the helper.** A `recv_timeout` in a test file is a wall-clock deadline that a
/// pause fails (RFC-155 A-4): the one place left is the stand-in portal's own wait, which is the delay it was asked to answer
/// after, not a deadline.
const ALLOWED: [(&str, &str); 1] = [(
    "system_appearance_portal.rs",
    "match rx.recv_timeout(wait) {",
)];

/// The files under every crate's `tests/` that call `recv_timeout` outside [`ALLOWED`] and outside the helper itself. `files` is
/// `(name, source)`.
fn waits_outside_the_helper(files: &[(String, String)]) -> Vec<String> {
    let mut bad = Vec::new();
    for (name, source) in files {
        if name.ends_with("common/deadline.rs") || name.ends_with("running_deadline.rs") {
            continue;
        }
        for (i, line) in source.lines().enumerate() {
            if line.trim_start().starts_with("//") || !line.contains("recv_timeout(") {
                continue;
            }
            let allowed = ALLOWED
                .iter()
                .any(|(file, text)| name.ends_with(file) && line.trim() == *text);
            if !allowed {
                bad.push(format!("{name}:{}: {}", i + 1, line.trim()));
            }
        }
    }
    bad
}

fn test_sources() -> Vec<(String, String)> {
    fn walk(dir: &std::path::Path, out: &mut Vec<(String, String)>) {
        for entry in std::fs::read_dir(dir).unwrap().flatten() {
            let path = entry.path();
            if path.is_dir() {
                walk(&path, out);
            } else if path.extension().is_some_and(|e| e == "rs") {
                out.push((
                    path.display().to_string(),
                    std::fs::read_to_string(&path).unwrap(),
                ));
            }
        }
    }
    let crates = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut out = Vec::new();
    for entry in std::fs::read_dir(&crates).unwrap().flatten() {
        let tests = entry.path().join("tests");
        if tests.is_dir() {
            walk(&tests, &mut out);
        }
    }
    out
}

#[test]
fn no_test_waits_with_recv_timeout_outside_the_helper() {
    let files = test_sources();
    assert!(
        files.len() > 50,
        "premise: the guard read {} test files",
        files.len()
    );
    // The premise that the guard can see the thing: the allowed line is in the files it read.
    assert!(
        files
            .iter()
            .any(|(n, s)| n.ends_with("system_appearance_portal.rs") && s.contains(ALLOWED[0].1)),
        "premise: the allowed stand-in wait is no longer where this guard looks for it"
    );
    let bad = waits_outside_the_helper(&files);
    assert!(
        bad.is_empty(),
        "a wait on the wall clock (RFC-155 A-4): use `common::deadline` (`recv_running`, or `Deadline`), which does not count a pause:\n  {}",
        bad.join("\n  ")
    );
}

/// **The plant:** the guard fails on a `recv_timeout` in a file it reads, and not on the allowed one nor on a comment.
#[test]
fn the_guard_fails_on_a_planted_recv_timeout() {
    let planted = vec![
        (
            "crates/snora/tests/a_new_test.rs".to_owned(),
            "fn wait(rx: Receiver<u8>) {\n    let _ = rx.recv_timeout(Duration::from_secs(5));\n}\n".to_owned(),
        ),
        (
            "crates/snora/tests/system_appearance_portal.rs".to_owned(),
            format!("        {}\n", ALLOWED[0].1),
        ),
        (
            "crates/snora/tests/a_comment.rs".to_owned(),
            "// rx.recv_timeout(x) is what this used to be\n".to_owned(),
        ),
    ];
    let bad = waits_outside_the_helper(&planted);
    assert_eq!(bad.len(), 1, "{bad:?}");
    assert!(bad[0].contains("a_new_test.rs:2"), "{bad:?}");
}
