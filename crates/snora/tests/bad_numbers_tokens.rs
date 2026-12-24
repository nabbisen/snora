//! **Bad numbers in `Tokens`** (0.71, coverage tranche 4 §A; the token inventory's rulings). `Tokens`' fields are public and an
//! application builds its own, so a NaN, an infinity, a negative or `f32::MAX` can reach any of them from a settings file. **None of
//! them may panic or hang a draw**, on either renderer. Snora converts a token in three places, and each is made safe there:
//!
//! * a color, in the one bridge (`snora_style::color::to_iced_color`): each channel is held to `0.0..=1.0`, and NaN is `0.0`;
//! * a text size or line height, in the twelve `snora_style::text` functions: one that is not a finite number above 0 is the default
//!   (16 px, 1.3 times the size), at any text scale;
//! * a length or an alpha, at each read, through the reading crate's private `sound` module: NaN is 0, a length is held to a million
//!   pixels, an alpha to `0.0..=1.0`.
//!
//! **What draws.** Sixteen drawn steps (the inventory's cover, which caught every one of the 315 (field, value) pairs that failed
//! on tiny-skia before the change, a chip for `radius.pill`, `snora::design::control`, and a radio group with an option that
//! cannot be chosen, the one reader of `palette.text_muted` since RFC-146), on the light preset, one bad field at a time, the rest of the tokens good. A step runs on a thread of
//! its own with a deadline, so that a hang is a failure and not a stalled suite (cosmic-text spins on a negative text size). The last
//! test holds the others to account: every field the tests set changes some frame of those steps, so that "it draws" never means "it
//! was never read".
//!
//! **Renderers.** All on tiny-skia, where iced's color conversion and geometry panic; the text test also on wgpu, where a size of 0
//! panics and a negative one hangs exactly as on tiny-skia. The others return at once on wgpu: wgpu draws every bad color and length
//! without panicking (the inventory's wgpu column), and the drawing there is slow.
#![cfg(all(feature = "widgets", feature = "design"))]
mod common;

use std::sync::mpsc;
use std::time::Duration;

use common::removal::Rig;
use common::subjects::designed;
use common::sweep::{Msg, Scene, State, apply_state, design_theme, leak, scenes};
use iced::Size;
use snora::LayoutDirection;
use snora::design::{Color, Tokens};

/// How a test sets one field of `Tokens` to a value.
type Setter = Box<dyn Fn(&mut Tokens, f32) + Send + Sync>;

/// One field of `Tokens`, by name, and how to set it.
struct Field {
    name: String,
    set: Setter,
}

macro_rules! field {
    ($v:ident, $name:expr, $($path:ident).+) => {
        $v.push(Field { name: $name.to_string(), set: Box::new(|t: &mut Tokens, x| t.$($path).+ = x) });
    };
}

/// The lengths: every spacing, every radius, the focus ring's width and offset, and the target's minimum.
fn lengths() -> Vec<Field> {
    let mut v = Vec::new();
    field!(v, "radius.sm", radius.sm);
    field!(v, "radius.md", radius.md);
    field!(v, "radius.lg", radius.lg);
    field!(v, "radius.pill", radius.pill);
    field!(v, "spacing.xs", spacing.xs);
    field!(v, "spacing.sm", spacing.sm);
    field!(v, "spacing.md", spacing.md);
    field!(v, "spacing.lg", spacing.lg);
    field!(v, "spacing.xl", spacing.xl);
    field!(v, "spacing.xxl", spacing.xxl);
    field!(v, "focus.ring_width", focus.ring_width);
    field!(v, "focus.ring_offset", focus.ring_offset);
    field!(v, "targets.min", targets.min);
    v
}

/// The alpha: the raised surface's shadow.
fn alphas() -> Vec<Field> {
    let mut v = Vec::new();
    field!(v, "elevation.shadow_alpha", elevation.shadow_alpha);
    v
}

