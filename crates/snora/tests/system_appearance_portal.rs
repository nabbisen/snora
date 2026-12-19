//! RFC-144 step 3, Unit 1: **the `system-appearance` reader, on Linux, against a stand-in for the desktop portal, on a private
//! session bus.** The subscription [`snora::system::appearance_changes`] is the thing under test, run as iced runs it: its one
//! recipe is taken out with `iced::advanced::subscription::into_recipes` and its stream is polled, so the code that runs is the
//! code an application installs, not a function beside it.
//!
//! # What each scenario holds
//!
//! The book's page for the feature (`getting-started/01-install.md`, `guides/accessibility.md`) and the module's own page say:
//!
//! - **an answer** (`answer_*`): the portal's `color-scheme` (1 dark, 2 light, 0 and anything else no preference) and `contrast`
//!   (1 more, anything else no preference) become the item, and a portal without the `contrast` key still gives the scheme;
//! - **a change while running** (`a_change_while_running_is_an_item_and_the_same_value_twice_is_not`): each change the person
//!   makes is the next item, and a value the system repeats is not an item (the feature's page says one item per *difference*);
//! - **no session, no portal** (`no_session_..`, `no_portal_..`): the item says "no preference" on both, at once, so the
//!   application's default stands;
//! - **a late answer** (`a_late_answer_..`): nothing waits for it, and the item comes when it does;
//! - **no answer at all** (`a_portal_that_never_answers_..`): no item, no timeout, and nothing stalled: creating the stream and
//!   its first poll return at once.
//!
//! # How it never touches anybody's session
//!
//! Each scenario makes a directory under the temp dir and starts `dbus-daemon` there with its own configuration (no service
//! directory: nothing can be activated). The portal stand-in and the reader are **child processes of this same test binary**
//! (`stand_in_child`, `reader_child`: tests that do nothing unless the parent set their variable), each with an environment of
//! exactly these variables: `PATH`, `XDG_RUNTIME_DIR` (the empty scenario directory, so that the reader's fallback to
//! `$XDG_RUNTIME_DIR/bus` finds nothing) and `DBUS_SESSION_BUS_ADDRESS` (the private bus, or an address nobody listens on). Children,
//! so that the environment is theirs and this process sets none (`set_var` is `unsafe`). The stand-in refuses to start on a bus
//! whose address does not contain the scenario directory. Nothing is stopped by name: every process is a `Child` this test started.
//!
//! # The stand-in
//!
//! **It is not a portal.** It serves `org.freedesktop.portal.Settings` with the two methods mundy 0.2 calls, `Read` (the value
//! inside a second variant, as the real portal sends it) and `ReadOne`, and emits `SettingChanged` when the parent writes a line to
//! its standard input. It can hold every reply back for a while, or for ever. What a real portal serves is the runner probe's.
//!
//! # What it would not catch
//!
//! What a real portal serves (a GNOME or KDE portal, the version, which keys it has): the runner probe
//! (`scripts/system-appearance-probe/`, run by hand) reads a real `xdg-desktop-portal` with its GTK backend, and the book's
//! table says only what ran. Windows and macOS (the probe, again). That an application's own `subscription` installs it: the
//! book's snippet compiles, and the application's own tests are its own.
//!
//! # What it needs
//!
//! `dbus-daemon` (Debian and Ubuntu: `apt install dbus-daemon`; the runner image has it). **A machine without it fails this test
//! and says what to install**, and does not pass it: a test that passes by not running proves nothing. `SNORA_PORTAL_TESTS=skip`
//! skips it, loudly; CI never sets it.
#![cfg(all(feature = "system-appearance", target_os = "linux"))]

use std::collections::HashMap;
use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll};
use std::time::{Duration, Instant};

// The one deadline helper of the tests (`common/deadline.rs`): the waits below count running time, so a pause of this whole process
// (the heat guard's `SIGSTOP`, a suspended CI runner) cannot fail them (RFC-155 P-4, A-4). Included by path: this file has no
// other use for `common`.
#[path = "common/deadline.rs"]
mod deadline;

use iced::advanced::subscription::into_recipes;
use iced::futures::StreamExt as _;
use iced::futures::task::noop_waker;
use snora::design::Scheme;
use snora::system::{SystemAppearance, SystemContrast};
use zbus::object_server::SignalEmitter;
use zbus::zvariant::Value;

