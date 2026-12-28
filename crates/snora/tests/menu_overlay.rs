//! RFC-124: the header's dropdown is an overlay anchored to its trigger. The geometry, the
//! cover (pointer, keyboard, Escape, focus), the engine learning "a menu is open" from the
//! tree, the ring gap, and a dropdown taller than the window. **Pixels, not only targets**:
//! a dropdown that is reachable and not drawn passes every target check.
//! Prints the tables (`--nocapture`).
//!
//! Renderer follows `ICED_TEST_BACKEND` (default tiny-skia); wgpu needs `--test-threads=1`.
#![cfg(feature = "widgets")]
mod common;
use std::sync::{Arc, Mutex};

use common::removal::Rig;
use iced::widget::{column, text};
use iced::{Element, Rectangle};
use iced_runtime::core::widget::{Id, Operation};
use snora::{AppLayout, LayoutDirection, Menu, MenuAction, MenuItem};

#[derive(Debug, Clone, PartialEq)]
enum Msg {
    Menu(MenuAction<u8, u8>),
    Close,
    /// `on_close_modals`, where a test needs it told apart from `Close` (`on_close_menus`).
    CloseModals,
    /// What the application set for Escape on a menu (`AppLayout::escape`).
    EscapeMenu,
    Page,
}
static ON_MENU: fn(MenuAction<u8, u8>) -> Msg = Msg::Menu;

fn menu(items: u8) -> Menu<u8, u8> {
    Menu {
        id: 0,
        label: "File".into(),
        icon: None,
        items: (0..items)
            .map(|i| MenuItem {
                menu_id: 0,
                id: i,
                label: format!("Item {i}"),
                icon: None,
            })
            .collect(),
    }
}

fn page() -> Element<'static, Msg> {
    column![snora::control(text("page"), snora::LayoutDirection::Ltr).on_press(Msg::Page)].into()
}

/// How `menus.md` wires a header menu: `app_header`, `on_close_menus`, and an empty
/// `Space` in `header_menu` while a menu is open.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Wiring {
    /// `menus.md`'s: the backdrop sink and the empty `Space`.
    Documented,
    /// The sink only: the empty `Space` is left out.
    SinkOnly,
    /// Neither: no backdrop at all.
    Bare,
}

fn header_scene(
    open: bool,
    wiring: Wiring,
    dir: LayoutDirection,
    items: u8,
) -> Element<'static, Msg> {
    header_scene_escaping(open, wiring, dir, items, None)
}

/// The same, with the application's own Escape message for menus, if any.
fn header_scene_escaping(
    open: bool,
    wiring: Wiring,
    dir: LayoutDirection,
    items: u8,
    escape_menu: Option<Msg>,
) -> Element<'static, Msg> {
    let active = open.then_some(&0u8);
    let header = snora::widget::app_header("App", vec![menu(items)], &ON_MENU, active, None, dir);
    let mut l =
        AppLayout::new(page())
            .header(header)
            .direction(dir)
            .escape(snora::keyboard::Escape {
                menu: escape_menu,
                ..Default::default()
            });
    if wiring != Wiring::Bare {
        l = l.on_close_menus(Msg::Close);
    }
    if wiring == Wiring::Documented && open {
        l = l.header_menu(iced::widget::space().into());
    }
    snora::render(l)
}

/// The bounds of the container with this id, as `operate` reports them.
fn bounds_of(rig: &mut Rig<Msg>, wanted: &'static str) -> Option<Rectangle> {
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
    *out.lock().unwrap()
}

#[test]
fn problem_3_the_headers_height_closed_and_open() {
    println!("\n## the header region and the page's first control, menu closed and open\n");
    println!(
        "| wiring | header height closed | header height open | body top closed | body top open |"
    );
    println!("|---|---|---|---|---|");
    for wiring in [Wiring::Bare, Wiring::SinkOnly, Wiring::Documented] {
        let mut closed = Rig::new(header_scene(false, wiring, LayoutDirection::Ltr, 3));
        let mut open = Rig::new(header_scene(true, wiring, LayoutDirection::Ltr, 3));
        let hc = bounds_of(&mut closed, "snora-header")
            .expect("header region")
            .height;
        let ho = bounds_of(&mut open, "snora-header")
            .expect("header region")
            .height;
        // Where the page begins: the body region's top edge.
        let yc = bounds_of(&mut closed, "snora-body").expect("body region").y;
        let yo = bounds_of(&mut open, "snora-body").expect("body region").y;
        println!("| {wiring:?} | {hc} | {ho} | {yc} | {yo} |");
    }
}

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

const LTR: LayoutDirection = LayoutDirection::Ltr;
const RTL: LayoutDirection = LayoutDirection::Rtl;

fn item_pressed(id: u8) -> Msg {
    Msg::Menu(MenuAction::MenuItemPressed {
        menu_id: 0,
        menu_item_id: id,
    })
}

/// The trigger's centre: read from the **closed** scene, because opening moves nothing.
fn trigger_center(dir: LayoutDirection) -> iced::Point {
    let mut closed = Rig::new(header_scene(false, Wiring::SinkOnly, dir, 3));
    closed.targets()[0].bounds.center()
}

/// A point on the page, clear of the header and of the dropdown.
const PAGE_POINT: iced::Point = iced::Point::new(500.0, 400.0);
/// On the page's own control (the top-left of the body).
const PAGE_CONTROL: iced::Point = iced::Point::new(10.0, 60.0);

// ---------------------------------------------------------------------------
// Problem 3, and R-1
// ---------------------------------------------------------------------------

#[test]
fn opening_a_menu_moves_nothing() {
    for wiring in [Wiring::Bare, Wiring::SinkOnly, Wiring::Documented] {
        let mut closed = Rig::new(header_scene(false, wiring, LTR, 3));
        let mut open = Rig::new(header_scene(true, wiring, LTR, 3));
        for id in ["snora-header", "snora-body"] {
            assert_eq!(
                bounds_of(&mut closed, id),
                bounds_of(&mut open, id),
                "[{wiring:?}] {id} moved when the menu opened"
            );
        }
    }
}

/// R-1: below the trigger, at its start edge, one ring's reach lower; mirrored under RTL.
/// The item is inset from the card by the same reach (a scrollable clips what it holds, and
/// the ring is outside the item), so the card's edges are the item's moved out by it.
#[test]
fn the_dropdown_is_below_its_trigger_at_the_start_edge() {
    // A literal, not the token it guards: every preset's ring is its width plus 2 out (4 on the default light preset this scene uses).
    const REACH: f32 = 4.0;
    println!("\n## the card against its trigger (card = item 0 moved out by the reach, {REACH})\n");
    println!("| direction | trigger | card | edge that lines up | card top - trigger bottom |");
    println!("|---|---|---|---|---|");
    for dir in [LTR, RTL] {
        let mut closed = Rig::new(header_scene(false, Wiring::SinkOnly, dir, 3));
        let mut open = Rig::new(header_scene(true, Wiring::SinkOnly, dir, 3));
        let trigger = closed.targets()[0].bounds;
        let item = open.targets()[0].bounds;
        let card = Rectangle {
            x: item.x - REACH,
            y: item.y - REACH,
            width: item.width + 2.0 * REACH,
            height: item.height,
        };
        let (edge, aligned) = if dir == LTR {
            ("left", (card.x - trigger.x).abs() < 0.5)
        } else {
            (
                "right",
                ((card.x + card.width) - (trigger.x + trigger.width)).abs() < 0.5,
            )
        };
        let below = card.y - (trigger.y + trigger.height);
        println!(
            "| {dir:?} | x {:.1} w {:.1} y {:.1} h {:.1} | x {:.1} w {:.1} y {:.1} | {edge}: {aligned} | {below:.1} |",
            trigger.x, trigger.width, trigger.y, trigger.height, card.x, card.width, card.y
        );
        assert!(
            aligned,
            "[{dir:?}] the card's {edge} edge is not the trigger's"
        );
        assert!(
            (below - REACH).abs() < 0.5,
            "[{dir:?}] the card begins {below} below the trigger, not one ring's reach ({REACH})"
        );
    }
}

/// R-1: kept inside the window. A label wider than the room beside the trigger.
#[test]
fn the_dropdown_stays_inside_the_window() {
    for dir in [LTR, RTL] {
        let wide = Menu {
            id: 0u8,
            label: "File".into(),
            icon: None,
            items: vec![MenuItem {
                menu_id: 0u8,
                id: 0u8,
                label: "W".repeat(70),
                icon: None,
            }],
        };
        let header = snora::widget::app_header("App", vec![wide], &ON_MENU, Some(&0u8), None, dir);
        let mut rig = Rig::new(snora::render(
            AppLayout::new(page())
                .header(header)
                .direction(dir)
                .on_close_menus(Msg::Close),
        ));
        let item = rig.targets()[0].bounds;
        println!(
            "[{dir:?}] 70-character item: x {:.1} .. {:.1} (window 0 .. 800)",
            item.x,
            item.x + item.width
        );
        assert!(
            item.x >= 0.0 && item.x + item.width <= 800.5,
            "[{dir:?}] the dropdown is outside the window: {item:?}"
        );
    }
}

// ---------------------------------------------------------------------------
// R-2, end to end, under `snora::render` and the documented wiring
// ---------------------------------------------------------------------------

/// Every wiring that has a sink (`menus.md`'s with the empty `Space`, and without it).
const COVERED: [Wiring; 2] = [Wiring::Documented, Wiring::SinkOnly];

#[test]
fn a_click_on_an_item_presses_it() {
    for wiring in COVERED {
        let mut rig = Rig::new(header_scene(true, wiring, LTR, 3));
        let at = rig.targets()[1].bounds.center();
        rig.click_at(at);
        assert_eq!(
            rig.messages,
            vec![item_pressed(1)],
            "[{wiring:?}] a click on an item must press it, and not close the menu"
        );
    }
}

#[test]
fn a_key_on_an_item_presses_it() {
    for wiring in COVERED {
        let mut rig = Rig::new(header_scene(true, wiring, LTR, 3));
        assert_eq!(
            rig.targets().len(),
            3,
            "[{wiring:?}] the items, and only the items, are focus targets"
        );
        assert!(rig.focused().is_empty(), "opening moved focus");
        rig.tab(false);
        assert_eq!(
            rig.focused(),
            vec![0],
            "[{wiring:?}] Tab did not reach item 0"
        );
        rig.enter();
        assert_eq!(rig.messages, vec![item_pressed(0)], "[{wiring:?}]");
    }
}