/// The text: every role's size and line height.
fn text_roles() -> Vec<Field> {
    let mut v = Vec::new();
    macro_rules! role {
        ($r:ident) => {
            field!(
                v,
                concat!("typography.", stringify!($r), ".size"),
                typography.$r.size
            );
            field!(
                v,
                concat!("typography.", stringify!($r), ".line_height"),
                typography.$r.line_height
            );
        };
    }
    role!(body);
    role!(body_small);
    role!(label);
    role!(title);
    role!(heading);
    role!(display);
    v
}

/// The colors: each channel of every palette role (the focus ring's color is `palette.focus`, from 0.75), and of the deprecated
/// `focus.ring_color`, which is set here to show that a bad number in it still draws (it is not read: `NEVER_READ`).
// `ring_color` is deprecated since 0.75 (RFC-153) and removed in 0.78: this list names it so that a bad value in it is still tried.
#[allow(deprecated)]
fn color_channels() -> Vec<Field> {
    let mut v: Vec<Field> = Vec::new();
    macro_rules! color {
        ($($path:ident).+) => {
            let name = stringify!($($path).+).replace(' ', "");
            let get: fn(&mut Tokens) -> &mut Color = |t| &mut t.$($path).+;
            for (ch, set) in [
                ("r", (|c: &mut Color, x| c.r = x) as fn(&mut Color, f32)),
                ("g", |c, x| c.g = x),
                ("b", |c, x| c.b = x),
                ("a", |c, x| c.a = x),
            ] {
                v.push(Field { name: format!("{name}.{ch}"), set: Box::new(move |t: &mut Tokens, x| set(get(t), x)) });
            }
        };
    }
    color!(palette.background);
    color!(palette.surface);
    color!(palette.surface_raised);
    color!(palette.text_primary);
    color!(palette.text_secondary);
    color!(palette.text_muted);
    color!(palette.border);
    color!(palette.accent);
    color!(palette.accent_text);
    color!(palette.success);
    color!(palette.success_text);
    color!(palette.warning);
    color!(palette.warning_text);
    color!(palette.danger);
    color!(palette.danger_text);
    color!(palette.info);
    color!(palette.info_text);
    color!(palette.focus);
    color!(focus.ring_color);
    v
}

/// The bad values for a color channel, a length and an alpha: NaN, both infinities, a negative, and the largest `f32`. 0 is not
/// among them: it is a valid channel and a valid length, so drawing it would claim nothing.
const BAD: [(&str, f32); 5] = [
    ("NaN", f32::NAN),
    ("+inf", f32::INFINITY),
    ("-inf", f32::NEG_INFINITY),
    ("-1", -1.0),
    ("f32::MAX", f32::MAX),
];

/// The bad values for a text size or line height: the same, and 0, which is not a usable size (cosmic-text panics on it).
const TEXT_BAD: [(&str, f32); 6] = [
    ("NaN", f32::NAN),
    ("+inf", f32::INFINITY),
    ("-inf", f32::NEG_INFINITY),
    ("-1", -1.0),
    ("f32::MAX", f32::MAX),
    ("0", 0.0),
];

/// The fields no snora crate reads, so that no frame can show them: `no_snora_crate_reads_the_fields_no_frame_shows` holds that to
/// the source. (`palette.text_muted` left this list in 0.71: an unavailable radio option's label is drawn from it, RFC-146.
/// `palette.focus` left it in 0.75, RFC-153: the ring and the text input's focused edge are drawn from it, and `focus.ring_color`,
/// deprecated and not drawn, took its place.)
const NEVER_READ: [&str; 3] = ["spacing.xl", "spacing.xxl", "focus.ring_color"];

// ---- the drawn steps ---------------------------------------------------------------------------------------------------------------

