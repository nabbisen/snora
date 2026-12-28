//! The pressed ring on the controls snora draws (RFC-151 Unit 2, "The ring's place", owner 2026-12-23).
//!
//! > **The pressed ring is 2 px wide, in the label's color, 3 px inside the control's edge. Where the control's padding is under
//! > 4.5 px on any side, it is 1 px inside instead.** The place follows from the control, never from its words.
//!
//! `snora-interaction`'s `ring_tests` read the rule on a control of known style (the width, the color, the corner, the layer, the
//! padding that decides). **These read it on the controls an application has**: the 25 the review drew (`KINDS`, by name), the
//! toggler, and the engine path's checkbox, toggler and select item (the checkbox and toggler keep 1 px of the vertical padding
//! inside the content, `Skin::mark_control`, so they are 1 px like the design path's; the select's items hold words and are 3 px), inside `snora_interaction::Inert` (the tracker that takes focus off a pressed control and gives it back; a control
//! tested bare would pass what an application would not), on every preset this target runs (`common::par::presets()`), with the
//! words **"Save" and "Ågjy"** (the second has ink above and below the line) at **100 % and 200 % text**.
//!
//! # How a ring is read
//!
//! From **drawn pixels at scale 2** (a thin stroke reaches its own color only at 2x or more, `sweep.rs`), on the row through the
//! middle of the control, from its left edge: the **run of pixels in the ring's color that ends where the ring's inset ends**. It is
//! 2 px (4 device pixels) long and ends `inset + 2` px in, for the inset the control's padding gives it (`KINDS`); on the kinds
//! whose edge is a line in the label's own color it runs into that line and is longer (`ONE_THICK_EDGE`: the review's cost, "reads
//! as one thick edge"). The ring's color is read from the frame, not from the style: that it is the **label's** color is read where
//! the style is known (`ring_tests`).
//!
//! # What these would not catch
//!
//! A ring right on the left edge and wrong on another one (the quad is one `fill_quad`, `ring_tests` reads the corners); a kind
//! that is not in `KINDS` (the list is written by hand; a kind added to snora must be added here, and `every_kind_is_listed`
//! counts them); another renderer's rounding (run under wgpu too).
//!
//! The renderer follows `ICED_TEST_BACKEND` (default tiny-skia); wgpu needs `--test-threads=1`.
#![cfg(all(feature = "widgets", feature = "design"))]
mod common;

use common::removal::Rig;
use common::sweep::{self, Msg};
use common::{color_of, contrast_ratio};
use iced::{Element, Point, Rectangle, Size};
use iced_runtime::core::widget::{Id, Operation};
use snora::LayoutDirection;
use snora::design::{TextScale, Tokens, button, chip, widget as dw};
use snora::{AppLayout, Crumb, Tab, TabBar, Toast, ToastIntent};
use snora_interaction::Inert;
use std::sync::{Arc, Mutex};

type Make = Box<dyn Fn(&'static Tokens, &'static str) -> Element<'static, Msg> + Send + Sync>;

struct Kind {
    name: &'static str,
    /// Which focus target is the pressed control.
    target: usize,
    /// How far inside the control's edge its ring sits, from its **padding**: 3 where the padding is 4.5 px or more on every
    /// side (the buttons, `control`, tabs, header titles and menu items, notice buttons), 1 where it is under 4.5 on one
    /// (chips, checkbox and toggler, crumbs, `link`, `select` and its items, side bar items, the toast's close).
    inset: usize,
    make: Make,
}

fn d() -> LayoutDirection {
    LayoutDirection::Ltr
}

fn scale_of(step: f32) -> TextScale {
    *TextScale::ALL
        .iter()
        .find(|s| (s.factor() - step).abs() < 0.001)
        .unwrap()
}