#[test]
fn a_click_outside_closes_and_presses_nothing() {
    for wiring in COVERED {
        for at in [PAGE_POINT, PAGE_CONTROL, trigger_center(LTR)] {
            let mut rig = Rig::new(header_scene(true, wiring, LTR, 3));
            rig.click_at(at);
            assert_eq!(
                rig.messages,
                vec![Msg::Close],
                "[{wiring:?}] a click at {at:?} (page, page control, trigger) must only close"
            );
        }
    }
}

#[test]
fn escape_closes_once_and_is_captured() {
    for wiring in COVERED {
        let mut rig = Rig::new(header_scene(true, wiring, LTR, 3));
        let status = rig.press(
            iced::keyboard::Key::Named(iced::keyboard::key::Named::Escape),
            iced::keyboard::Modifiers::empty(),
        );
        assert_eq!(rig.messages, vec![Msg::Close], "[{wiring:?}] once");
        assert_eq!(
            status,
            iced_runtime::core::event::Status::Captured,
            "[{wiring:?}]"
        );
    }
}

/// The trigger's focus is set aside while the menu is open and comes back after.
#[test]
fn focus_returns_to_the_trigger() {
    for wiring in COVERED {
        let mut rig = Rig::new(header_scene(false, wiring, LTR, 3));
        rig.tab(false);
        assert_eq!(
            rig.focused(),
            vec![0],
            "[{wiring:?}] Tab reaches the trigger"
        );
        rig.enter();
        assert_eq!(rig.messages, vec![Msg::Menu(MenuAction::MenuPressed(0))]);
        // The application opens the menu; the runtime rebuilds, then redraws.
        let mut rig = rig.rebuilt(header_scene(true, wiring, LTR, 3));
        // No ring under the open menu: the frame is the one of the same menu opened with
        // nothing ever focused. (`focused()` cannot say: a covered layer reports no target.)
        let mut never_focused = Rig::new(header_scene(true, wiring, LTR, 3));
        assert!(
            rig.frame() == never_focused.frame(),
            "[{wiring:?}] the trigger kept its ring under the open menu"
        );
        assert!(
            rig.focused().is_empty(),
            "[{wiring:?}] the trigger kept its ring under the open menu: {:?}",
            rig.focused()
        );
        rig.tab(false);
        assert_eq!(rig.focused(), vec![0], "[{wiring:?}] Tab reaches item 0");
        // Escape; the application closes the menu.
        rig.press(
            iced::keyboard::Key::Named(iced::keyboard::key::Named::Escape),
            iced::keyboard::Modifiers::empty(),
        );
        let mut rig = rig.rebuilt(header_scene(false, wiring, LTR, 3));
        let targets = rig.targets();
        assert_eq!(targets.len(), 2, "[{wiring:?}] trigger and page control");
        assert_eq!(
            rig.focused(),
            vec![0],
            "[{wiring:?}] focus did not return to the trigger"
        );
    }
}

// ---------------------------------------------------------------------------
// R-3: the engine learns it from the tree
// ---------------------------------------------------------------------------

/// With only the sink set (no `Space`), the layer is covered exactly while a menu is
/// open: the same view code, three states.
#[test]
fn the_cover_follows_what_the_tree_holds() {
    let mut rig = Rig::new(header_scene(false, Wiring::SinkOnly, LTR, 3));
    rig.click_at(PAGE_CONTROL);
    assert_eq!(rig.messages, vec![Msg::Page], "closed: the page is live");
    rig.messages.clear();

    let mut rig = rig.rebuilt(header_scene(true, Wiring::SinkOnly, LTR, 3));
    rig.click_at(PAGE_CONTROL);
    assert_eq!(rig.messages, vec![Msg::Close], "open: the page is covered");
    rig.messages.clear();

    let mut rig = rig.rebuilt(header_scene(false, Wiring::SinkOnly, LTR, 3));
    rig.click_at(PAGE_CONTROL);
    assert_eq!(
        rig.messages,
        vec![Msg::Page],
        "closed again: the page is live"
    );
}

/// **With no sink the page is covered until one ask goes unanswered** (RFC-164; it was "no cover, as today": `with_no_sink_the_page_stays_live`).
/// An open header menu asks for itself to be closed with `MenuCloseRequested`: the first press outside is that ask and reaches nothing;
/// an application that did not close it (this rig answers nothing) leaves the page as live as it was.
#[test]
fn with_no_sink_the_page_is_covered_until_one_ask_goes_unanswered() {
    let mut rig = Rig::new(header_scene(true, Wiring::Bare, LTR, 3));
    assert_eq!(
        rig.targets().len(),
        3,
        "the three items: the trigger and the page control are covered"
    );
    rig.click_at(PAGE_CONTROL);
    assert_eq!(
        rig.messages,
        vec![Msg::Menu(MenuAction::MenuCloseRequested(0))],
        "the press is the ask"
    );
    rig.messages.clear();
    let mut rig = rig.rebuilt(header_scene(true, Wiring::Bare, LTR, 3));
    assert_eq!(
        rig.targets().len(),
        5,
        "trigger, page control, three items: live after the ask went unanswered"
    );
    rig.click_at(PAGE_CONTROL);
    assert_eq!(rig.messages, vec![Msg::Page]);
}

/// `menus.md`'s empty `Space` is harmless: both wirings draw the same pixels and offer
/// the same targets.
#[test]
fn the_empty_space_is_harmless() {
    let mut a = Rig::new(header_scene(true, Wiring::Documented, LTR, 3));
    let mut b = Rig::new(header_scene(true, Wiring::SinkOnly, LTR, 3));
    let (fa, fb) = (a.frame(), b.frame());
    let differing: Vec<usize> = fa
        .as_chunks::<4>()
        .0
        .iter()
        .zip(fb.as_chunks::<4>().0)
        .enumerate()
        .filter(|(_, (x, y))| x != y)
        .map(|(i, _)| i)
        .collect();
    println!(
        "pixels differing with and without the Space: {} (first at {:?})",
        differing.len(),
        differing.first().map(|i| (i % 800, i / 800))
    );
    if let (Some(i), Some(j)) = (differing.first(), differing.last()) {
        println!(
            "  first {:?} {:?} vs {:?}",
            (i % 800, i / 800),
            &fa[i * 4..i * 4 + 4],
            &fb[i * 4..i * 4 + 4]
        );
        println!(
            "  last {:?} {:?} vs {:?}",
            (j % 800, j / 800),
            &fa[j * 4..j * 4 + 4],
            &fb[j * 4..j * 4 + 4]
        );
        let xs: Vec<usize> = differing.iter().map(|i| i % 800).collect();
        let ys: Vec<usize> = differing.iter().map(|i| i / 800).collect();
        println!(
            "  x {}..{} y {}..{}",
            xs.iter().min().unwrap(),
            xs.iter().max().unwrap(),
            ys.iter().min().unwrap(),
            ys.iter().max().unwrap()
        );
    }
    assert!(differing.is_empty(), "the Space changed what is drawn");
    let ta: Vec<_> = a.targets().iter().map(|t| t.bounds).collect();
    let tb: Vec<_> = b.targets().iter().map(|t| t.bounds).collect();
    assert_eq!(ta, tb, "the Space changed what is reachable");
}

/// The starter's wiring: the menu's content is the application's own, in `header_menu`,
/// and `app_header` gets an empty `items` list.
#[test]
fn the_starters_wiring_still_works() {
    let header = snora::widget::app_header("App", vec![menu(0)], &ON_MENU, Some(&0), None, LTR);
    let content: Element<'static, Msg> = snora::control(text("Open…"), snora::LayoutDirection::Ltr)
        .on_press(Msg::Menu(MenuAction::MenuItemPressed {
            menu_id: 0,
            menu_item_id: 9,
        }))
        .into();
    let scene = |content| {
        snora::render(
            AppLayout::new(page())
                .header(header_clone(&ON_MENU))
                .header_menu(content)
                .on_close_menus(Msg::Close),
        )
    };
    drop(header);
    let mut rig = Rig::new(scene(content));
    let n = rig.targets().len();
    assert!(
        n >= 1,
        "the application's own menu content is reachable ({n})"
    );
    let at = rig.targets().last().unwrap().bounds.center();
    rig.click_at(at);
    assert_eq!(rig.messages, vec![item_pressed(9)]);
    rig.messages.clear();
    rig.click_at(PAGE_POINT);
    assert_eq!(rig.messages, vec![Msg::Close]);
}

fn header_clone(on: &'static fn(MenuAction<u8, u8>) -> Msg) -> Element<'static, Msg> {
    snora::widget::app_header("App", vec![menu(0)], on, Some(&0), None, LTR)
}

// ---------------------------------------------------------------------------
// Q-3: the open menu's overlay passes `Inert`, and nothing else does
// ---------------------------------------------------------------------------

fn dialog_scene(menu_open: bool) -> Element<'static, Msg> {
    let header = snora::widget::app_header(
        "App",
        vec![menu(3)],
        &ON_MENU,
        menu_open.then_some(&0u8),
        None,
        LTR,
    );
    snora::render(
        AppLayout::new(page())
            .header(header)
            .on_close_menus(Msg::Close)
            .dialog(snora::Dialog::new(text("dialog").into()))
            .on_close_modals(Msg::Close),
    )
}

/// A menu open under a dialog is covered by the dim like everything else: its overlay is
/// not drawn above it, and its items are not reachable.
#[test]
fn a_modal_covers_the_open_menu_too() {
    let mut open = Rig::new(dialog_scene(true));
    let mut closed = Rig::new(dialog_scene(false));
    assert_eq!(
        open.frame(),
        closed.frame(),
        "the dropdown is drawn above the dim"
    );
    let n = open.targets().len();
    let m = closed.targets().len();
    assert_eq!(n, m, "the dropdown's items are reachable under the dim");
    // The premise: without the dialog, the same two scenes do differ.
    let mut a = Rig::new(header_scene(true, Wiring::SinkOnly, LTR, 3));
    let mut b = Rig::new(header_scene(false, Wiring::SinkOnly, LTR, 3));
    assert_ne!(
        a.frame(),
        b.frame(),
        "premise: an open dropdown draws something"
    );
    // And when the dialog goes, the open menu is there again.
    let mut rig = open.rebuilt(header_scene(true, Wiring::SinkOnly, LTR, 3));
    assert_eq!(rig.targets().len(), 3);
}