const APPEARANCE: &str = "org.freedesktop.appearance";
const PORTAL_PATH: &str = "/org/freedesktop/portal/desktop";

// ===========================================================================================================================
// The child: the reader, run as iced runs it. Does nothing unless the parent asked.
// ===========================================================================================================================

/// `SNORA_PORTAL_CHILD=items:<count>:<wait_ms>`: print the first poll, then each item as it arrives, until `count` items have come
/// or `wait_ms` passes without one. Every line starts with a tag the parent reads (`MADE`, `POLL`, `ITEM`, `NO-ITEM`, `END`).
#[test]
fn reader_child() {
    let Ok(mode) = std::env::var("SNORA_PORTAL_CHILD") else {
        return;
    };
    let mut parts = mode.split(':');
    assert_eq!(parts.next(), Some("items"), "unknown child mode {mode}");
    let count: usize = parts.next().and_then(|n| n.parse().ok()).expect("count");
    let wait = Duration::from_millis(parts.next().and_then(|n| n.parse().ok()).expect("wait ms"));

    let started = Instant::now();
    let made = Instant::now();
    let mut recipes = into_recipes(snora::system::appearance_changes());
    assert_eq!(recipes.len(), 1, "appearance_changes() is one recipe");
    let mut stream = recipes
        .pop()
        .expect("one recipe")
        .stream(iced::futures::stream::empty().boxed());
    println!("MADE {}", made.elapsed().as_millis());

    // The first poll, on this thread, with a waker that wakes nothing: it must return at once, whatever the system does.
    let waker = noop_waker();
    let mut cx = Context::from_waker(&waker);
    let polled = Instant::now();
    let first = stream.poll_next_unpin(&mut cx);
    let mut seen = 0;
    match first {
        Poll::Pending => println!("POLL {} pending", polled.elapsed().as_millis()),
        Poll::Ready(Some(item)) => {
            println!("POLL {} item", polled.elapsed().as_millis());
            println!("{}", item_line(item, started));
            seen += 1;
        }
        Poll::Ready(None) => println!("POLL {} ended", polled.elapsed().as_millis()),
    }

    // The rest on another thread, so that this one can give up waiting (a silent portal never replies).
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        iced::futures::executor::block_on(async move {
            while let Some(item) = stream.next().await {
                if tx.send(item).is_err() {
                    break;
                }
            }
        });
    });
    while seen < count {
        match rx.recv_timeout(wait) {
            Ok(item) => {
                println!("{}", item_line(item, started));
                seen += 1;
            }
            Err(_) => {
                println!("NO-ITEM {}", wait.as_millis());
                std::process::exit(0);
            }
        }
    }
    println!("END");
    std::process::exit(0);
}

fn item_line(item: SystemAppearance, started: Instant) -> String {
    let scheme = match item.scheme {
        None => "None",
        Some(Scheme::Light) => "Light",
        Some(Scheme::Dark) => "Dark",
    };
    let contrast = match item.contrast {
        SystemContrast::NoPreference => "NoPreference",
        SystemContrast::More => "More",
        other => panic!("a new contrast {other:?}"),
    };
    format!(
        "ITEM scheme={scheme} contrast={contrast} ms={}",
        started.elapsed().as_millis()
    )
}

// ===========================================================================================================================
// The stand-in portal: a child of this binary, on the private bus. Does nothing unless the parent asked.
// ===========================================================================================================================

/// What the stand-in serves, and how fast it replies. `mode`: `normal`, `silent` (never replies), or `slow:<ms>` (replies after).
struct Settings {
    store: Arc<Mutex<HashMap<String, u32>>>,
    mode: String,
}

impl Settings {
    async fn hold(&self) {
        if self.mode == "silent" {
            std::future::pending::<()>().await;
        } else if let Some(ms) = self.mode.strip_prefix("slow:") {
            async_io::Timer::after(Duration::from_millis(ms.parse().expect("slow:<ms>"))).await;
        }
    }

    fn value(&self, namespace: &str, key: &str) -> zbus::fdo::Result<u32> {
        let found =
            (namespace == APPEARANCE).then(|| self.store.lock().expect("store").get(key).copied());
        found
            .flatten()
            .ok_or_else(|| zbus::fdo::Error::Failed(format!("no such setting: {namespace} {key}")))
    }
}