#[derive(Clone, Copy)]
enum Step {
    /// A sweep scene, in a state (`None`: focused, as a focus task leaves it).
    Scene(&'static str, Option<State>),
    /// A design subject, focused.
    Subject(&'static str),
    /// Every text role, at its size and line height from the `snora_style::text` functions.
    TextRoles,
    /// `snora::design::control`, focused: the one design control no sweep scene or subject builds.
    DesignControl,
    /// `snora::design::radio_group` with one option that cannot be chosen, hovered: the one reader of `palette.text_muted`
    /// (the unavailable label, RFC-146), and the slash's marks.
    RadioUnavailable,
}

/// The inventory's cover, twelve steps that together failed on every one of the 315 failing pairs; a filter chip, the one reader
/// of `radius.pill`, which none of the twelve draws (`every_field_the_tests_set_changes_a_frame` found it); and
/// `snora::design::control`, whose reads of the ring and the target no other step makes; and a radio group with an option that
/// cannot be chosen, the one reader of `palette.text_muted`.
const STEPS: [Step; 16] = [
    Step::Scene("select, open", None),
    Step::TextRoles,
    Step::Scene("progress row", Some(State::Rest)),
    Step::Subject("design toast close"),
    Step::Scene("toast, success", Some(State::Rest)),
    Step::Scene("toast, warning", Some(State::Rest)),
    Step::Scene("toast, error", Some(State::Rest)),
    Step::Scene("sidebar, names in tooltips", Some(State::Hovered)),
    // The same rail at rest, with **every** bad value reaching it, spacing included: a rail with no room for its items is drawn, and
    // needs no control to be (RFC-159 R-3: the step above has its spacing finite, so that it has an item to hover).
    Step::Scene("sidebar, names in tooltips", Some(State::Rest)),
    Step::Scene("toggler, on", None),
    Step::Scene("slider", None),
    Step::Scene("notice, info", Some(State::Rest)),
    Step::Scene("breadcrumb", Some(State::Rest)),
    Step::Scene("filter chip, selected", Some(State::Rest)),
    Step::DesignControl,
    Step::RadioUnavailable,
];

fn label(step: Step) -> String {
    match step {
        Step::Scene(name, Some(State::Rest)) => format!("{name} at rest"),
        Step::Scene(name, Some(State::Hovered)) => format!("{name} hovered"),
        Step::Scene(name, Some(State::Pressed)) => format!("{name} pressed"),
        Step::Scene(name, None) => format!("{name} focused"),
        Step::Subject(name) => format!("{name} focused"),
        Step::TextRoles => "every text role".to_owned(),
        Step::DesignControl => "design::control focused".to_owned(),
        Step::RadioUnavailable => "radio group, an option unavailable, hovered".to_owned(),
    }
}

/// The scene on a fixed white page: the sweeps' own page reads `palette.surface` itself, and a bad surface must reach snora, not
/// the harness.
fn on_a_page(sc: &Scene, t: &'static Tokens) -> iced::Element<'static, Msg> {
    use iced::widget::container;
    let el = (sc.make)(t, LayoutDirection::Ltr);
    if sc.own_page {
        return el;
    }
    container(el)
        .padding(20)
        .width(iced::Length::Fill)
        .height(iced::Length::Fill)
        .style(|_| container::Style {
            background: Some(iced::Color::WHITE.into()),
            ..Default::default()
        })
        .into()
}

fn focus_first<M: Clone + 'static>(rig: &mut Rig<M>) {
    if !rig.targets().is_empty() {
        rig.focus_at(0);
        rig.redraw();
    }
}

/// The same tokens with the two spacings a side bar's gap and padding read (`md`, `lg`) put back to the light preset's.
fn with_finite_spacing(t: &'static Tokens) -> &'static Tokens {
    let sane = Tokens::light();
    let mut fixed = t.clone();
    fixed.spacing.md = sane.spacing.md;
    fixed.spacing.lg = sane.spacing.lg;
    Box::leak(Box::new(fixed))
}

/// Draws one step with these tokens, in the theme built from them, and returns the frame.
fn draw(step: Step, t: &'static Tokens) -> Vec<u8> {
    let theme = design_theme(t);
    let size = Size::new(800.0, 600.0);
    match step {
        Step::Scene(name, state) => {
            let all = scenes();
            let sc = all
                .iter()
                .find(|s| s.name == name)
                .unwrap_or_else(|| panic!("no sweep scene named {name:?}"));
            // **The side bar's own spacing is finite in the one scene that hovers a bar's item** (RFC-159 R-3, Unit 0's review). A rail
            // whose gap or padding is infinite or `f32::MAX` has no room for its first item: it is laid out with no size, and a control
            // with no size is no target, so there is nothing in it to hover. Every other field of the bad tokens still reaches the
            // scene, and the rail at rest with all of them bad is drawn by the step after it (a step does not need a control
            // to be drawn, only to be hovered).
            let scene_tokens =
                if name == "sidebar, names in tooltips" && state == Some(State::Hovered) {
                    with_finite_spacing(t)
                } else {
                    t
                };
            let mut rig = Rig::sized(on_a_page(sc, scene_tokens), size);
            match state {
                Some(State::Rest) => {}
                Some(state) => {
                    let first = rig
                        .targets()
                        .first()
                        .map(|x| x.bounds)
                        .expect("the scene has a control to hover or press");
                    apply_state(&mut rig, first, state);
                }
                None => focus_first(&mut rig),
            }
            rig.frame_scaled(&theme, 1.0)
        }
        Step::Subject(name) => {
            let all = designed(t);
            let subject = all
                .iter()
                .find(|s| s.name == name)
                .unwrap_or_else(|| panic!("no design subject named {name:?}"));
            let mut rig = Rig::sized(subject.element(), size);
            focus_first(&mut rig);
            rig.frame_scaled(&theme, 1.0)
        }
        Step::TextRoles => {
            use iced::widget::{column, text};
            use snora::design::style::text as tx;
            let el: iced::Element<'static, ()> = column![
                text("body")
                    .size(tx::body_size(t))
                    .line_height(tx::body_line_height(t)),
                text("body_small")
                    .size(tx::body_small_size(t))
                    .line_height(tx::body_small_line_height(t)),
                text("label")
                    .size(tx::label_size(t))
                    .line_height(tx::label_line_height(t)),
                text("title")
                    .size(tx::title_size(t))
                    .line_height(tx::title_line_height(t)),
                text("heading")
                    .size(tx::heading_size(t))
                    .line_height(tx::heading_line_height(t)),
                text("display")
                    .size(tx::display_size(t))
                    .line_height(tx::display_line_height(t)),
            ]
            .into();
            Rig::sized(el, size).frame_scaled(&theme, 1.0)
        }
        Step::DesignControl => {
            use iced::widget::{container, text};
            let el: iced::Element<'static, ()> = container(
                snora::design::control(t, text("Open"), snora::LayoutDirection::Ltr).on_press(()),
            )
            .padding(20)
            .into();
            let mut rig = Rig::sized(el, size);
            focus_first(&mut rig);
            rig.frame_scaled(&theme, 1.0)
        }
        Step::RadioUnavailable => {
            use iced::widget::container;
            let el: iced::Element<'static, ()> = container(
                snora::design::radio_group(
                    t,
                    ["Auto", "By meaning"],
                    Some(&"Auto"),
                    |_| (),
                    LayoutDirection::Ltr,
                )
                .disabled_options(["By meaning"]),
            )
            .padding(20)
            .into();
            let mut rig = Rig::sized(el, size);
            // Hovered, so that the label is read against the tint too.
            if let Some(first) = rig.targets().first().map(|x| x.bounds) {
                rig.point_at(Some(first.center()));
                rig.redraw();
            }
            rig.frame_scaled(&theme, 1.0)
        }
    }
}