/// **A dialog that opens over a dropdown that is already laid out** (the 0.62 audit's H-3, M-049).
/// `a_modal_covers_the_open_menu_too` builds the dialog scene from the start, so the dropdown was
/// never open first; it is not edited, and states what it states. Here the menu is open and laid
/// out, and then the dialog opens (a rebuild keeping the widget state, as `view` does after
/// `update`): the dropdown is not drawn above the dim, and a click where its first item was is the
/// dim's, publishing `on_close_modals` and nothing else.
#[test]
fn a_dialog_opened_over_a_laid_out_dropdown_covers_it_and_takes_its_clicks() {
    let scene = |menu_open: bool, dialog: bool| {
        let header = snora::widget::app_header(
            "App",
            vec![menu(3)],
            &ON_MENU,
            menu_open.then_some(&0u8),
            None,
            LTR,
        );
        let mut layout = AppLayout::new(page())
            .header(header)
            .on_close_menus(Msg::Close);
        if dialog {
            layout = layout
                .dialog(snora::Dialog::new(text("dialog").into()))
                .on_close_modals(Msg::CloseModals);
        }
        snora::render(layout)
    };

    // The premise: with no dialog, a click on the first item's place presses it.
    let mut alone = Rig::new(scene(true, false));
    let item = *alone.targets().last().expect("the dropdown has items");
    let place = item.bounds.center();
    alone.click_at(place);
    assert!(
        alone
            .messages
            .iter()
            .any(|m| matches!(m, Msg::Menu(MenuAction::MenuItemPressed { .. }))),
        "premise: the click is on an item: {:?}",
        alone.messages
    );

    // The dropdown is open and laid out first; then the dialog opens.
    let mut rig = Rig::new(scene(true, false)).rebuilt(scene(true, true));
    let mut closed = Rig::new(scene(false, true));
    assert_eq!(
        rig.frame(),
        closed.frame(),
        "the dropdown is drawn above the dim"
    );
    rig.click_at(place);
    assert_eq!(
        rig.messages,
        vec![Msg::CloseModals],
        "a click where the dropdown's item was is the dim's, and only the dim's"
    );
}

#[test]
fn every_wiring_draws_the_dropdown_on_the_first_frame() {
    let mut closed = Rig::new(header_scene(false, Wiring::SinkOnly, LTR, 3));
    let plain = closed.frame();
    for wiring in [Wiring::Bare, Wiring::SinkOnly, Wiring::Documented] {
        let mut open = Rig::new(header_scene(true, wiring, LTR, 3));
        let shown = open.frame();
        let differing = shown
            .as_chunks::<4>()
            .0
            .iter()
            .zip(plain.as_chunks::<4>().0)
            .filter(|(x, y)| x != y)
            .count();
        assert!(
            differing > 500,
            "[{wiring:?}] the open menu drew {differing} pixels beyond the closed one: the dropdown is not on the screen"
        );
    }
}

/// Where a word is drawn: the centre of its laid-out run (`Operation::text`), so a test hovers **on the control it names**,
/// wherever the header's height and the title's width put it, and not at a point chosen by looking at one frame.
fn centre_of(scene: Element<'static, Msg>, word: &str) -> iced::Point {
    let mut rig = Rig::new(scene);
    let (_, b) = rig
        .text_runs()
        .into_iter()
        .find(|(t, _)| t == word)
        .unwrap_or_else(|| panic!("the scene draws {word:?}"));
    iced::Point::new(b.x + b.width / 2.0, b.y + b.height / 2.0)
}

/// A page overlay that is already showing when a menu opens. `Inert` cannot tell one
/// overlay in a group from another, so a covered page is given no pointer instead, and a
/// tooltip that needs one goes. Without that, the bubble floats above the open menu.
#[test]
fn a_page_tooltip_showing_when_a_menu_opens() {
    use iced::widget::tooltip;
    let scene = |open: bool, tip: bool| -> Element<'static, Msg> {
        let body: Element<'static, Msg> = if tip {
            tooltip(
                text("hover me"),
                text("TOOLTIP BUBBLE"),
                tooltip::Position::Bottom,
            )
            .into()
        } else {
            text("hover me").into()
        };
        let header = snora::widget::app_header(
            "App",
            vec![menu(3)],
            &ON_MENU,
            open.then_some(&0u8),
            None,
            LTR,
        );
        snora::render(
            AppLayout::new(body)
                .header(header)
                .on_close_menus(Msg::Close),
        )
    };
    let hover = centre_of(scene(false, true), "hover me");
    let mut with = Rig::new(scene(false, true));
    with.point_at(Some(hover));
    let mut without = Rig::new(scene(false, false));
    without.point_at(Some(hover));
    assert!(
        with.frame() != without.frame(),
        "premise: hovering showed no tooltip"
    );

    let mut with = with.rebuilt(scene(true, true));
    let mut without = without.rebuilt(scene(true, false));
    let differing = |a: &[u8], b: &[u8]| {
        a.as_chunks::<4>()
            .0
            .iter()
            .zip(b.as_chunks::<4>().0)
            .filter(|(x, y)| x != y)
            .count()
    };
    let (a, b) = (with.frame(), without.frame());
    assert_eq!(
        differing(&a, &b),
        0,
        "the page's tooltip is still drawn above the open menu"
    );
    // The pointer moves: the next event.
    with.point_at(Some(iced::Point::new(400.0, 400.0)));
    without.point_at(Some(iced::Point::new(400.0, 400.0)));
    let (a, b) = (with.frame(), without.frame());
    println!(
        "after the pointer moves away: {} px differ",
        differing(&a, &b)
    );
    assert_eq!(
        differing(&a, &b),
        0,
        "the tooltip is still showing after the pointer left"
    );
}

// ---------------------------------------------------------------------------
// Law 7: Escape publishes the escape message if one is set, else the close message
// ---------------------------------------------------------------------------

#[test]
fn escape_publishes_the_applications_escape_message_when_it_set_one() {
    for wiring in COVERED {
        let mut rig = Rig::new(header_scene_escaping(
            true,
            wiring,
            LTR,
            3,
            Some(Msg::EscapeMenu),
        ));
        rig.press(
            iced::keyboard::Key::Named(iced::keyboard::key::Named::Escape),
            iced::keyboard::Modifiers::empty(),
        );
        assert_eq!(
            rig.messages,
            vec![Msg::EscapeMenu],
            "[{wiring:?}] Escape must publish the application's escape message, once, and not the close message"
        );
    }
}

/// And a click outside still publishes the close message: the escape message is Escape's only.
#[test]
fn a_click_outside_still_publishes_the_close_message_when_an_escape_message_is_set() {
    let mut rig = Rig::new(header_scene_escaping(
        true,
        Wiring::SinkOnly,
        LTR,
        3,
        Some(Msg::EscapeMenu),
    ));
    rig.click_at(PAGE_POINT);
    assert_eq!(rig.messages, vec![Msg::Close]);
}

// ---------------------------------------------------------------------------
// A gap equal to the ring's reach: the trigger's focus ring is never covered
// ---------------------------------------------------------------------------

/// The pixels of a region of a frame (logical == physical at scale 1).
fn region(frame: &[u8], r: Rectangle) -> Vec<[u8; 4]> {
    let (x0, y0) = (r.x.floor().max(0.0) as usize, r.y.floor().max(0.0) as usize);
    // The far edge rounds down: a quad that ends at 40.8 is drawn to row 40, which the next
    // quad (starting at 40.8, snapped to 41) shares only when they overlap.
    let (x1, y1) = (
        ((r.x + r.width).floor() as usize).min(800),
        ((r.y + r.height).floor() as usize).min(600),
    );
    let mut out = Vec::new();
    for y in y0..y1 {
        for x in x0..x1 {
            let i = (y * 800 + x) * 4;
            out.push([frame[i], frame[i + 1], frame[i + 2], frame[i + 3]]);
        }
    }
    out
}

/// A scene with its list open, **after one ask the application did not answer** (RFC-164): a list that asks covers the page, its trigger
/// with it, until it has asked and been left open; these scenes have no application behind them, so the trigger they measure, focused
/// under the open list, is the trigger after one ignored ask (an Escape, and the rebuild that follows an update). A scene whose list
/// does not ask is left as it is.
fn released(make: impl Fn() -> Element<'static, Msg>) -> Rig<Msg> {
    let mut rig = Rig::new(make());
    if rig.named(iced::keyboard::key::Named::Escape, false)
        == iced_runtime::core::event::Status::Captured
    {
        rig.messages.clear();
        rig = rig.rebuilt(make());
    }
    rig
}

/// With the trigger focused, the ring is the same whether the menu is open or closed. Only
/// the no-cover case can have both: with a cover the trigger's focus is set aside (here: after one ignored ask).
fn ring_is_unobscured(
    closed: Element<'static, Msg>,
    open: impl Fn() -> Element<'static, Msg>,
    reach: f32,
) {
    ring_band_is_clear(closed, open, reach, false);
}

/// The same for a list that opened **above** its trigger: the ring's outer edge is where the renderer snaps it (a quad's edge is
/// drawn on the nearest pixel row), and so is the card's bottom edge, so the band's top row is the rounded one, not the floor: with the
/// edge at 569.8 the ring starts on row 570 and the card ends on row 569, and the floor would count row 569 (which the ring never
/// reaches) as the ring's.
fn ring_is_unobscured_above(
    closed: Element<'static, Msg>,
    open: impl Fn() -> Element<'static, Msg>,
    reach: f32,
) {
    ring_band_is_clear(closed, open, reach, true);
}

fn ring_band_is_clear(
    closed: Element<'static, Msg>,
    open: impl Fn() -> Element<'static, Msg>,
    reach: f32,
    snap_top: bool,
) {
    let mut closed = Rig::new(closed);
    closed.tab(false);
    assert_eq!(
        closed.focused(),
        vec![0],
        "premise: Tab focuses the trigger"
    );
    let trigger = closed.targets()[0].bounds;
    let mut open = released(open);
    open.tab(false);
    assert_eq!(
        open.focused(),
        vec![0],
        "premise: the trigger is focused under the open menu"
    );
    // The ring lies within `reach` of the control. Its lower edge is where the card begins.
    let mut band = Rectangle {
        x: trigger.x - reach,
        y: trigger.y - reach,
        width: trigger.width + 2.0 * reach,
        height: trigger.height + 2.0 * reach,
    };
    if snap_top {
        let top = band.y.round();
        band.height -= top - band.y;
        band.y = top;
    }
    let (a, b) = (region(&closed.frame(), band), region(&open.frame(), band));
    let differing = a.iter().zip(&b).filter(|(x, y)| x != y).count();
    assert_eq!(
        differing, 0,
        "the open menu covers {differing} pixels of the trigger's focus ring"
    );
}