/// The page body a kind sits in, inside `Inert` as `snora::render` builds it.
fn inert(body: Element<'static, Msg>) -> Element<'static, Msg> {
    Inert::new(iced::widget::container(body).padding(20), false).into()
}

fn kinds() -> Vec<Kind> {
    use snora::design::{Tone, notice::Notice};
    let mut v: Vec<Kind> = Vec::new();
    macro_rules! kind {
        ($name:expr, $target:expr, $inset:expr, $make:expr) => {
            v.push(Kind {
                name: $name,
                target: $target,
                inset: $inset,
                make: Box::new($make),
            })
        };
    }
    // ---- 3 px: padding 5 or more
    kind!("primary", 0, 3, |t, l| inert(
        button::primary(t, l, Msg::Go).into()
    ));
    kind!("secondary", 0, 3, |t, l| inert(
        button::secondary(t, l, Msg::Go).into()
    ));
    kind!("ghost", 0, 3, |t, l| inert(
        button::ghost(t, l, Msg::Go).into()
    ));
    kind!("danger", 0, 3, |t, l| inert(
        button::danger(t, l, Msg::Go).into()
    ));
    kind!("control-words", 0, 3, |t, l| inert(
        snora::design::control(t, iced::widget::text(l), d())
            .on_press(Msg::Go)
            .into()
    ));
    kind!("control-mark", 0, 3, |t, _| inert(
        snora::design::control(t, iced::widget::text("\u{d7}"), d())
            .on_press(Msg::Go)
            .mark_alone()
            .into()
    ));
    for (name, target) in [("tab-inactive", 0usize), ("tab-active", 1)] {
        kind!(name, target, 3, |t, l| {
            let bar = TabBar {
                tabs: (0..3u8)
                    .map(|i| Tab {
                        id: i,
                        label: l.to_string(),
                        icon: None,
                    })
                    .collect(),
                active: 1,
            };
            inert(dw::app_tab_bar(t, bar, &sweep::ON_TAB, d()))
        });
    }
    kind!("menu-title", 0, 3, |t, l| inert(dw::app_header(
        t,
        "App",
        vec![sweep::menu(0, l, 2)],
        &sweep::ON_MENU,
        None,
        None,
        d()
    )));
    // Target 1: an open menu covers the page and its own title, so the items are the targets (RFC-164: it asks, wired or not); the second
    // item was target 2 behind the title.
    kind!("menu-item", 1, 3, |t, l| {
        let h = dw::app_header(
            t,
            "App",
            vec![sweep::menu(0, l, 2)],
            &sweep::ON_MENU,
            Some(&0u8),
            None,
            d(),
        );
        snora::design::render(
            AppLayout::new(iced::widget::column![iced::widget::text("Page text")].into())
                .header(h)
                .direction(d()),
            t,
        )
    });
    kind!("notice-action", 0, 3, |t, l| inert(
        Notice::new(t, Tone::Info, "Body text of the notice.", d())
            .title("Notice title")
            .action(l, Msg::Go)
            .dismiss(Msg::Go)
            .render()
    ));
    kind!("notice-close", 1, 3, |t, l| inert(
        Notice::new(t, Tone::Info, "Body text of the notice.", d())
            .title("Notice title")
            .action(l, Msg::Go)
            .dismiss(Msg::Go)
            .render()
    ));
    // ---- 1 px: padding under 4.5 on one side
    kind!("link", 0, 1, |t, l| inert(
        button::link(t, l, Msg::Go).into()
    ));
    kind!("chip-selected", 0, 1, |t, l| inert(
        chip::removable(t, l, true, Msg::Go, Msg::Go, d()).into()
    ));
    kind!("chip-unselected", 0, 1, |t, l| inert(
        chip::removable(t, l, false, Msg::Go, Msg::Go, d()).into()
    ));
    kind!("chip-remove", 1, 1, |t, l| inert(
        chip::removable(t, l, false, Msg::Go, Msg::Go, d()).into()
    ));
    kind!("filter-selected", 0, 1, |t, l| inert(
        chip::filter(t, l, true, Msg::Go, d()).into()
    ));
    kind!("filter-unselected", 0, 1, |t, l| inert(
        chip::filter(t, l, false, Msg::Go, d()).into()
    ));
    kind!("crumb", 0, 1, |t, l| inert(dw::app_breadcrumb(
        t,
        vec![
            Crumb::ancestor(0u8, l),
            Crumb::ancestor(1, "Mid"),
            Crumb::leaf(2, "Here")
        ],
        &sweep::ON_CRUMB,
        d()
    )));
    kind!("checkbox", 0, 1, |t, l| inert(
        snora::design::checkbox(t, true, d())
            .label(l)
            .on_toggle(|_| Msg::Go)
            .into()
    ));
    kind!("toggler", 0, 1, |t, l| inert(
        snora::design::toggler(t, true, d())
            .label(l)
            .on_toggle(|_| Msg::Go)
            .into()
    ));
    // The engine path's own (the host's theme and the stock padding of 5): the vertical padding is kept inside the content
    // (`Skin::mark_control`), so these are 1 px like the design path's, and clear of the box.
    kind!("engine-checkbox", 0, 1, |_, l| inert(
        snora::checkbox(true, d())
            .label(l)
            .on_toggle(|_| Msg::Go)
            .into()
    ));
    kind!("engine-toggler", 0, 1, |_, l| inert(
        snora::toggler(true, d())
            .label(l)
            .on_toggle(|_| Msg::Go)
            .into()
    ));
    kind!("select", 0, 1, |t, l| {
        let items: [&'static str; 3] = [l, "Banana", "Cherry"];
        let sel: &'static &'static str = Box::leak(Box::new(l));
        inert(
            snora::design::select(t, items, Some(sel), |_| Msg::Go, d())
                .on_open_change(|_| Msg::Go)
                .into(),
        )
    });
    // **3 px, not 1:** the engine path's option holds words, as a menu item does, and has the stock padding of 5 (the design path's
    // is the tokens', under 4.5). The review leaves it at 3 px.
    kind!("engine-select-item", 1, 3, |_, l| {
        let items: [&'static str; 3] = [l, "Banana", "Cherry"];
        let sel: &'static &'static str = Box::leak(Box::new("Banana"));
        let select = snora::select(items, Some(sel), |_| Msg::Go, d())
            .opened(true)
            .on_open_change(|_| Msg::Go);
        let body: Element<'static, Msg> = iced::widget::column![
            select,
            iced::widget::space().height(iced::Length::Fixed(260.0)),
            iced::widget::text("Page text")
        ]
        .into();
        snora::render(AppLayout::new(body).direction(d()))
    });
    kind!("select-item", 1, 1, |t, l| {
        let items: [&'static str; 3] = [l, "Banana", "Cherry"];
        let sel: &'static &'static str = Box::leak(Box::new("Banana"));
        let select = snora::design::select(t, items, Some(sel), |_| Msg::Go, d())
            .opened(true)
            .on_open_change(|_| Msg::Go);
        let body: Element<'static, Msg> = iced::widget::column![
            select,
            iced::widget::space().height(iced::Length::Fixed(260.0)),
            iced::widget::text("Page text")
        ]
        .into();
        snora::design::render(AppLayout::new(body).direction(d()), t)
    });
    for (name, labels) in [
        ("sidebar-beside", dw::SideBarLabels::Beside),
        ("sidebar-beneath", dw::SideBarLabels::Beneath),
    ] {
        kind!(name, 0, 1, move |t, l| {
            let rail = snora::SideBar {
                items: (0..3u8)
                    .map(|i| snora::SideBarItem {
                        view_id: i,
                        icon: snora::Icon::Text(format!("{}", i + 1)),
                        tooltip: l.to_string(),
                        on_press: Msg::Go,
                    })
                    .collect(),
                active: 1,
            };
            inert(dw::app_side_bar_with(t, rail, d(), labels))
        });
    }
    kind!("toast-close", 0, 1, |t, l| snora::design::render(
        AppLayout::new(iced::widget::column![iced::widget::text("Page text")].into())
            .toasts(vec![Toast::new(
                7,
                ToastIntent::Info,
                l,
                "Toast message",
                Msg::Go
            )])
            .direction(d()),
        t
    ));
    v
}

/// **The kinds whose edge is a line in the label's own color**, where the ring runs into it and reads as one thick edge: the
/// review's accepted cost (an outlined chip, the select, the checkbox's box). The toggler's track is not an outline and is not here.
const ONE_THICK_EDGE: [&str; 5] = [
    "chip-unselected",
    "chip-remove",
    "filter-unselected",
    "select",
    "checkbox",
];

/// **Kinds with a line of their own on the two device pixels just outside the ring** (found by `border_beside`, listed by name so
/// that another fails): the outlined kinds' border (`chip-unselected`, `filter-unselected`, `chip-remove` and the select's),
/// `link`'s underline, and **the active tab's underline** (found by this test, not
/// named in the review: it lies against the ring's outside edge, and is not under it; on tiny-skia only, so the test lets it be
/// there or not). The checkbox is not here: its line is on
/// its sides, not on its top and bottom. **The side bar's name is not here either:** under the CI fonts (DejaVu) its foot is in the ring's
/// band and not beside it, and under Noto beside it; `the_ring_meets_exactly_what_the_book_names_besides_a_border` holds it.
const LINE_BESIDE_THE_RING: [&str; 6] = [
    "chip-remove",
    "chip-unselected",
    "filter-unselected",
    "link",
    "select",
    "tab-active",
];

/// **Where the ring meets something while the press lasts**, in the ring's own band, listed by name so that a third kind fails: a
/// link's underline, and the foot of the name in a side bar with names beneath (at 100 % text). The select's own border lies beside the ring
/// and not in it (it reads as one thick edge, as an outlined chip's does), and is in `LINE_BESIDE_THE_RING`.
const MEETINGS: [&str; 2] = ["link", "sidebar-beneath"];

const LABELS: [(&str, &str); 2] = [("Save", "Save"), ("Agjy", "\u{c5}gjy")];
const STEPS: [f32; 2] = [1.0, 2.0];
const WINDOW: Size = Size::new(900.0, 600.0);
const SCALE: usize = 2;

/// A frame at scale 2.
struct Shot {
    w: usize,
    h: usize,
    data: Vec<u8>,
}

impl Shot {
    fn of(rig: &mut Rig<Msg>, theme: &iced::Theme) -> Self {
        rig.redraw();
        let data = rig.frame_scaled(theme, SCALE as f32);
        let w = WINDOW.width as usize * SCALE;
        Shot {
            w,
            h: data.len() / 4 / w,
            data,
        }
    }
    fn at(&self, x: usize, y: usize) -> [u8; 4] {
        let i = (y * self.w + x) * 4;
        [
            self.data[i],
            self.data[i + 1],
            self.data[i + 2],
            self.data[i + 3],
        ]
    }
}

/// One cell: a kind, a label, a text step, a preset, drawn at rest, hovered and pressed by the pointer.
struct Cell {
    bounds: Rectangle,
    rest: Shot,
    hovered: Shot,
    pressed: Shot,
}

fn drawn(
    kind: &Kind,
    t: &'static Tokens,
    label: &'static str,
) -> (Rig<Msg>, Rectangle, iced::Theme) {
    let theme = sweep::design_theme(t);
    let mut rig = Rig::sized_hosted((kind.make)(t, label), WINDOW, 16.0);
    let bounds = rig.targets()[kind.target].bounds;
    (rig, bounds, theme)
}

fn centre(b: Rectangle) -> Point {
    Point::new(b.x + b.width / 2.0, b.y + b.height / 2.0)
}

fn cell(kind: &Kind, t: &'static Tokens, label: &'static str) -> Cell {
    let (mut rig, bounds, theme) = drawn(kind, t, label);
    let rest = Shot::of(&mut rig, &theme);
    rig.point_at(Some(centre(bounds)));
    let hovered = Shot::of(&mut rig, &theme);
    rig.left_button(true);
    let pressed = Shot::of(&mut rig, &theme);
    Cell {
        bounds,
        rest,
        hovered,
        pressed,
    }
}

fn leaked(name: &'static str, tokens: &Tokens, step: f32) -> (&'static str, &'static Tokens) {
    (
        name,
        Box::leak(Box::new(tokens.clone().with_text_scale(scale_of(step)))),
    )
}

/// Every cell this target runs: the preset, the step, and the tokens they make.
fn cells() -> Vec<(String, &'static Tokens)> {
    let mut out = Vec::new();
    for (preset, tokens) in common::par::presets() {
        for step in STEPS {
            let (_, t) = leaked(preset, &tokens, step);
            out.push((format!("{preset} @{}%", (step * 100.0) as u32), t));
        }
    }
    out
}

/// How far apart two pixels may be and still be "the same color" (a channel's difference): the ring is read through anti-aliasing,
/// because a control's edge is not on a whole pixel in every kind (a tab, a menu item and a notice sit at fractional offsets).
const SAME: i32 = 24;

fn near(a: [u8; 4], b: [u8; 4]) -> bool {
    (0..3).all(|i| (i32::from(a[i]) - i32::from(b[i])).abs() <= SAME)
}

/// **The run of ring-colored pixels on the row through the control's middle, at its left edge**: `(start, length, color)` in device
/// pixels from the control's edge, the run through the middle of where the ring should be (`inset` px in, 2 px wide). The ring's color
/// is the color at that middle. **Read to within a device pixel**: `RING_TOLERANCE`.
fn ring_run(shot: &Shot, b: Rectangle, inset: usize) -> (usize, usize, [u8; 4]) {
    let x0 = (b.x * SCALE as f32).round() as usize;
    let y = ((b.y + b.height / 2.0) * SCALE as f32) as usize;
    let middle = x0 + (inset + 1) * SCALE;
    let colour = shot.at(middle, y);
    let (mut start, mut end) = (middle, middle + 1);
    while start > x0 && near(shot.at(start - 1, y), colour) {
        start -= 1;
    }
    while end < x0 + 12 * SCALE && near(shot.at(end, y), colour) {
        end += 1;
    }
    (start - x0, end - start, colour)
}

/// The ring's place is read to within one device pixel (half a pixel at scale 2), of its start, and of its length.
const RING_TOLERANCE: usize = 1;

/// What the fill is just inside the ring, on the same row (half a pixel past its end).
fn inside_of(shot: &Shot, b: Rectangle, start: usize, len: usize) -> [u8; 4] {
    let x0 = (b.x * SCALE as f32).round() as usize;
    let y = ((b.y + b.height / 2.0) * SCALE as f32) as usize;
    shot.at(x0 + start + len + 1, y)
}

fn contrast(a: [u8; 4], b: [u8; 4]) -> f32 {
    contrast_ratio(color_of(a), color_of(b))
}

fn differing(a: &Shot, b: &Shot) -> usize {
    a.data.iter().zip(&b.data).filter(|(x, y)| x != y).count()
}

/// The pixels **outside** the control (its bounds, and one pixel around them) that differ between two frames.
fn outside_differing(a: &Shot, b: &Shot, bounds: Rectangle) -> usize {
    let (x0, x1) = (
        ((bounds.x - 1.0) * SCALE as f32).floor().max(0.0) as usize,
        ((bounds.x + bounds.width + 1.0) * SCALE as f32).ceil() as usize,
    );
    let (y0, y1) = (
        ((bounds.y - 1.0) * SCALE as f32).floor().max(0.0) as usize,
        ((bounds.y + bounds.height + 1.0) * SCALE as f32).ceil() as usize,
    );
    let mut n = 0;
    for y in 0..a.h.min(b.h) {
        for x in 0..a.w {
            if (x0..x1).contains(&x) && (y0..y1).contains(&y) {
                continue;
            }
            n += usize::from(a.at(x, y) != b.at(x, y));
        }
    }
    n
}

/// Runs `f` on every (kind, label, cell) and collects the complaints: one list, so a failure names every cell that failed.
fn sweep_cells(f: impl Fn(&Kind, &str, &str, &Cell) -> Vec<String> + Sync) -> Vec<String> {
    let ks = kinds();
    let cs = cells();
    let nc = cs.len();
    let work: Vec<(usize, usize, usize)> = (0..ks.len())
        .flat_map(|k| (0..LABELS.len()).flat_map(move |l| (0..nc).map(move |c| (k, l, c))))
        .collect();
    let out = common::par::map(&work, |(k, l, c)| {
        let (kind, (_, label), (cname, t)) = (&ks[*k], LABELS[*l], &cs[*c]);
        let cell = cell(kind, t, label);
        f(kind, label, cname, &cell)
    });
    out.into_iter().flatten().collect()
}

// ---------------------------------------------------------------------------------------------------------------------
// The tests
// ---------------------------------------------------------------------------------------------------------------------

/// **Which kinds there are**: 29 by name (the review's 25, the toggler, and the engine path's checkbox, toggler and select item), so a kind that is added must be added to `kinds()`
/// and given its place, or this fails. (The count is of this list: a kind snora gains without anyone listing it is not seen.)
#[test]
fn every_kind_is_listed() {
    let names: Vec<&str> = kinds().iter().map(|k| k.name).collect();
    assert_eq!(names.len(), 29, "{names:?}");
    let mut sorted = names.clone();
    sorted.sort_unstable();
    sorted.dedup();
    assert_eq!(sorted.len(), 29, "a name twice: {names:?}");
    for named in ONE_THICK_EDGE.iter().chain(&MEETINGS) {
        assert!(names.contains(named), "{named} is not a kind");
    }
}

/// The bounds of every container in the tree (`Operation::container`), as the tree reports them.
fn containers(rig: &mut Rig<Msg>) -> Vec<Rectangle> {
    struct Collect(Arc<Mutex<Vec<Rectangle>>>);
    impl Operation for Collect {
        fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
            operate(self);
        }
        fn container(&mut self, _id: Option<&Id>, bounds: Rectangle) {
            self.0.lock().unwrap().push(bounds);
        }
    }
    let out = Arc::new(Mutex::new(Vec::new()));
    rig.run(Box::new(Collect(out.clone())));
    out.lock().unwrap().clone()
}

/// **At rest the engine path's checkbox and toggler are where they were** (RFC-151 Unit 2, `Skin::mark_control`): the control keeps 4
/// px of the vertical padding and the other 1 px is the content's own, so **the control's bounds and every container inside it
/// (the mark among them) are the same as with the stock padding of 5 on the control**. The numbers are those of the tree before the
/// change (read from the tip before it, 2026-12-23): bounds, and the containers of height 20 or less, one line "Save" and a label
/// that wraps over two lines at 110 px, the checkbox and the toggler, on and off.
///
/// **What it would not catch:** a change of pixels that moves no container (the color of the mark); the 16 pixel hashes the review
/// compared (both controls, on and off, enabled and disabled) were run once, by hand, and are in the README, and are not pinned
/// here because they differ by font set.
#[test]
fn the_engine_paths_checkbox_and_toggler_are_where_they_were_at_rest() {
    let mut got = Vec::new();
    for (name, on) in [
        ("checkbox", false),
        ("checkbox", true),
        ("toggler", false),
        ("toggler", true),
    ] {
        for label in ["Save", "two words that wrap over"] {
            let e: Element<'static, Msg> = if name == "checkbox" {
                snora::checkbox(on, LayoutDirection::Ltr)
                    .label(label)
                    .on_toggle(|_| Msg::Go)
                    .into()
            } else {
                snora::toggler(on, LayoutDirection::Ltr)
                    .label(label)
                    .on_toggle(|_| Msg::Go)
                    .into()
            };
            let mut rig = Rig::new(
                iced::widget::container(iced::widget::container(e).width(110))
                    .padding(20)
                    .into(),
            );
            let control = rig.targets()[0].bounds;
            let inner: Vec<Rectangle> = containers(&mut rig)
                .into_iter()
                .filter(|r| {
                    r.height <= 20.0
                        && r.x >= control.x
                        && r.y >= control.y
                        && r.y + r.height <= control.y + control.height
                })
                .collect();
            got.push(format!("{name} {on} {label:?}: {control:?} {inner:?}"));
        }
    }
    let got = got.join("\n");
    if std::env::var("PRINT_REST").is_ok() {
        println!("REST-BEGIN\n{got}\nREST-END");
    }
    assert_eq!(got, REST_BEFORE.join("\n"));
}