/// How long one step may take, in **running** time, before it counts as a hang (`common/deadline.rs`: a pause of the whole process,
/// by the heat guard or a CI runner, is not counted). A step takes well under a second; cosmic-text's spin on a negative size never
/// ends.
const DEADLINE: Duration = Duration::from_secs(30);

/// Draws `step` on a thread of its own. `Err` names what went wrong: a panic (with its message) or a missed deadline. **After a
/// hang the spinning thread is left behind and holds the text system's lock**, so the caller stops at the first hang.
fn draw_within_deadline(step: Step, t: &'static Tokens) -> Result<Vec<u8>, String> {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let drawn = std::panic::catch_unwind(|| draw(step, t)).map_err(|payload| {
            payload
                .downcast_ref::<&str>()
                .map(|s| (*s).to_owned())
                .or_else(|| payload.downcast_ref::<String>().cloned())
                .unwrap_or_default()
        });
        let _ = tx.send(drawn);
    });
    match common::deadline::recv_running(&rx, DEADLINE) {
        Ok(Ok(frame)) => Ok(frame),
        Ok(Err(message)) => Err(format!(
            "panicked: {}",
            message.lines().next().unwrap_or("")
        )),
        Err(_) => Err(format!(
            "hung: no frame, {}",
            common::deadline::timed_out(DEADLINE)
        )),
    }
}