#[test]
fn the_card_does_not_cover_the_triggers_ring_on_the_engine_path() {
    ring_is_unobscured(
        header_scene(false, Wiring::Bare, LTR, 3),
        || header_scene(true, Wiring::Bare, LTR, 3),
        2.0,
    );
}

#[cfg(feature = "design")]
#[test]
fn the_card_does_not_cover_the_triggers_ring_in_any_preset() {
    println!("\n## ring reach per preset (Tokens::focus.ring_offset)\n");
    // Every preset reaches 2 px; a token that reaches further is what tells the gap follows
    // the token and not a literal.
    let mut wide = snora::design::Tokens::light();
    wide.focus.ring_offset = 6.0;
    let all = common::par::presets()
        .into_iter()
        .chain([("light, ring_offset 6", wide)]);
    for (name, tokens) in all {
        let reach = tokens.focus.ring_offset;
        println!("- {name}: {reach}");
        let scene = |open: bool| -> Element<'static, Msg> {
            let tokens = Box::leak(Box::new(tokens.clone()));
            let header = snora::design::widget::app_header(
                tokens,
                "App",
                vec![menu(3)],
                &ON_MENU,
                open.then_some(&0u8),
                None,
                LTR,
            );
            snora::design::render(AppLayout::new(page()).header(header), tokens)
        };
        ring_is_unobscured(scene(false), || scene(true), reach);
    }
}

// ---------------------------------------------------------------------------
// A dropdown taller than the window scrolls, and the focused item is kept in view
// ---------------------------------------------------------------------------

/// Where the changed pixels between two frames are: their centre, and the height of the
/// box around them. The ring is what changed when the same view is drawn focused and not.
fn changed_box(shown: &[u8], plain: &[u8]) -> Option<(iced::Point, usize)> {
    let (mut n, mut sx, mut sy) = (0usize, 0usize, 0usize);
    let (mut top, mut bottom) = (usize::MAX, 0usize);
    for (i, (a, b)) in shown
        .as_chunks::<4>()
        .0
        .iter()
        .zip(plain.as_chunks::<4>().0)
        .enumerate()
    {
        if a != b {
            let (x, y) = (i % 800, i / 800);
            n += 1;
            sx += x;
            sy += y;
            top = top.min(y);
            bottom = bottom.max(y);
        }
    }
    (n > 0).then(|| {
        (
            iced::Point::new((sx / n) as f32, (sy / n) as f32),
            bottom - top + 1,
        )
    })
}

fn ring_centre(shown: &[u8], plain: &[u8]) -> Option<iced::Point> {
    changed_box(shown, plain).map(|(at, _)| at)
}

#[test]
fn a_tall_dropdown_scrolls_and_the_focused_item_is_in_view() {
    const ITEMS: u8 = 40;
    let scene = || header_scene(true, Wiring::SinkOnly, LTR, ITEMS);
    let mut rig = Rig::new(scene());
    println!("\n## {ITEMS} items in a 600 px window: where the ring is after each Tab\n");
    let mut last = None;
    let mut whole_ring: Option<usize> = None;
    for k in 0..usize::from(ITEMS) {
        rig.tab(false);
        assert_eq!(rig.focused(), vec![k], "Tab {k} did not reach item {k}");
        let shown = rig.frame();
        // The same view, same scroll, nothing focused: what the ring is drawn over.
        rig.focus_at(usize::MAX);
        let plain = rig.frame();
        rig.focus_at(k);
        let (at, height) = changed_box(&shown, &plain).unwrap_or_else(|| {
            panic!("item {k} is focused and no ring is drawn: it is out of view")
        });
        // The whole ring is in view, not only part of it: the same height as item 0's,
        // which is not near an edge (a ring cut off is shorter).
        let whole = *whole_ring.get_or_insert(height);
        // Up to 2 px shorter than item 0's: the ring's two lines are 2 px of ink each, and a line that stands on a half pixel spreads over
        // three rows, so the ring counts taller; and at the foot of the card the ring lies on the card's own edge, which a frame difference
        // does not see, so it counts a row less (read from the frames, with the item style of origin/main as with a row's rounded ring,
        // RFC-162 A-1: no ring is cut). A ring cut by more than that is the fault this reads for.
        assert!(
            height.abs_diff(whole) <= 2,
            "item {k}: the ring is {height} px tall, item 0's is {whole}: part of it is cut off"
        );
        assert!(
            (40.0..600.0).contains(&at.y),
            "item {k}: the ring is at {at:?}, outside the dropdown's room"
        );
        if k % 10 == 0 || k == usize::from(ITEMS) - 1 {
            println!("- item {k}: ring at y = {:.0}", at.y);
        }
        last = Some(at);
    }
    // The last item is at the bottom of the window, drawn, and pressable.
    let at = last.expect("40 Tabs");
    assert!(at.y > 500.0, "the last item is not at the bottom: {at:?}");
    let mut by_key = Rig::new(scene());
    for _ in 0..ITEMS {
        by_key.tab(false);
    }
    by_key.enter();
    assert_eq!(by_key.messages, vec![item_pressed(ITEMS - 1)]);
    // And by the pointer, where it is drawn.
    rig.click_at(at);
    assert_eq!(rig.messages, vec![item_pressed(ITEMS - 1)]);
}

/// A dropdown that fits is not scrolled: item 0 stays where it opened.
#[test]
fn a_dropdown_that_fits_does_not_scroll() {
    let mut open = Rig::new(header_scene(true, Wiring::SinkOnly, LTR, 3));
    let before = open.frame();
    for _ in 0..3 {
        open.tab(false);
    }
    open.focus_at(0);
    open.redraw();
    let mut clean = Rig::new(header_scene(true, Wiring::SinkOnly, LTR, 3));
    let plain = clean.frame();
    assert_eq!(plain, before, "premise: same view, same frame");
    let at = ring_centre(&open.frame(), &plain).expect("a ring on item 0");
    assert!(at.y < 80.0, "item 0 moved: ring at {at:?}");
}

/// Ruling 3: a page covered by a menu gets no pointer. A hover tint on a control a click
/// cannot reach would promise a click that does not happen.
#[test]
fn a_page_under_an_open_menu_shows_no_hover() {
    let scene = |open: bool| -> Element<'static, Msg> {
        let header = snora::widget::app_header(
            "App",
            vec![menu(3)],
            &ON_MENU,
            open.then_some(&0u8),
            None,
            LTR,
        );
        snora::render(
            AppLayout::new(
                iced::widget::button(text("page button"))
                    .on_press(Msg::Page)
                    .into(),
            )
            .header(header)
            .on_close_menus(Msg::Close),
        )
    };
    // The page button's own centre, read from the layout.
    let on_button = centre_of(scene(false), "page button");
    let away = iced::Point::new(700.0, 500.0);
    let frame = |open: bool, at: iced::Point| {
        let mut rig = Rig::new(scene(open));
        rig.point_at(Some(at));
        rig.redraw();
        rig.frame()
    };
    // The premise that makes a zero mean something: the open menu's dropdown does not cover the point. What the open menu
    // changed on the page (against the closed one, the pointer away) is the dropdown; the point is outside it.
    let (shut, open) = (frame(false, away), frame(true, away));
    let (mut x0, mut y0, mut x1, mut y1) = (usize::MAX, usize::MAX, 0usize, 0usize);
    for (i, (a, b)) in shut
        .as_chunks::<4>()
        .0
        .iter()
        .zip(open.as_chunks::<4>().0)
        .enumerate()
    {
        if a != b {
            let (x, y) = (i % 800, i / 800);
            x0 = x0.min(x);
            y0 = y0.min(y);
            x1 = x1.max(x);
            y1 = y1.max(y);
        }
    }
    assert!(x1 > x0, "premise: the open menu draws a dropdown");
    assert!(
        !((x0 as f32..=x1 as f32).contains(&on_button.x)
            && (y0 as f32..=y1 as f32).contains(&on_button.y)),
        "premise: the dropdown ({x0},{y0})-({x1},{y1}) covers the page button at {on_button:?}, so a zero would prove nothing"
    );
    let differing = |open: bool| {
        let (a, b) = (frame(open, away), frame(open, on_button));
        a.as_chunks::<4>()
            .0
            .iter()
            .zip(b.as_chunks::<4>().0)
            .filter(|(x, y)| x != y)
            .count()
    };
    assert!(
        differing(false) > 0,
        "premise: with the menu closed, hovering the page button shows hover"
    );
    assert_eq!(
        differing(true),
        0,
        "the page shows hover under an open menu"
    );
}

// ---------------------------------------------------------------------------
// 0.68 tranche 2, commit E: where a dropdown goes, and what it leaves uncovered
// ---------------------------------------------------------------------------

