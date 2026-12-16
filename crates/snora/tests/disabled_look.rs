//! **A disabled form control can be read** (RFC-150, Unit 1): the five form controls (checkbox, toggle, radio group, select,
//! slider) drawn while they cannot be used. The rule the book states: **filled means on, empty means off, the slash means
//! unavailable.** Five claims, each a test; the marks' own shape is `lucide_marks_in_the_starting_state.rs` and
//! `marks_need_no_system_font.rs`, the contrast floors are the sweeps (`nontext_sweep.rs`, `text_sweep.rs`), and the
//! behaviour of the state (no key, no click, no Tab stop) is `form_controls.rs`.
//!
//! 1. **The value is drawn** (`the_value_is_drawn_by_behaviour_in_a_disabled_control`): a disabled control that is on and one
//!    that is off differ by 3:1 or more, read by behaviour, in grey: the largest contrast between the two frames at any one pixel
//!    of the control, on frames at scale 1 turned to grey (Rec. 709 luma). A control whose state shows only in its accent fails
//!    here, since a disabled control has no accent.
//! 2. **No accent: the marks are the outline color** (`a_disabled_form_control_has_no_accent_its_marks_are_the_outline_color`):
//!    what a disabled checkbox, toggle, radio option and slider fill is filled in the preset's outline color
//!    (`palette.text_secondary`), not the accent, and not that color faded.
//! 3. **The slash never covers the value** (`the_slash_is_cut_out_of_a_fill_and_never_crosses_the_value`): a chosen radio's disc
//!    and a ticked box are filled everywhere but under the slash, which is cut out of the fill in the page's color; a toggle's
//!    knob is whole, and the slash is in the end the knob is not at.
//! 4. **Nothing moves** (`nothing_moves_when_a_form_control_is_disabled`): each label's box, and what is laid out beside and
//!    below, is the same enabled and disabled, in a window narrow enough to wrap a five-option horizontal group and with a
//!    slider that fills its width.
//! 5. **The pointer** (`over_a_disabled_form_control_the_pointer_is_not_allowed`): `NotAllowed` over each, the pointer it
//!    always was over what is enabled and `None` off the control, and nothing else changes (a click publishes nothing, the
//!    control is no Tab stop).
//!
//! **Where a control is, and where its marks are:** a control with no label, below the text `anchor`, so the rectangle under that
//! text holds the control and nothing else; then its tight ink box is read from the frame at scale 2, and a point is a fraction
//! of that box. No pixel is read from where the code puts a mark. The expected values (3:1, "cut out is the page", the
//! fractions) are written here.
//!
//! Every preset this target runs, and iced's Light and Dark for the engine path, at 100 % and 200 % text. The renderer follows
//! `ICED_TEST_BACKEND`; a wgpu run must use `--test-threads=1`.
#![cfg(all(feature = "widgets", feature = "design"))]
mod common;

use common::marks::{Ink, SOLID};
use common::removal::Rig;
use common::{color_of, contrast_ratio};
use iced::widget::{column, row, text};
use iced::{Color, Element, Length, Point, Rectangle, Size, Theme, mouse};
use snora::LayoutDirection::{self, Ltr, Rtl};
use snora::design::{TextScale, Tokens};

#[derive(Debug, Clone, PartialEq)]
enum Msg {
    Go,
    Pick(&'static str),
}

#[derive(Clone)]
enum Paint {
    Design(&'static Tokens),
    Engine(Theme),
}

#[derive(Clone)]
struct Subject {
    name: String,
    paint: Paint,
    big: bool,
}

/// Every preset this target draws, then the engine path in iced's Light and Dark; at 100 % text, or at 200 %.
fn subjects(big: bool) -> Vec<Subject> {
    let mut v: Vec<Subject> = common::par::presets()
        .into_iter()
        .map(|(name, t)| {
            let t = if big {
                t.with_text_scale(TextScale::Percent200)
            } else {
                t
            };
            Subject {
                name: name.to_owned(),
                paint: Paint::Design(Box::leak(Box::new(t))),
                big,
            }
        })
        .collect();
    for (name, theme) in [("engine Light", Theme::Light), ("engine Dark", Theme::Dark)] {
        v.push(Subject {
            name: name.to_owned(),
            paint: Paint::Engine(theme),
            big,
        });
    }
    v
}

impl Subject {
    fn theme(&self) -> Theme {
        match &self.paint {
            Paint::Design(t) => snora::design::theme(t),
            Paint::Engine(t) => t.clone(),
        }
    }

