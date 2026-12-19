//! What the system says about the color scheme and the contrast, read through snora's `system-appearance` feature
//! (RFC-144 step 3): `snora::system::appearance_changes()`, the subscription an application installs, in a real window.
//!
//! Prints one line per item, to standard output and flushed, so that a script can wait for it:
//!
//! ```text
//! PROBE start os=linux unix_ms=1766000000000
//! PROBE palette default_scheme=#FF8000 none=#808000 light=#00C0FF dark=#8000FF default_contrast=#FFC000 nopref=#00C000 more=#FF0000 unknown=#FF00FF
//! PROBE view n=1 ms=9 shows=default/default
//! PROBE opened ms=31
//! PROBE frame n=1 ms=44 shows=default/default
//! PROBE item n=1 ms=412 scheme=Dark contrast=NoPreference
//! PROBE applied n=1 ms=412 scheme=Dark contrast=NoPreference
//! PROBE shot ms=61 top=#8000FF bottom=#00C000
//! PROBE item n=2 ms=2150 scheme=Light contrast=NoPreference
//! PROBE stop reason=stop-file
//! ```
//!
//! What each line times (RFC-156 Unit 0; every `ms` counts from the start of `main`, and `unix_ms` on the `start` line is the same
//! instant on the wall clock, so that a sampler outside the process can put its readings on this scale):
//!
//! - `view`: the first call of `view` (once). iced builds the first user interface **before** it shows the window, so this is
//!   earlier than any frame. `shows` is the state the application had then: `default` until an item has been *applied*.
//! - `opened`: iced's own `Opened` window event, which it sends **right after** it asked the window to become visible
//!   (`iced_winit-0.14.0/src/lib.rs`, `set_visible(true)`, then the event). It is the request to show, not the window on screen.
//! - `frame`: the first `RedrawRequested` event of the window (`iced::window::frames()`), handled **before** that frame is drawn
//!   and presented; `shows` is the state the application has when it is drawn (the frame's own update has run).
//! - `shot`: the application's own `iced::window::screenshot` of that first frame came back: two pixels of it (a point inside
//!   the top band and one inside the bottom band). The action is deferred by iced until after the redraw, so it is read as the first
//!   frame **drawn**; that it is the frame **presented** is an inference the workflow checks on Ubuntu against the window's own pixels
//!   (`first_frame.py`).
//! - `item`: an item reached `update`. `applied`: the application started to draw from it (the same instant, unless
//!   `--hold-first-item-ms` is given).
//!
//! **The picture says which state it was drawn from.** The window is two flat bands (the top one for the scheme, the bottom one for the
//! contrast) in colors that no runner's desktop uses and that differ from one another by far more than any capture could blur: the
//! `palette` line is the table. They are not themes. `default_scheme` and `default_contrast` are the application's own default,
//! drawn until the first item is applied. A sampler outside the process reads the bands' colors; **this is what lets "which appearance did the first presented
//! frame show" be read from pixels** and not from the program's own account of itself.
//!
//! `ms` counts from the start of `main`. The feature gives an item only when a value differs from the one before, so a second
//! item is a change the system reported, and no second item is a change it did not. `NoPreference` on the scheme line means the
//! feature's `None`.
//!
//! Arguments: `--stop-file <path>` (leave when that file exists; checked once a second), `--max-seconds <n>` (leave anyway;
//! default 120, so that a probe nobody stops does not run for ever on a runner) and `--hold-first-item-ms <n>` (**the positive
//! control**, RFC-156 A-2: the application starts to draw from the first item only `n` ms after it reached `update`, so that its
//! first presented frame is the default one, whatever the system did; `0`, the default, is the application as it is).
//!
//! **Linux only, a second program in the same binary:** `stand-in --mode <normal|silent|slow:<ms>> --set key=value,...` (see
//! `stand_in.rs`): a stand-in portal on the run's private bus, for the cases where the system answers late or never.
//!
//! This reads; it never sets anything. The workflow's script sets the system's values and reads this program's output.

use std::io::Write as _;
use std::path::PathBuf;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use iced::widget::{column, container, text};
use iced::{Background, Color, Element, Length, Point, Size, Subscription, Task};

#[cfg(target_os = "linux")]
mod stand_in;