#[zbus::interface(name = "org.freedesktop.portal.Settings")]
impl Settings {
    /// What mundy 0.2 calls. The real portal's `Read` wraps the value in a second variant (`v` inside `v`); mundy flattens it.
    async fn read(&self, namespace: String, key: String) -> zbus::fdo::Result<Value<'static>> {
        self.hold().await;
        Ok(Value::Value(Box::new(Value::U32(
            self.value(&namespace, &key)?,
        ))))
    }

    async fn read_one(&self, namespace: String, key: String) -> zbus::fdo::Result<Value<'static>> {
        self.hold().await;
        Ok(Value::U32(self.value(&namespace, &key)?))
    }

    #[zbus(signal)]
    async fn setting_changed(
        emitter: &SignalEmitter<'_>,
        namespace: &str,
        key: &str,
        value: Value<'_>,
    ) -> zbus::Result<()>;
}

/// `SNORA_PORTAL_STAND_IN=<mode>`, `SNORA_PORTAL_SETS=color-scheme=1,contrast=0`: serve those, print `READY`, and apply each line
/// of standard input (`key=value`) as a change, until standard input closes. Refuses any bus but the scenario's own.
#[test]
fn stand_in_child() {
    let Ok(mode) = std::env::var("SNORA_PORTAL_STAND_IN") else {
        return;
    };
    let dir = std::env::var("SNORA_PORTAL_TEST_BUS_DIR").expect("the scenario directory");
    let address = std::env::var("DBUS_SESSION_BUS_ADDRESS").unwrap_or_default();
    assert!(
        !dir.is_empty() && address.contains(&dir),
        "REFUSED: DBUS_SESSION_BUS_ADDRESS is not the private bus this test made: {address}"
    );
    let mut store = HashMap::new();
    for pair in std::env::var("SNORA_PORTAL_SETS")
        .unwrap_or_default()
        .split(',')
        .filter(|p| !p.is_empty())
    {
        let (key, value) = pair.split_once('=').expect("key=value");
        store.insert(key.to_owned(), value.parse::<u32>().expect("a number"));
    }
    let store = Arc::new(Mutex::new(store));

    let (tx, mut rx) = iced::futures::channel::mpsc::unbounded::<String>();
    std::thread::spawn(move || {
        for line in std::io::stdin().lines().map_while(Result::ok) {
            if tx.unbounded_send(line).is_err() {
                break;
            }
        }
    });

    async_io::block_on(async move {
        let connection = zbus::connection::Builder::session()
            .expect("the session bus")
            .name("org.freedesktop.portal.Desktop")
            .expect("the portal's name")
            .serve_at(
                PORTAL_PATH,
                Settings {
                    store: store.clone(),
                    mode,
                },
            )
            .expect("serve the settings")
            .build()
            .await
            .expect("own the portal's name");
        println!("READY");
        let iface = connection
            .object_server()
            .interface::<_, Settings>(PORTAL_PATH)
            .await
            .expect("the served interface");
        while let Some(line) = rx.next().await {
            let (key, value) = line.split_once('=').expect("key=value");
            let value: u32 = value.trim().parse().expect("a number");
            store.lock().expect("store").insert(key.to_owned(), value);
            Settings::setting_changed(iface.signal_emitter(), APPEARANCE, key, Value::U32(value))
                .await
                .expect("emit SettingChanged");
        }
    });
}

// ===========================================================================================================================
// The parent: a private bus, a stand-in portal, and the child.
// ===========================================================================================================================