/// Sets each field to each bad value, one at a time, and draws every step. Returns what failed, one line each; stops at the first
/// hang (see [`draw_within_deadline`]).
fn failures(fields: &[Field], values: &[(&str, f32)]) -> Vec<String> {
    let mut failed = Vec::new();
    for field in fields {
        for &(value_name, value) in values {
            let mut t = Tokens::light();
            (field.set)(&mut t, value);
            let t: &'static Tokens = leak(t);
            for step in STEPS {
                if let Err(what) = draw_within_deadline(step, t) {
                    let hung = what.starts_with("hung");
                    failed.push(format!(
                        "{} = {value_name}: {} {what}",
                        field.name,
                        label(step)
                    ));
                    if hung {
                        failed.push("(stopped at the first hang: the thread left spinning holds the text system)".to_owned());
                        return failed;
                    }
                }
            }
        }
    }
    failed
}

fn assert_none(what: &str, failed: &[String]) {
    assert!(
        failed.is_empty(),
        "{what}: {} of the draws failed (a draw panicked, or made no frame within its limit of running time; after a hang the \
         thread left behind holds the text system, so no draw after it is tried: the first line is the one to read):\n{}",
        failed.len(),
        failed
            .iter()
            .take(30)
            .cloned()
            .collect::<Vec<_>>()
            .join("\n")
    );
}

fn on_wgpu() -> bool {
    std::env::var("ICED_TEST_BACKEND").is_ok_and(|b| b == "wgpu")
}

// ---- the tests ---------------------------------------------------------------------------------------------------------------------

/// Every channel of every color in `Tokens` (the seventeen palette roles and the focus ring), set to each bad value, draws. Before
/// the change, tiny-skia panicked converting the color (`engine.rs:652`), and a debug build first at iced's own assertion.
#[test]
fn every_color_channel_that_is_not_a_color_draws() {
    if on_wgpu() {
        return;
    }
    assert_none("a bad color channel", &failures(&color_channels(), &BAD));
}