static START: OnceLock<Instant> = OnceLock::new();
static ARGS: OnceLock<Args> = OnceLock::new();

struct Args {
    stop_file: Option<PathBuf>,
    max_seconds: u64,
    hold_first_item_ms: u64,
}

/// The window: a fixed size and a fixed place, no decorations, so that a capture of a screen region finds it and the bands are
/// the window's whole client area. The sampler does not depend on where it is (it counts the palette's colors in a region that
/// contains the window); the size is what makes each band large enough to count.
const WINDOW_SIZE: (f32, f32) = (300.0, 200.0);
const WINDOW_AT: (f32, f32) = (60.0, 60.0);

/// What the picture's colors mean. One table, printed on the `palette` line, which the analysis reads (it never uses its own copy
/// without comparing).
const PALETTE: [(&str, (u8, u8, u8)); 8] = [
    // The top band, for the scheme.
    ("default_scheme", (0xFF, 0x80, 0x00)),
    ("none", (0x80, 0x80, 0x00)),
    ("light", (0x00, 0xC0, 0xFF)),
    ("dark", (0x80, 0x00, 0xFF)),
    // The bottom band, for the contrast: no color in common with the top one, so that counting colors says which band showed what.
    ("default_contrast", (0xFF, 0xC0, 0x00)),
    ("nopref", (0x00, 0xC0, 0x00)),
    ("more", (0xFF, 0x00, 0x00)),
    ("unknown", (0xFF, 0x00, 0xFF)),
];

fn color_of(name: &str) -> Color {
    let (_, (r, g, b)) = PALETTE
        .iter()
        .find(|(n, _)| *n == name)
        .expect("a palette name");
    Color::from_rgb8(*r, *g, *b)
}

/// What the application has applied: nothing yet (its default), or an item's two words.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Heard {
    scheme: &'static str,
    contrast: &'static str,
}

impl Heard {
    /// The two band names, as the palette spells them.
    fn bands(self) -> (&'static str, &'static str) {
        let top = match self.scheme {
            "Light" => "light",
            "Dark" => "dark",
            _ => "none",
        };
        let bottom = match self.contrast {
            "NoPreference" => "nopref",
            "More" => "more",
            _ => "unknown",
        };
        (top, bottom)
    }
}

#[derive(Debug, Clone)]
enum Message {
    Item(Heard),
    /// The positive control's delay ran out: draw from what was held back.
    Release,
    Second,
    Opened,
    Frame,
    Shot(iced::window::Screenshot),
}

#[derive(Default)]
struct Probe {
    items: u32,
    applied: u32,
    seconds: u64,
    last: String,
    heard: Option<Heard>,
    /// Items that arrived while the first one was being held back (the positive control).
    held: Vec<Heard>,
    holding: bool,
    frame_seen: bool,
}

/// Printed once each: the first call of `view`.
static VIEWED: AtomicBool = AtomicBool::new(false);

fn say(line: &str) {
    let mut out = std::io::stdout().lock();
    let _ = writeln!(out, "PROBE {line}");
    let _ = out.flush();
}

/// The lines that carry what RFC-156 Unit 0 reads, built as strings so that a test can hold them to `log-example.txt`, the fixture
/// that `first_frame.py selftest` parses: the two sides of the log's format are checked against one file, not kept alike by care.
mod lines {
    use super::{Heard, PALETTE, shows};

    pub fn start(os: &str, unix_ms: u128) -> String {
        format!("start os={os} unix_ms={unix_ms}")
    }

    pub fn palette() -> String {
        let cells: Vec<String> = PALETTE
            .iter()
            .map(|(n, (r, g, b))| format!("{n}=#{r:02X}{g:02X}{b:02X}"))
            .collect();
        format!("palette {}", cells.join(" "))
    }

    pub fn view(ms: u128, heard: Option<Heard>) -> String {
        format!("view n=1 ms={ms} shows={}", shows(heard))
    }

    pub fn opened(ms: u128) -> String {
        format!("opened ms={ms}")
    }

    pub fn frame(ms: u128, heard: Option<Heard>) -> String {
        format!("frame n=1 ms={ms} shows={}", shows(heard))
    }

    pub fn item(n: u32, ms: u128, heard: Heard) -> String {
        format!(
            "item n={n} ms={ms} scheme={} contrast={}",
            heard.scheme, heard.contrast
        )
    }

