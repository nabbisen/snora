//! RFC-145: **every place snora draws one of its own marks**, and how each is found in a frame. Read by
//! `lucide_marks_in_the_starting_state.rs` (with the machine's fonts) and `marks_need_no_system_font.rs` (with none).

use super::marks::{Ink, SOLID, Shape};
use super::removal::Rig;
use super::removal_scenes::tokens;
use super::sweep::Msg;
use iced::widget::{column, text};
use iced::{Element, Length, Rectangle};
use snora::LayoutDirection::{self, Ltr};
use snora::design::style::text::{body_size, label_size};
use snora::{AppLayout, Toast, ToastIntent};

/// The host's default text size in these rigs (`Headless::new(.., Pixels(16.0), ..)`).
const HOST: f32 = 16.0;
/// RFC-115's toast close mark: 1.125 em.
const CLOSE_EM: f32 = 1.125;
pub const SCALE: usize = 2;
const WINDOW: usize = 800;
/// The text above a control that is found by it ([`Place::Under`]).
/// The slash's square, in ems: 1.25, one size on every control (RFC-150).
const SQUARE: f32 = 1.25;
const ANCHOR: &str = "anchor";

fn body() -> Element<'static, Msg> {
    text("body").into()
}

fn toast_layout(d: LayoutDirection) -> AppLayout<Element<'static, Msg>, Msg> {
    AppLayout::new(body())
        .toasts(vec![Toast::new(
            7,
            ToastIntent::Info,
            "Title",
            "Message",
            Msg::Go,
        )])
        .direction(d)
}

/// Where the control is found. A form control that cannot be used is no focus target, so it is found by an anchor: the text
/// `anchor`, drawn above it, and the rectangle `w` x `h` logical px under that text's box, at its left edge.
#[derive(Clone, Copy)]
pub enum Place {
    /// The `n`-th focus target.
    Target(usize),
    Under {
        w: f32,
        h: f32,
    },
}

/// A scene, the focus target that is the mark's control, how much of the control's edge to leave out so only the
/// mark is inside, the shape it must be, and the size it is asked for at (px).
pub struct Mark {
    pub name: &'static str,
    pub design: bool,
    pub place: Place,
    /// Logical px left out on each side of the control (its ring, its box, its label).
    pub region: Region,
    pub shape: Shape,
    pub px: f32,
    pub make: fn(LayoutDirection) -> Element<'static, Msg>,
}

/// Where inside the control the mark is read.
#[derive(Clone, Copy)]
pub enum Region {
    /// The control's box, `px` logical pixels in from every side (a close mark has nothing else in its control).
    Inset(f32),
    /// Inside the outline the control draws (a checkbox's box, a select's trigger): its tight ink box in from every
    /// side by `inner`, and, if `right` is `Some(w)`, only the last `w` px of it (a select's chevron, not its label).
    InsideOutline { inner: f32, right: Option<f32> },
    /// The half of the inside of the outline, the end half or the start half (a toggle's slot with the slash in it), `inner`
    /// px in from the outline.
    Half { inner: f32, second: bool },
    /// A square of `side` logical px at the control's centre (a slider's thumb, inside its ring).
    Centre { side: f32 },
    /// The tick of an open select's chosen option: inside the outline of the list under the trigger, the first `width`
    /// logical px (the tick's column, not the label).
    OpenList { width: f32 },
}

