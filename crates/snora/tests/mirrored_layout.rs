//! RFC-132: **the order is logical, and the positions mirror.**
//!
//! Under both directions a row's children sit in reading order in the tree, and under RTL the row
//! places them from the right edge. So a picture under RTL is the left-to-right picture reflected
//! (R-1 to R-3), Tab goes start to end under both, a change of direction keeps every widget's state,
//! and the one directional glyph snora draws flips (R-4).
//!
//! **Everything here is read from what the tree reports** (bounds from `Operation`s, the pixels that
//! change on a hover, the focus target after a Tab), never from how the widgets are built: a row that
//! reorders its children and a row that places them can be told apart only by looking.
//!
//! The mirror law, used throughout: an element at `x`, `w` wide, inside `[lo, hi]` under LTR is at
//! `lo + hi - x - w` under RTL, within a pixel.
//!
//! The renderer follows `ICED_TEST_BACKEND` (default tiny-skia); layout bounds do not depend on it.
#![cfg(all(feature = "widgets", feature = "design"))]
mod common;

use std::sync::{Arc, Mutex};

use common::removal::{Rig, answered};
use iced::keyboard::Modifiers;
use iced::keyboard::key::Named;
use iced::widget::{column, container, row, scrollable, text};
use iced::{Element, Length, Rectangle};
use iced_runtime::core::widget::{Id, Operation};
use snora::design::{Tokens, widget as dw};
use snora::widget::SideBarLabels;
use snora::{
    AppLayout, BreadcrumbAction, Crumb, Icon, LayoutDirection, Menu, MenuAction, MenuItem, SideBar,
    SideBarItem, Tab, TabAction, TabBar, Toast, ToastIntent, ToastPosition,
};
use snora_interaction::MirroredRow;

const W: f32 = 800.0;
const DIRS: [LayoutDirection; 2] = [LayoutDirection::Ltr, LayoutDirection::Rtl];

#[derive(Debug, Clone, PartialEq)]
enum Msg {
    Go,
    Menu(MenuAction<u8, u8>),
    Tab(TabAction<u8>),
    Crumb(BreadcrumbAction<u8>),
}
static ON_MENU: fn(MenuAction<u8, u8>) -> Msg = Msg::Menu;
static ON_TAB: fn(TabAction<u8>) -> Msg = Msg::Tab;
static ON_CRUMB: fn(BreadcrumbAction<u8>) -> Msg = Msg::Crumb;

fn tokens() -> &'static Tokens {
    Box::leak(Box::new(Tokens::light()))
}

// ---- readers ----------------------------------------------------------------------------------------------------------

fn container_bounds(rig: &mut Rig<Msg>, wanted: &'static str) -> Rectangle {
    struct Find(&'static str, Arc<Mutex<Option<Rectangle>>>);
    impl Operation for Find {
        fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
            operate(self);
        }
        fn container(&mut self, id: Option<&Id>, bounds: Rectangle) {
            if id.is_some_and(|i| *i == Id::new(self.0)) {
                *self.1.lock().unwrap() = Some(bounds);
            }
        }
    }
    let out = Arc::new(Mutex::new(None));
    rig.run(Box::new(Find(wanted, out.clone())));
    let found = *out.lock().unwrap();
    found.unwrap_or_else(|| panic!("no container {wanted:?} in the tree"))
}

/// Every text in the tree, with its bounds, in tree order.
fn texts(rig: &mut Rig<Msg>) -> Vec<(String, Rectangle)> {
    struct Collect(Arc<Mutex<Vec<(String, Rectangle)>>>);
    impl Operation for Collect {
        fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
            operate(self);
        }
        fn text(&mut self, _id: Option<&Id>, bounds: Rectangle, text: &str) {
            self.0.lock().unwrap().push((text.to_owned(), bounds));
        }
    }
    let out = Arc::new(Mutex::new(Vec::new()));
    rig.run(Box::new(Collect(out.clone())));
    out.lock().unwrap().clone()
}

fn bounds_of(rig: &mut Rig<Msg>, wanted: &str) -> Rectangle {
    texts(rig)
        .into_iter()
        .find(|(s, _)| s == wanted)
        .unwrap_or_else(|| panic!("no text {wanted:?}"))
        .1
}

/// The text a focus target holds: every text whose centre is inside it.
fn label_of(target: Rectangle, tx: &[(String, Rectangle)]) -> String {
    tx.iter()
        .filter(|(_, b)| {
            let (cx, cy) = (b.x + b.width / 2.0, b.y + b.height / 2.0);
            cx >= target.x
                && cx <= target.x + target.width
                && cy >= target.y
                && cy <= target.y + target.height
        })
        .map(|(s, _)| s.as_str())
        .collect::<Vec<_>>()
        .join("+")
}

/// Press Tab once per target and name each target focused, in the order Tab visited them.
fn tab_walk(rig: &mut Rig<Msg>) -> Vec<String> {
    let tx = texts(rig);
    let n = rig.targets().len();
    (0..n)
        .map(|_| {
            rig.tab(false);
            let focused = rig.focused();
            let targets = rig.targets();
            focused
                .first()
                .map(|i| label_of(targets[*i].bounds, &tx))
                .unwrap_or_else(|| "(nothing)".into())
        })
        .collect()
}

// ---- the law ----------------------------------------------------------------------------------------------------------

/// `ltr` and `rtl` are the same element in the two frames; both frames' span is `[lo, hi]`.
#[track_caller]
fn assert_mirrored(what: &str, ltr: Rectangle, rtl: Rectangle, lo: f32, hi: f32) {
    let want = lo + hi - ltr.x - ltr.width;
    assert!(
        (rtl.x - want).abs() <= 1.0 && (rtl.width - ltr.width).abs() <= 1.0,
        "{what}: x {:.0}..{:.0} under LTR should be x {want:.0}..{:.0} under RTL (the mirror about {lo:.0}..{hi:.0}), \
         but it is x {:.0}..{:.0}",
        ltr.x,
        ltr.x + ltr.width,
        want + ltr.width,
        rtl.x,
        rtl.x + rtl.width,
    );
}

/// Every text the two frames share, by string (a reordered tree has another order, which is not the
/// question here), mirrored about `[lo, hi]`. Repeated strings pair by occurrence.
#[track_caller]
fn assert_all_texts_mirrored(
    what: &str,
    ltr: &[(String, Rectangle)],
    rtl: &[(String, Rectangle)],
    skip: &[&str],
    lo: f32,
    hi: f32,
) {
    let mut used = vec![false; rtl.len()];
    let mut checked = 0;
    for (s, a) in ltr {
        if skip.contains(&s.as_str()) {
            continue;
        }
        let j = (0..rtl.len())
            .find(|j| !used[*j] && rtl[*j].0 == *s)
            .unwrap_or_else(|| {
                panic!("{what}: {s:?} is in the left-to-right frame and not the other")
            });
        used[j] = true;
        assert_mirrored(&format!("{what}: {s:?}"), *a, rtl[j].1, lo, hi);
        checked += 1;
    }
    assert!(checked > 0, "{what}: nothing was compared");
}

// ---- scenes -----------------------------------------------------------------------------------------------------------

fn menu(id: u8, label: &str, items: u8) -> Menu<u8, u8> {
    Menu {
        id,
        label: label.into(),
        icon: None,
        items: (0..items)
            .map(|i| MenuItem {
                menu_id: id,
                id: i,
                label: format!("{label}{i}"),
                icon: None,
            })
            .collect(),
    }
}