const REST_BEFORE: [&str; 8] = [
    "checkbox false \"Save\": Rectangle { x: 20.0, y: 20.0, width: 87.27344, height: 30.8 } [Rectangle { x: 30.0, y: 25.4, width: 20.0, height: 20.0 }, Rectangle { x: 30.0, y: 25.4, width: 20.0, height: 20.0 }]",
    "checkbox false \"two words that wrap over\": Rectangle { x: 20.0, y: 20.0, width: 95.94531, height: 114.0 } [Rectangle { x: 30.0, y: 67.0, width: 20.0, height: 20.0 }, Rectangle { x: 30.0, y: 67.0, width: 20.0, height: 20.0 }]",
    "checkbox true \"Save\": Rectangle { x: 20.0, y: 20.0, width: 87.27344, height: 30.8 } [Rectangle { x: 30.0, y: 25.4, width: 20.0, height: 20.0 }, Rectangle { x: 30.0, y: 25.4, width: 20.0, height: 20.0 }, Rectangle { x: 33.5, y: 25.4, width: 13.0, height: 20.0 }]",
    "checkbox true \"two words that wrap over\": Rectangle { x: 20.0, y: 20.0, width: 95.94531, height: 114.0 } [Rectangle { x: 30.0, y: 67.0, width: 20.0, height: 20.0 }, Rectangle { x: 30.0, y: 67.0, width: 20.0, height: 20.0 }, Rectangle { x: 33.5, y: 67.0, width: 13.0, height: 20.0 }]",
    "toggler false \"Save\": Rectangle { x: 20.0, y: 20.0, width: 107.27344, height: 30.8 } [Rectangle { x: 30.0, y: 25.4, width: 40.0, height: 20.0 }, Rectangle { x: 30.0, y: 25.4, width: 40.0, height: 20.0 }, Rectangle { x: 30.0, y: 25.4, width: 20.0, height: 20.0 }, Rectangle { x: 30.0, y: 25.4, width: 20.0, height: 20.0 }, Rectangle { x: 33.0, y: 28.4, width: 14.0, height: 14.0 }, Rectangle { x: 50.0, y: 25.4, width: 20.0, height: 20.0 }]",
    "toggler false \"two words that wrap over\": Rectangle { x: 20.0, y: 20.0, width: 107.625, height: 134.8 } [Rectangle { x: 30.0, y: 77.4, width: 40.0, height: 20.0 }, Rectangle { x: 30.0, y: 77.4, width: 40.0, height: 20.0 }, Rectangle { x: 30.0, y: 77.4, width: 20.0, height: 20.0 }, Rectangle { x: 30.0, y: 77.4, width: 20.0, height: 20.0 }, Rectangle { x: 33.0, y: 80.4, width: 14.0, height: 14.0 }, Rectangle { x: 50.0, y: 77.4, width: 20.0, height: 20.0 }]",
    "toggler true \"Save\": Rectangle { x: 20.0, y: 20.0, width: 107.27344, height: 30.8 } [Rectangle { x: 30.0, y: 25.4, width: 40.0, height: 20.0 }, Rectangle { x: 30.0, y: 25.4, width: 40.0, height: 20.0 }, Rectangle { x: 30.0, y: 25.4, width: 20.0, height: 20.0 }, Rectangle { x: 50.0, y: 25.4, width: 20.0, height: 20.0 }, Rectangle { x: 50.0, y: 25.4, width: 20.0, height: 20.0 }, Rectangle { x: 53.0, y: 28.4, width: 14.0, height: 14.0 }]",
    "toggler true \"two words that wrap over\": Rectangle { x: 20.0, y: 20.0, width: 107.625, height: 134.8 } [Rectangle { x: 30.0, y: 77.4, width: 40.0, height: 20.0 }, Rectangle { x: 30.0, y: 77.4, width: 40.0, height: 20.0 }, Rectangle { x: 30.0, y: 77.4, width: 20.0, height: 20.0 }, Rectangle { x: 50.0, y: 77.4, width: 20.0, height: 20.0 }, Rectangle { x: 50.0, y: 77.4, width: 20.0, height: 20.0 }, Rectangle { x: 53.0, y: 80.4, width: 14.0, height: 14.0 }]",
];