/// `control` under the anchor text that finds it ([`Place::Under`]).
fn under(control: Element<'static, Msg>) -> Element<'static, Msg> {
    column![text(ANCHOR), control].into()
}

pub fn marks() -> Vec<Mark> {
    let t = tokens();
    vec![
        Mark {
            name: "toast close, engine path",
            design: false,
            place: Place::Target(0),
            region: Region::Inset(2.0),
            shape: Shape::Cross,
            px: CLOSE_EM * HOST,
            make: |d| snora::render(toast_layout(d)),
        },
        Mark {
            name: "toast close, design path",
            design: true,
            place: Place::Target(0),
            region: Region::Inset(2.0),
            shape: Shape::Cross,
            px: CLOSE_EM * body_size(t).0,
            make: |d| snora::design::render(toast_layout(d), tokens()),
        },
        Mark {
            name: "notice dismiss, design path",
            design: true,
            place: Place::Target(0),
            region: Region::Inset(4.0),
            shape: Shape::Cross,
            px: label_size(t).0,
            make: |d| {
                snora::design::notice::Notice::new(
                    tokens(),
                    snora::design::Tone::Info,
                    "Body text of the notice.",
                    d,
                )
                .dismiss(Msg::Go)
                .render()
            },
        },
        Mark {
            name: "chip remove, design path",
            design: true,
            place: Place::Target(1),
            region: Region::Inset(5.0),
            shape: Shape::Cross,
            px: label_size(t).0,
            make: |d| {
                snora::design::chip::removable(tokens(), "Rust", false, Msg::Go, Msg::Go, d).into()
            },
        },
        Mark {
            name: "checkbox tick, engine path",
            design: false,
            place: Place::Target(0),
            region: Region::InsideOutline {
                inner: 4.0,
                right: None,
            },
            shape: Shape::Tick,
            px: HOST,
            make: |d| snora::checkbox(true, d).on_toggle(|_| Msg::Go).into(),
        },
        Mark {
            name: "checkbox tick, design path",
            design: true,
            place: Place::Target(0),
            region: Region::InsideOutline {
                inner: 4.0,
                right: None,
            },
            shape: Shape::Tick,
            px: label_size(t).0,
            make: |d| {
                snora::design::checkbox(tokens(), true, d)
                    .on_toggle(|_| Msg::Go)
                    .into()
            },
        },
        Mark {
            name: "select chevron, engine path",
            design: false,
            place: Place::Target(0),
            region: Region::InsideOutline {
                inner: 4.0,
                right: Some(24.0),
            },
            shape: Shape::Chevron,
            px: HOST,
            make: |d| {
                snora::select(["Apple", "Banana"], Some(&"Apple"), |_| Msg::Go, d)
                    .on_open_change(|_| Msg::Go)
                    .into()
            },
        },
        Mark {
            name: "select chevron, design path",
            design: true,
            place: Place::Target(0),
            region: Region::InsideOutline {
                inner: 4.0,
                right: Some(24.0),
            },
            shape: Shape::Chevron,
            px: label_size(t).0,
            make: |d| {
                snora::design::select(
                    tokens(),
                    ["Apple", "Banana"],
                    Some(&"Apple"),
                    |_| Msg::Go,
                    d,
                )
                .on_open_change(|_| Msg::Go)
                .into()
            },
        },
        Mark {
            name: "open select's chosen tick, engine path",
            design: false,
            place: Place::Target(0),
            region: Region::OpenList { width: 26.0 },
            shape: Shape::Tick,
            px: HOST,
            make: |d| {
                snora::select(["Apple", "Banana"], Some(&"Apple"), |_| Msg::Go, d)
                    .opened(true)
                    .on_open_change(|_| Msg::Go)
                    .into()
            },
        },
        Mark {
            name: "open select's chosen tick, design path",
            design: true,
            place: Place::Target(0),
            region: Region::OpenList { width: 26.0 },
            shape: Shape::Tick,
            px: label_size(t).0,
            make: |d| {
                snora::design::select(
                    tokens(),
                    ["Apple", "Banana"],
                    Some(&"Apple"),
                    |_| Msg::Go,
                    d,
                )
                .opened(true)
                .on_open_change(|_| Msg::Go)
                .into()
            },
        },
        Mark {
            name: "disabled checkbox, empty, slash across the box, engine path",
            design: false,
            place: Place::Under { w: 160.0, h: 48.0 },
            region: Region::InsideOutline {
                inner: 4.0,
                right: None,
            },
            shape: Shape::Slash,
            px: SQUARE * HOST,
            make: |d| under(snora::checkbox(false, d).into()),
        },
        Mark {
            name: "disabled checkbox, ticked, slash cut out of the fill, engine path",
            design: false,
            place: Place::Under { w: 160.0, h: 48.0 },
            region: Region::InsideOutline {
                inner: 4.0,
                right: None,
            },
            shape: Shape::Slash,
            px: SQUARE * HOST,
            make: |d| under(snora::checkbox(true, d).into()),
        },
        Mark {
            name: "disabled radio, not chosen, slash across the ring, engine path",
            design: false,
            place: Place::Under { w: 160.0, h: 48.0 },
            region: Region::InsideOutline {
                inner: 4.0,
                right: None,
            },
            shape: Shape::Slash,
            px: SQUARE * HOST,
            make: |d| {
                under(
                    snora::radio_group([" "], None, |_| Msg::Go, d)
                        .disabled(true)
                        .into(),
                )
            },
        },
        Mark {
            name: "disabled radio, chosen, slash cut out of the disc, engine path",
            design: false,
            place: Place::Under { w: 160.0, h: 48.0 },
            region: Region::InsideOutline {
                inner: 4.0,
                right: None,
            },
            shape: Shape::Slash,
            px: SQUARE * HOST,
            make: |d| {
                under(
                    snora::radio_group([" "], Some(&" "), |_| Msg::Go, d)
                        .disabled(true)
                        .into(),
                )
            },
        },
        Mark {
            name: "disabled toggle, off, slash in the end slot, engine path",
            design: false,
            place: Place::Under { w: 160.0, h: 48.0 },
            region: Region::Half {
                inner: 4.0,
                second: true,
            },
            shape: Shape::Slash,
            px: SQUARE * HOST,
            make: |d| under(snora::toggler(false, d).into()),
        },
        Mark {
            name: "disabled toggle, on, slash cut out in the start slot, engine path",
            design: false,
            place: Place::Under { w: 160.0, h: 48.0 },
            region: Region::Half {
                inner: 4.0,
                second: false,
            },
            shape: Shape::Slash,
            px: SQUARE * HOST,
            make: |d| under(snora::toggler(true, d).into()),
        },
        Mark {
            name: "disabled select, slash in place of the chevron, engine path",
            design: false,
            place: Place::Under { w: 160.0, h: 48.0 },
            region: Region::InsideOutline {
                inner: 4.0,
                right: Some(24.0),
            },
            shape: Shape::Slash,
            px: SQUARE * HOST,
            make: |d| {
                under(snora::select(["Apple", "Banana"], Some(&"Apple"), |_| Msg::Go, d).into())
            },
        },
        Mark {
            name: "disabled slider, slash on the thumb, engine path",
            design: false,
            place: Place::Under { w: 100.0, h: 34.0 },
            region: Region::Centre { side: 9.0 },
            shape: Shape::Slash,
            px: 9.0,
            make: |d| {
                under(
                    snora::slider(0.0..=100.0, 50.0, |_| Msg::Go, d)
                        .width(Length::Fixed(100.0))
                        .disabled(true)
                        .into(),
                )
            },
        },
        Mark {
            name: "disabled checkbox, empty, slash across the box, design path",
            design: true,
            place: Place::Under { w: 160.0, h: 48.0 },
            region: Region::InsideOutline {
                inner: 4.0,
                right: None,
            },
            shape: Shape::Slash,
            px: SQUARE * label_size(t).0,
            make: |d| under(snora::design::checkbox(tokens(), false, d).into()),
        },
        Mark {
            name: "disabled checkbox, ticked, slash cut out of the fill, design path",
            design: true,
            place: Place::Under { w: 160.0, h: 48.0 },
            region: Region::InsideOutline {
                inner: 4.0,
                right: None,
            },
            shape: Shape::Slash,
            px: SQUARE * label_size(t).0,
            make: |d| under(snora::design::checkbox(tokens(), true, d).into()),
        },
        Mark {
            name: "disabled radio, not chosen, slash across the ring, design path",
            design: true,
            place: Place::Under { w: 160.0, h: 48.0 },
            region: Region::InsideOutline {
                inner: 4.0,
                right: None,
            },
            shape: Shape::Slash,
            px: SQUARE * label_size(t).0,
            make: |d| {
                under(
                    snora::design::radio_group(tokens(), [" "], None, |_| Msg::Go, d)
                        .disabled(true)
                        .into(),
                )
            },
        },
        Mark {
            name: "disabled radio, chosen, slash cut out of the disc, design path",
            design: true,
            place: Place::Under { w: 160.0, h: 48.0 },
            region: Region::InsideOutline {
                inner: 4.0,
                right: None,
            },
            shape: Shape::Slash,
            px: SQUARE * label_size(t).0,
            make: |d| {
                under(
                    snora::design::radio_group(tokens(), [" "], Some(&" "), |_| Msg::Go, d)
                        .disabled(true)
                        .into(),
                )
            },
        },
        Mark {
            name: "disabled toggle, off, slash in the end slot, design path",
            design: true,
            place: Place::Under { w: 160.0, h: 48.0 },
            region: Region::Half {
                inner: 4.0,
                second: true,
            },
            shape: Shape::Slash,
            px: SQUARE * label_size(t).0,
            make: |d| under(snora::design::toggler(tokens(), false, d).into()),
        },
        Mark {
            name: "disabled toggle, on, slash cut out in the start slot, design path",
            design: true,
            place: Place::Under { w: 160.0, h: 48.0 },
            region: Region::Half {
                inner: 4.0,
                second: false,
            },
            shape: Shape::Slash,
            px: SQUARE * label_size(t).0,
            make: |d| under(snora::design::toggler(tokens(), true, d).into()),
        },
        Mark {
            name: "disabled select, slash in place of the chevron, design path",
            design: true,
            place: Place::Under { w: 160.0, h: 48.0 },
            region: Region::InsideOutline {
                inner: 4.0,
                right: Some(24.0),
            },
            shape: Shape::Slash,
            px: SQUARE * label_size(t).0,
            make: |d| {
                under(
                    snora::design::select(
                        tokens(),
                        ["Apple", "Banana"],
                        Some(&"Apple"),
                        |_| Msg::Go,
                        d,
                    )
                    .into(),
                )
            },
        },
        Mark {
            name: "disabled slider, slash on the thumb, design path",
            design: true,
            place: Place::Under { w: 100.0, h: 29.0 },
            region: Region::Centre { side: 9.0 },
            shape: Shape::Slash,
            px: 9.0,
            make: |d| {
                under(
                    snora::design::slider(tokens(), 0.0..=100.0, 50.0, |_| Msg::Go, d)
                        .width(Length::Fixed(100.0))
                        .disabled(true)
                        .into(),
                )
            },
        },
    ]
}

/// The ink of the mark inside its control, at 2x.
pub fn mark_ink(m: &Mark) -> Option<Ink> {
    let mut rig = Rig::new((m.make)(Ltr));
    let b: Rectangle = match m.place {
        Place::Target(n) => {
            let targets = rig.targets();
            targets
                .get(n)
                .unwrap_or_else(|| {
                    panic!(
                        "{}: {} focus targets, wanted target {n}",
                        m.name,
                        targets.len()
                    )
                })
                .bounds
        }
        Place::Under { w, h } => {
            let anchor = rig
                .text_runs()
                .into_iter()
                .find(|(t, _)| t == ANCHOR)
                .unwrap_or_else(|| panic!("{}: the anchor text is not drawn", m.name))
                .1;
            Rectangle {
                x: anchor.x,
                y: anchor.y + anchor.height,
                width: w,
                height: h,
            }
        }
    };
    rig.point_at(None);
    rig.redraw();
    let theme = if m.design {
        snora::design::theme(tokens())
    } else {
        iced::Theme::Light
    };
    let frame = rig.frame_scaled(&theme, SCALE as f32);
    let sc = SCALE as f32;
    let (x0, y0, w, h) = match m.region {
        Region::OpenList { width } => {
            // The list opens under the trigger. 20 px to either side of it and clear of its focus ring.
            let below = (
                ((b.x - 20.0).max(0.0) * sc) as usize,
                ((b.y + b.height + 2.0) * sc) as usize,
                ((b.width + 40.0) * sc) as usize,
                (120.0 * sc) as usize,
            );
            let list = Ink::read(&frame, WINDOW * SCALE, below, SOLID)
                .unwrap_or_else(|| panic!("{}: no list is drawn under the trigger", m.name));
            // The first row only: its tick, not the next option's label.
            let inner = (4.0 * sc) as usize;
            (
                list.x + inner,
                list.y + inner,
                (width * sc) as usize,
                (30.0 * sc) as usize,
            )
        }
        Region::Centre { side } => (
            ((b.x + (b.width - side) / 2.0) * sc) as usize,
            ((b.y + (b.height - side) / 2.0) * sc) as usize,
            (side * sc) as usize,
            (side * sc) as usize,
        ),
        Region::Half { inner, second } => {
            let whole = (
                (b.x * sc) as usize,
                (b.y * sc) as usize,
                (b.width * sc) as usize,
                (b.height * sc) as usize,
            );
            let outline = Ink::read(&frame, WINDOW * SCALE, whole, SOLID)
                .unwrap_or_else(|| panic!("{}: the control draws no outline", m.name));
            // A square about the middle of the slot (a quarter and three quarters of the way along), so that the slash
            // is cut the same on every side.
            let side = outline.height.saturating_sub(2 * (inner * sc) as usize);
            let centre = outline.x + outline.width * if second { 3 } else { 1 } / 4;
            (
                centre - side / 2,
                outline.y + (outline.height - side) / 2,
                side,
                side,
            )
        }
        Region::Inset(px) => (
            ((b.x + px) * sc) as usize,
            ((b.y + px) * sc) as usize,
            ((b.width - 2.0 * px) * sc) as usize,
            ((b.height - 2.0 * px) * sc) as usize,
        ),
        Region::InsideOutline { inner, right } => {
            let whole = (
                (b.x * sc) as usize,
                (b.y * sc) as usize,
                (b.width * sc) as usize,
                (b.height * sc) as usize,
            );
            let outline = Ink::read(&frame, WINDOW * SCALE, whole, SOLID)
                .unwrap_or_else(|| panic!("{}: the control draws no outline", m.name));
            let inner = (inner * sc) as usize;
            let x_end = outline.x + outline.width - inner;
            let x_start = match right {
                Some(width) => (x_end).saturating_sub((width * sc) as usize),
                None => outline.x + inner,
            };
            (
                x_start,
                outline.y + inner,
                x_end - x_start,
                outline.height.saturating_sub(2 * inner),
            )
        }
    };
    // A slash runs through its square's top left corner, so its background is read at the top right.
    Ink::read_against(
        &frame,
        WINDOW * SCALE,
        (x0, y0, w, h),
        SOLID,
        m.shape == Shape::Slash,
    )
}