fn flip_button() -> Element<'static, Msg> {
    snora::control(text("Flip"), snora::LayoutDirection::Ltr)
        .on_press(Msg::Go)
        .into()
}

fn header(
    dir: LayoutDirection,
    design: bool,
    menus: usize,
    end: bool,
    open: Option<u8>,
) -> Element<'static, Msg> {
    let ms: Vec<_> = (0..menus as u8)
        .map(|i| menu(i, &format!("Menu{i}"), 2))
        .collect();
    let end = end.then(flip_button);
    if design {
        dw::app_header(tokens(), "App title", ms, &ON_MENU, open.as_ref(), end, dir)
    } else {
        snora::widget::app_header("App title", ms, &ON_MENU, open.as_ref(), end, dir)
    }
}

fn page() -> Element<'static, Msg> {
    column![
        snora::control(text("Body A"), snora::LayoutDirection::Ltr).on_press(Msg::Go),
        snora::control(text("Body B"), snora::LayoutDirection::Ltr).on_press(Msg::Go)
    ]
    .into()
}

fn rail(n: u8) -> SideBar<Msg, u8> {
    SideBar {
        items: (0..n)
            .map(|i| SideBarItem {
                view_id: i,
                icon: Icon::Text(format!("{}", i + 1)),
                tooltip: format!("Item{i}"),
                on_press: Msg::Go,
            })
            .collect(),
        active: 0,
    }
}

/// The whole skeleton: a header with a menu and an end control, a rail, a body of two controls, and a footer control.
fn skeleton(dir: LayoutDirection, labels: SideBarLabels) -> Element<'static, Msg> {
    let l = AppLayout::new(page())
        .header(header(dir, false, 1, true, None))
        .side_bar(snora::widget::app_side_bar_with(rail(2), dir, labels))
        .footer(snora::widget::app_footer(
            snora::control(text("Foot"), snora::LayoutDirection::Ltr)
                .on_press(Msg::Go)
                .into(),
            snora::LayoutDirection::Ltr,
        ))
        .direction(dir);
    snora::render(l)
}

fn tab_bar(dir: LayoutDirection, design: bool, icon: bool) -> Element<'static, Msg> {
    let bar = TabBar {
        tabs: (0..4u8)
            .map(|i| Tab {
                id: i,
                label: format!("Tab{i}"),
                icon: (icon && i == 1).then(|| Icon::Text("★".into())),
            })
            .collect(),
        active: 1,
    };
    if design {
        dw::app_tab_bar(tokens(), bar, &ON_TAB, dir)
    } else {
        snora::widget::app_tab_bar(bar, &ON_TAB, dir)
    }
}

fn crumbs(dir: LayoutDirection) -> Element<'static, Msg> {
    let trail = vec![
        Crumb::ancestor(0u8, "Root"),
        Crumb::ancestor(1, "Mid"),
        Crumb::leaf(2, "Here"),
    ];
    snora::widget::app_breadcrumb(trail, &ON_CRUMB, dir)
}

fn scene_rig(make: impl Fn(LayoutDirection) -> Element<'static, Msg>) -> [Rig<Msg>; 2] {
    [Rig::new(make(DIRS[0])), Rig::new(make(DIRS[1]))]
}

// ---- R-1: the row ------------------------------------------------------------------------------------------------------

/// **R-1: a mirrored row places its direct children from the right, and keeps their order in the tree.**
/// Spacing, padding and a `Fill` child are the cases a reflection could get wrong.
#[test]
fn a_mirrored_row_places_its_children_from_the_right_and_keeps_their_order() {
    let build = |mirrored: bool| -> Element<'static, Msg> {
        let r = row![
            container(text("first"))
                .width(Length::Fixed(60.0))
                .id("first"),
            container(text("second")).width(Length::Fill).id("second"),
            container(text("third"))
                .width(Length::Fixed(90.0))
                .id("third"),
        ]
        .spacing(7)
        .padding([0, 11]);
        container(MirroredRow::new(r, mirrored))
            .width(Length::Fill)
            .into()
    };
    let mut ltr = Rig::new(build(false));
    let mut rtl = Rig::new(build(true));
    // The tree order is the same: reflection moves positions only.
    let order = |rig: &mut Rig<Msg>| texts(rig).into_iter().map(|x| x.0).collect::<Vec<_>>();
    assert_eq!(
        order(&mut ltr),
        order(&mut rtl),
        "the children stay in logical order"
    );
    // The cells are reflected (a cell's own text is not: it is the cell's content).
    for id in ["first", "second", "third"] {
        let (a, b) = (
            container_bounds(&mut ltr, id),
            container_bounds(&mut rtl, id),
        );
        assert_mirrored(&format!("the {id} cell"), a, b, 0.0, W);
    }
    // And it is a reflection, not a no-op: the first cell is at the left under one, the right under the other.
    let (a, b) = (
        container_bounds(&mut ltr, "first"),
        container_bounds(&mut rtl, "first"),
    );
    assert!(a.x < 100.0 && b.x > 600.0, "first cell: {a:?} / {b:?}");
}

/// **A row that is not mirrored is the row it wraps**, to the pixel: this is what keeps every left-to-right
/// frame as it was. (The before-and-after table for the widgets themselves is in the request's `evidence/`.)
#[test]
fn an_unmirrored_row_is_the_row_it_wraps_to_the_pixel() {
    let plain = || {
        row![
            container(text("a")).width(Length::Fixed(60.0)),
            container(text("b")).width(Length::Fill),
            snora::control(text("c"), snora::LayoutDirection::Ltr).on_press(Msg::Go),
        ]
        .spacing(5)
        .padding(9)
    };
    let mut wrapped: Rig<Msg> = Rig::new(MirroredRow::new(plain(), false).into());
    let mut bare: Rig<Msg> = Rig::new(plain().into());
    assert_eq!(wrapped.frame(), bare.frame(), "the pixels");
    let (a, b) = (texts(&mut wrapped), texts(&mut bare));
    assert_eq!(a.len(), b.len());
    for (x, y) in a.iter().zip(&b) {
        assert_eq!((&x.0, x.1), (&y.0, y.1), "the bounds");
    }
    // `row_dir` under LTR is a plain row too.
    let two = |wrapped: bool| -> Element<'static, Msg> {
        if wrapped {
            snora::direction::row_dir(
                LayoutDirection::Ltr,
                text("start"),
                container(text("end")).width(Length::Fill),
            )
            .spacing(3)
            .into()
        } else {
            row![text("start"), container(text("end")).width(Length::Fill)]
                .spacing(3)
                .into()
        }
    };
    assert_eq!(
        Rig::new(two(true)).frame(),
        Rig::new(two(false)).frame(),
        "row_dir under LTR"
    );
}

/// `row_dir` and `row_dir_three`: the order in the tree is `start`, `end` (and the centre between) under both
/// directions, and the positions mirror.
#[test]
fn row_dir_and_row_dir_three_keep_logical_order_and_mirror_the_positions() {
    use snora::direction::{row_dir, row_dir_three};
    let two = |dir| -> Element<'static, Msg> {
        container(row_dir(dir, text("start"), text("end")).spacing(10))
            .width(Length::Fill)
            .into()
    };
    let three = |dir| -> Element<'static, Msg> {
        container(row_dir_three(dir, text("start"), text("middle"), text("end")).spacing(10))
            .width(Length::Fill)
            .into()
    };
    for (what, make) in [
        ("row_dir", &two as &dyn Fn(_) -> _),
        ("row_dir_three", &three),
    ] {
        let [mut ltr, mut rtl] = scene_rig(make);
        let (l, r) = (texts(&mut ltr), texts(&mut rtl));
        assert_eq!(
            l.iter().map(|x| &x.0).collect::<Vec<_>>(),
            r.iter().map(|x| &x.0).collect::<Vec<_>>(),
            "{what}: the tree order"
        );
        // A `Shrink` row is reflected about its own width, then sits where its container puts it. The container here is
        // `Fill`, and the row shrinks: both frames put it at the left, so compare the order of positions instead.
        assert_order_mirrors(what, &l, &r);
    }
}