    /// The host's text size: 32 px stands for 200 % on the engine path.
    fn host(&self) -> f32 {
        if self.big { 32.0 } else { 16.0 }
    }

    /// 1 at 100 % text, 2 at 200 %: what a window and a fixed width are scaled by.
    fn k(&self) -> f32 {
        if self.big { 2.0 } else { 1.0 }
    }

    fn label(&self) -> String {
        format!("{} {}", self.name, if self.big { "200%" } else { "100%" })
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    Checkbox,
    Toggle,
    Radio,
    Select,
    Slider,
}

const FIVE: [Kind; 5] = [
    Kind::Checkbox,
    Kind::Toggle,
    Kind::Radio,
    Kind::Select,
    Kind::Slider,
];

/// What a control is asked to be: `on` (ticked, on, the chosen option, a slider at 80 rather than 20), `usable`, and a label.
#[derive(Clone, Copy)]
struct Want {
    kind: Kind,
    on: bool,
    usable: bool,
    dir: LayoutDirection,
    label: Option<&'static str>,
    /// A slider's width.
    width: Length,
}

impl Want {
    fn new(kind: Kind, on: bool, usable: bool) -> Self {
        Want {
            kind,
            on,
            usable,
            dir: Ltr,
            label: None,
            width: Length::Fixed(100.0),
        }
    }
}

fn control(s: &Subject, w: Want) -> Element<'static, Msg> {
    let go = |_: bool| Msg::Go;
    match (w.kind, &s.paint) {
        (Kind::Checkbox, paint) => {
            let mut c = match paint {
                Paint::Design(t) => snora::design::checkbox(t, w.on, w.dir),
                Paint::Engine(_) => snora::checkbox(w.on, w.dir),
            };
            if let Some(l) = w.label {
                c = c.label(l);
            }
            if w.usable {
                c = c.on_toggle(go);
            }
            c.into()
        }
        (Kind::Toggle, paint) => {
            let mut c = match paint {
                Paint::Design(t) => snora::design::toggler(t, w.on, w.dir),
                Paint::Engine(_) => snora::toggler(w.on, w.dir),
            };
            if let Some(l) = w.label {
                c = c.label(l);
            }
            if w.usable {
                c = c.on_toggle(go);
            }
            c.into()
        }
        (Kind::Radio, paint) => {
            // One option, with a blank label when there is none asked for, so that the frame holds the mark and nothing else.
            let option = w.label.unwrap_or(" ");
            let selected = w.on.then_some(&option);
            match paint {
                Paint::Design(t) => {
                    snora::design::radio_group(t, [option], selected, Msg::Pick, w.dir)
                        .disabled(!w.usable)
                        .into()
                }
                Paint::Engine(_) => snora::radio_group([option], selected, Msg::Pick, w.dir)
                    .disabled(!w.usable)
                    .into(),
            }
        }
        (Kind::Select, paint) => {
            let options = ["Apple", "Banana"];
            let c = match paint {
                Paint::Design(t) => {
                    snora::design::select(t, options, Some(&"Apple"), Msg::Pick, w.dir)
                }
                Paint::Engine(_) => snora::select(options, Some(&"Apple"), Msg::Pick, w.dir),
            };
            if w.usable {
                c.on_open_change(|_| Msg::Go).into()
            } else {
                c.into()
            }
        }
        (Kind::Slider, paint) => {
            let value = if w.on { 80.0 } else { 20.0 };
            match paint {
                Paint::Design(t) => {
                    snora::design::slider(t, 0.0..=100.0, value, |_| Msg::Go, w.dir)
                        .width(w.width)
                        .disabled(!w.usable)
                        .into()
                }
                Paint::Engine(_) => snora::slider(0.0..=100.0, value, |_| Msg::Go, w.dir)
                    .width(w.width)
                    .disabled(!w.usable)
                    .into(),
            }
        }
    }
}

const ANCHOR: &str = "anchor";

/// The control under the text `anchor`, and nothing else.
fn alone(s: &Subject, w: Want) -> Rig<Msg> {
    let k = s.k();
    let w = Want {
        width: Length::Fixed(100.0 * k),
        ..w
    };
    let root: Element<'static, Msg> = column![text(ANCHOR), control(s, w)].into();
    Rig::sized_hosted(root, Size::new(260.0 * k, 120.0 * k), s.host())
}

/// The rectangle under the anchor: 200 x 60 logical px at 100 %, the control's place.
fn under(rig: &mut Rig<Msg>, s: &Subject) -> Rectangle {
    let anchor = rig
        .text_runs()
        .into_iter()
        .find(|(t, _)| t == ANCHOR)
        .expect("the anchor text is drawn")
        .1;
    Rectangle {
        x: anchor.x,
        y: anchor.y + anchor.height,
        width: 200.0 * s.k(),
        height: 60.0 * s.k(),
    }
}

fn size_of(s: &Subject) -> Size {
    Size::new(260.0 * s.k(), 120.0 * s.k())
}

/// A frame as RGBA at `scale`.
fn frame(rig: &mut Rig<Msg>, s: &Subject, scale: f32) -> Vec<u8> {
    rig.frame_scaled(&s.theme(), scale)
}

fn grey(p: [u8; 4]) -> Color {
    // Rec. 709 luma of the sRGB values: what a monochrome display or a grey-scale filter shows.
    let y = (0.2126 * f32::from(p[0]) + 0.7152 * f32::from(p[1]) + 0.0722 * f32::from(p[2])).round()
        as u8;
    color_of([y, y, y, 255])
}

fn px(frame: &[u8], stride: usize, x: usize, y: usize) -> [u8; 4] {
    let i = (y * stride + x) * 4;
    frame[i..i + 4].try_into().unwrap()
}

/// **The value is drawn, by behaviour** (RFC-150 R-2): a disabled control that is on and the same control off differ by at least
/// 3:1, in grey, at some pixel of the control. For each of the four controls that has a value to show (a select's value is its
/// text, which is at 4.5:1 in the sweeps): a checkbox ticked or empty, a toggle on or off, the radio option chosen or not, and
/// a slider at 80 or at 20. Frames at scale 1, turned to grey (Rec. 709); per pixel, the contrast between the two frames'
/// colors; the largest in the control's rectangle.
///
/// **Premise:** the same measure between the same controls **enabled** is at least 3:1 (so the rectangle is the control and the
/// measure reads a difference where there is one).
///
/// **What it would not catch:** the part that differs being small (one pixel is enough here; the sweeps hold a fill's
/// area), and a difference that is lost to blur or to a small screen (round 3's blurred reading was kept for the owner's
/// review, not held here).
#[test]
fn the_value_is_drawn_by_behaviour_in_a_disabled_control() {
    let mut failures = Vec::new();
    let mut read = 0;
    for big in [false, true] {
        for s in subjects(big) {
            for kind in [Kind::Checkbox, Kind::Toggle, Kind::Radio, Kind::Slider] {
                let largest = |usable: bool| -> f32 {
                    let mut on = alone(&s, Want::new(kind, true, usable));
                    let mut off = alone(&s, Want::new(kind, false, usable));
                    let r = under(&mut on, &s);
                    let size = size_of(&s);
                    let stride = size.width as usize;
                    let (a, b) = (frame(&mut on, &s, 1.0), frame(&mut off, &s, 1.0));
                    let mut best = 1.0_f32;
                    for y in r.y as usize..((r.y + r.height) as usize).min(size.height as usize) {
                        for x in r.x as usize..((r.x + r.width) as usize).min(stride) {
                            best = best.max(contrast_ratio(
                                grey(px(&a, stride, x, y)),
                                grey(px(&b, stride, x, y)),
                            ));
                        }
                    }
                    best
                };
                let enabled = largest(true);
                assert!(
                    enabled >= 3.0,
                    "{} {kind:?}: premise, the enabled on and off differ by {enabled:.2}:1, under 3:1: the measure does not read the control",
                    s.label()
                );
                let disabled = largest(false);
                read += 1;
                println!(
                    "{} {kind:?}: disabled on against off {disabled:.2}:1 (enabled {enabled:.2}:1)",
                    s.label()
                );
                if disabled < 3.0 {
                    failures.push(format!(
                        "{} {kind:?}: a disabled control that is on and one that is off differ by {disabled:.2}:1 in grey, under 3:1",
                        s.label()
                    ));
                }
            }
        }
    }
    assert!(read >= 2 * 4 * 4, "only {read} controls were read");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// The color at a fraction `(fx, fy)` of the ink box `b`, in a frame at scale 2.
fn at(frame: &[u8], stride: usize, b: &Ink, (fx, fy): (f32, f32)) -> Color {
    let x = b.x as f32 + fx * b.width as f32;
    let y = b.y as f32 + fy * b.height as f32;
    color_of(px(frame, stride, x as usize, y as usize))
}

fn dist(a: Color, b: Color) -> f32 {
    (a.r - b.r).abs() + (a.g - b.g).abs() + (a.b - b.b).abs()
}

/// A point is "the same color" within this distance, summed over three channels of 0..1: anti-aliasing is far under it, and
/// the page against a mark is far over it.
const SAME: f32 = 0.08;

/// Where, as fractions of the control's ink box: on the slash (top left to bottom right) and off it, on the other diagonal.
const ON_SLASH: [(f32, f32); 3] = [(0.4, 0.4), (0.5, 0.5), (0.6, 0.6)];
const OFF_SLASH: [(f32, f32); 2] = [(0.3, 0.7), (0.7, 0.3)];

fn read_box(rig: &mut Rig<Msg>, s: &Subject) -> (Vec<u8>, usize, Ink, Color) {
    let r = under(rig, s);
    let stride = (size_of(s).width * 2.0) as usize;
    let f = frame(rig, s, 2.0);
    let page = color_of(px(
        &f,
        stride,
        (r.x * 2.0) as usize + 1,
        (r.y * 2.0) as usize + 1,
    ));
    let ink = Ink::read(
        &f,
        stride,
        (
            (r.x * 2.0) as usize,
            (r.y * 2.0) as usize,
            (r.width * 2.0) as usize,
            (r.height * 2.0) as usize,
        ),
        SOLID,
    )
    .expect("the control draws something");
    (f, stride, ink, page)
}

/// **The knob of a toggle, read by its disc** (RFC-150 R-1: the slash never covers what shows the value). From the middle of the
/// knob's slot (the track's end, half the track's height in), the region of the knob's own color, found by flood fill inside the
/// track's ink box, must be a circle: bounds square within 2 px at scale 2; every pixel within the radius less 2 px of its middle
/// has that color; and no pixel at 2 or 3 px outside the radius has it. `Err` says which fails.
///
/// The knob's color is read from the frame: a knob that is on is the page's color on the fill, one that is off is the outline's on
/// the page (premise: it is the page's, or at 3:1 from it).
fn knob_is_a_whole_disc(
    f: &[u8],
    stride: usize,
    ink: &Ink,
    knob_left: bool,
    on: bool,
    page: Color,
) -> Result<(), String> {
    let (w, h) = (ink.width, ink.height);
    let (cx, cy) = (
        if knob_left {
            ink.x + h / 2
        } else {
            ink.x + w - h / 2
        },
        ink.y + h / 2,
    );
    let k = color_of(px(f, stride, cx, cy));
    if on && dist(k, page) > SAME {
        return Err(format!(
            "premise: the knob of a toggle that is on is not the page's color ({k:?})"
        ));
    }
    if !on && contrast_ratio(k, page) < 3.0 {
        return Err(format!(
            "premise: the knob of a toggle that is off is not 3:1 from the page ({k:?})"
        ));
    }
    let is_k = |x: usize, y: usize| dist(color_of(px(f, stride, x, y)), k) <= SAME;
    // Flood fill, 4-connected, inside the ink box.
    let (x0, y0, x1, y1) = (ink.x, ink.y, ink.x + w, ink.y + h);
    let mut seen = std::collections::HashSet::new();
    let mut stack = vec![(cx, cy)];
    let (mut lo, mut hi) = ((usize::MAX, usize::MAX), (0, 0));
    while let Some((x, y)) = stack.pop() {
        if x < x0 || x >= x1 || y < y0 || y >= y1 || !is_k(x, y) || !seen.insert((x, y)) {
            continue;
        }
        lo = (lo.0.min(x), lo.1.min(y));
        hi = (hi.0.max(x), hi.1.max(y));
        stack.extend([(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)]);
    }
    let (bw, bh) = (hi.0 - lo.0 + 1, hi.1 - lo.1 + 1);
    if bw.abs_diff(bh) > 2 {
        return Err(format!(
            "the knob's color is not a circle: {bw} x {bh} px, from its middle"
        ));
    }
    let (mx, my) = ((lo.0 + hi.0) as f32 / 2.0, (lo.1 + hi.1) as f32 / 2.0);
    let r = (bw + bh) as f32 / 4.0;
    for y in y0..y1 {
        for x in x0..x1 {
            let d = ((x as f32 - mx).powi(2) + (y as f32 - my).powi(2)).sqrt();
            if d <= r - 2.0 && !is_k(x, y) {
                return Err(format!(
                    "a pixel {d:.1} px from the knob's middle (radius {r:.1}) is not the knob's color: the disc is covered"
                ));
            }
            if (r + 2.0..=r + 3.0).contains(&d) && is_k(x, y) {
                return Err(format!(
                    "a pixel {d:.1} px from the knob's middle (radius {r:.1}) is the knob's color: something is joined to the disc"
                ));
            }
        }
    }
    Ok(())
}

/// **The slash never covers the value** (RFC-150 R-1, R-2). Read from the frame, at scale 2, as fractions of the control's ink
/// box:
///
/// - **a chosen radio option and a ticked box** (a fill): the points on the slash are the page's color (the slash is cut out
///   of the fill), and the points on the other diagonal are the fill, which is at least 3:1 against the page: the value is
///   there outside the slash, whole;
/// - **a toggle, on and off**, in both directions, **at 100 % and at 200 % text**: in the slot the knob is not in, the points on the
///   slash's diagonal differ from the points on the other diagonal (the slash is there: the premise); and **the knob is read by its
///   disc** (`knob_is_a_whole_disc`): from the middle of the knob's slot, the region of the knob's own color is a circle (its
///   bounds are square), **every pixel inside the disc, away from its anti-aliased edge, has the knob's color**, and **no pixel in
///   the ring just outside it has**. The slash is the knob's color too (the page's on a fill, the outline's on the page), so a slash that
///   touched the knob would join it: the region would stop being a circle, or the ring would hold the knob's color.
///
/// **What it would not catch:** the slider (its slash is on the thumb by design; the value is the thumb's place and the fill,
/// which `the_value_is_drawn_by_behaviour_in_a_disabled_control` holds), a slash that comes within the ring's width of the knob
/// without touching it (a slash 2 px from the knob is read as one that is 10 px from it), and the slash's width.
#[test]
fn the_slash_is_cut_out_of_a_fill_and_never_crosses_the_value() {
    let mut failures = Vec::new();
    let mut read = 0;
    for big in [false, true] {
        for s in subjects(big) {
            let mut fail = |what: String| failures.push(format!("{}: {what}", s.label()));
            // A fill: a ticked box, a chosen option.
            for kind in [Kind::Checkbox, Kind::Radio] {
                let mut rig = alone(&s, Want::new(kind, true, false));
                let (f, stride, ink, page) = read_box(&mut rig, &s);
                read += 1;
                for p in ON_SLASH {
                    let c = at(&f, stride, &ink, p);
                    if dist(c, page) > SAME {
                        fail(format!(
                            "{kind:?} chosen: the point {p:?} on the slash is not the page's color (a slash is cut out of the fill)"
                        ));
                    }
                }
                for p in OFF_SLASH {
                    let c = at(&f, stride, &ink, p);
                    let ratio = contrast_ratio(c, page);
                    if ratio < 3.0 {
                        fail(format!(
                            "{kind:?} chosen: the point {p:?} off the slash is {ratio:.2}:1 on the page, not a fill"
                        ));
                    }
                }
            }
            // A toggle's slot with the knob in it, and the one without.
            for dir in [Ltr, Rtl] {
                for on in [false, true] {
                    let mut rig = alone(
                        &s,
                        Want {
                            dir,
                            ..Want::new(Kind::Toggle, on, false)
                        },
                    );
                    let (f, stride, ink, page) = read_box(&mut rig, &s);
                    read += 1;
                    // The knob is at the start when off and at the end when on; the start is on the left in LTR.
                    let knob_left = (dir == Ltr) != on;
                    let (w, h) = (ink.width as f32, ink.height as f32);
                    for (left, has_knob) in [(true, knob_left), (false, !knob_left)] {
                        let centre = (
                            ink.x as f32 + w * if left { 0.25 } else { 0.75 },
                            ink.y as f32 + h / 2.0,
                        );
                        // Towards the other slot: to the right of the left slot, to the left of the right one.
                        let sign = if left { 1.0 } else { -1.0 };
                        let sample = |dx: f32, dy: f32| {
                            color_of(px(
                                &f,
                                stride,
                                (centre.0 + sign * dx * h) as usize,
                                (centre.1 + dy * h) as usize,
                            ))
                        };
                        // The slash runs top left to bottom right: down to the right, so on the left slot's inner (right)
                        // side its diagonal is below the middle, and on the right slot's inner (left) side above it.
                        let differs =
                            |d: f32| dist(sample(d, d * sign), sample(d, -d * sign)) > SAME;
                        let which = format!("toggle {dir:?} {}", if on { "on" } else { "off" });
                        // The slash is in the slot the knob is not in (the premise of the next), 0.2 of the track's height
                        // from the slot's middle along each axis, at every size.
                        if !has_knob && !differs(0.2) {
                            fail(format!(
                                "{which}: no slash in the slot the knob is not in (premise)"
                            ));
                        }
                        // A further premise, read at 100 % text only: the slash reaches 0.3 of the height from its slot's middle
                        // along each axis (the 0.2 one above is read at every size).
                        if !big && !has_knob && !differs(0.3) {
                            fail(format!(
                                "{which}: the slash does not reach 0.3 of the height from its slot's middle (premise)"
                            ));
                        }
                    }
                    // The knob, read by its disc: it is whole, at every size.
                    if let Err(why) = knob_is_a_whole_disc(&f, stride, &ink, knob_left, on, page) {
                        fail(format!(
                            "toggle {dir:?} {}: {why}",
                            if on { "on" } else { "off" }
                        ));
                    }
                }
            }
        }
    }
    assert!(read >= 2 * 8 * (2 + 4), "only {read} controls were read");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// The scene every layout is read in: the control, labelled, with text above, beside and below it.
fn around(s: &Subject, w: Want, window: Size) -> Rig<Msg> {
    let label = match w.kind {
        Kind::Checkbox | Kind::Toggle | Kind::Radio => Some("Label"),
        Kind::Select | Kind::Slider => None,
    };
    let w = Want { label, ..w };
    let root: Element<'static, Msg> = column![
        text("above"),
        row![control(s, w), text("beside")]
            .spacing(12)
            .align_y(iced::Alignment::Center),
        text("below"),
    ]
    .spacing(8)
    .into();
    Rig::sized_hosted(root, window, s.host())
}

/// The text in the scene: the texts it was given. A mark snora draws announces itself in the tree as text ("/" for the slash, and
/// the character a tick and a chevron replaced), which a disabled control has one more of; it is not text laid out.
fn runs(rig: &mut Rig<Msg>) -> Vec<(String, Rectangle)> {
    rig.text_runs()
        .into_iter()
        .filter(|(t, _)| t.chars().count() > 1)
        .collect()
}

const WRAP_OPTIONS: [&str; 5] = ["Small", "Medium", "Large", "Extra large", "Huge"];

/// **Nothing moves when a form control is disabled** (RFC-150 R-3): every text run in the scene (the control's label, the text
/// above, beside and below it) has the same box enabled and disabled, for each of the five controls, on every path, in both
/// directions, at 100 % and 200 % text. **The two layouts that move first:** a horizontal group of five options in a window of 300
/// px (at 100 %), which wraps, enabled, disabled, and with one option unavailable; and a slider that fills its width, with text
/// beside it.
///
/// **What it would not catch:** a mark drawn outside its place without moving what the layout holds (the marks' own tests read
/// where a mark is), and a layout that moves by under a pixel (the boxes are compared exactly, so it would).
#[test]
fn nothing_moves_when_a_form_control_is_disabled() {
    let mut failures = Vec::new();
    let mut read = 0;
    for big in [false, true] {
        for s in subjects(big) {
            let window = Size::new(420.0 * s.k(), 220.0 * s.k());
            for kind in FIVE {
                for dir in [Ltr, Rtl] {
                    for on in [false, true] {
                        let want = Want {
                            dir,
                            width: Length::Fill,
                            ..Want::new(kind, on, true)
                        };
                        let enabled = runs(&mut around(&s, want, window));
                        let disabled = runs(&mut around(
                            &s,
                            Want {
                                usable: false,
                                ..want
                            },
                            window,
                        ));
                        read += 1;
                        if enabled != disabled {
                            failures.push(format!(
                                "{} {kind:?} {dir:?} {}: the text moved when disabled, {enabled:?} to {disabled:?}",
                                s.label(),
                                if on { "on" } else { "off" }
                            ));
                        }
                    }
                }
            }
            // The five options that wrap.
            let group = |disabled: bool, unavailable: &'static [&'static str]| -> Rig<Msg> {
                let window = Size::new(300.0 * s.k(), 200.0 * s.k());
                let selected = Some(&"Medium");
                let g: Element<'static, Msg> = match &s.paint {
                    Paint::Design(t) => {
                        snora::design::radio_group(t, WRAP_OPTIONS, selected, Msg::Pick, Ltr)
                            .horizontal(true)
                            .disabled(disabled)
                            .disabled_options(unavailable.iter().copied())
                            .into()
                    }
                    Paint::Engine(_) => snora::radio_group(WRAP_OPTIONS, selected, Msg::Pick, Ltr)
                        .horizontal(true)
                        .disabled(disabled)
                        .disabled_options(unavailable.iter().copied())
                        .into(),
                };
                Rig::sized_hosted(
                    column![text("above"), g, text("below")].into(),
                    window,
                    s.host(),
                )
            };
            let rest = runs(&mut group(false, &[]));
            let wrapped = rest
                .iter()
                .map(|(_, r)| r.y as i32)
                .collect::<std::collections::BTreeSet<_>>();
            assert!(
                wrapped.len() > 3,
                "{}: premise, five options in a window of 300 px wrap onto more than one line (rows at {wrapped:?})",
                s.label()
            );
            for (case, got) in [
                ("disabled", runs(&mut group(true, &[]))),
                ("one unavailable", runs(&mut group(false, &["Large"]))),
            ] {
                read += 1;
                if got != rest {
                    failures.push(format!(
                        "{} five options wrapping, {case}: the text moved, {rest:?} to {got:?}",
                        s.label()
                    ));
                }
            }
        }
    }
    assert!(read >= 2 * 8 * (5 * 4 + 2), "only {read} scenes were read");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

fn centre(r: Rectangle) -> Point {
    Point::new(r.x + r.width / 2.0, r.y + r.height / 2.0)
}

/// **Over a disabled form control the pointer is `NotAllowed`** (RFC-150 R-9), over each of the five, on both paths: over its
/// label (or the slider's bar, or the select's text) `NotAllowed`, and **nothing else changes**: a click publishes nothing, and
/// the control is not a Tab stop. **Premise:** over the same control enabled the pointer is not `NotAllowed`, and off the
/// disabled control (the far corner of the window) it is `None`.
///
/// **And only these five:** a disabled `snora::control` still shows `None`.
///
/// **What it would not catch:** the pointer over a disabled control's padding, outside its label (a point at the label's centre is
/// read).
#[test]
fn over_a_disabled_form_control_the_pointer_is_not_allowed() {
    let mut failures = Vec::new();
    for s in [
        Subject {
            name: "light".into(),
            paint: Paint::Design(Box::leak(Box::new(Tokens::light()))),
            big: false,
        },
        Subject {
            name: "engine Light".into(),
            paint: Paint::Engine(Theme::Light),
            big: false,
        },
    ] {
        for kind in FIVE {
            let want = |usable: bool| Want {
                label: match kind {
                    Kind::Checkbox | Kind::Toggle => Some("Label"),
                    Kind::Radio => Some("Label"),
                    _ => None,
                },
                ..Want::new(kind, true, usable)
            };
            // The control's point: its label's centre, a select's text, or the middle of a slider's bar.
            let scene = |usable: bool| -> (Rig<Msg>, Point) {
                let root: Element<'static, Msg> =
                    column![text(ANCHOR), control(&s, want(usable))].into();
                let mut rig = Rig::sized_hosted(root, Size::new(300.0, 120.0), 16.0);
                let runs = rig.text_runs();
                let find = |t: &str| runs.iter().find(|(x, _)| x == t).map(|(_, r)| *r);
                let at = match kind {
                    Kind::Select => centre(find("Apple").expect("the select's text")),
                    Kind::Slider => {
                        let a = find(ANCHOR).expect("anchor");
                        Point::new(a.x + 50.0, a.y + a.height + 12.0)
                    }
                    _ => centre(find("Label").expect("the label")),
                };
                (rig, at)
            };
            let case = format!("{} {kind:?}", s.label());
            let (mut enabled, at) = scene(true);
            let got = enabled.interaction_at(at);
            assert_ne!(
                got,
                mouse::Interaction::NotAllowed,
                "{case}: premise, over the enabled control the pointer is {got:?}"
            );
            assert!(
                !enabled.targets().is_empty(),
                "{case}: premise, the enabled control is a Tab stop"
            );
            let (mut rig, at) = scene(false);
            let got = rig.interaction_at(at);
            if got != mouse::Interaction::NotAllowed {
                failures.push(format!(
                    "{case}: over the disabled control the pointer is {got:?}, not NotAllowed"
                ));
            }
            let away = rig.interaction_at(Point::new(290.0, 115.0));
            if away != mouse::Interaction::None {
                failures.push(format!(
                    "{case}: off the control the pointer is {away:?}, not None"
                ));
            }
            let before = rig.messages.len();
            rig.click_at(at);
            if rig.messages.len() != before {
                failures.push(format!(
                    "{case}: a click on a disabled control published {:?}",
                    &rig.messages[before..]
                ));
            }
            if !rig.targets().is_empty() {
                failures.push(format!("{case}: a disabled control is a Tab stop"));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// **No accent; the marks are the outline color** (RFC-150 R-1, R-4): in a disabled checkbox that is ticked, a toggle that is on, a
/// radio option that is chosen and a slider, **the fill is the preset's outline color** (`palette.text_secondary`: the color
/// the design path draws a mark in), whole and not faded. Read from the frame at scale 2, at a point inside each fill and off the
/// slash: the checkbox's and the radio's at `(0.3, 0.7)` of the ink box, the toggle's above the knob's slot, the slider's at a fifth
/// of the way along the bar at 80, where it is filled. Design path, every preset, at 100 % and 200 % text.
///
/// **What it would not catch:** the engine path (its colors are the host theme's, held to 3:1 by a rule that may swap the
/// accent for black or white: `form_unstyled_drawn.rs`'s sweep holds its contrast); a fill that is the outline color in
/// one part and faded in another (the points are four).
#[test]
fn a_disabled_form_control_has_no_accent_its_marks_are_the_outline_color() {
    let mut failures = Vec::new();
    let mut read = 0;
    for big in [false, true] {
        for s in subjects(big) {
            let Paint::Design(t) = &s.paint else { continue };
            let c = &t.palette.text_secondary;
            let outline = Color::from_rgb(c.r, c.g, c.b);
            let mut fail = |what: String| failures.push(format!("{}: {what}", s.label()));
            for (kind, point) in [
                (Kind::Checkbox, (0.3, 0.7)),
                (Kind::Radio, (0.3, 0.7)),
                (Kind::Toggle, (0.5, 0.12)),
                (Kind::Slider, (0.2, 0.5)),
            ] {
                let mut rig = alone(&s, Want::new(kind, true, false));
                let (f, stride, ink, _) = read_box(&mut rig, &s);
                let got = at(&f, stride, &ink, point);
                read += 1;
                if dist(got, outline) > SAME {
                    fail(format!(
                        "{kind:?}: the fill at {point:?} is {:?}, not the outline color {:?}",
                        got.into_rgba8(),
                        outline.into_rgba8()
                    ));
                }
            }
        }
    }
    // Four fills a preset, at two text sizes, in as many presets as this renderer runs this target on (`common/par.rs`).
    let expected = 2 * 4 * common::par::presets().len();
    assert!(
        expected > 0 && read == expected,
        "premise: {read} fills were read, {expected} were to be"
    );
    // RFC-151: a disabled `snora::control` draws the slash, so it shows the sign too (it showed none before 0.74).
    let mut generic = Rig::sized(
        snora::control(text("Generic"), snora::LayoutDirection::Ltr)
            .on_press_maybe(None::<Msg>)
            .into(),
        Size::new(300.0, 120.0),
    );
    let at = centre(
        generic
            .text_runs()
            .into_iter()
            .find(|(t, _)| t == "Generic")
            .expect("text")
            .1,
    );
    let got = generic.interaction_at(at);
    if got != mouse::Interaction::NotAllowed {
        failures.push(format!(
            "a disabled snora::control shows {got:?}, not NotAllowed: it draws the slash"
        ));
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