/// The color bridge hands iced a color it can draw: every channel in `0.0..=1.0`, and NaN as 0. Before the change it handed the
/// channels on unchanged, and `iced::Color::from_rgba` asserts the range in a debug build.
#[test]
fn the_color_bridge_hands_iced_a_color_in_range() {
    use snora::design::style::color::to_iced_color;
    let mut failed = Vec::new();
    for (name, value) in BAD {
        for c in [
            Color::rgba(value, 0.5, 0.5, 1.0),
            Color::rgba(0.5, value, 0.5, 1.0),
            Color::rgba(0.5, 0.5, value, 1.0),
            Color::rgba(0.5, 0.5, 0.5, value),
        ] {
            match std::panic::catch_unwind(|| to_iced_color(c)) {
                Ok(ic) => {
                    let channels = [ic.r, ic.g, ic.b, ic.a];
                    if !channels.iter().all(|v| (0.0..=1.0).contains(v)) {
                        failed.push(format!("{name}: {c:?} became {channels:?}"));
                    }
                    if value.is_nan() && !channels.contains(&0.0) {
                        failed.push(format!(
                            "{name}: {c:?} became {channels:?}, with no channel at 0"
                        ));
                    }
                }
                Err(_) => failed.push(format!("{name}: {c:?} panicked")),
            }
        }
    }
    assert_none("the color bridge", &failed);
}

/// Every length in `Tokens` (spacing, radius, the focus ring's width and offset, the target's minimum), set to each bad value,
/// draws. Before the change a NaN spacing or a NaN, infinite or huge ring offset panicked in tiny-skia's geometry.
#[test]
fn every_length_that_is_not_a_length_draws() {
    if on_wgpu() {
        return;
    }
    assert_none("a bad length", &failures(&lengths(), &BAD));
}

/// The shadow's alpha, set to each bad value, draws. Before the change an infinite or huge alpha panicked converting the shadow's
/// color on tiny-skia.
#[test]
fn a_shadow_alpha_that_is_not_an_alpha_draws() {
    if on_wgpu() {
        return;
    }
    assert_none("a bad shadow alpha", &failures(&alphas(), &BAD));
}

/// Every text role's size and line height, set to each bad value, draws, **on both renderers**. Before the change a size of 0
/// panicked in cosmic-text, a negative one hung it, and a NaN, infinite or huge one panicked in tiny-skia's geometry.
#[test]
fn every_text_size_and_line_height_that_is_not_one_draws() {
    assert_none(
        "a bad text size or line height",
        &failures(&text_roles(), &TEXT_BAD),
    );
}

/// **The other tests are not vacuous:** a finite change to each field they set changes some frame of the steps they draw. The three
/// fields no snora crate reads are the exception, and `no_snora_crate_reads_the_fields_no_frame_shows` holds that.
#[test]
fn every_field_the_tests_set_changes_a_frame() {
    if on_wgpu() {
        return;
    }
    let good: &'static Tokens = leak(Tokens::light());
    let before: Vec<Vec<u8>> = STEPS.iter().map(|&s| draw(s, good)).collect();
    let mut unread = Vec::new();
    let fields: Vec<Field> = [lengths(), alphas(), text_roles(), color_channels()]
        .into_iter()
        .flatten()
        .collect();
    for field in &fields {
        if NEVER_READ.iter().any(|n| field.name.starts_with(n)) {
            continue;
        }
        // Small, large and in between, so that a floor (`targets.min` under a control's own height) or a cap does not hide a read.
        let changed = [0.37_f32, 3.0, 0.9, 60.0].into_iter().any(|value| {
            let mut t = Tokens::light();
            (field.set)(&mut t, value);
            if t == *good {
                return false;
            }
            let t: &'static Tokens = leak(t);
            STEPS.iter().zip(&before).any(|(&s, b)| draw(s, t) != *b)
        });
        if !changed {
            unread.push(field.name.clone());
        }
    }
    assert!(
        unread.is_empty(),
        "no drawn step reads these fields, so their 'draws' rows say nothing: {unread:?}"
    );
}

/// The two scans below read a crate's code, not its tests: a test that names a field in order to set it is not a read that draws.
/// **One rule for both, and for B2-002's guard in `snora_style::color`:** a file named `tests.rs` (or `*_tests.rs`) is skipped, and
/// a file is read only up to its first `#[cfg(test)]` (or `#[cfg(all(test, ..))]`) line, where its test module starts. A test module
/// placed above code would hide that code from both scans; snora puts its test modules last.
fn is_test_file(name: &str) -> bool {
    name == "tests.rs" || name.ends_with("_tests.rs")
}