/// **The law for a row that shrinks** (`row_dir`, `row_dir_three`): it sits at the left in both frames, so its
/// positions cannot be mirrored about the window, and what is mirrored is the **order**: left to right under LTR,
/// right to left under RTL, over the same children in the same tree order. Named, so that `direction_guard.rs`
/// can tell this reading from an assertion that merely mentions `Rtl`.
#[track_caller]
fn assert_order_mirrors(what: &str, ltr: &[(String, Rectangle)], rtl: &[(String, Rectangle)]) {
    let xs = |t: &[(String, Rectangle)]| t.iter().map(|x| x.1.x).collect::<Vec<_>>();
    assert!(
        xs(ltr).windows(2).all(|p| p[0] < p[1]),
        "{what}: LTR left to right {:?}",
        xs(ltr)
    );
    assert!(
        xs(rtl).windows(2).all(|p| p[0] > p[1]),
        "{what}: RTL right to left {:?}",
        xs(rtl)
    );
}

/// **P52 (audit 0.69 B, T-1): `LogicalRow`'s padding is logical.** The sentence it holds (`LogicalRow::padding`,
/// `snora-widgets/src/direction.rs`): "It is logical too: a left padding under LTR is the same padding on the right
/// under RTL, since the whole row is reflected."
///
/// A `Fill` row with **10 px of padding on its left side only** and one 60 px cell, in an 800 px window: under LTR the
/// cell's left edge is at 10 (the start edge is the left), and under RTL its right edge is at 790 (the start edge is
/// the right), so the cell is 10 px from the start edge under both. The premise is the row that was not given the
/// padding: its cell is at 0 and at 800, so the 10 px is the padding's.
///
/// **What it would not catch:** padding on the top or the bottom (not mirrored, and not read here); a row that is not
/// `Fill` wide, which is reflected about its own width and stays at the left (the law `assert_order_mirrors` holds).
#[test]
fn a_logical_rows_padding_is_on_the_start_side_under_both_directions() {
    use iced::Padding;
    use snora::direction::LogicalRow;
    let build = |dir: LayoutDirection, padded: bool| -> Element<'static, Msg> {
        let mut r = LogicalRow::new(dir).width(Length::Fill).push(
            container(text("cell"))
                .width(Length::Fixed(60.0))
                .id("cell"),
        );
        if padded {
            r = r.padding(Padding::ZERO.left(10.0));
        }
        container(r).width(Length::Fill).into()
    };
    // (direction, padded) -> the cell's start-side edge: its left under LTR, its right under RTL.
    let expected: [(LayoutDirection, bool, f32); 4] = [
        (LayoutDirection::Ltr, false, 0.0),
        (LayoutDirection::Rtl, false, 800.0),
        (LayoutDirection::Ltr, true, 10.0),
        (LayoutDirection::Rtl, true, 790.0),
    ];
    for (dir, padded, want) in expected {
        let cell = container_bounds(&mut Rig::new(build(dir, padded)), "cell");
        let edge = match dir {
            LayoutDirection::Ltr => cell.x,
            LayoutDirection::Rtl => cell.x + cell.width,
        };
        assert!(
            (edge - want).abs() <= 0.5,
            "{dir:?}, {}: the cell's start-side edge is at {edge:.1}, expected {want:.1} (the padding is \
             given on the left, which is the start side under LTR and must be the right under RTL); cell {cell:?}",
            if padded {
                "10 px of left padding"
            } else {
                "no padding"
            },
        );
    }
}

// ---- R-1, R-3: each place snora mirrors ---------------------------------------------------------------------------------

/// **The skeleton**: the sidebar and the body swap sides, and the rail's own contents mirror with it.
#[test]
fn the_skeleton_is_a_mirror_image() {
    let [mut ltr, mut rtl] = scene_rig(|d| skeleton(d, SideBarLabels::Beneath));
    for id in [
        "snora-sidebar",
        "snora-body",
        "snora-header",
        "snora-footer",
    ] {
        let (a, b) = (
            container_bounds(&mut ltr, id),
            container_bounds(&mut rtl, id),
        );
        assert_mirrored(id, a, b, 0.0, W);
    }
    // The header and the rail are whole pictures, mirrored. (The body's own content and the footer's are the application's.)
    let (l, r) = (texts(&mut ltr), texts(&mut rtl));
    let keep = ["App title", "Menu0", "Flip", "Item0", "Item1", "1", "2"];
    let only = |t: &[(String, Rectangle)]| {
        t.iter()
            .filter(|x| keep.contains(&x.0.as_str()))
            .cloned()
            .collect::<Vec<_>>()
    };
    assert_all_texts_mirrored(
        "the skeleton's header and rail",
        &only(&l),
        &only(&r),
        &[],
        0.0,
        W,
    );
}

/// **The header, in every variant** (R-2): the title at the start edge, the menus after it in logical order, the end
/// controls at the end edge. Design and unstyled; no, one and two menus; with and without an end control.
#[test]
fn the_header_is_a_mirror_image_in_every_variant() {
    for design in [true, false] {
        for menus in 0..=2usize {
            for end in [false, true] {
                let what = format!(
                    "{} header, {menus} menu(s), end control {end}",
                    if design { "design" } else { "unstyled" }
                );
                let [mut ltr, mut rtl] = scene_rig(|d| header(d, design, menus, end, None));
                let (l, r) = (texts(&mut ltr), texts(&mut rtl));
                assert_all_texts_mirrored(&what, &l, &r, &[], 0.0, W);
                // Each focus target too (a trigger is bigger than its label).
                let targets = |rig: &mut Rig<Msg>, tx: &[(String, Rectangle)]| {
                    rig.targets()
                        .into_iter()
                        .map(|t| (label_of(t.bounds, tx), t.bounds))
                        .collect::<Vec<_>>()
                };
                let (tl, tr) = (targets(&mut ltr, &l), targets(&mut rtl, &r));
                assert_eq!(tl.len(), menus + usize::from(end), "{what}: premise");
                if !tl.is_empty() {
                    assert_all_texts_mirrored(&format!("{what} (targets)"), &tl, &tr, &[], 0.0, W);
                }
            }
        }
    }
}