/// **A dropdown stays inside the window** (M-013), at either end edge and near the bottom, with a wide list and a tall one. A narrow
/// trigger (the header's "File") is put against each of the window's left and right edges, with the dropdown start-aligned (LTR) and
/// end-aligned (RTL): a list wider than the room beyond the trigger is **moved in**, not run off the edge it opened towards. A list
/// that ran off would still be drawn, so what is read is its viewport (`Operation::scrollable`): the list is a scrollable, whose
/// controls are laid out past its viewport and scrolled out of sight, so a control's bounds would say "outside" for a list that is
/// fine. (A trigger **on** the bottom edge has no room below it at all and opens a 0 px list: reported in the E request, not asserted.)
#[test]
fn a_dropdown_stays_inside_the_window_at_every_edge() {
    use iced::{Alignment, Length};
    for end_aligned in [false, true] {
        for (edge, ax, ay) in [
            ("right, near the bottom", Alignment::End, Alignment::End),
            ("left, near the bottom", Alignment::Start, Alignment::End),
            ("right, top", Alignment::End, Alignment::Start),
            ("left, top", Alignment::Start, Alignment::Start),
        ] {
            let scene = || -> Element<'static, Msg> {
                let items = (0..40).map(|i| {
                    text(format!(
                        "Item {i}: a label that is far wider than the trigger it hangs from, wide enough to run off an edge"
                    ))
                    .into()
                });
                let list = iced::widget::scrollable(column(items));
                let anchor = snora_interaction::MenuAnchor::new(
                    snora::control(text("File"), snora::LayoutDirection::Ltr).on_press(Msg::Page),
                    Some(list.into()),
                    end_aligned,
                    2.0,
                );
                // 120 px clear of the bottom edge: the list has room for a few rows and not for the 40.
                iced::widget::container(Element::from(anchor))
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .padding(iced::Padding {
                        bottom: 120.0,
                        ..iced::Padding::ZERO
                    })
                    .align_x(ax)
                    .align_y(ay)
                    .into()
            };
            let mut rig = Rig::new(scene());
            let trigger = rig.targets()[0].bounds;
            assert!(
                trigger.width < 100.0,
                "premise: the trigger is narrow ({trigger:?})"
            );
            let viewports = rig.scrollable_viewports();
            assert_eq!(viewports.len(), 1, "premise: one list scrolls");
            let v = viewports[0];
            assert!(
                v.width > 400.0,
                "premise: the list ({} px) is far wider than the room beyond the trigger",
                v.width
            );
            assert!(
                v.x >= -0.5 && v.y >= -0.5 && v.x + v.width <= 800.5 && v.y + v.height <= 600.5,
                "end_aligned {end_aligned} {edge}: the open list's viewport is at {v:?}, outside the 800x600 window"
            );
            assert!(
                v.height >= 60.0,
                "end_aligned {end_aligned} {edge}: the open list's viewport is {} px tall: a list with no room is not clamped, it is gone",
                v.height
            );
        }
    }
}

/// **A select's open list clears its trigger's focus ring** (V1-089): the trigger focused, the list closed and open, and the pixels
/// within the ring's reach of the trigger are the same in both. Six presets and a wide `ring_offset` token, so the gap is the token's
/// and not a literal. (`ring_is_unobscured` is the header's; this is the select's own placement, `MenuAnchor` with the ring's reach.)
#[cfg(feature = "design")]
#[test]
fn a_selects_open_list_does_not_cover_its_triggers_ring() {
    let mut wide = snora::design::Tokens::light();
    wide.focus.ring_offset = 6.0;
    let all = common::par::presets()
        .into_iter()
        .chain([("light, ring_offset 6", wide)]);
    for (name, tokens) in all {
        let reach = tokens.focus.ring_offset;
        let tokens: &'static snora::design::Tokens = Box::leak(Box::new(tokens));
        let scene = |open: bool| -> Element<'static, Msg> {
            let options = vec!["Apple", "Banana", "Cherry"];
            let select =
                snora::design::select(tokens, options, Some(&"Banana"), |_| Msg::Page, LTR)
                    .opened(open)
                    .on_open_change(|_| Msg::Page);
            // **Without the engine's cover.** An open list that asks puts a cover over the page and the trigger with it (RFC-164: the
            // trigger shows no ring while its list is open, as a header's title does not with `on_close_menus`), so a scene that
            // checks where the card stands relative to a *ringed* trigger is the anchor alone.
            common::removal::answered(iced::widget::container(select).padding(60).into())
        };
        println!("- select, {name}: reach {reach}");
        ring_is_unobscured(scene(false), || scene(true), reach);
    }
}

// ---------------------------------------------------------------------------
// 0.68 finding 4: a dropdown with no room below opens above
// ---------------------------------------------------------------------------
//
// **The rule** (one sentence): the list opens below its trigger; if it does not fit below and there is more room above, it opens
// above instead; either way it is no taller than the room on its side, and the rest scrolls.

/// A header menu in the **footer**, `clear` px above the window's bottom edge: the trigger is at the bottom of the window, with the
/// engine around it (the arrows' walk, the menu cover), and the dropdown has the room above it and little or none below.
fn footer_menu(open: bool, items: u8, clear: f32) -> Element<'static, Msg> {
    let active = open.then_some(&0u8);
    let header = snora::widget::app_header(
        "App",
        vec![menu(items)],
        &ON_MENU,
        active,
        None,
        LayoutDirection::Ltr,
    );
    snora::render(AppLayout::new(empty_page()).footer(Element::from(
        iced::widget::container(header).padding(iced::Padding {
            bottom: clear,
            ..iced::Padding::ZERO
        }),
    )))
}

/// A page with nothing to focus, so the menu's trigger is the first focus target.
fn empty_page() -> Element<'static, Msg> {
    iced::widget::space()
        .width(iced::Length::Fill)
        .height(iced::Length::Fill)
        .into()
}

/// The same menu in the header, at the top, where the list fits below it: the case that must not move.
fn header_menu_at_top(open: bool, items: u8) -> Element<'static, Msg> {
    header_scene(open, Wiring::Bare, LTR, items)
}

/// The open list's viewport and its trigger, the focus target at `index`.
fn list_and_trigger(mut rig: Rig<Msg>, index: usize) -> (Rectangle, Rectangle) {
    let viewports = rig.scrollable_viewports();
    assert_eq!(viewports.len(), 1, "premise: one open list");
    let trigger = rig.targets()[index].bounds;
    assert!(
        trigger.width > 20.0 && trigger.height > 20.0,
        "premise: target 1 is the menu's trigger ({trigger:?})"
    );
    (viewports[0], trigger)
}

/// **A trigger on the window's bottom edge opens its list above** (finding 4): drawn, inside the window, clear of the trigger, and
/// taller than one item, for a short list (all of it shows) and a long one (it scrolls in the room above).
#[test]
fn a_dropdown_with_no_room_below_opens_above() {
    for items in [3u8, 40] {
        let (v, trigger) = list_and_trigger(released(|| footer_menu(true, items, 0.0)), 0);
        assert!(
            v.y >= -0.5 && v.y + v.height <= trigger.y + 0.5,
            "{items} items: the list's viewport {v:?} is not above the trigger {trigger:?}"
        );
        assert!(
            v.height > 60.0,
            "{items} items: the list is {} px tall: no better than gone",
            v.height
        );
        if items == 3 {
            // All of a short list shows: three rows and their padding.
            assert!(v.height > 3.0 * 20.0, "the short list is cut: {v:?}");
        }
    }
}

/// **A thin room below, and more above, opens above** (a trigger 10 px from the bottom): the same defect, smaller.
#[test]
fn a_dropdown_with_a_thin_room_below_opens_above() {
    let (v, trigger) = list_and_trigger(released(|| footer_menu(true, 40, 10.0)), 0);
    assert!(
        v.y + v.height <= trigger.y + 0.5 && v.height > 60.0,
        "the list {v:?} should be above the trigger {trigger:?} and tall"
    );
}

/// **A list that fits below does not move**: the header's menu at the top of the window, with the list's top as a literal from the
/// run before the fix (42.8 px: the header's 8 px padding, the trigger's 30.8, then the ring's 2 px reach and the card's own 2 px
/// edge). The x and the width depend on the face, so only the vertical is a literal.
#[test]
fn a_dropdown_that_fits_below_stays_below() {
    let (v, trigger) = list_and_trigger(released(|| header_menu_at_top(true, 3)), 0);
    assert!(
        (v.y - (trigger.y + trigger.height + 4.0)).abs() < 0.01,
        "the list's top {} is not 4 px (the ring's reach and the card's edge) below the trigger's bottom {}",
        v.y,
        trigger.y + trigger.height
    );
    assert!(
        (v.y - BEFORE_FIX_TOP_OF_A_LIST_THAT_FITS).abs() < 0.01,
        "the list moved: its top is {}, it was {BEFORE_FIX_TOP_OF_A_LIST_THAT_FITS} before the fix",
        v.y
    );
}

/// The list's top, in a window 800 x 600, for `header_menu_at_top(true, 3)`: read on the tree before the flip was written.
const BEFORE_FIX_TOP_OF_A_LIST_THAT_FITS: f32 = 42.8;

/// **The ring band is clear when the list is above**: the trigger focused, the list closed and open, the pixels within the ring's
/// reach of the trigger the same in both (E10's law, for the flipped side).
#[test]
fn a_flipped_list_does_not_cover_its_triggers_ring() {
    ring_is_unobscured_above(
        footer_menu(false, 3, 0.0),
        || footer_menu(true, 3, 0.0),
        2.0,
    );
    ring_is_unobscured_above(
        footer_menu(false, 40, 0.0),
        || footer_menu(true, 40, 0.0),
        2.0,
    );
}

/// **The arrows walk a flipped list, and the focused item is drawn**: ↓ from the focused trigger takes the first item, each ↓ the
/// next, and every one is inside the list's viewport (scrolled into view) and inside the window; the frame changes with each (the
/// ring is drawn).
#[test]
fn the_arrows_walk_a_flipped_list_and_the_focused_item_is_drawn() {
    let mut rig = released(|| footer_menu(true, 40, 0.0));
    rig.tab(false);
    assert_eq!(rig.focused(), vec![0], "premise: the trigger is focused");
    assert!(
        rig.targets()[0].bounds.y > 400.0,
        "premise: target 0 is the trigger at the window's foot, not an item of the list"
    );
    let v = rig.scrollable_viewports()[0];
    let mut last = rig.frame();
    for step in 0..12 {
        rig.named(iced::keyboard::key::Named::ArrowDown, false);
        rig.redraw();
        let focused = rig.focused();
        assert_eq!(focused.len(), 1, "step {step}: one focused target");
        let item = rig.targets()[focused[0]].bounds;
        assert!(
            item.y >= v.y - 0.5 && item.y + item.height <= v.y + v.height + 0.5,
            "step {step}: the focused item {item:?} is outside the list's viewport {v:?}: not scrolled into view"
        );
        assert!(
            item.y + item.height <= 600.5,
            "step {step}: the focused item is below the window"
        );
        let now = rig.frame();
        assert_ne!(now, last, "step {step}: moving focus drew nothing");
        last = now;
    }
}

/// A design select in the footer, `clear` px above the window's bottom edge, open or closed, with `n` options.
#[cfg(feature = "design")]
fn footer_select(
    tokens: &'static snora::design::Tokens,
    open: bool,
    n: usize,
    clear: f32,
) -> Element<'static, Msg> {
    let options: Vec<String> = (0..n).map(|i| format!("Option {i}")).collect();
    let select = snora::design::select(tokens, options, None::<&String>, |_| Msg::Page, LTR)
        .opened(open)
        .on_open_change(|_| Msg::Page);
    // The select at the window's bottom edge, without the engine's cover (see `a_selects_open_list_does_not_cover_its_triggers_ring`).
    let _ = tokens;
    common::removal::answered(
        iced::widget::column![
            iced::widget::space::vertical(),
            iced::widget::container(select).padding(iced::Padding {
                bottom: clear,
                ..iced::Padding::ZERO
            }),
        ]
        .into(),
    )
}