/// Why this machine cannot run the scenarios, or `Ok`.
fn tools() -> Result<(), String> {
    if Command::new("dbus-daemon")
        .arg("--version")
        .stdout(Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
    {
        Ok(())
    } else {
        Err("`dbus-daemon` is not installed (Debian, Ubuntu: apt install dbus-daemon)".to_owned())
    }
}

fn skipped() -> bool {
    match tools() {
        Ok(()) => false,
        Err(why) if std::env::var("SNORA_PORTAL_TESTS").as_deref() == Ok("skip") => {
            eprintln!("SKIPPED (SNORA_PORTAL_TESTS=skip): {why}");
            true
        }
        Err(why) => panic!(
            "this test needs a tool this machine lacks, and a test that passes by not running proves nothing: {why}"
        ),
    }
}

/// A private session bus in a directory of its own, and what runs on it. Everything is a `Child` this test started, stopped on
/// drop by its handle.
struct Rig {
    dir: PathBuf,
    address: String,
    children: Vec<Child>,
    portal_stdin: Option<ChildStdin>,
}

impl Rig {
    fn new(tag: &str) -> Rig {
        let dir = std::env::temp_dir().join(format!("snora-portal-{}-{tag}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("scenario directory");
        // The guard comes first: from here every way out of this function (a failed assert, a timeout, a panic) drops it, and `Drop`
        // kills and waits for each `Child` and removes the directory (C-2 of the RFC-155 Unit 1 review). Nothing is killed by hand
        // before a panic.
        let mut rig = Rig {
            address: format!("unix:path={}", dir.join("bus").display()),
            dir: dir.clone(),
            children: Vec::new(),
            portal_stdin: None,
        };
        let socket = dir.join("bus");
        let conf = dir.join("bus.conf");
        // No servicedir: nothing on this bus can be activated, and so nothing outside this test can start on it.
        std::fs::write(
            &conf,
            format!(
                "<!DOCTYPE busconfig PUBLIC \"-//freedesktop//DTD D-Bus Bus Configuration 1.0//EN\"\n \
                 \"http://www.freedesktop.org/standards/dbus/1.0/busconfig.dtd\">\n\
                 <busconfig><type>session</type><keep_umask/><listen>unix:path={}</listen><auth>EXTERNAL</auth>\n\
                 <policy context=\"default\"><allow send_destination=\"*\" eavesdrop=\"true\"/><allow eavesdrop=\"true\"/>\
                 <allow own=\"*\"/></policy></busconfig>\n",
                socket.display()
            ),
        )
        .expect("bus.conf");
        let bus = Command::new("dbus-daemon")
            .arg(format!("--config-file={}", conf.display()))
            .arg("--nofork")
            .env_clear()
            .env("PATH", path())
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .expect("dbus-daemon");
        rig.children.push(bus);
        let limit = Duration::from_secs(10);
        assert!(
            deadline::Deadline::new(limit).poll(|| socket.exists()),
            "the private bus did not start: {}",
            deadline::timed_out(limit)
        );
        rig
    }

    /// The stand-in portal, serving `sets` as `(key, value)` in the appearance namespace.
    fn portal(&mut self, mode: &str, sets: &[(&str, u32)]) {
        let sets: Vec<String> = sets.iter().map(|(k, v)| format!("{k}={v}")).collect();
        let mut child = Command::new(std::env::current_exe().expect("this test binary"))
            .args([
                "stand_in_child",
                "--exact",
                "--nocapture",
                "--test-threads=1",
            ])
            .env_clear()
            .env("PATH", path())
            .env("DBUS_SESSION_BUS_ADDRESS", &self.address)
            .env("SNORA_PORTAL_TEST_BUS_DIR", &self.dir)
            .env("XDG_RUNTIME_DIR", &self.dir)
            .env("SNORA_PORTAL_STAND_IN", mode)
            .env("SNORA_PORTAL_SETS", sets.join(","))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .expect("the stand-in child");
        self.portal_stdin = child.stdin.take();
        let stdout = child.stdout.take().expect("piped");
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            for line in BufReader::new(stdout).lines().map_while(Result::ok) {
                let _ = tx.send(line);
            }
        });
        self.children.push(child);
        // `--nocapture` leaves the harness's own `test stand_in_child ... ` on the first line, so READY may follow it.
        let limit = Duration::from_secs(10);
        let mut running = deadline::Deadline::new(limit);
        loop {
            match running.recv(&rx) {
                Ok(line) if line.contains("READY") => break,
                Ok(_) => {}
                Err(mpsc::RecvTimeoutError::Timeout) => panic!(
                    "the portal stand-in did not say READY: {}",
                    deadline::timed_out(limit)
                ),
                Err(e) => panic!("the portal stand-in did not say READY: {e}"),
            }
        }
    }

    /// A change in the person's setting: the stand-in updates its store and emits `SettingChanged`.
    fn set(&mut self, key: &str, value: u32) {
        let stdin = self.portal_stdin.as_mut().expect("a portal");
        writeln!(stdin, "{key}={value}").expect("stand-in stdin");
        stdin.flush().expect("flush");
    }

    /// The reader, in a child with the environment described at the top of this file. `address`: the private bus, or an address
    /// nobody listens on (no session).
    fn reader(&mut self, address: &str, count: usize, wait_ms: u64) -> Reader {
        let mut child = Command::new(std::env::current_exe().expect("this test binary"))
            .args(["reader_child", "--exact", "--nocapture", "--test-threads=1"])
            .env_clear()
            .env("PATH", path())
            .env("XDG_RUNTIME_DIR", &self.dir)
            .env("DBUS_SESSION_BUS_ADDRESS", address)
            .env("SNORA_PORTAL_CHILD", format!("items:{count}:{wait_ms}"))
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .expect("the reader child");
        let stdout = child.stdout.take().expect("piped");
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            for line in BufReader::new(stdout).lines().map_while(Result::ok) {
                // `--nocapture` leaves the harness's own `test reader_child ... ` on the first line, so a tag may follow it.
                let at = ["MADE ", "POLL ", "ITEM ", "NO-ITEM ", "END"]
                    .iter()
                    .filter_map(|t| line.find(t))
                    .min();
                if let Some(at) = at {
                    let _ = tx.send(line[at..].to_owned());
                }
            }
        });
        self.children.push(child);
        Reader { lines: rx }
    }
}