/// **Header start/end controls swap sides, by the screen's own sides** (the workbench checklist's item 17; RFC-155 Unit 2, F-4). The
/// test above compares an LTR frame with an RTL frame as mirrors, so it passes when **both** frames have the controls on the wrong
/// side. This one says where they are: the menus (the start) in the left half of the window under LTR and the right half under RTL,
/// the end control the other way round, in the design header and the unstyled one, with one and two menus. Would not catch: the
/// header's contents in the middle (the title), or a header in another width (the window is 800 wide here).
#[test]
fn the_headers_menus_are_on_the_start_side_and_its_end_control_on_the_end_side() {
    for design in [true, false] {
        for menus in 1..=2usize {
            for dir in DIRS {
                let what = format!(
                    "{} header, {menus} menu(s), {dir:?}",
                    if design { "design" } else { "unstyled" }
                );
                let mut rig = Rig::new(header(dir, design, menus, true, None));
                let tx = texts(&mut rig);
                let stops: Vec<(String, Rectangle)> = rig
                    .targets()
                    .into_iter()
                    .map(|t| (label_of(t.bounds, &tx), t.bounds))
                    .collect();
                assert_eq!(
                    stops.len(),
                    menus + 1,
                    "{what}: premise, the menus and the end control: {stops:?}"
                );
                let start_is_left = dir == LayoutDirection::Ltr;
                let (mut at_end, mut at_start) = (0, 0);
                for (label, b) in &stops {
                    let is_left = b.center_x() < W / 2.0;
                    if label.contains("Flip") {
                        at_end += 1;
                        assert_eq!(
                            is_left, !start_is_left,
                            "{what}: the end control {label:?} at {b:?}"
                        );
                    } else {
                        at_start += 1;
                        assert_eq!(
                            is_left, start_is_left,
                            "{what}: the menu {label:?} at {b:?}"
                        );
                    }
                }
                assert_eq!(
                    (at_start, at_end),
                    (menus, 1),
                    "{what}: premise, which is which"
                );
            }
        }
    }
}

/// **The sidebar's tooltip opens on the end side of the rail**: right of the item under LTR, left under RTL. An overlay is
/// not reported by `operate`, so this reads the pixels that change when the item is hovered.
#[test]
fn the_sidebars_tooltip_opens_on_the_end_side() {
    for dir in DIRS {
        let l = AppLayout::new(page())
            .side_bar(snora::widget::app_side_bar_with(
                rail(2),
                dir,
                SideBarLabels::Tooltip,
            ))
            .direction(dir);
        let mut rig = Rig::new(snora::render(l));
        let tx = texts(&mut rig);
        let item = rig
            .targets()
            .into_iter()
            .map(|t| t.bounds)
            .find(|b| label_of(*b, &tx).contains('1'))
            .expect("the first rail item");
        rig.redraw();
        let clean = rig.frame();
        rig.point_at(Some(iced::Point::new(
            item.x + item.width / 2.0,
            item.y + item.height / 2.0,
        )));
        rig.redraw();
        let hot = rig.frame();
        let (mut x0, mut x1) = (i32::MAX, -1i32);
        for y in 0..600usize {
            for x in 0..800usize {
                let k = (y * 800 + x) * 4;
                if clean[k..k + 4] != hot[k..k + 4] {
                    x0 = x0.min(x as i32);
                    x1 = x1.max(x as i32);
                }
            }
        }
        assert!(x1 >= 0, "{dir:?}: hovering the item changed nothing");
        // **On the end side, clear of the item.** Hovering changes nothing but the tooltip, so the changed pixels are the tooltip.
        // iced snaps a tooltip into the window instead of flipping it, so one asked for on the wrong side at the window's edge
        // still lands partly over the item: "it reaches past the item on the end side" is not enough, it must not touch it.
        let (left, right) = (item.x, item.x + item.width);
        match dir {
            LayoutDirection::Ltr => assert!(
                x0 as f32 >= right,
                "LTR: the tooltip should be drawn clear of the item ({left:.0}..{right:.0}), on its right; changed pixels span x {x0}..{x1}"
            ),
            LayoutDirection::Rtl => assert!(
                x1 as f32 <= left,
                "RTL: the tooltip should be drawn clear of the item ({left:.0}..{right:.0}), on its left; changed pixels span x {x0}..{x1}"
            ),
        }
    }
}

/// **The rail's labelled forms**: icon and name, mirrored about the rail's own bounds.
#[test]
fn the_labelled_rail_mirrors_inside_itself() {
    for labels in [SideBarLabels::Beneath, SideBarLabels::Beside] {
        let shrink = |d| -> Element<'static, Msg> {
            container(snora::widget::app_side_bar_with(rail(2), d, labels))
                .width(Length::Shrink)
                .id("probe")
                .into()
        };
        let [mut ltr, mut rtl] = scene_rig(shrink);
        let (bl, br) = (
            container_bounds(&mut ltr, "probe"),
            container_bounds(&mut rtl, "probe"),
        );
        assert_eq!(
            (bl.x, bl.width),
            (br.x, br.width),
            "{labels:?}: the rail is the same box"
        );
        let (l, r) = (texts(&mut ltr), texts(&mut rtl));
        assert_all_texts_mirrored(
            &format!("{labels:?} rail"),
            &l,
            &r,
            &[],
            bl.x,
            bl.x + bl.width,
        );
        if labels == SideBarLabels::Beside {
            // The name is on the end side of its icon under both directions' reading: right under LTR, left under RTL.
            let (i, n) = (bounds_of(&mut ltr, "1"), bounds_of(&mut ltr, "Item0"));
            assert!(i.x < n.x, "LTR: the icon is before the name");
            let (i, n) = (bounds_of(&mut rtl, "1"), bounds_of(&mut rtl, "Item0"));
            assert!(
                i.x > n.x,
                "RTL: the icon is before the name, which is to its right"
            );
        }
    }
}

/// **The tab bar** (R-1): the first declared tab at the start edge, and **inside a tab** the icon at the start edge of its label.
#[test]
fn the_tab_bar_is_a_mirror_image_and_so_is_each_tab() {
    for design in [false, true] {
        let [mut ltr, mut rtl] = scene_rig(|d| tab_bar(d, design, true));
        let (l, r) = (texts(&mut ltr), texts(&mut rtl));
        assert_all_texts_mirrored(
            &format!("{} tab bar", if design { "design" } else { "unstyled" }),
            &l,
            &r,
            &[],
            0.0,
            W,
        );
        // Inside the tab that has an icon: the icon is before the label in reading order, so on the right under RTL.
        for (dir, rig) in [(DIRS[0], &mut ltr), (DIRS[1], &mut rtl)] {
            let (icon, label) = (bounds_of(rig, "★"), bounds_of(rig, "Tab1"));
            match dir {
                LayoutDirection::Ltr => assert!(icon.x < label.x, "LTR: icon left of the label"),
                LayoutDirection::Rtl => assert!(icon.x > label.x, "RTL: icon right of the label"),
            }
        }
    }
}

/// **The breadcrumb** (R-1): the trail starts at the start edge (it used to be reversed and still start at the left), and
/// **R-4: the separator is a directional glyph and flips**, `›` under LTR and `‹` under RTL, at every join.
#[test]
fn the_breadcrumb_is_a_mirror_image_and_its_separator_flips() {
    let [mut ltr, mut rtl] = scene_rig(crumbs);
    let (l, r) = (texts(&mut ltr), texts(&mut rtl));
    let seps = |t: &[(String, Rectangle)], glyph: &str| t.iter().filter(|x| x.0 == glyph).count();
    assert_eq!((seps(&l, "›"), seps(&l, "‹")), (2, 0), "LTR separators");
    assert_eq!((seps(&r, "›"), seps(&r, "‹")), (0, 2), "RTL separators");
    // Positions: the glyphs differ between the frames, so compare them as "a separator" and the crumbs by name.
    let norm = |t: &[(String, Rectangle)]| {
        t.iter()
            .map(|x| {
                (
                    if x.0 == "‹" {
                        "›".to_owned()
                    } else {
                        x.0.clone()
                    },
                    x.1,
                )
            })
            .collect::<Vec<_>>()
    };
    assert_all_texts_mirrored("breadcrumb", &norm(&l), &norm(&r), &[], 0.0, W);
    let (root, here) = (bounds_of(&mut rtl, "Root"), bounds_of(&mut rtl, "Here"));
    assert!(
        root.x > here.x && root.x + root.width > W - 40.0,
        "RTL: Root is at the right edge, got {root:?}"
    );
}