/// **The ring's place, on every kind, both labels, both sizes, every preset** (RFC-151 R-3; row 2 and row 10 of the evidence
/// plan): the run of ring-colored pixels ends `inset + 2` px in and is 2 px long (4 device pixels), longer only on
/// `ONE_THICK_EDGE`; it is **not the hovered frame's pixel** (the press is visible), it holds **3:1 against the fill just inside
/// it**; and **the same kind has the same place for "Save" and "Ågjy"**, at both sizes (the place follows from the control).
///
/// **What it would not catch:** a ring in the wrong color (the label's: `ring_tests`), and a ring on the left edge only.
#[test]
fn the_pressed_ring_is_where_its_padding_puts_it_on_every_kind() {
    let failures = sweep_cells(|kind, label, cname, c| {
        let mut out = Vec::new();
        let what = format!("{} {label} {cname}", kind.name);
        let (start, len, colour) = ring_run(&c.pressed, c.bounds, kind.inset);
        let (want_start, want_len) = (kind.inset * SCALE, 2 * SCALE);
        let thick = ONE_THICK_EDGE.contains(&kind.name);
        let long_enough = if thick {
            len + RING_TOLERANCE >= want_len
        } else {
            len.abs_diff(want_len) <= RING_TOLERANCE
        };
        // A thick edge runs into the control's own line, so it starts earlier; the end is where the ring's inset ends.
        let place = if thick {
            (start + len).abs_diff(want_start + want_len) <= RING_TOLERANCE
        } else {
            start.abs_diff(want_start) <= RING_TOLERANCE
        };
        if !long_enough || !place {
            out.push(format!(
                "{what}: the ring is {len} device px long from {start}; wanted {want_len} from {want_start}"
            ));
        }
        let x0 = (c.bounds.x * SCALE as f32).round() as usize;
        let y = ((c.bounds.y + c.bounds.height / 2.0) * SCALE as f32) as usize;
        if near(c.hovered.at(x0 + start + len / 2, y), colour) {
            out.push(format!(
                "{what}: the hovered frame has the ring's pixel already: the press shows nothing there"
            ));
        }
        let fill = inside_of(&c.pressed, c.bounds, start, len);
        let ratio = contrast(colour, fill);
        if ratio < 3.0 {
            out.push(format!(
                "{what}: the ring is {ratio:.2}:1 against the fill inside it"
            ));
        }
        out
    });
    assert!(
        failures.is_empty(),
        "{} cells:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

/// **The same place for "Save" and "Ågjy"** (row 10 as F's rule): per kind and cell, the ring's start and length are equal for the
/// two labels. (`the_pressed_ring_is_where_its_padding_puts_it_on_every_kind` fixes the place; this fixes that the words do not move it.)
#[test]
fn the_place_does_not_depend_on_the_words() {
    let ks = kinds();
    let cs = cells();
    let nc = cs.len();
    let work: Vec<(usize, usize)> = (0..ks.len())
        .flat_map(|k| (0..nc).map(move |c| (k, c)))
        .collect();
    let out: Vec<Option<String>> = common::par::map(&work, |(k, c)| {
        let (kind, (cname, t)) = (&ks[*k], &cs[*c]);
        let places: Vec<_> = LABELS
            .iter()
            .map(|(_, label)| {
                let cell = cell(kind, t, label);
                let (start, len, _) = ring_run(&cell.pressed, cell.bounds, kind.inset);
                (start, len)
            })
            .collect();
        // The end of the ring is its place; its start is read too, except where the ring runs into the control's own line.
        let end = |p: (usize, usize)| p.0 + p.1;
        let apart = end(places[0]).abs_diff(end(places[1])) > RING_TOLERANCE
            || (!ONE_THICK_EDGE.contains(&kind.name)
                && (places[0].0.abs_diff(places[1].0) > RING_TOLERANCE
                    || places[0].1.abs_diff(places[1].1) > RING_TOLERANCE));
        apart.then(|| format!("{} {cname}: {places:?}", kind.name))
    });
    let failures: Vec<String> = out.into_iter().flatten().collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// **Pressed differs from hovered, and a press takes no room** (rows 1 and 4): on every kind and cell the pressed frame differs from
/// the hovered one (`light_aaa` and `dark_aaa` draw the same fill for both, so the ring is what tells them apart), **and nothing
/// outside the control's bounds changes** (the ring takes no room and draws nothing outside).
#[test]
fn a_press_differs_from_a_hover_and_changes_nothing_outside_the_control() {
    let failures = sweep_cells(|kind, label, cname, c| {
        let mut out = Vec::new();
        let what = format!("{} {label} {cname}", kind.name);
        if differing(&c.hovered, &c.pressed) == 0 {
            out.push(format!("{what}: pressed is hovered"));
        }
        let n = outside_differing(&c.hovered, &c.pressed, c.bounds);
        if n != 0 {
            out.push(format!(
                "{what}: {n} bytes outside the control change when it is pressed"
            ));
        }
        out
    });
    assert!(
        failures.is_empty(),
        "{} cells:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

/// **The kinds whose press drew nothing before show it now** (the toast's close, the select and a side-bar item among them):
/// the pressed frame differs from the **rest** frame, on every cell.
#[test]
fn every_kind_shows_a_press_against_rest() {
    let failures = sweep_cells(|kind, label, cname, c| {
        (differing(&c.rest, &c.pressed) == 0)
            .then(|| format!("{} {label} {cname}: pressed is rest", kind.name))
            .into_iter()
            .collect()
    });
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// **Where the ring meets something** (the review's costs, by name): the pixels of the ring's band that are not the fill in the
/// frame at rest, read on the top and the bottom side (the middle eighth of the columns). The kinds
/// that meet something are exactly `MEETINGS`: a link's underline, and the foot of the name in a side bar with names beneath **at 100 %
/// text**. A third fails this test, and one of these that stops meeting fails it too. **The select's own border is not a meeting:** the
/// ring lies against the control's own line, with no gap, as on an outlined chip, and reads as one thick edge; that is held by
/// `the_ring_lies_against_the_controls_own_border_on_exactly_the_outlined_kinds`.
///
/// **What it would not catch:** a meeting at a corner; a meeting with something fainter than 40/255 of the fill.
#[test]
fn the_ring_meets_exactly_what_the_book_names_besides_a_border() {
    use std::collections::BTreeSet;
    let hits: Vec<Option<(String, bool)>> = {
        let ks = kinds();
        let cs: Vec<_> = cells().into_iter().collect();
        let nc = cs.len();
        let work: Vec<(usize, usize, usize)> = (0..ks.len())
            .flat_map(|k| (0..LABELS.len()).flat_map(move |l| (0..nc).map(move |c| (k, l, c))))
            .collect();
        common::par::map(&work, |(k, l, c)| {
            let (kind, (_, label), (cname, t)) = (&ks[*k], LABELS[*l], &cs[*c]);
            let cell = cell(kind, t, label);
            let inset = kind.inset;
            met(&cell.rest, cell.bounds, inset).then(|| {
                (
                    format!("{} @{}", kind.name, &cname[cname.len() - 4..]),
                    true,
                )
            })
        })
    };
    let seen: BTreeSet<String> = hits.into_iter().flatten().map(|(s, _)| s).collect();
    let by_kind: BTreeSet<&str> = seen.iter().map(|s| s.split(' ').next().unwrap()).collect();
    let want: BTreeSet<&str> = MEETINGS.iter().copied().collect();
    assert_eq!(
        by_kind, want,
        "the kinds whose ring meets something: {seen:?}"
    );
    assert!(
        seen.contains("sidebar-beneath @100%"),
        "the side bar's name is met at 100 % text: {seen:?}"
    );
}

/// Whether anything in the ring's band, on the middle quarter of a side, differs from the fill by 40/255 or more, **at rest**.
fn met(rest: &Shot, b: Rectangle, inset: usize) -> bool {
    let s = SCALE as f32;
    let (x0, y0) = ((b.x * s).round() as i32, (b.y * s).round() as i32);
    let (w, h) = ((b.width * s).round() as i32, (b.height * s).round() as i32);
    // The fill: the pixel just inside the band on the middle of the left side.
    let fill = rest.at(
        (x0 + ((inset + 2) * SCALE) as i32) as usize,
        (y0 + h / 2) as usize,
    );
    let far = |p: [u8; 4]| {
        (0..3)
            .map(|i| (i32::from(p[i]) - i32::from(fill[i])).abs())
            .max()
            .unwrap()
            >= 40
    };
    // The band starts half a pixel in: an outline's own edge (a chip's, 1 px at the control's edge) anti-aliases into the band's first
    // device pixel, and is the control's edge and not something the ring meets.
    let (band_lo, band_hi) = ((inset * SCALE + 1) as i32, ((inset + 2) * SCALE) as i32);
    // Each of the four sides, the middle eighth of it (a pill's edge curves away from its middle, and its own border would run through
    // the band anywhere else).
    for d in band_lo..band_hi {
        for y in (y0 + 7 * h / 16)..(y0 + 9 * h / 16) {
            if far(rest.at((x0 + d) as usize, y as usize))
                || far(rest.at((x0 + w - 1 - d) as usize, y as usize))
            {
                return true;
            }
        }
        for x in (x0 + 7 * w / 16)..(x0 + 9 * w / 16) {
            if far(rest.at(x as usize, (y0 + d) as usize))
                || far(rest.at(x as usize, (y0 + h - 1 - d) as usize))
            {
                return true;
            }
        }
    }
    false
}

/// Whether the control's **own line** is on the two device pixels just outside the ring's band (top and bottom, the middle eighth of the
/// columns), **at rest**: only a 1 px-in kind has such pixels (a 3 px-in kind's are its padding).
fn border_beside(rest: &Shot, b: Rectangle, inset: usize) -> bool {
    let s = SCALE as f32;
    let (x0, y0) = ((b.x * s).round() as i32, (b.y * s).round() as i32);
    let (w, h) = ((b.width * s).round() as i32, (b.height * s).round() as i32);
    let fill = rest.at(
        (x0 + 3 * w / 8) as usize,
        (y0 + ((inset + 2) * SCALE) as i32) as usize,
    );
    let far = |p: [u8; 4]| (0..3).any(|i| (i32::from(p[i]) - i32::from(fill[i])).abs() >= 40);
    let lo = (inset * SCALE).saturating_sub(2) as i32;
    (lo..(inset * SCALE) as i32).any(|d| {
        (x0 + 7 * w / 16..x0 + 9 * w / 16).any(|x| {
            far(rest.at(x as usize, (y0 + d) as usize))
                || far(rest.at(x as usize, (y0 + h - 1 - d) as usize))
        })
    })
}

/// **The ring lies against the control's own line** (the review's cost: "on an outlined chip, select or checkbox the ring sits
/// against the control's own border and reads as one thick edge"): the kinds with a line on the two device pixels just
/// outside the ring are exactly `LINE_BESIDE_THE_RING`, at both sizes. **What it would not catch:** a border fainter than 40/255 of the fill; a kind whose border is not on its top or bottom.
#[test]
fn the_ring_lies_against_the_controls_own_border_on_exactly_the_outlined_kinds() {
    use std::collections::BTreeSet;
    let ks = kinds();
    let cs = cells();
    let nc = cs.len();
    let work: Vec<(usize, usize, usize)> = (0..ks.len())
        .flat_map(|k| (0..LABELS.len()).flat_map(move |l| (0..nc).map(move |c| (k, l, c))))
        .collect();
    let hits: Vec<Option<String>> = common::par::map(&work, |(k, l, c)| {
        let (kind, (_, label), (cname, t)) = (&ks[*k], LABELS[*l], &cs[*c]);
        let cell = cell(kind, t, label);
        border_beside(&cell.rest, cell.bounds, kind.inset)
            .then(|| format!("{} {cname} {label}", kind.name))
    });
    let seen: Vec<String> = hits.into_iter().flatten().collect();
    let by_kind: BTreeSet<&str> = seen.iter().map(|s| s.split(' ').next().unwrap()).collect();
    let want: BTreeSet<&str> = LINE_BESIDE_THE_RING.iter().copied().collect();
    // **`tab-active` is renderer-dependent** (its underline is beside the ring's outer edge on tiny-skia, a hair off it on wgpu), so
    // it may be there or not; every other kind must be, exactly.
    let by_kind: BTreeSet<&str> = by_kind.into_iter().filter(|k| *k != "tab-active").collect();
    let want: BTreeSet<&str> = want.into_iter().filter(|k| *k != "tab-active").collect();
    assert_eq!(
        by_kind, want,
        "kinds with a line of their own beside the ring"
    );
    // The outlined kinds have it in every cell, on every preset (a kind that has it on some presets only is a different finding).
    for kind in [
        "chip-unselected",
        "filter-unselected",
        "chip-remove",
        "select",
    ] {
        let n = seen
            .iter()
            .filter(|s| s.starts_with(&format!("{kind} ")))
            .count();
        assert_eq!(
            n,
            nc * LABELS.len(),
            "{kind}: {n} cells have a border beside the ring"
        );
    }
}

/// **Pointer, touch and key draw the same ring** (row 3), on every kind (Save, 100 %, every preset): inside the control's bounds
/// the three pressed frames are equal; **the pointer's and the touch's have nothing outside the bounds** that the hovered frame
/// has not, **the key's has the focus ring there** (a key press has both, a pointer press only the pressed look).
#[test]
fn pointer_touch_and_key_draw_the_same_ring() {
    let ks = kinds();
    let t: Vec<(&'static str, &'static Tokens)> = common::par::presets()
        .iter()
        .map(|(n, t)| leaked(n, t, 1.0))
        .collect();
    let work: Vec<(usize, usize)> = (0..ks.len())
        .flat_map(|k| (0..t.len()).map(move |p| (k, p)))
        .collect();
    let out: Vec<Vec<String>> = common::par::map(&work, |(k, p)| {
        let (kind, (preset, tokens)) = (&ks[*k], t[*p]);
        let theme = sweep::design_theme(tokens);
        let what = format!("{} {preset}", kind.name);
        let mut out = Vec::new();
        let inside = |s: &Shot, b: Rectangle| -> Vec<u8> {
            let (x0, x1) = (
                (b.x * SCALE as f32) as usize,
                ((b.x + b.width) * SCALE as f32) as usize,
            );
            let (y0, y1) = (
                (b.y * SCALE as f32) as usize,
                ((b.y + b.height) * SCALE as f32) as usize,
            );
            // **Not the corners** (8 px square): a key press also has the focus ring, whose corner arcs (the style's radius, not
            // enlarged by the offset) pass inside the control's box on a pill or a rounded control.
            let corner = 8 * SCALE;
            (y0..y1)
                .flat_map(|y| {
                    (x0..x1)
                        .filter(move |x| {
                            let dx = (x - x0).min(x1 - 1 - x);
                            let dy = (y - y0).min(y1 - 1 - y);
                            !(dx < corner && dy < corner)
                        })
                        .flat_map(move |x| s.at(x, y))
                })
                .collect()
        };
        // pointer
        let (mut rig, b, _) = drawn(kind, tokens, "Save");
        rig.point_at(Some(centre(b)));
        let hovered = Shot::of(&mut rig, &theme);
        rig.left_button(true);
        let pointer = Shot::of(&mut rig, &theme);
        // touch
        let (mut rig, b2, _) = drawn(kind, tokens, "Save");
        rig.point_at(Some(centre(b2)));
        let _ = rig.batch(&[iced_runtime::core::Event::Touch(
            iced::touch::Event::FingerPressed {
                id: iced::touch::Finger(1),
                position: centre(b2),
            },
        )]);
        let touch = Shot::of(&mut rig, &theme);
        // key: the pointer away, the control focused, Space down
        let (mut rig, b3, _) = drawn(kind, tokens, "Save");
        let rest = Shot::of(&mut rig, &theme);
        rig.focus_at(kind.target);
        let _ = rig.press_on(
            iced::keyboard::Key::Named(iced::keyboard::key::Named::Space),
            iced::keyboard::key::Physical::Code(iced::keyboard::key::Code::Space),
            iced::keyboard::Modifiers::empty(),
        );
        let key = Shot::of(&mut rig, &theme);
        if inside(&pointer, b) != inside(&touch, b2) {
            out.push(format!(
                "{what}: the touch press differs from the pointer's inside the control"
            ));
        }
        if inside(&pointer, b) != inside(&key, b3) {
            out.push(format!(
                "{what}: the key press differs from the pointer's inside the control"
            ));
        }
        if outside_differing(&hovered, &pointer, b) != 0
            || outside_differing(&hovered, &touch, b) != 0
        {
            out.push(format!(
                "{what}: a pointer or touch press draws outside the control"
            ));
        }
        if outside_differing(&rest, &key, b3) == 0 {
            out.push(format!(
                "{what}: a key press has no focus ring outside the control"
            ));
        }
        out
    });
    let failures: Vec<String> = out.into_iter().flatten().collect();
    assert!(
        failures.is_empty(),
        "{} cells:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

/// **Nothing moves** (row 4): the focus targets' bounds and every text run's bounds are the same at rest and pressed, by the
/// pointer and by the key, on every kind (Save, 100 % and 200 %, light).
#[test]
fn a_press_moves_nothing_on_any_kind() {
    let ks = kinds();
    let tokens = common::par::presets();
    let (preset, light) = tokens
        .iter()
        .find(|(n, _)| *n == "light")
        .expect("the light preset is run");
    let mut failures = Vec::new();
    for step in STEPS {
        let (_, t) = leaked(preset, light, step);
        for kind in &ks {
            for how in ["pointer", "key"] {
                let (mut rig, b, _) = drawn(kind, t, "Save");
                let rest = (
                    rig.targets().iter().map(|t| t.bounds).collect::<Vec<_>>(),
                    rig.text_runs(),
                );
                if how == "pointer" {
                    rig.point_at(Some(centre(b)));
                    rig.left_button(true);
                } else {
                    rig.focus_at(kind.target);
                    let _ = rig.press_on(
                        iced::keyboard::Key::Named(iced::keyboard::key::Named::Space),
                        iced::keyboard::key::Physical::Code(iced::keyboard::key::Code::Space),
                        iced::keyboard::Modifiers::empty(),
                    );
                }
                rig.redraw();
                let pressed = (
                    rig.targets().iter().map(|t| t.bounds).collect::<Vec<_>>(),
                    rig.text_runs(),
                );
                if rest != pressed {
                    failures.push(format!(
                        "{} {how} @{}%: the bounds or text runs moved",
                        kind.name,
                        (step * 100.0) as u32
                    ));
                }
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// **A disabled control and a `focus_only` one draw no ring** (row 9): a disabled `design::control`, a radio group and a slider
/// (the two `focus_only` controls snora draws) are pressed at their middle, and the band the ring would occupy is as it is hovered.
/// (A text input is iced's own widget, not a `Control`: it presses nothing and shows its focus edge.)
#[test]
fn disabled_and_focus_only_controls_draw_no_ring() {
    let tokens = common::par::presets();
    let mut failures = Vec::new();
    for (preset, t) in &tokens {
        let t: &'static Tokens = Box::leak(Box::new(t.clone()));
        let theme = sweep::design_theme(t);
        let makes: Vec<(&str, Element<'static, Msg>)> = vec![
            (
                "disabled control",
                inert(
                    snora::design::control(t, iced::widget::text("Save"), d())
                        .on_press_maybe(None)
                        .into(),
                ),
            ),
            (
                "radio group",
                inert(
                    snora::design::radio_group(t, ["One", "Two"], Some(&"One"), |_| Msg::Go, d())
                        .into(),
                ),
            ),
            (
                "slider",
                inert(snora::design::slider(t, 0.0..=10.0, 5.0, |_| Msg::Go, d()).into()),
            ),
        ];
        for (name, root) in makes {
            let mut rig = Rig::sized_hosted(root, WINDOW, 16.0);
            // A disabled control is not a focus target: it is pressed where its words are, and its whole frame must stay as hovered.
            let Some(b) = rig.targets().first().map(|t| t.bounds) else {
                let at = rig
                    .text_runs()
                    .first()
                    .map(|(_, b)| centre(*b))
                    .expect("its words");
                rig.point_at(Some(at));
                let hovered = Shot::of(&mut rig, &theme);
                rig.left_button(true);
                let pressed = Shot::of(&mut rig, &theme);
                if differing(&hovered, &pressed) != 0 {
                    failures.push(format!("{preset} {name}: pressing changes the frame"));
                }
                continue;
            };
            rig.point_at(Some(centre(b)));
            let hovered = Shot::of(&mut rig, &theme);
            rig.left_button(true);
            let pressed = Shot::of(&mut rig, &theme);
            // The ring's band on the left edge, 1 and 3 px in, at the middle row.
            let x0 = (b.x * SCALE as f32).round() as usize;
            let y = ((b.y + b.height / 2.0) * SCALE as f32) as usize;
            for col in SCALE..5 * SCALE {
                if hovered.at(x0 + col, y) != pressed.at(x0 + col, y) {
                    failures.push(format!(
                        "{preset} {name}: device column {col} of the edge changes when pressed"
                    ));
                }
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
