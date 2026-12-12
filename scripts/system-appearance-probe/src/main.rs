//! What the system says about the colour scheme and the contrast, read the way snora's `system-appearance` feature reads it
//! (RFC-144 step 3): mundy's `Preferences::stream`, handed to iced as a `Subscription`, in a real window.
//!
//! Prints one line per item, to standard output and flushed, so that a script can wait for it:
//!
//! ```text
//! PROBE start os=linux
//! PROBE item n=1 ms=412 scheme=Dark contrast=NoPreference
//! PROBE item n=2 ms=2150 scheme=Light contrast=NoPreference
//! PROBE stop reason=stop-file
//! ```
//!
//! `ms` counts from the start of `main`. mundy sends an item only when a value differs from the one before, so a second item
//! is a change the system reported, and no second item is a change it did not.
//!
//! Arguments: `--stop-file <path>` (leave when that file exists; checked once a second) and `--max-seconds <n>` (leave anyway;
//! default 120, so that a probe nobody stops does not run for ever on a runner).
//!
//! This reads; it never sets anything. The workflow's script sets the system's values and reads this program's output.

use std::io::Write as _;
use std::path::PathBuf;
use std::sync::OnceLock;
use std::time::{Duration, Instant};

use futures_lite::StreamExt as _;
use iced::{Element, Subscription, Task};

static START: OnceLock<Instant> = OnceLock::new();
static ARGS: OnceLock<Args> = OnceLock::new();

struct Args {
    stop_file: Option<PathBuf>,
    max_seconds: u64,
}

#[derive(Debug, Clone)]
enum Message {
    Item {
        scheme: &'static str,
        contrast: &'static str,
    },
    Second,
}

#[derive(Default)]
struct Probe {
    items: u32,
    seconds: u64,
    last: String,
}

fn say(line: &str) {
    let mut out = std::io::stdout().lock();
    let _ = writeln!(out, "PROBE {line}");
    let _ = out.flush();
}

fn ms() -> u128 {
    START.get().map_or(0, |t| t.elapsed().as_millis())
}

fn args() -> &'static Args {
    ARGS.get().expect("set in main")
}

/// The reader: the one call the feature makes, with the one `Interest` it makes it with.
fn preferences() -> impl iced::futures::Stream<Item = Message> {
    mundy::Preferences::stream(mundy::Interest::ColorScheme | mundy::Interest::Contrast).map(|p| {
        Message::Item {
            scheme: match p.color_scheme {
                mundy::ColorScheme::NoPreference => "NoPreference",
                mundy::ColorScheme::Light => "Light",
                mundy::ColorScheme::Dark => "Dark",
            },
            contrast: match p.contrast {
                mundy::Contrast::NoPreference => "NoPreference",
                mundy::Contrast::More => "More",
                mundy::Contrast::Less => "Less",
                mundy::Contrast::Custom => "Custom",
            },
        }
    })
}

impl Probe {
    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Item { scheme, contrast } => {
                self.items += 1;
                self.last = format!("scheme={scheme} contrast={contrast}");
                say(&format!("item n={} ms={} {}", self.items, ms(), self.last));
                Task::none()
            }
            Message::Second => {
                self.seconds += 1;
                let args = args();
                let reason = if args.stop_file.as_ref().is_some_and(|p| p.exists()) {
                    Some("stop-file")
                } else if self.seconds >= args.max_seconds {
                    Some("max-seconds")
                } else {
                    None
                };
                match reason {
                    Some(reason) => {
                        say(&format!("stop reason={reason} items={}", self.items));
                        iced::exit()
                    }
                    None => Task::none(),
                }
            }
        }
    }

    fn view(&self) -> Element<'_, Message> {
        iced::widget::text(if self.last.is_empty() {
            "waiting for the system".to_string()
        } else {
            self.last.clone()
        })
        .into()
    }

    fn subscription(&self) -> Subscription<Message> {
        Subscription::batch([
            Subscription::run(preferences),
            iced::time::every(Duration::from_secs(1)).map(|_| Message::Second),
        ])
    }
}

fn main() -> iced::Result {
    let _ = START.set(Instant::now());
    let mut args = Args {
        stop_file: None,
        max_seconds: 120,
    };
    let mut it = std::env::args().skip(1);
    while let Some(flag) = it.next() {
        match flag.as_str() {
            "--stop-file" => args.stop_file = it.next().map(PathBuf::from),
            "--max-seconds" => {
                args.max_seconds = it.next().and_then(|n| n.parse().ok()).unwrap_or(120)
            }
            other => {
                eprintln!("unknown argument {other}");
                std::process::exit(2);
            }
        }
    }
    let _ = ARGS.set(args);
    say(&format!("start os={}", std::env::consts::OS));
    iced::application(Probe::default, Probe::update, Probe::view)
        .subscription(Probe::subscription)
        .run()
}