/// **A select on the window's bottom edge opens its list above**, drawn, inside the window, taller than one item; a thin room
/// below and more above, the same; and the ring band is clear on the flipped side, in six presets and a wide `ring_offset` token.
#[cfg(feature = "design")]
#[test]
fn a_select_with_no_room_below_opens_above_and_clears_its_ring() {
    let mut wide = snora::design::Tokens::light();
    wide.focus.ring_offset = 6.0;
    let all = common::par::presets()
        .into_iter()
        .chain([("light, ring_offset 6", wide)]);
    for (name, tokens) in all {
        let reach = tokens.focus.ring_offset;
        let tokens: &'static snora::design::Tokens = Box::leak(Box::new(tokens));
        for (n, clear) in [(3usize, 0.0f32), (40, 0.0), (40, 10.0)] {
            let (v, trigger) =
                list_and_trigger(released(|| footer_select(tokens, true, n, clear)), 0);
            assert!(
                v.y >= -0.5 && v.y + v.height <= trigger.y + 0.5 && v.height > 60.0,
                "{name} {n} options, {clear} px clear: the list {v:?} is not above the trigger {trigger:?} and taller than one item"
            );
        }
        println!("- flipped select, {name}: reach {reach}");
        ring_is_unobscured_above(
            footer_select(tokens, false, 3, 0.0),
            || footer_select(tokens, true, 3, 0.0),
            reach,
        );
    }
}

/// **Under the engine's menu cover too** (`menus.md`'s wiring: `on_close_menus` and an empty `Space` in `header_menu`): a list that
/// opened above is walked by ↓ from nothing focused (the trigger is set aside under the cover), each item inside the list's viewport
/// and the window, and a click on the cover outside the list closes the menus once. The cover reads the open-menu mark from the
/// tree, not a position, so it follows the list wherever `place` puts it.
#[test]
fn a_flipped_list_works_under_the_menu_cover() {
    let header = snora::widget::app_header(
        "App",
        vec![menu(40)],
        &ON_MENU,
        Some(&0u8),
        None,
        LayoutDirection::Ltr,
    );
    let scene = snora::render(
        AppLayout::new(empty_page())
            .footer(header)
            .on_close_menus(Msg::Close)
            .header_menu(iced::widget::space().into()),
    );
    let mut rig = Rig::new(scene);
    let v = rig.scrollable_viewports()[0];
    assert!(
        v.height > 60.0 && v.y + v.height < 600.0,
        "premise: the list opened above: {v:?}"
    );
    for step in 0..6 {
        rig.named(iced::keyboard::key::Named::ArrowDown, false);
        rig.redraw();
        let focused = rig.focused();
        assert_eq!(focused.len(), 1, "step {step}: one focused target");
        let item = rig.targets()[focused[0]].bounds;
        assert!(
            item.y >= v.y - 0.5 && item.y + item.height <= v.y + v.height + 0.5,
            "step {step}: the focused item {item:?} is outside the list's viewport {v:?}"
        );
    }
    rig.messages.clear();
    rig.click_at(iced::Point::new(700.0, 100.0));
    assert_eq!(
        rig.messages,
        vec![Msg::Close],
        "a click on the cover outside the list closes the menus once"
    );
}

// ---------------------------------------------------------------------------
// RFC-162 R-1: an open list's item is the whole row.
// ---------------------------------------------------------------------------

#[cfg(feature = "design")]
mod whole_rows {
    use super::common::open_list::{
        Case, Kind, Shape, japanese, labels, many, right, shape_on, three, tokens_of,
    };
    use super::*;
    use iced::Size;

    const EPS: f32 = 0.06;

    const KINDS: [Kind; 4] = [
        Kind::Select,
        Kind::Header,
        Kind::ContextLayer,
        Kind::HeaderLayer,
    ];

    /// Which side of the list the labels stand against: **the start edge**, in every kind (RFC-162 A-2 put the header's there under
    /// RTL too: it had been missed, and its labels stood at the left).
    fn labels_on_the_right(_kind: Kind, dir: LayoutDirection) -> bool {
        dir == LayoutDirection::Rtl
    }

    /// How far label `i` is from the list's start edge.
    fn offset(s: &Shape, i: usize, on_the_right: bool) -> f32 {
        if on_the_right {
            right(s.card) - right(s.labels[i])
        } else {
            s.labels[i].x - s.card.x
        }
    }

    /// **Each row is as wide as the card (one width, with the same room at both sides), the card is as wide as the longest label's
    /// row would have been alone, and every label stands where it would stand alone** (RFC-162 R-1). The oracle for "where it was"
    /// is the list of that one label: its row has nothing to grow into, so it is today's layout, whatever the fonts.
    #[test]
    fn an_item_is_the_whole_row_and_nothing_moves() {
        let mut cases = 0;
        for kind in KINDS {
            for dir in [LayoutDirection::Ltr, LayoutDirection::Rtl] {
                for host in [16.0, 32.0] {
                    for (ls, size) in [
                        (three(), Size::new(800.0, 600.0)),
                        (japanese(), Size::new(800.0, 600.0)),
                        (many(8), Size::new(800.0, 600.0)),
                        (three(), Size::new(320.0, 480.0)),
                    ] {
                        let c = Case::new(kind, true)
                            .dir(dir)
                            .host(host)
                            .labels(ls.clone())
                            .size(size.width, size.height);
                        let s = shape_on(&c, None);
                        let name = c.name();
                        assert_eq!(s.rows.len(), ls.len(), "{name}: one row per item");
                        let width = s.rows[0].width;
                        let on_right = labels_on_the_right(kind, dir);
                        for (i, row) in s.rows.iter().enumerate() {
                            assert!(
                                (row.width - width).abs() < EPS,
                                "{name}: row {i} is {} wide, row 0 {width}",
                                row.width
                            );
                            assert!(
                                ((row.x - s.card.x) - (right(s.card) - right(*row))).abs() < EPS,
                                "{name}: row {i} {row:?} does not fill the card {:?}",
                                s.card
                            );
                        }
                        // A menu's items have no mark before the label: it stands one padding from the start edge of its row (under RTL
                        // the right edge of it), and no more.
                        if matches!(kind, Kind::Header | Kind::ContextLayer | Kind::HeaderLayer) {
                            for (row, label) in s.rows.iter().zip(&s.labels) {
                                let gap = if on_right {
                                    right(*row) - right(*label)
                                } else {
                                    label.x - row.x
                                };
                                assert!(
                                    (0.0..16.0).contains(&gap),
                                    "{name}: a label is {gap} px from the start edge of its row {row:?}"
                                );
                            }
                        }
                        let mut widest_alone = 0.0_f32;
                        for (i, l) in ls.iter().enumerate() {
                            let alone = shape_on(&c.clone().labels(vec![l.clone()]), None);
                            widest_alone = widest_alone.max(alone.card.width);
                            assert!(
                                (offset(&s, i, on_right) - offset(&alone, 0, on_right)).abs() < EPS
                                    && (s.labels[i].width - alone.labels[0].width).abs() < EPS,
                                "{name}: label {i} {:?} is not where it is alone ({:?} in {:?})",
                                s.labels[i],
                                alone.labels[0],
                                alone.card
                            );
                        }
                        assert!(
                            (s.card.width - widest_alone).abs() < EPS,
                            "{name}: the card is {} wide, the longest label's own card {widest_alone}",
                            s.card.width
                        );
                        cases += 1;
                    }
                }
            }
        }
        assert_eq!(cases, 4 * 2 * 2 * 4);
    }