    pub fn applied(n: u32, ms: u128, heard: Heard) -> String {
        format!(
            "applied n={n} ms={ms} scheme={} contrast={}",
            heard.scheme, heard.contrast
        )
    }

    pub fn shot(ms: u128, width: u32, height: u32, top: &str, bottom: &str) -> String {
        format!("shot ms={ms} size={width}x{height} top={top} bottom={bottom}")
    }
}

fn ms() -> u128 {
    START.get().map_or(0, |t| t.elapsed().as_millis())
}

/// The band names a state is drawn in: the application's default until something is applied.
fn shows(heard: Option<Heard>) -> String {
    match heard {
        None => "default/default".to_owned(),
        Some(h) => {
            let (top, bottom) = h.bands();
            format!("{top}/{bottom}")
        }
    }
}

fn args() -> &'static Args {
    ARGS.get().expect("set in main")
}

/// One item of the feature, as a line's two words.
fn item(system: snora::system::SystemAppearance) -> Message {
    use snora::design::Scheme;
    use snora::system::SystemContrast;
    Message::Item(Heard {
        scheme: match system.scheme {
            None => "NoPreference",
            Some(Scheme::Light) => "Light",
            Some(Scheme::Dark) => "Dark",
        },
        contrast: match system.contrast {
            SystemContrast::NoPreference => "NoPreference",
            SystemContrast::More => "More",
            _ => "Unknown",
        },
    })
}

impl Probe {
    /// Start to draw from an item.
    fn apply(&mut self, heard: Heard) {
        self.applied += 1;
        self.heard = Some(heard);
        self.last = format!("scheme={} contrast={}", heard.scheme, heard.contrast);
        say(&lines::applied(self.applied, ms(), heard));
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Item(heard) => {
                self.items += 1;
                say(&lines::item(self.items, ms(), heard));
                let hold = args().hold_first_item_ms;
                if self.items == 1 && hold > 0 {
                    // The positive control: the first item is drawn from `hold` ms after it arrived.
                    self.holding = true;
                    self.held.push(heard);
                    return Task::future(async move {
                        let (tx, rx) = iced::futures::channel::oneshot::channel();
                        std::thread::spawn(move || {
                            std::thread::sleep(Duration::from_millis(hold));
                            let _ = tx.send(());
                        });
                        let _ = rx.await;
                        Message::Release
                    });
                }
                if self.holding {
                    self.held.push(heard);
                } else {
                    self.apply(heard);
                }
                Task::none()
            }
            Message::Release => {
                self.holding = false;
                for heard in std::mem::take(&mut self.held) {
                    self.apply(heard);
                }
                Task::none()
            }
            Message::Opened => {
                say(&lines::opened(ms()));
                Task::none()
            }
            Message::Frame => {
                if self.frame_seen {
                    return Task::none();
                }
                self.frame_seen = true;
                say(&lines::frame(ms(), self.heard));
                iced::window::oldest()
                    .and_then(iced::window::screenshot)
                    .map(Message::Shot)
            }
            Message::Shot(shot) => {
                let at = |fx: f32, fy: f32| -> String {
                    let (w, h) = (shot.size.width as usize, shot.size.height as usize);
                    let x = ((w as f32 * fx) as usize).min(w.saturating_sub(1));
                    let y = ((h as f32 * fy) as usize).min(h.saturating_sub(1));
                    let i = (y * w + x) * 4;
                    match shot.rgba.get(i..i + 3) {
                        Some(p) => format!("#{:02X}{:02X}{:02X}", p[0], p[1], p[2]),
                        None => "none".to_owned(),
                    }
                };
                say(&lines::shot(
                    ms(),
                    shot.size.width,
                    shot.size.height,
                    &at(0.9, 0.25),
                    &at(0.9, 0.75),
                ));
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
        if !VIEWED.swap(true, Ordering::Relaxed) {
            say(&lines::view(ms(), self.heard));
        }
        let (top, bottom) = match self.heard {
            None => ("default_scheme", "default_contrast"),
            Some(h) => h.bands(),
        };
        let band = |name: &'static str, label: String| {
            container(text(label).color(Color::BLACK))
                .width(Length::Fill)
                .height(Length::Fill)
                .style(move |_| container::Style {
                    background: Some(Background::Color(color_of(name))),
                    ..container::Style::default()
                })
        };
        column![
            band(
                top,
                if self.last.is_empty() {
                    "waiting for the system".to_string()
                } else {
                    self.last.clone()
                }
            ),
            band(bottom, String::new()),
        ]
        .into()
    }