/// **The breadcrumb on the design path** (0.69 coverage, tranche 3, K3): `design::widget::app_breadcrumb` takes a
/// direction too, and the test above builds only the unstyled one. The trail starts at the start edge and the
/// separators flip, as there.
#[test]
fn the_design_breadcrumb_is_a_mirror_image_and_its_separator_flips() {
    let trail = || {
        vec![
            Crumb::ancestor(0u8, "Root"),
            Crumb::ancestor(1, "Mid"),
            Crumb::leaf(2, "Here"),
        ]
    };
    let [mut ltr, mut rtl] = scene_rig(|d| dw::app_breadcrumb(tokens(), trail(), &ON_CRUMB, d));
    let (l, r) = (texts(&mut ltr), texts(&mut rtl));
    let seps = |t: &[(String, Rectangle)], glyph: &str| t.iter().filter(|x| x.0 == glyph).count();
    assert_eq!((seps(&l, "›"), seps(&l, "‹")), (2, 0), "LTR separators");
    assert_eq!((seps(&r, "›"), seps(&r, "‹")), (0, 2), "RTL separators");
    let norm = |t: &[(String, Rectangle)]| {
        t.iter()
            .map(|x| {
                (
                    if x.0 == "‹" {
                        "›".to_owned()
                    } else {
                        x.0.clone()
                    },
                    x.1,
                )
            })
            .collect::<Vec<_>>()
    };
    assert_all_texts_mirrored("design breadcrumb", &norm(&l), &norm(&r), &[], 0.0, W);
}

/// **The rail with no form named** (`app_side_bar`, on both paths): it is the `Beneath` rail, and mirrors inside its
/// own box as the labelled-rail test above shows for `app_side_bar_with`.
///
/// **What this can and cannot see.** The `Beneath` form draws the same under both directions today (every arm of
/// `labelled_rail` that handles it is symmetric), so a wrapper that dropped the direction on the way to
/// `app_side_bar_with` would draw the same frame, and no test of drawn output could tell: that plant does not fail,
/// and is not claimed. What is read is that **nothing in the default rail is physical**: a name inset on the left
/// only, a left-aligned column, an icon at a fixed side would show here as a rail that is not its own reflection.
#[test]
fn the_default_rail_is_a_mirror_image_on_both_paths() {
    type Make = fn(LayoutDirection) -> Element<'static, Msg>;
    let plain: Make = |d| snora::widget::app_side_bar(rail(2), d);
    let design: Make = |d| dw::app_side_bar(tokens(), rail(2), d);
    for (what, make) in [("unstyled", plain), ("design", design)] {
        let boxed = move |d| -> Element<'static, Msg> {
            container(make(d)).width(Length::Shrink).id("probe").into()
        };
        let [mut ltr, mut rtl] = scene_rig(boxed);
        let (bl, br) = (
            container_bounds(&mut ltr, "probe"),
            container_bounds(&mut rtl, "probe"),
        );
        assert_eq!(
            (bl.x, bl.width),
            (br.x, br.width),
            "{what}: the rail is the same box"
        );
        let (l, r) = (texts(&mut ltr), texts(&mut rtl));
        assert_all_texts_mirrored(
            &format!("{what} default rail"),
            &l,
            &r,
            &[],
            bl.x,
            bl.x + bl.width,
        );
    }
}

/// **Toasts** at all six positions: the box (done in 0.62) **and the inside** (R-1): the close mark is at the end edge of
/// its toast, which is the left under RTL. **R-4's other half: the close mark is not directional, and does not change.**
#[test]
fn a_toast_mirrors_at_every_position_and_its_close_mark_does_not_change() {
    for pos in [
        ToastPosition::TopStart,
        ToastPosition::TopCenter,
        ToastPosition::TopEnd,
        ToastPosition::BottomStart,
        ToastPosition::BottomCenter,
        ToastPosition::BottomEnd,
    ] {
        let mut seen = Vec::new();
        for dir in DIRS {
            let l = AppLayout::new(text("page").into())
                .toasts(vec![Toast::new(
                    7,
                    ToastIntent::Info,
                    "TTitle",
                    "message",
                    Msg::Go,
                )])
                .toast_position(pos)
                .direction(dir);
            let mut rig = Rig::new(snora::render(l));
            let b = container_bounds(&mut rig, "snora-toast-7");
            let tx = texts(&mut rig);
            let close = rig.targets().last().expect("the close control").bounds;
            let glyph = label_of(close, &tx);
            seen.push((b, bounds_of(&mut rig, "TTitle"), close, glyph));
        }
        let [(bl, tl, cl, gl), (br, tr, cr, gr)] = [seen[0].clone(), seen[1].clone()];
        assert_mirrored(&format!("{pos:?}: the toast"), bl, br, 0.0, W);
        // Inside its own box: the box moves, and the close mark is reflected within it.
        let local = |r: Rectangle, of: Rectangle| Rectangle { x: r.x - of.x, ..r };
        assert_mirrored(
            &format!("{pos:?}: its close control, inside the toast"),
            local(cl, bl),
            local(cr, br),
            0.0,
            bl.width,
        );
        // The title is the near side of the close control: before it under LTR, after it under RTL.
        assert!(
            tl.x + tl.width <= cl.x,
            "{pos:?} LTR: the title is left of the close control"
        );
        assert!(
            tr.x >= cr.x + cr.width,
            "{pos:?} RTL: the title is right of the close control"
        );
        assert!(
            !gl.is_empty() && gl == gr,
            "{pos:?}: the close mark is {gl:?} under LTR and {gr:?} under RTL"
        );
    }
}

/// **A menu's trigger and its items**: the icon is at the start edge of the label.
#[test]
fn a_menu_triggers_and_items_icon_sits_at_the_start_edge_of_its_label() {
    let mk = |dir: LayoutDirection| -> Element<'static, Msg> {
        let mut m = menu(0, "File", 2);
        m.icon = Some(Icon::Text("#".into()));
        m.items[0].icon = Some(Icon::Text("@".into()));
        let h = snora::widget::app_header("App title", vec![m], &ON_MENU, Some(&0u8), None, dir);
        snora::render(AppLayout::new(page()).header(h).direction(dir))
    };
    let [mut ltr, mut rtl] = scene_rig(mk);
    ltr.redraw();
    rtl.redraw();
    for (dir, rig) in [(DIRS[0], &mut ltr), (DIRS[1], &mut rtl)] {
        for (icon, label) in [("#", "File"), ("@", "File0")] {
            let (i, l) = (bounds_of(rig, icon), bounds_of(rig, label));
            match dir {
                LayoutDirection::Ltr => assert!(i.x < l.x, "LTR: {icon} is left of {label}"),
                LayoutDirection::Rtl => assert!(i.x > l.x, "RTL: {icon} is right of {label}"),
            }
        }
    }
}

// ---- Tab order -------------------------------------------------------------------------------------------------------

/// **Tab goes start to end under both directions** (Q-1): the same sequence of controls, which is right to left on screen under
/// RTL. Measured by pressing Tab and reading which control holds focus.
/// A name, a builder for either direction, and the controls in the order Tab should visit them.
type Scene = (
    &'static str,
    Box<dyn Fn(LayoutDirection) -> Element<'static, Msg>>,
    Vec<&'static str>,
);