/// Where a file's test module starts (see [`is_test_file`]).
fn starts_test_code(line: &str) -> bool {
    let line = line.trim_start();
    line.starts_with("#[cfg(test)]") || line.starts_with("#[cfg(all(test")
}

/// The three fields no frame shows are read by no snora crate, so that "no frame shows them" is not a gap in the steps. Code only:
/// a test module that names one of them to set it is not a read (see [`is_test_file`]).
#[test]
fn no_snora_crate_reads_the_fields_no_frame_shows() {
    let crates = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut reads = Vec::new();
    let mut files = 0;
    for krate in [
        "snora",
        "snora-style",
        "snora-widgets",
        "snora-interaction",
        "snora-core",
    ] {
        let mut dirs = vec![crates.join(krate).join("src")];
        while let Some(dir) = dirs.pop() {
            for entry in std::fs::read_dir(&dir).expect("a source directory") {
                let path = entry.expect("an entry").path();
                if path.is_dir() {
                    dirs.push(path);
                } else if path.extension().is_some_and(|e| e == "rs")
                    && !is_test_file(path.file_name().and_then(|n| n.to_str()).unwrap_or(""))
                {
                    files += 1;
                    let source = std::fs::read_to_string(&path).expect("a source file");
                    for (n, line) in source.lines().enumerate() {
                        if starts_test_code(line) {
                            break;
                        }
                        let code = line.split("//").next().unwrap_or("");
                        for needle in [".spacing.xl", ".spacing.xxl", "focus.ring_color"] {
                            let hit = code.match_indices(needle).any(|(at, _)| {
                                // `.spacing.xl` must not match `.spacing.xl` inside `.spacing.xxl`'s neighbour: the next character
                                // ends the name.
                                !code[at + needle.len()..]
                                    .starts_with(|c: char| c.is_alphanumeric() || c == '_')
                            });
                            if hit {
                                reads.push(format!(
                                    "{}:{}: {}",
                                    path.display(),
                                    n + 1,
                                    line.trim()
                                ));
                            }
                        }
                    }
                }
            }
        }
    }
    // 90 code files at 0.71 (the five crates' `src`, test files left out); before test files were skipped it was over 100.
    assert!(
        files > 80,
        "only {files} source files read: the walk stopped"
    );
    assert!(
        reads.is_empty(),
        "a snora crate now reads a field no drawn step shows; add a step that draws it, and take it out of NEVER_READ:\n{}",
        reads.join("\n")
    );
}

/// The steps are cheap enough to run per (field, value) pair: printed, so that a slow renderer is seen.
///
/// **Held: a step draws within a tenth of the deadline, in running time** (RFC-155 A-4: the time is the helper's counted time, so
/// that a pause of the whole process, the heat guard's or a runner's, is not a slow renderer; the step is drawn on a thread and
/// waited for through `common/deadline.rs`). **Not held:** that a step is cheap in wall time on a machine that is itself slow (a
/// starved slice counts at most twice its length, so it is judged late, not early).
#[test]
fn a_step_is_drawn_well_inside_the_deadline() {
    let t: &'static Tokens = leak(Tokens::light());
    for step in STEPS {
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let _ = tx.send(draw(step, t));
        });
        let mut running = common::deadline::Deadline::new(DEADLINE / 10);
        let got = running.recv(&rx);
        let took = running.running();
        println!("{:>8.1} ms  {}", took.as_secs_f64() * 1000.0, label(step));
        match got {
            Ok(_) => {}
            Err(mpsc::RecvTimeoutError::Timeout) => panic!(
                "{} took more than a tenth of the deadline: {}",
                label(step),
                common::deadline::timed_out(DEADLINE / 10)
            ),
            Err(e) => panic!("{} drew no frame: {e}", label(step)),
        }
    }
}