    /// The same on the design path, for every preset this target runs (the row's padding and the ring are the tokens').
    #[test]
    fn an_item_is_the_whole_row_on_the_design_path() {
        for (name, _) in super::common::par::presets() {
            let t = tokens_of(name);
            for kind in KINDS {
                for dir in [LayoutDirection::Ltr, LayoutDirection::Rtl] {
                    let c = Case::new(kind, true).dir(dir).labels(labels(&[
                        "Light",
                        "A much longer option label",
                        "Dark",
                    ]));
                    let s = shape_on(&c, Some(t));
                    let width = s.rows[0].width;
                    for row in &s.rows {
                        assert!(
                            (row.width - width).abs() < EPS,
                            "{name} {}: rows differ in width",
                            c.name()
                        );
                        assert!(
                            ((row.x - s.card.x) - (right(s.card) - right(*row))).abs() < EPS,
                            "{name} {}: a row does not fill the card",
                            c.name()
                        );
                    }
                    let on_right = labels_on_the_right(kind, dir);
                    let alone = shape_on(
                        &c.clone().labels(vec!["A much longer option label".into()]),
                        Some(t),
                    );
                    assert!(
                        (s.card.width - alone.card.width).abs() < EPS,
                        "{name} {}: the card grew",
                        c.name()
                    );
                    assert!(
                        (offset(&s, 1, on_right) - offset(&alone, 0, on_right)).abs() < EPS
                            && (offset(&s, 0, on_right)
                                - offset(
                                    &shape_on(&c.clone().labels(vec!["Light".into()]), Some(t)),
                                    0,
                                    on_right
                                ))
                            .abs()
                                < EPS,
                        "{name} {}: a label moved",
                        c.name()
                    );
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------
// RFC-162 R-2: the card keeps every press on it.
// ---------------------------------------------------------------------------

#[cfg(feature = "design")]
mod open_card {
    use super::common::open_list::{
        Case, Kind, card_of, differing, differing_outside, frame_of, list_card_of, named_points,
        outcome, page_region, rig, rig_on, right, rows_in, tokens_of,
    };
    use super::*;
    use iced::{Point, mouse};

    const KINDS: [Kind; 4] = [
        Kind::Select,
        Kind::Header,
        Kind::ContextLayer,
        Kind::HeaderLayer,
    ];
    const BOTH: [LayoutDirection; 2] = [LayoutDirection::Ltr, LayoutDirection::Rtl];

    /// The change in a page region that no cause but the pointer's arrival makes: the noise a verdict must clear.
    const SCROLLED: usize = 1000;

    /// The points 1 px inside the card's perimeter, one per 4 px, corners included.
    fn strip(card: Rectangle) -> Vec<Point> {
        let mut out = Vec::new();
        let (x0, y0, x1, y1) = (
            card.x + 1.0,
            card.y + 1.0,
            right(card) - 1.0,
            card.y + card.height - 1.0,
        );
        let mut x = x0;
        while x <= x1 {
            out.push(Point::new(x, y0));
            out.push(Point::new(x, y1));
            x += 4.0;
        }
        out.push(Point::new(x1, y0));
        out.push(Point::new(x1, y1));
        let mut y = y0;
        while y <= y1 {
            out.push(Point::new(x0, y));
            out.push(Point::new(x1, y));
            y += 4.0;
        }
        out
    }

    /// **A press 1 px inside the card's edge, all round, chooses an item or nothing: it never reaches the page and never closes the
    /// list** (RFC-162 R-2), with and without `on_close_menus`, in both directions, on both paths. The premise: a press a little
    /// outside the card does reach the page, or close the list, so the probe sees a press that gets through.
    #[test]
    fn a_press_on_the_cards_edge_is_the_cards() {
        for (path, design) in [("engine", None), ("design", Some(tokens_of("light")))] {
            for kind in KINDS {
                for close in [false, true] {
                    for dir in BOTH {
                        let c = Case::new(kind, close).dir(dir);
                        let mut r = rig_on(&c, design);
                        let card = card_of(&mut r).expect("a card");
                        let name = format!("{path} {}", c.name());
                        let mut none = 0;
                        for p in strip(card) {
                            r.messages.clear();
                            r.click_at(p);
                            let o = outcome(&std::mem::take(&mut r.messages));
                            assert!(
                                o == "item" || o == "none",
                                "{name}: a press at {p:?} on the card's edge came out as {o:?}"
                            );
                            none += usize::from(o == "none");
                        }
                        if matches!(kind, Kind::Select | Kind::Header) {
                            assert!(
                                none > 0,
                                "{name}: no press on the edge was kept: the strip is not on the card's ring"
                            );
                        }
                        // Premise: just outside the card, a press gets through.
                        let mid = card.y + card.height / 2.0;
                        let outside = if right(card) + 6.0 < c.size.width {
                            Point::new(right(card) + 6.0, mid)
                        } else {
                            Point::new(card.x - 6.0, mid)
                        };
                        r.messages.clear();
                        r.click_at(outside);
                        let o = outcome(&std::mem::take(&mut r.messages));
                        assert_eq!(
                            o,
                            // A press outside an open select or an anchored header menu asks for it to be closed, wired or not
                            // (RFC-164); a menu in a layer asks in the next commit.
                            if close || matches!(kind, Kind::Select | Kind::Header) {
                                "close"
                            } else {
                                "page"
                            },
                            "{name}: premise, a press outside the card at {outside:?}"
                        );
                    }
                }
            }
        }
    }

    /// The same for a select in a dialog: a press on the card's edge neither closes the dialog (`on_close_modals`) nor the list.
    #[test]
    fn a_selects_card_in_a_dialog_keeps_its_presses() {
        for close in [false, true] {
            for dir in BOTH {
                let c = Case::new(Kind::Select, close).dir(dir).in_dialog();
                let mut r = rig(&c);
                let card = list_card_of(&mut r).expect("the list's card");
                let name = c.name();
                let mut tally = std::collections::BTreeMap::new();
                for p in strip(card) {
                    r.messages.clear();
                    r.click_at(p);
                    let o = outcome(&std::mem::take(&mut r.messages));
                    *tally.entry(o).or_insert(0usize) += 1;
                    assert!(
                        o == "item" || o == "none",
                        "{name}: a press at {p:?} on the card's edge came out as {o:?}"
                    );
                }
                println!("{name}: card {card:?}, presses on its edge {tally:?}");
                // Premise: on the dialog's backdrop, a press is the dialog's.
                r.messages.clear();
                r.click_at(Point::new(c.size.width - 4.0, c.size.height - 4.0));
                let o = outcome(&std::mem::take(&mut r.messages));
                assert!(
                    o != "none" && o != "item",
                    "{name}: premise, a press on the backdrop came out as {o:?}"
                );
            }
        }
    }

    /// The pointer's shape over the card is the arrow, never the page's, and a press that began on a row and ends on the edge is
    /// the card's too. Premise: with nothing open the same point shows the page's.
    #[test]
    fn the_pointer_over_the_card_is_not_the_pages() {
        for kind in [Kind::Select, Kind::Header] {
            let c = Case::new(kind, false);
            let mut r = rig(&c);
            let card = card_of(&mut r).expect("a card");
            let rows = rows_in(&mut r, card);
            for (n, (what, p)) in named_points(card, &rows).into_iter().enumerate() {
                let shape = r.interaction_at(p);
                // The first two points are on a row (a row now fills the card's width), which asks for the hand; the other two are on
                // the card's rim, where no row is: the arrow, and nothing the page beneath asks for.
                let on_a_row = n < 2;
                assert!(
                    shape == mouse::Interaction::Idle
                        || (on_a_row && shape == mouse::Interaction::Pointer),
                    "{}: {what}: the pointer shows {shape:?}",
                    c.name()
                );
            }
            let mut quiet = rig(&c.clone().closed());
            // Premise: the probe can see a shape that is not the arrow: the page's Pointer, over the same point of the page.
            let (_, p) = named_points(card, &rows)[2];
            assert_eq!(
                quiet.interaction_at(p),
                mouse::Interaction::Pointer,
                "{}: premise, a page button there",
                c.name()
            );
            // A press that began on a row and ends on the card's edge is nobody's.
            let on_row = Point::new(card.x + card.width / 2.0, rows[0].y + rows[0].height / 2.0);
            let edge = Point::new(card.x + 0.5, card.y + card.height - 0.5);
            r.messages.clear();
            r.point_at(Some(on_row));
            r.left_button(true);
            r.point_at(Some(edge));
            r.left_button(false);
            assert_eq!(r.messages, vec![], "{}: row to edge", c.name());
        }
    }

    /// Hover: the page's button under the card is not hovered by a pointer on the card. Seen as the pixels of the page's row to the
    /// right of the card; premise: with nothing open the same point hovers it.
    #[test]
    fn no_hover_beneath_the_card() {
        for kind in KINDS {
            for dir in BOTH {
                let c = Case::new(kind, false).dir(dir);
                let mut r = rig(&c);
                let card = card_of(&mut r).expect("a card");
                let rows = rows_in(&mut r, card);
                for (what, p) in named_points(card, &rows) {
                    let side = if right(card) + 12.0 < c.size.width {
                        right(card) + 8.0
                    } else {
                        4.0
                    };
                    let region = Rectangle {
                        x: side,
                        y: p.y - 1.0,
                        width: 3.0,
                        height: 2.0,
                    };
                    let away = Point::new(1.0, c.size.height - 1.0);
                    let hovered = |c: &Case| {
                        let mut r = rig(c);
                        r.point_at(Some(away));
                        let quiet = frame_of(&mut r);
                        r.point_at(Some(p));
                        differing(&quiet, &frame_of(&mut r), c.size, region)
                    };
                    let (open, closed) = (hovered(&c), hovered(&c.clone().closed()));
                    assert!(
                        closed > 0,
                        "{} {what}: premise, the page's row is hovered when nothing is open",
                        c.name()
                    );
                    assert_eq!(
                        open,
                        0,
                        "{} {what}: the page's row beside the card is hovered through it",
                        c.name()
                    );
                }
            }
        }
    }

    /// Tooltip: the page's own tooltip does not open under the card. Seen as pixels below the page's tip control; premise: with
    /// nothing open the same point opens it.
    #[test]
    fn no_tooltip_beneath_the_card() {
        for kind in KINDS {
            let c = Case::new(kind, false).tip();
            let mut r = rig(&c);
            let card = card_of(&mut r).expect("a card");
            let tip = r
                .text_runs()
                .into_iter()
                .find(|(t, _)| t.starts_with("page tip control"))
                .map(|(_, b)| b)
                .expect("the tip control");
            let rows = rows_in(&mut r, card);
            let region = Rectangle {
                x: 300.0,
                y: tip.y + tip.height + 1.0,
                width: 200.0,
                height: 40.0,
            };
            for (what, x) in [
                ("on a row", card.x + card.width / 2.0),
                ("at the card's end edge", right(card) - 1.0),
            ] {
                let p = Point::new(x, tip.y + tip.height / 2.0);
                assert!(
                    p.y >= card.y && p.y < card.y + card.height,
                    "{}: the tip control is under the card at {p:?} ({:?}, rows {:?})",
                    c.name(),
                    card,
                    rows.len()
                );
                let opened = |c: &Case| {
                    let mut r = rig(c);
                    r.point_at(Some(Point::new(1.0, c.size.height - 1.0)));
                    let quiet = frame_of(&mut r);
                    r.point_at(Some(p));
                    differing_outside(&quiet, &frame_of(&mut r), c.size, region, card)
                };
                assert!(
                    opened(&c.clone().closed()) > 0,
                    "{} {what}: premise, the tooltip opens with nothing over the control",
                    c.name()
                );
                assert_eq!(
                    opened(&c),
                    0,
                    "{} {what}: the page's tooltip opens under the card",
                    c.name()
                );
            }
        }
    }

    /// Wheel: a turn over the card does not scroll the page beneath. Seen as the pixels of the page below the card, with the noise of
    /// the pointer's arrival taken off; premise: with nothing open the same turn at the same point scrolls it.
    #[test]
    fn no_wheel_beneath_the_card() {
        for kind in KINDS {
            for dir in BOTH {
                let c = Case::new(kind, false).dir(dir).scroll();
                let mut r = rig(&c);
                let card = card_of(&mut r).expect("a card");
                let rows = rows_in(&mut r, card);
                let region = page_region(&c, card);
                for (what, p) in named_points(card, &rows) {
                    let turned = |c: &Case, wheel: bool| {
                        let mut r = rig(c);
                        let quiet = frame_of(&mut r);
                        if wheel {
                            r.wheel(p, 3);
                        } else {
                            r.point_at(Some(p));
                        }
                        differing(&quiet, &frame_of(&mut r), c.size, region)
                    };
                    let noise = turned(&c, false);
                    let closed = turned(&c.clone().closed(), true);
                    let open = turned(&c, true);
                    assert!(
                        closed > noise + SCROLLED,
                        "{} {what}: premise, the page scrolls ({closed} px, noise {noise})",
                        c.name()
                    );
                    assert!(
                        open <= noise + SCROLLED,
                        "{} {what}: the page scrolled under the card ({open} px, noise {noise})",
                        c.name()
                    );
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------
// RFC-162 A-1: a menu's row has the highlight a select's row has.
// ---------------------------------------------------------------------------

#[cfg(feature = "design")]
mod highlight {
    use super::common::open_list::{
        Case, Kind, card_of, change_box, contrast_of, frame_with, pixel, rig_on, right,
        row_targets, tokens_of,
    };
    use super::*;
    use iced::{Point, Theme};

    /// The two paths: the engine's, drawn with the host's theme, and the design path's, with a preset's tokens.
    fn paths() -> Vec<(String, Option<&'static snora::design::Tokens>, Theme)> {
        let mut out = vec![
            ("engine light".to_owned(), None, Theme::Light),
            ("engine dark".to_owned(), None, Theme::Dark),
        ];
        for (name, _) in super::common::par::presets() {
            let t = tokens_of(name);
            out.push((format!("design {name}"), Some(t), snora::design::theme(t)));
        }
        out
    }

    /// Which kinds draw on which path: the layer's menu has no design variant, the header's and the select's have both.
    fn kinds_of(design: bool) -> Vec<Kind> {
        if design {
            vec![Kind::Select, Kind::Header]
        } else {
            vec![Kind::Select, Kind::Header, Kind::ContextLayer]
        }
    }

    fn inside(b: Rectangle, row: Rectangle, slack: f32) -> bool {
        b.x >= row.x - slack
            && b.y >= row.y - slack
            && right(b) <= right(row) + slack
            && b.y + b.height <= row.y + row.height + slack
    }

    fn covers(b: Rectangle, row: Rectangle, slack: f32) -> bool {
        b.x <= row.x + slack
            && b.y <= row.y + slack
            && right(b) >= right(row) - slack
            && b.y + b.height >= row.y + row.height - slack
    }

    /// **What a click chooses, the highlight and the ring are one rectangle** (RFC-162 A-1), read from the frame. The pointer on the end
    /// edge of a short label's row (beside the word) draws the highlight over the whole row, and only it; the keyboard's focus on
    /// another row draws its ring around that row and no other; with both the two are seen; and where they are one row the ring reads
    /// against the highlight (3:1).
    #[test]
    fn the_highlight_the_ring_and_what_a_click_chooses_are_one_rectangle() {
        let mut ring_failures: Vec<String> = Vec::new();
        for (path, design, theme) in paths() {
            for kind in kinds_of(design.is_some()) {
                for dir in [LayoutDirection::Ltr, LayoutDirection::Rtl] {
                    let c = Case::new(kind, true).dir(dir);
                    let name = format!("{path} {}", c.name());
                    let mut r = rig_on(&c, design);
                    let card = card_of(&mut r).expect("a card");
                    let rows = row_targets(&mut r, card);
                    assert_eq!(rows.len(), 3, "{name}: three rows");
                    let away = Point::new(1.0, c.size.height - 1.0);
                    let end_of =
                        |row: Rectangle| Point::new(right(row) - 3.0, row.y + row.height / 2.0);
                    let (_, row0) = rows[0];
                    let (idx2, row2) = rows[2];
                    r.point_at(Some(away));
                    let rest = frame_with(&mut r, &theme);
                    // The pointer beside the short label of row 0.
                    r.point_at(Some(end_of(row0)));
                    let hovered = frame_with(&mut r, &theme);
                    let b = change_box(&rest, &hovered, c.size, card)
                        .unwrap_or_else(|| panic!("{name}: the pointer on row 0 changed nothing"));
                    assert!(
                        covers(b, row0, 1.5) && inside(b, row0, 1.5),
                        "{name}: the highlight {b:?} is not row 0 {row0:?}"
                    );
                    // Focus on row 2, the pointer away.
                    r.point_at(Some(away));
                    r.focus_at(idx2);
                    let ringed = frame_with(&mut r, &theme);
                    let b = change_box(&rest, &ringed, c.size, card)
                        .unwrap_or_else(|| panic!("{name}: focus on row 2 draws no ring"));
                    // A menu in a layer of its own is drawn in a scroller that clips the ring at its sides and its foot (as it did before this
                    // RFC): there the ring is the strip above the row; elsewhere it surrounds the row.
                    let at_row2 = if kind == Kind::ContextLayer {
                        (b.y + b.height - row2.y).abs() <= 5.0 && b.y > row0.y + row0.height
                    } else {
                        covers(b, row2, 1.5)
                    };
                    assert!(
                        at_row2 && b.y > row0.y + row0.height,
                        "{name}: the ring {b:?} is not at row 2 {row2:?} alone"
                    );
                    let ring_at = (row2.x + row2.width / 2.0, b.y + 1.0);
                    // Both at once, on two rows: both are seen.
                    r.point_at(Some(end_of(row0)));
                    let both = frame_with(&mut r, &theme);
                    assert_ne!(
                        pixel(&both, c.size, end_of(row0).x, end_of(row0).y),
                        pixel(&rest, c.size, end_of(row0).x, end_of(row0).y),
                        "{name}: the highlight is lost when another row has focus"
                    );
                    assert_eq!(
                        pixel(&both, c.size, ring_at.0, ring_at.1),
                        pixel(&ringed, c.size, ring_at.0, ring_at.1),
                        "{name}: the ring is lost under the pointer on another row"
                    );
                    // One row: the pointer on the focused row. The ring against the highlight beside it.
                    r.point_at(Some(end_of(row2)));
                    let one = frame_with(&mut r, &theme);
                    let ring = pixel(&one, c.size, ring_at.0, ring_at.1);
                    let fill = pixel(&one, c.size, end_of(row2).x, end_of(row2).y);
                    assert_ne!(
                        fill,
                        pixel(&rest, c.size, end_of(row2).x, end_of(row2).y),
                        "{name}: the focused row under the pointer shows no highlight"
                    );
                    let against_fill = contrast_of(ring, fill);
                    if against_fill < 3.0 {
                        ring_failures.push(format!(
                            "{name}: the ring {ring:?} reads {against_fill:.2}:1 against the highlight {fill:?}"
                        ));
                    }
                }
            }
        }
        assert!(
            ring_failures.is_empty(),
            "{} cells:\n{}",
            ring_failures.len(),
            ring_failures.join("\n")
        );
    }

    /// The text on the highlight: **the label's ink holds the level of its preset on the row's own fill at rest, under the pointer and
    /// pressed**, on both paths, for every preset (4.5, and 7 where the preset's own table says so) and every host theme the engine
    /// path draws (4.5), and the highlight is a visible step from rest (the sum of the three channels moves by 12 or more).
    #[test]
    fn the_label_holds_its_level_on_the_highlight_in_every_state() {
        const LEVELS: [(&str, f32); 8] = [
            ("light", 4.5),
            ("dark", 4.5),
            ("light_aaa", 7.0),
            ("dark_aaa", 7.0),
            ("high_contrast_light", 7.0),
            ("high_contrast_dark", 7.0),
            ("soft_light", 4.5),
            ("soft_dark", 4.5),
        ];
        let mut cells = 0;
        let mut failures = Vec::new();
        let mut run = |path: String,
                       design: Option<&'static snora::design::Tokens>,
                       theme: Theme,
                       floor: f32| {
            for kind in kinds_of(design.is_some()) {
                let c = Case::new(kind, true);
                let mut r = rig_on(&c, design);
                let card = card_of(&mut r).expect("a card");
                let (_, row) = row_targets(&mut r, card)[0];
                let (inner, mid) = (
                    Point::new(row.x + 6.0, row.y + 2.0),
                    Point::new(right(row) - 6.0, row.y + row.height / 2.0),
                );
                let mut seen: Vec<[u8; 3]> = Vec::new();
                for state in ["rest", "hovered", "pressed"] {
                    // A menu in a layer of its own has no surface: at rest its text is on the application's page, not on a fill of its own.
                    if state == "rest" && kind == Kind::ContextLayer {
                        continue;
                    }
                    r.left_button(false);
                    r.point_at(Some(Point::new(1.0, c.size.height - 1.0)));
                    if state != "rest" {
                        r.point_at(Some(mid));
                    }
                    if state == "pressed" {
                        r.left_button(true);
                    }
                    let f = frame_with(&mut r, &theme);
                    let fill = pixel(&f, c.size, inner.x + row.width / 2.0, inner.y);
                    // The ink: the pixel furthest in contrast from the fill, inside the row and 3 px in.
                    let mut best = (1.0_f32, fill);
                    for y in (row.y + 3.0) as usize..(row.y + row.height - 3.0) as usize {
                        for x in (row.x + 3.0) as usize..(right(row) - 3.0) as usize {
                            let p = pixel(&f, c.size, x as f32, y as f32);
                            let k = contrast_of(p, fill);
                            if k > best.0 {
                                best = (k, p);
                            }
                        }
                    }
                    cells += 1;
                    if best.0 < floor - 0.05 {
                        failures.push(format!("{path} {kind:?} {state}: ink {:?} on {fill:?} is {:.2}:1, floor {floor}", best.1, best.0));
                    }
                    seen.push(fill);
                }
                let step = |a: [u8; 3], b: [u8; 3]| {
                    a.iter()
                        .zip(b)
                        .map(|(x, y)| (i32::from(*x) - i32::from(y)).abs())
                        .sum::<i32>()
                };
                if seen.windows(2).any(|w| step(w[0], w[1]) < 12) {
                    failures.push(format!("{path} {kind:?}: the fills {seen:?} (rest, hovered, pressed) are not visible steps"));
                }
            }
        };
        for (name, _) in super::common::par::presets() {
            let floor = LEVELS
                .iter()
                .find(|(n, _)| *n == name)
                .unwrap_or_else(|| panic!("`{name}` is a new preset: say its level in LEVELS"))
                .1;
            let t = tokens_of(name);
            run(
                format!("design {name}"),
                Some(t),
                snora::design::theme(t),
                floor,
            );
        }
        for theme in Theme::ALL {
            run(format!("engine {theme}"), None, theme.clone(), 4.5);
        }
        assert!(
            failures.is_empty(),
            "{} of {cells} cells:\n{}",
            failures.len(),
            failures.join("\n")
        );
    }
}

/// RFC-164: an open list asks its application to be closed.
#[path = "menu_overlay/asks.rs"]
mod asks;