#[test]
fn tab_visits_the_same_controls_in_the_same_order_under_both_directions() {
    let scenes: Vec<Scene> = vec![
        (
            "skeleton",
            Box::new(|d| skeleton(d, SideBarLabels::Beneath)),
            vec![
                "Menu0", "Flip", "1+Item0", "2+Item1", "Body A", "Body B", "Foot",
            ],
        ),
        (
            "header",
            Box::new(|d| header(d, false, 2, true, None)),
            vec!["Menu0", "Menu1", "Flip"],
        ),
        (
            "tab bar",
            Box::new(|d| tab_bar(d, false, true)),
            vec!["Tab0", "★+Tab1", "Tab2", "Tab3"],
        ),
        ("breadcrumb", Box::new(crumbs), vec!["Root", "Mid"]),
        (
            "labelled rail",
            Box::new(|d| snora::widget::app_side_bar_with(rail(3), d, SideBarLabels::Beside)),
            vec!["1+Item0", "2+Item1", "3+Item2"],
        ),
    ];
    for (what, make, want) in scenes {
        for dir in DIRS {
            let mut rig = Rig::new(answered(make(dir)));
            let walk = tab_walk(&mut rig);
            // The labelled rail names its content in tree order, icon first under LTR and name first under RTL if reordered.
            assert_eq!(walk, want, "{what}, {dir:?}: Tab order");
        }
    }
}

// ---- the flip --------------------------------------------------------------------------------------------------------

fn flip_scene(dir: LayoutDirection, open: Option<u8>) -> Element<'static, Msg> {
    let body: Element<'static, Msg> =
        scrollable(column((0..80).map(|i| text(format!("row {i}")).into())))
            .id("scroll")
            .height(Length::Fill)
            .into();
    let l = AppLayout::new(body)
        .header(header(dir, false, 1, true, open))
        .side_bar(snora::widget::app_side_bar_with(
            rail(2),
            dir,
            SideBarLabels::Beneath,
        ))
        .direction(dir);
    snora::render(l)
}

fn scroll_offsets(rig: &mut Rig<Msg>) -> Vec<f32> {
    struct Offs(Arc<Mutex<Vec<f32>>>);
    impl Operation for Offs {
        fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
            operate(self);
        }
        fn scrollable(
            &mut self,
            _id: Option<&Id>,
            _b: Rectangle,
            _c: Rectangle,
            translation: iced::Vector,
            _s: &mut dyn iced_runtime::core::widget::operation::Scrollable,
        ) {
            self.0.lock().unwrap().push(translation.y);
        }
    }
    let out = Arc::new(Mutex::new(Vec::new()));
    rig.run(Box::new(Offs(out.clone())));
    out.lock().unwrap().clone()
}

/// **A live flip keeps focus** (R-1): whichever control holds it (the header's menu and end control, the rail's two
/// items), in both directions of change. The view is rebuilt around the kept widget state, as `view` does after `update`.
#[test]
fn a_flip_keeps_focus_on_the_same_control() {
    for (from, to) in [(DIRS[0], DIRS[1]), (DIRS[1], DIRS[0])] {
        let n = Rig::new(flip_scene(from, None)).targets().len();
        assert_eq!(n, 4, "premise: four controls");
        for at in 0..n {
            let mut rig = Rig::new(flip_scene(from, None));
            rig.focus_at(at);
            let tx = texts(&mut rig);
            let name = |rig: &mut Rig<Msg>, tx: &[(String, Rectangle)]| {
                let focused = rig.focused();
                let targets = rig.targets();
                focused.first().map(|i| label_of(targets[*i].bounds, tx))
            };
            let before = name(&mut rig, &tx);
            assert!(
                before.is_some(),
                "{from:?}: premise, target {at} is focused"
            );
            let mut rig = rig.rebuilt(flip_scene(to, None));
            let tx = texts(&mut rig);
            assert_eq!(
                name(&mut rig, &tx),
                before,
                "{from:?} -> {to:?}: focus on target {at} survives the flip"
            );
        }
    }
}

/// **A live flip keeps a scroll offset**, and an open menu stays open and follows its trigger to the other side.
#[test]
fn a_flip_keeps_the_scroll_offset_and_the_open_menu() {
    for (from, to) in [(DIRS[0], DIRS[1]), (DIRS[1], DIRS[0])] {
        let mut rig = Rig::new(flip_scene(from, None));
        rig.run(Box::new(
            iced_runtime::core::widget::operation::scrollable::scroll_to::<()>(
                Id::new("scroll"),
                iced_runtime::core::widget::operation::scrollable::AbsoluteOffset {
                    x: Some(0.0),
                    y: Some(200.0),
                },
            ),
        ));
        rig.redraw();
        // The offsets are the **side bar's own scroll area first (RFC-159 R-2: at 0, for its two items fit), then the page's**.
        assert_eq!(
            scroll_offsets(&mut rig),
            vec![0.0, 200.0],
            "premise: the rail's, and the page scrolled"
        );
        let mut rig = rig.rebuilt(flip_scene(to, None));
        assert_eq!(
            scroll_offsets(&mut rig),
            vec![0.0, 200.0],
            "{from:?} -> {to:?}: the rail's offset and the page's"
        );

        // The menu: the application holds its id, so it stays open; its dropdown follows the trigger.
        let mut rig = Rig::new(flip_scene(from, Some(0)));
        let item = |rig: &mut Rig<Msg>| bounds_of(rig, "Menu00");
        let trigger = |rig: &mut Rig<Msg>| bounds_of(rig, "Menu0");
        let (i0, t0) = (item(&mut rig), trigger(&mut rig));
        let mut rig = rig.rebuilt(flip_scene(to, Some(0)));
        let (i1, t1) = (item(&mut rig), trigger(&mut rig));
        assert!(
            (i0.x - t0.x).abs() < 40.0 && (i1.x - t1.x).abs() < 40.0,
            "the dropdown is at its trigger"
        );
        assert!(
            (t1.x - t0.x).abs() > 100.0,
            "premise: the trigger moved across ({t0:?} -> {t1:?})"
        );
    }
}

// ---- R-5 -------------------------------------------------------------------------------------------------------------

/// **R-5: snora answers no ← or →** (today), so the rule for when it does ("they follow the screen: → moves right under both
/// directions"; Tab, F6 and the tab shortcuts stay logical) has nothing to bind yet. This fails the day something answers
/// one, and its message says where the rule is written: `snora_interaction::Router`'s rules.
#[test]
fn snora_answers_no_horizontal_arrow() {
    let scenes: Vec<(&str, Element<'static, Msg>)> = vec![
        ("tab bar", tab_bar(DIRS[1], false, true)),
        ("skeleton", skeleton(DIRS[1], SideBarLabels::Beside)),
        ("open menu", flip_scene(DIRS[1], Some(0))),
        ("breadcrumb", crumbs(DIRS[1])),
    ];
    for (what, el) in scenes {
        let mut rig = Rig::new(el);
        let n = rig.targets().len();
        for at in 0..n {
            rig.focus_at(at);
            for key in [Named::ArrowLeft, Named::ArrowRight] {
                for mods in [
                    Modifiers::empty(),
                    Modifiers::SHIFT,
                    Modifiers::CTRL,
                    Modifiers::ALT,
                ] {
                    let status = rig.press(iced::keyboard::Key::Named(key), mods);
                    assert_eq!(
                        status,
                        iced_runtime::core::event::Status::Ignored,
                        "{what}, target {at}: snora answered {key:?} with {mods:?}. RFC-132 R-5: horizontal arrows follow the \
                         SCREEN under both directions (→ moves right); Tab, F6 and the tab shortcuts stay logical. \
                         Read the rule in `snora_interaction::Router`'s documentation before answering one."
                    );
                }
            }
        }
        assert!(
            rig.messages.is_empty(),
            "{what}: an arrow published {:?}",
            rig.messages
        );
    }
}