impl Drop for Rig {
    fn drop(&mut self) {
        for child in &mut self.children {
            let _ = child.kill();
            let _ = child.wait();
        }
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn path() -> std::ffi::OsString {
    std::env::var_os("PATH").unwrap_or_default()
}

struct Reader {
    lines: Receiver<String>,
}

impl Reader {
    /// The next tagged line, or a failure naming what was waited for.
    fn next(&self, what: &str) -> String {
        let limit = Duration::from_secs(20);
        let line = deadline::recv_running(&self.lines, limit).unwrap_or_else(|e| match e {
            mpsc::RecvTimeoutError::Timeout => {
                panic!("waiting for {what}: {}", deadline::timed_out(limit))
            }
            e => panic!("waiting for {what}: {e}"),
        });
        if std::env::var_os("SNORA_PORTAL_TRACE").is_some() {
            eprintln!("  [{what}] {line}");
        }
        line
    }

    /// The next item, as `scheme/contrast` (and its `ms`).
    fn item(&self, what: &str) -> (String, u128) {
        let line = self.next(what);
        let rest = line
            .strip_prefix("ITEM scheme=")
            .unwrap_or_else(|| panic!("waiting for {what}: expected an item, got `{line}`"));
        let (scheme, rest) = rest.split_once(" contrast=").expect("contrast");
        let (contrast, ms) = rest.split_once(" ms=").expect("ms");
        (format!("{scheme}/{contrast}"), ms.parse().expect("ms"))
    }

    /// `MADE <ms>` and `POLL <ms> pending`: creating the stream and its first poll return at once.
    fn nothing_waits(&self) {
        let made = self.next("MADE");
        let ms: u128 = made
            .strip_prefix("MADE ")
            .unwrap_or_else(|| panic!("`{made}`"))
            .parse()
            .expect("ms");
        assert!(
            ms < 500,
            "creating the stream took {ms} ms: it must wait for nothing"
        );
        let polled = self.next("POLL");
        let mut words = polled.split(' ');
        assert_eq!(words.next(), Some("POLL"), "`{polled}`");
        let ms: u128 = words.next().expect("ms").parse().expect("ms");
        assert_eq!(
            words.next(),
            Some("pending"),
            "the first poll must be pending, not an answer: `{polled}`"
        );
        assert!(
            ms < 500,
            "the first poll took {ms} ms: it must return at once"
        );
    }
}

// ===========================================================================================================================
// The scenarios
// ===========================================================================================================================

/// A scenario with a portal that answers: the first item is `want`.
fn answers(tag: &str, sets: &[(&str, u32)], want: &str) {
    if skipped() {
        return;
    }
    let mut rig = Rig::new(tag);
    rig.portal("normal", sets);
    let address = rig.address.clone();
    let reader = rig.reader(&address, 1, 10_000);
    reader.nothing_waits();
    assert_eq!(reader.item("the portal's answer").0, want, "{tag}");
}

#[test]
fn answer_dark_and_no_contrast_preference() {
    answers(
        "dark",
        &[("color-scheme", 1), ("contrast", 0)],
        "Dark/NoPreference",
    );
}

#[test]
fn answer_light_and_more_contrast() {
    answers(
        "light-more",
        &[("color-scheme", 2), ("contrast", 1)],
        "Light/More",
    );
}

#[test]
fn answer_no_scheme_preference() {
    answers(
        "no-scheme",
        &[("color-scheme", 0), ("contrast", 0)],
        "None/NoPreference",
    );
}

#[test]
fn answer_a_value_this_feature_does_not_know_is_no_preference() {
    // The portal's specification says 0, 1, 2 for the scheme and 0, 1 for contrast; a portal that sends 7 and 9 has sent
    // something this feature does not report, and the item says so with "no preference", not with a guess.
    answers(
        "unknown",
        &[("color-scheme", 7), ("contrast", 9)],
        "None/NoPreference",
    );
}

#[test]
fn answer_a_portal_without_the_contrast_key_still_gives_the_scheme() {
    // Older portals have `color-scheme` and no `contrast`: the scheme must not be lost with the missing key.
    answers(
        "no-contrast-key",
        &[("color-scheme", 1)],
        "Dark/NoPreference",
    );
}

#[test]
fn a_change_while_running_is_an_item_and_the_same_value_twice_is_not() {
    if skipped() {
        return;
    }
    let mut rig = Rig::new("change");
    rig.portal("normal", &[("color-scheme", 1), ("contrast", 0)]);
    let address = rig.address.clone();
    let reader = rig.reader(&address, 3, 10_000);
    reader.nothing_waits();
    assert_eq!(reader.item("the first value").0, "Dark/NoPreference");
    // The person switches to light: the next item.
    rig.set("color-scheme", 2);
    assert_eq!(reader.item("the change to light").0, "Light/NoPreference");
    // The system says light again (no change), and then asks for more contrast: the repeat is not an item, so the next item is
    // the contrast change, not a second "Light/NoPreference".
    rig.set("color-scheme", 2);
    rig.set("contrast", 1);
    assert_eq!(reader.item("the change to more contrast").0, "Light/More");
    assert_eq!(reader.next("END"), "END");
}

#[test]
fn no_session_says_no_preference_at_once_so_the_default_stands() {
    if skipped() {
        return;
    }
    let mut rig = Rig::new("no-session");
    // An address nobody listens on, and an XDG_RUNTIME_DIR with no bus in it.
    let nobody = format!("unix:path={}", rig.dir.join("nobody-listens").display());
    let reader = rig.reader(&nobody, 1, 10_000);
    reader.nothing_waits();
    let (item, ms) = reader.item("an item with no preference");
    assert_eq!(item, "None/NoPreference");
    assert!(
        ms < 5_000,
        "no session must be answered at once, took {ms} ms"
    );
}

#[test]
fn no_portal_says_no_preference_at_once_so_the_default_stands() {
    if skipped() {
        return;
    }
    let mut rig = Rig::new("no-portal");
    // A bus is there; nothing on it owns the portal's name.
    let address = rig.address.clone();
    let reader = rig.reader(&address, 1, 10_000);
    reader.nothing_waits();
    let (item, ms) = reader.item("an item with no preference");
    assert_eq!(item, "None/NoPreference");
    assert!(
        ms < 5_000,
        "no portal must be answered at once, took {ms} ms"
    );
}

#[test]
fn a_late_answer_waits_for_nothing_and_comes_when_it_does() {
    if skipped() {
        return;
    }
    let mut rig = Rig::new("slow");
    rig.portal("slow:1500", &[("color-scheme", 1), ("contrast", 1)]);
    let address = rig.address.clone();
    let reader = rig.reader(&address, 1, 15_000);
    reader.nothing_waits();
    let (item, ms) = reader.item("the late answer");
    assert_eq!(item, "Dark/More");
    // Two reads at 1.5 s each, one after the other: not before the first could have been answered.
    assert!(
        ms >= 1_400,
        "the item came at {ms} ms, before the portal had answered"
    );
}

#[test]
fn a_portal_that_never_answers_gives_no_item_and_stalls_nothing() {
    if skipped() {
        return;
    }
    let mut rig = Rig::new("silent");
    rig.portal("silent", &[("color-scheme", 1), ("contrast", 1)]);
    let address = rig.address.clone();
    let reader = rig.reader(&address, 1, 3_000);
    // Creating the stream and the first poll return at once; then three seconds with no item, and no timeout stands in for one.
    reader.nothing_waits();
    assert_eq!(reader.next("no item"), "NO-ITEM 3000");
}