    fn subscription(&self) -> Subscription<Message> {
        let mut subscriptions = vec![
            snora::system::appearance_changes().map(item),
            iced::time::every(Duration::from_secs(1)).map(|_| Message::Second),
            iced::window::open_events().map(|_| Message::Opened),
        ];
        if !self.frame_seen {
            subscriptions.push(iced::window::frames().map(|_| Message::Frame));
        }
        Subscription::batch(subscriptions)
    }
}

fn main() -> iced::Result {
    let _ = START.set(Instant::now());
    let unix_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis());
    let mut raw: Vec<String> = std::env::args().skip(1).collect();
    #[cfg(target_os = "linux")]
    if raw.first().map(String::as_str) == Some("stand-in") {
        raw.remove(0);
        stand_in::run(raw);
        return Ok(());
    }
    let mut args = Args {
        stop_file: None,
        max_seconds: 120,
        hold_first_item_ms: 0,
    };
    let mut it = raw.into_iter();
    while let Some(flag) = it.next() {
        match flag.as_str() {
            "--stop-file" => args.stop_file = it.next().map(PathBuf::from),
            "--max-seconds" => {
                args.max_seconds = it.next().and_then(|n| n.parse().ok()).unwrap_or(120)
            }
            "--hold-first-item-ms" => {
                args.hold_first_item_ms = it.next().and_then(|n| n.parse().ok()).unwrap_or(0)
            }
            other => {
                eprintln!("unknown argument {other}");
                std::process::exit(2);
            }
        }
    }
    let _ = ARGS.set(args);
    say(&lines::start(std::env::consts::OS, unix_ms));
    say(&lines::palette());
    iced::application(Probe::default, Probe::update, Probe::view)
        .subscription(Probe::subscription)
        .window(iced::window::Settings {
            size: Size::new(WINDOW_SIZE.0, WINDOW_SIZE.1),
            position: iced::window::Position::Specific(Point::new(WINDOW_AT.0, WINDOW_AT.1)),
            decorations: false,
            resizable: false,
            ..iced::window::Settings::default()
        })
        .run()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **The log's format, held to a file.** `log-example.txt` is what a probe run prints, in order, for a window that showed the
    /// default first and was drawn from "dark, no preference" afterwards; `first_frame.py selftest` reads the same file with the
    /// parser that reads a real run. Neither can change a word of the format without the other saying so.
    ///
    /// It would not catch: a line the probe prints that this test does not build (`stop`), or what iced does with the window
    /// (the first frame itself): those are the workflow's, on a runner.
    #[test]
    fn the_lines_are_the_ones_the_analysis_reads() {
        let dark = Heard {
            scheme: "Dark",
            contrast: "NoPreference",
        };
        let built = [
            lines::start("linux", 1_766_000_000_000),
            lines::palette(),
            lines::view(9, None),
            lines::opened(31),
            lines::frame(44, None),
            lines::item(1, 52, dark),
            lines::applied(1, 1052, dark),
            lines::shot(61, 300, 200, "#FF8000", "#FFC000"),
        ];
        let want: Vec<String> = include_str!("../log-example.txt")
            .lines()
            .map(|l| l.strip_prefix("PROBE ").expect("a PROBE line").to_owned())
            .collect();
        assert_eq!(built.to_vec(), want);
    }

    /// The names a state is drawn in are the palette's (`first_frame.py` reads them back from the pictures' colors).
    #[test]
    fn every_name_a_state_is_drawn_in_is_in_the_palette() {
        let names: Vec<&str> = PALETTE.iter().map(|(n, _)| *n).collect();
        for scheme in ["Light", "Dark", "NoPreference"] {
            for contrast in ["NoPreference", "More", "Unknown"] {
                let (top, bottom) = Heard { scheme, contrast }.bands();
                assert!(
                    names.contains(&top) && names.contains(&bottom),
                    "{top} {bottom}"
                );
            }
        }
        assert!(names.contains(&"default_scheme") && names.contains(&"default_contrast"));
    }
}