// ---- 0.69 coverage, tranche 3: where things ARE, not only that they mirror ----------------------------------------------
//
// The mirror law above holds for a pair of swapped arms: a sidebar on the right under LTR and the left under RTL is the
// mirror image of the right one. Each test below reads **the side** (an absolute edge), in both directions, so that a
// swapped pair is told from the pair that was meant. Layout bounds do not depend on the renderer.

/// One side of the window.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Side {
    Left,
    Right,
    Centre,
}

/// **A toast is at the edge its position names**, in both directions (C1-A24, A1-059, A1-083, A2-043, A2-049).
///
/// `TopStart` is the top left under LTR and the top right under RTL; `End` the other way; `Centre` the middle. Written as a
/// table of **sides**, not computed from `ToastPosition::is_top` or `horizontal_align`. Both axes, because the existing
/// mirror test reads only that the RTL box is the LTR box reflected, and a swapped pair is its own reflection.
/// (`toast_overflow.rs` reads the vertical edge and the order for a full stack; this one is whole on its own.)
///
/// Read from `snora-toast-{id}`, **not** `snora-toast-stack`: that is the full-window layer, so its bounds say nothing
/// about where the column is. Three toasts, so the newest (id 3) is the one nearest the anchor edge. Two windows, so that a
/// number written to match one size cannot pass.
#[test]
fn a_toast_is_at_the_edge_its_position_names_in_both_directions() {
    use LayoutDirection::{Ltr, Rtl};
    use Side::*;
    // (position, top?, side under LTR, side under RTL)
    let table = [
        (ToastPosition::TopStart, true, Left, Right),
        (ToastPosition::TopCenter, true, Centre, Centre),
        (ToastPosition::TopEnd, true, Right, Left),
        (ToastPosition::BottomStart, false, Left, Right),
        (ToastPosition::BottomCenter, false, Centre, Centre),
        (ToastPosition::BottomEnd, false, Right, Left),
    ];
    const PAD: f32 = 24.0;
    let near = |a: f32, b: f32| (a - b).abs() <= 1.0;
    let mut checked = 0;
    for window in [
        iced::Size::new(800.0, 600.0),
        iced::Size::new(1000.0, 500.0),
    ] {
        let toasts = || {
            (1..=3u64)
                .map(|id| Toast::new(id, ToastIntent::Info, format!("T{id}"), "message", Msg::Go))
                .collect::<Vec<_>>()
        };
        // The default (no `.toast_position(..)` call) is TopEnd; the six explicit ones are the table's.
        let cases = table
            .iter()
            .map(|&(p, top, l, r)| (Some(p), format!("{p:?}"), top, l, r))
            .chain([(None, "the default".to_owned(), true, Right, Left)]);
        for (position, name, top, under_ltr, under_rtl) in cases {
            for (dir, side) in [(Ltr, under_ltr), (Rtl, under_rtl)] {
                let mut l = AppLayout::new(text("page").into())
                    .toasts(toasts())
                    .direction(dir);
                if let Some(p) = position {
                    l = l.toast_position(p);
                }
                let mut rig = Rig::sized(snora::render(l), window);
                let newest = container_bounds(&mut rig, "snora-toast-3");
                let at =
                    format!("{name} under {dir:?} in {window:?}: the newest toast is {newest:?}");
                assert!(
                    newest.width + 2.0 * PAD < window.width && newest.width > 100.0,
                    "premise: a toast narrower than the window and not a sliver ({at})"
                );
                match side {
                    Left => assert!(
                        near(newest.x, PAD),
                        "{at}; it should touch the left padding"
                    ),
                    Right => assert!(
                        near(newest.x + newest.width, window.width - PAD),
                        "{at}; it should touch the right padding"
                    ),
                    Centre => assert!(
                        near(newest.x + newest.width / 2.0, window.width / 2.0),
                        "{at}; it should be centred"
                    ),
                }
                if top {
                    assert!(
                        near(newest.y, PAD),
                        "{at}; the newest should touch the top padding"
                    );
                } else {
                    assert!(
                        near(newest.y + newest.height, window.height - PAD),
                        "{at}; the newest should touch the bottom padding"
                    );
                }
                // Every toast of the column is on the same side (one column, one edge).
                for id in ["snora-toast-1", "snora-toast-2"] {
                    let b = container_bounds(&mut rig, id);
                    assert!(
                        near(b.x, newest.x) && near(b.width, newest.width),
                        "{at}: {id} is {b:?}, not in the newest's column"
                    );
                }
                checked += 1;
            }
        }
    }
    assert_eq!(
        checked,
        2 * 7 * 2,
        "premise: two windows, six positions and the default, two directions"
    );
}

/// **The skeleton's sidebar is on the start side** (W2-D01, W2-D02, W2-D04): the left under LTR, the right under RTL, and
/// the body takes the rest. `the_skeleton_is_a_mirror_image` passes for the reverse too (a swapped pair of arms is its own
/// mirror image), so this reads the absolute sides. (The dialog half of W2-D01 is
/// `overlay_laws.rs::a_dialog_is_centred_on_both_paths_and_both_directions`.)
#[test]
fn the_skeletons_sidebar_is_on_the_start_side_and_the_body_takes_the_rest() {
    let near = |a: f32, b: f32| (a - b).abs() <= 1.0;
    for dir in DIRS {
        let mut rig = Rig::new(skeleton(dir, SideBarLabels::Beneath));
        let side = container_bounds(&mut rig, "snora-sidebar");
        let body = container_bounds(&mut rig, "snora-body");
        assert!(
            side.width > 20.0 && body.width > 200.0,
            "premise: a rail and a body, {side:?} and {body:?}"
        );
        match dir {
            LayoutDirection::Ltr => {
                assert!(
                    near(side.x, 0.0),
                    "LTR: the sidebar starts at the left edge: {side:?}"
                );
                assert!(
                    near(body.x, side.x + side.width),
                    "LTR: the body follows it: {body:?}"
                );
                assert!(
                    near(body.x + body.width, W),
                    "LTR: the body ends at the right edge: {body:?}"
                );
            }
            LayoutDirection::Rtl => {
                assert!(
                    near(side.x + side.width, W),
                    "RTL: the sidebar ends at the right edge: {side:?}"
                );
                assert!(
                    near(body.x, 0.0),
                    "RTL: the body starts at the left edge: {body:?}"
                );
                assert!(
                    near(body.x + body.width, side.x),
                    "RTL: the body ends where the sidebar starts: {body:?}"
                );
            }
        }
    }
}

