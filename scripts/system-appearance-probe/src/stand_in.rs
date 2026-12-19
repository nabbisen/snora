//! **A stand-in for the desktop portal, on the run's own private session bus** (RFC-156 Unit 0, step A). Linux only. Started by
//! `run.sh first-frame` for the cases where the system answers late or never:
//!
//! ```text
//! snora-system-appearance-probe stand-in --mode slow:1000 --set color-scheme=1,contrast=0
//! ```
//!
//! **It is not a portal.** It serves `org.freedesktop.portal.Settings` with the two methods mundy 0.2 calls, `Read` (the value inside
//! a second variant, as the real portal sends it) and `ReadOne`, and emits `SettingChanged` when a line `key=value` is written to its
//! standard input. `--mode` is `normal` (replies at once), `silent` (never replies) or `slow:<ms>` (every reply waits that long).
//! Prints `READY` once it owns the portal's name.
//!
//! **The same logic as the stand-in in `crates/snora/tests/system_appearance_portal.rs`, written again here on purpose:** the probe
//! is its own Cargo project, in no workspace build, and must not depend on a test (RFC-156's handoff). The two are read side by
//! side when either changes.
//!
//! **It refuses to start on any bus but the one `run.sh` made for the run** (`SNORA_PROBE_PRIVATE_BUS=1`, set only by `run.sh`'s
//! re-execution under `dbus-run-session`, and an address that is not the bus the script was started on): a stand-in on the
//! account's own session bus would answer the account's own programs.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use iced::futures::StreamExt as _;
use zbus::object_server::SignalEmitter;
use zbus::zvariant::Value;

const APPEARANCE: &str = "org.freedesktop.appearance";
const PORTAL_PATH: &str = "/org/freedesktop/portal/desktop";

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

/// `args`: `--mode <mode>` and `--set key=value,key=value`. Does not return until standard input closes.
pub fn run(args: Vec<String>) {
    let mut mode = "normal".to_owned();
    let mut sets = String::new();
    let mut it = args.into_iter();
    while let Some(flag) = it.next() {
        match flag.as_str() {
            "--mode" => mode = it.next().expect("--mode needs a value"),
            "--set" => sets = it.next().expect("--set needs a value"),
            other => {
                eprintln!("stand-in: unknown argument {other}");
                std::process::exit(2);
            }
        }
    }
    let address = std::env::var("DBUS_SESSION_BUS_ADDRESS").unwrap_or_default();
    let outer = std::env::var("SNORA_PROBE_OUTER_BUS").unwrap_or_default();
    if std::env::var("SNORA_PROBE_PRIVATE_BUS").as_deref() != Ok("1")
        || address.is_empty()
        || address == outer
    {
        eprintln!(
            "REFUSED: the session bus is not the private one run.sh made (SNORA_PROBE_PRIVATE_BUS={:?}, bus {address:?}, outer bus {outer:?})",
            std::env::var("SNORA_PROBE_PRIVATE_BUS").ok()
        );
        std::process::exit(1);
    }
    let mut store = HashMap::new();
    for pair in sets.split(',').filter(|p| !p.is_empty()) {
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