/// **Every read of a `Tokens` length or alpha goes through its crate's guard, and every read of a text size or line height through
/// `snora_style::text`**, so that the change is safe by construction and not only where a drawn step happens to reach: a new read
/// added without the guard fails here. Read from the source of the three crates that read `Tokens` (outside their tests; doc
/// examples are comments and are not read).
#[test]
fn every_token_number_is_read_through_its_guard() {
    const LENGTHS: [&str; 12] = [
        ".spacing.xs",
        ".spacing.sm",
        ".spacing.md",
        ".spacing.lg",
        ".spacing.xl",
        ".spacing.xxl",
        ".radius.sm",
        ".radius.md",
        ".radius.lg",
        ".radius.pill",
        ".focus.ring_width",
        ".focus.ring_offset",
    ];
    let crates = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let (mut unguarded, mut guarded, mut files) = (Vec::new(), 0, 0);
    for krate in ["snora", "snora-style", "snora-widgets"] {
        let mut dirs = vec![crates.join(krate).join("src")];
        while let Some(dir) = dirs.pop() {
            for entry in std::fs::read_dir(&dir).expect("a source directory") {
                let path = entry.expect("an entry").path();
                if path.is_dir() {
                    dirs.push(path);
                    continue;
                }
                let name = path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("")
                    .to_owned();
                if !name.ends_with(".rs") || is_test_file(&name) || name.ends_with("_register.rs") {
                    continue;
                }
                files += 1;
                let text_rs = krate == "snora-style" && name == "text.rs";
                let source = std::fs::read_to_string(&path).expect("a source file");
                for (n, line) in source.lines().enumerate() {
                    if starts_test_code(line) {
                        break;
                    }
                    let code = line.split("//").next().unwrap_or("");
                    let mut needles: Vec<(&str, &str)> =
                        LENGTHS.iter().map(|l| (*l, "sound::length(")).collect();
                    needles.push((".targets.min", "sound::length("));
                    needles.push((".elevation.shadow_alpha", "sound::alpha("));
                    for (needle, guard) in needles {
                        for (at, _) in code.match_indices(needle) {
                            if code[at + needle.len()..]
                                .starts_with(|c: char| c.is_alphanumeric() || c == '_')
                            {
                                continue; // `.spacing.xl` inside `.spacing.xxl`
                            }
                            // The receiver (`tokens`, `t`, `self.tokens`) and what comes before it.
                            let before = code[..at].trim_end_matches(|c: char| {
                                c.is_alphanumeric() || c == '_' || c == '.'
                            });
                            if before.ends_with(guard) {
                                guarded += 1;
                            } else {
                                unguarded.push(format!(
                                    "{}:{}: {}",
                                    path.display(),
                                    n + 1,
                                    line.trim()
                                ));
                            }
                        }
                    }
                    if !text_rs {
                        for (at, _) in code.match_indices(".typography.") {
                            let rest = &code[at + ".typography.".len()..];
                            let field = rest
                                .split(|c: char| !(c.is_alphanumeric() || c == '_' || c == '.'))
                                .next()
                                .unwrap_or("");
                            if field.ends_with(".size") || field.ends_with(".line_height") {
                                unguarded.push(format!(
                                    "{}:{}: {}",
                                    path.display(),
                                    n + 1,
                                    line.trim()
                                ));
                            }
                        }
                    }
                }
            }
        }
    }
    assert!(
        files > 40,
        "only {files} source files read: the walk stopped"
    );
    assert!(
        guarded > 70,
        "only {guarded} guarded reads found: the needles no longer match the reads"
    );
    assert!(
        unguarded.is_empty(),
        "a `Tokens` number is read without its guard (`crate::sound::length`/`alpha`, or `snora_style::text::*`):\n{}",
        unguarded.join("\n")
    );
}