/// **The layout's direction and the widgets' direction are separate inputs** (A1-056): `AppLayout::direction` places the
/// regions (the body row), and each widget's own direction orders what is inside it. A layout and its widgets that flip
/// together are what `the_skeleton_is_a_mirror_image` reads; this sets them apart, both ways, against the frame where both
/// are LTR. With no `.direction(..)` call the layout is the LTR one, frame for frame.
#[test]
fn the_layouts_direction_and_the_widgets_direction_are_separate() {
    let build = |layout: Option<LayoutDirection>, widgets: LayoutDirection| {
        let mut l = AppLayout::new(page())
            .header(header(widgets, false, 1, true, None))
            .side_bar(snora::widget::app_side_bar_with(
                rail(2),
                widgets,
                SideBarLabels::Beneath,
            ));
        if let Some(d) = layout {
            l = l.direction(d);
        }
        Rig::new(snora::render(l))
    };
    let region = |rig: &mut Rig<Msg>, id: &'static str| container_bounds(rig, id);
    let header_texts = |rig: &mut Rig<Msg>| -> Vec<(String, Rectangle)> {
        texts(rig)
            .into_iter()
            .filter(|(s, _)| ["App title", "Menu0", "Flip"].contains(&s.as_str()))
            .collect()
    };
    let (ltr, rtl) = (LayoutDirection::Ltr, LayoutDirection::Rtl);
    let mut base = build(Some(ltr), ltr);
    let (base_side, base_body) = (
        region(&mut base, "snora-sidebar"),
        region(&mut base, "snora-body"),
    );
    let base_header = header_texts(&mut base);
    assert_eq!(
        base_header.len(),
        3,
        "premise: the header's three texts are found"
    );

    // Layout RTL, widgets LTR: the regions are the mirror image; the header's own order is the LTR one.
    let mut a = build(Some(rtl), ltr);
    assert_mirrored(
        "layout RTL: the sidebar",
        base_side,
        region(&mut a, "snora-sidebar"),
        0.0,
        W,
    );
    assert_mirrored(
        "layout RTL: the body",
        base_body,
        region(&mut a, "snora-body"),
        0.0,
        W,
    );
    assert_eq!(
        header_texts(&mut a),
        base_header,
        "layout RTL, widgets LTR: the header's own order is the widgets' (LTR), not the layout's"
    );

    // Layout LTR, widgets RTL: the regions have not moved; the header's content is the mirror image.
    //
    // **The first assertion below (the regions have not moved) has no breakage row, and cannot have one in today's code**:
    // `render` takes the body row's direction from the layout alone, and no widget's direction reaches it, so there is no
    // one-line edit that makes the regions follow the widgets. It guards a future change (a widget direction that starts to
    // place regions), not a defect that can be shown here. The assertion after it (the header's content is mirrored) does
    // have one: `app_header` built with a fixed `Ltr`.
    let mut b = build(Some(ltr), rtl);
    assert_eq!(
        region(&mut b, "snora-sidebar"),
        base_side,
        "widgets RTL, layout LTR: the sidebar region is where LTR puts it"
    );
    assert_eq!(
        region(&mut b, "snora-body"),
        base_body,
        "widgets RTL, layout LTR: the body region is where LTR puts it"
    );
    assert_all_texts_mirrored(
        "widgets RTL, layout LTR: the header",
        &base_header,
        &header_texts(&mut b),
        &[],
        0.0,
        W,
    );

    // No `.direction(..)` call is the LTR layout: the same pixels.
    let mut unset = build(None, ltr);
    assert!(
        unset.frame() == base.frame(),
        "an AppLayout with no `.direction(..)` call draws differently from `.direction(Ltr)`"
    );
}

/// **A context menu keeps its box and mirrors inside it** (A3-079). The engine does not place a context menu (the
/// application passes a positioned element), so its box is the same in both directions; inside the box the icon is at the
/// start edge of each label, and each row's start edge is flush with the menu's inner start edge, whatever the label's
/// width (`direction.md`: "the menu's stack at the start edge"). The rows' widths are unequal on purpose: a row that is
/// narrower than the menu is the one that shows where its start edge is. The law is about **the menu's own box**, not the
/// window: read from the focus targets, which are the rows.
#[test]
fn a_context_menu_keeps_its_box_and_mirrors_inside_it() {
    let build = |dir: LayoutDirection| {
        let menu = Menu {
            id: 0u8,
            label: "File".into(),
            icon: Some(Icon::Text("#".into())),
            items: ["A", "A much longer item", "Mid item"]
                .iter()
                .enumerate()
                .map(|(i, label)| MenuItem {
                    menu_id: 0,
                    id: i as u8,
                    label: (*label).into(),
                    icon: Some(Icon::Text("@".into())),
                })
                .collect(),
        };
        let l = AppLayout::new(text("page").into())
            .context_menu(
                snora::widget::render_menu(menu, &ON_MENU, true, dir),
                Msg::Go,
            )
            .direction(dir);
        Rig::new(snora::render(l))
    };
    let span = |rig: &mut Rig<Msg>| {
        let t = rig.targets();
        assert!(
            t.len() >= 4,
            "premise: the trigger and three items are rows: {} targets",
            t.len()
        );
        let lo = t.iter().map(|t| t.bounds.x).fold(f32::MAX, f32::min);
        let hi = t
            .iter()
            .map(|t| t.bounds.x + t.bounds.width)
            .fold(f32::MIN, f32::max);
        (lo, hi)
    };
    let (mut ltr, mut rtl) = (build(LayoutDirection::Ltr), build(LayoutDirection::Rtl));
    let ((l_lo, l_hi), (r_lo, r_hi)) = (span(&mut ltr), span(&mut rtl));
    assert!(
        (l_lo - r_lo).abs() <= 1.0 && (l_hi - r_hi).abs() <= 1.0,
        "the menu's box moved with the direction: {l_lo:.0}..{l_hi:.0} under LTR, {r_lo:.0}..{r_hi:.0} under RTL \
         (the application places a context menu; the engine does not)"
    );
    assert!(l_hi - l_lo > 60.0, "premise: a menu with some width");
    let (lt, rt) = (texts(&mut ltr), texts(&mut rtl));
    let mine = |t: &[(String, Rectangle)]| -> Vec<(String, Rectangle)> {
        t.iter().filter(|x| x.0 != "page").cloned().collect()
    };
    assert_all_texts_mirrored("the context menu", &mine(&lt), &mine(&rt), &[], l_lo, l_hi);
    // Flush at the start edge: every `@` (the items' icons) the same distance from the inner start edge, and so is each
    // label after it, under both directions.
    let offsets = |t: &[(String, Rectangle)], dir: LayoutDirection, what: &str| -> Vec<f32> {
        t.iter()
            .filter(|(s, _)| s == what)
            .map(|(_, b)| match dir {
                LayoutDirection::Ltr => b.x - l_lo,
                LayoutDirection::Rtl => l_hi - (b.x + b.width),
            })
            .collect()
    };
    for (dir, t) in [(LayoutDirection::Ltr, &lt), (LayoutDirection::Rtl, &rt)] {
        let icons = offsets(t, dir, "@");
        assert_eq!(icons.len(), 3, "premise: three item icons under {dir:?}");
        assert!(
            icons.iter().all(|o| (o - icons[0]).abs() <= 1.0),
            "{dir:?}: the item icons are not flush at the start edge: {icons:?}"
        );
        // The labels start where the icons end, so a longer label does not move the shorter one's start.
        let starts: Vec<f32> = ["A", "A much longer item", "Mid item"]
            .iter()
            .map(|s| offsets(t, dir, s)[0])
            .collect();
        assert!(
            starts.iter().all(|o| (o - starts[0]).abs() <= 1.0),
            "{dir:?}: the item labels are not flush at the start edge: {starts:?}"
        );
    }
}
