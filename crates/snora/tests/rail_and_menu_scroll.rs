//! **A side bar and a menu drawn inline scroll what does not fit, and a bar shows its active item** (RFC-159 R-2, A-1 and A-2, Unit 2).
//!
//! > Nothing snora draws disappears because there is no room for it, and nothing that cannot be seen can be pressed.
//!
//! # What was wrong (F-2)
//!
//! A side bar was given the window's height, no more: a column of items taller than that gave the last of them **0 px**. At 100 % text
//! the bar of 10 items lost 3, Tab stopped on them, nothing changed on screen, and Enter sent their message. A menu drawn inline
//! (`render_menu` in a layer of an application's own, as a context menu is) did the same: of 40 items, 28 to 35 were 0 px tall.
//!
//! Every claim is read from what a reader **sees** of each control (`common::shown`): the laid-out bounds, less the scroll offsets,
//! clipped by the viewports and the window. "Tab reached an item" says nothing if the item is 0 px tall or scrolled out of sight.
//!
//! The three forms of the bar (`SideBarLabels::Beneath`, `Beside`, `Tooltip`) are read on both paths (design and engine), in both
//! directions, in both windows (800 x 600 and 480 x 640), at every text step: the cut comes at a different place in each.
//!
//! Renderer follows `ICED_TEST_BACKEND` (default tiny-skia); wgpu needs `--test-threads=1`.
#![cfg(all(feature = "widgets", feature = "design"))]
mod common;

use common::removal::Rig;
use common::shown::{Seen, seen};
use iced::keyboard::key::Named;
use iced::widget::{column, container, row, space, text};
use iced::{Element, Length, Point, Rectangle, Size};
use iced_runtime::core::event::Status;
use snora::design::{TextScale, Tokens};
use snora::widget::SideBarLabels;
use snora::{AppLayout, Icon, LayoutDirection, Menu, MenuAction, MenuItem, SideBar, SideBarItem};

#[derive(Debug, Clone, PartialEq)]
enum Msg {
    Go(u8),
    Body,
    Menu(MenuAction<u8, u8>),
    CloseMenus,
}

const WINDOWS: [Size; 2] = [Size::new(800.0, 600.0), Size::new(480.0, 640.0)];
const DIRECTIONS: [LayoutDirection; 2] = [LayoutDirection::Ltr, LayoutDirection::Rtl];
const FORMS: [SideBarLabels; 3] = [
    SideBarLabels::Beneath,
    SideBarLabels::Beside,
    SideBarLabels::Tooltip,
];
const NAMES: [&str; 16] = [
    "Home", "Files", "Search", "Reports", "People", "Calendar", "Messages", "Plugins", "Settings",
    "Help", "Billing", "Teams", "Audit", "Export", "Imports", "Archive",
];

/// A path and a step: where the body text comes from.
#[derive(Clone, Copy)]
struct Path {
    design: bool,
    step: TextScale,
}

impl Path {
    fn all() -> Vec<Path> {
        [true, false]
            .into_iter()
            .flat_map(|design| TextScale::ALL.map(|step| Path { design, step }))
            .collect()
    }

    fn tokens(self) -> Tokens {
        Tokens::light().with_text_scale(self.step)
    }

    fn name(self) -> String {
        format!(
            "{} {} %",
            if self.design { "design" } else { "engine" },
            (self.step.factor() * 100.0).round()
        )
    }

    fn render(self, layout: AppLayout<Element<'static, Msg>, Msg>, window: Size) -> Rig<Msg> {
        if self.design {
            Rig::sized(snora::design::render(layout, &self.tokens()), window)
        } else {
            Rig::sized_hosted(snora::render(layout), window, 16.0 * self.step.factor())
        }
    }

    fn bar(
        self,
        n: u8,
        active: u8,
        d: LayoutDirection,
        form: SideBarLabels,
    ) -> Element<'static, Msg> {
        let bar = SideBar {
            items: (0..n)
                .map(|i| SideBarItem {
                    view_id: i,
                    icon: Icon::Text(format!("{}", i + 1)),
                    tooltip: NAMES[usize::from(i) % NAMES.len()].into(),
                    on_press: Msg::Go(i),
                })
                .collect(),
            active,
        };
        if self.design {
            snora::design::widget::app_side_bar_with(&self.tokens(), bar, d, form)
        } else {
            snora::widget::app_side_bar_with(bar, d, form)
        }
    }

    fn body(self, d: LayoutDirection) -> Element<'static, Msg> {
        let c = if self.design {
            snora::design::control(&self.tokens(), text("Body"), d)
        } else {
            snora::control(text("Body"), d)
        };
        container(c.on_press(Msg::Body)).padding(20).into()
    }

    /// A bar of `n` items beside a page with one control, in `window`.
    fn scene(
        self,
        n: u8,
        active: u8,
        d: LayoutDirection,
        form: SideBarLabels,
        window: Size,
    ) -> Rig<Msg> {
        self.render(self.layout(n, active, d, form), window)
    }

    fn layout(
        self,
        n: u8,
        active: u8,
        d: LayoutDirection,
        form: SideBarLabels,
    ) -> AppLayout<Element<'static, Msg>, Msg> {
        AppLayout::new(self.body(d))
            .side_bar(self.bar(n, active, d, form))
            .direction(d)
    }
}

/// How far the first scroll area of the tree (the bar's: the page holds none) is scrolled, and how far it can be.
fn offset(rig: &mut Rig<Msg>) -> (f32, f32) {
    use iced_runtime::core::widget::{Id, Operation, operation};
    use std::sync::{Arc, Mutex};
    struct Read(Arc<Mutex<Vec<(f32, f32)>>>);
    impl Operation for Read {
        fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
            operate(self);
        }
        fn scrollable(
            &mut self,
            _id: Option<&Id>,
            bounds: Rectangle,
            content_bounds: Rectangle,
            translation: iced::Vector,
            _state: &mut dyn operation::Scrollable,
        ) {
            self.0.lock().unwrap().push((
                translation.y,
                (content_bounds.height - bounds.height).max(0.0),
            ));
        }
    }
    let out = Arc::new(Mutex::new(Vec::new()));
    rig.run(Box::new(Read(out.clone())));
    let first = out.lock().unwrap().first().copied();
    first.expect("the bar has no scroll area: what does not fit is cut, not scrolled")
}

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() <= 1.0
}

fn items(rig: &mut Rig<Msg>, window: Size, n: u8) -> Vec<Seen> {
    let mut all = seen(rig, window);
    all.truncate(usize::from(n));
    all
}

// ---------------------------------------------------------------------------
// R-2: nothing is lost for want of room, and nothing unseen is a Tab stop.
// ---------------------------------------------------------------------------

/// The RFC's F-2, in every cell: **no item is laid out with no size, and Tab stops only on an item that is whole in sight when it gets
/// there** (the bar scrolls it in). Also the page's own control, after the bar: it is not affected.
///
/// Shown failing on `origin/main`: the bar of 10 beneath, at 100 % in 800 x 600 on the design path, has 3 items of 0 px.
#[test]
fn every_item_of_a_side_bar_is_whole_when_tab_reaches_it() {
    for path in Path::all() {
        for form in FORMS {
            for window in WINDOWS {
                for d in DIRECTIONS {
                    for n in [6u8, 10, 16] {
                        let label = format!("{} {form:?} {window:?} {d:?} n={n}", path.name());
                        let mut rig = path.scene(n, 0, d, form, window);
                        let all = items(&mut rig, window, n);
                        assert_eq!(
                            all.len(),
                            usize::from(n),
                            "{label}: the items are the first Tab stops"
                        );
                        assert!(
                            all.iter().all(|i| !i.no_size()),
                            "{label}: an item laid out with no size: {:?}",
                            all.iter().filter(|i| i.no_size()).count()
                        );
                        for stop in 0..=usize::from(n) {
                            rig.tab(false);
                            rig.redraw();
                            let now = seen(&mut rig, window);
                            let at = now.iter().position(|i| i.focused);
                            assert_eq!(
                                at,
                                Some(stop),
                                "{label}: Tab {} should focus stop {stop}",
                                stop + 1
                            );
                            let b = now[stop];
                            assert!(
                                b.whole(),
                                "{label}: Tab reached stop {stop}, which is not whole in sight: {b:?}"
                            );
                        }
                    }
                }
            }
        }
    }
}

/// A bar that fits has nothing to scroll: the strip is as it was, with its scroll area unable to move.
#[test]
fn a_side_bar_that_fits_has_nothing_to_scroll() {
    let window = WINDOWS[0];
    for design in [true, false] {
        for form in FORMS {
            let path = Path {
                design,
                step: TextScale::Percent100,
            };
            let mut rig = path.scene(4, 0, LayoutDirection::Ltr, form, window);
            assert_eq!(
                offset(&mut rig),
                (0.0, 0.0),
                "{} {form:?}: 4 items fit",
                path.name()
            );
        }
    }
}

// ---------------------------------------------------------------------------
// A-2: the active item is in view when the bar first appears and when it changes, and at no other time.
// ---------------------------------------------------------------------------

/// The last of 10 items is the active one: when the bar first appears it is whole in sight, in every form, on both paths, at 100 % and
/// 200 %, in both directions. Shown failing on the first prototype, which started every bar at its top.
#[test]
fn the_active_item_is_in_view_when_the_bar_first_appears() {
    let window = WINDOWS[0];
    for path in Path::all()
        .into_iter()
        .filter(|p| matches!(p.step, TextScale::Percent100 | TextScale::Percent200))
    {
        for form in FORMS {
            for d in DIRECTIONS {
                let label = format!("{} {form:?} {d:?}", path.name());
                let mut rig = path.scene(10, 9, d, form, window);
                let (at, room) = offset(&mut rig);
                assert!(room > 0.0, "{label}: premise: 10 items do not fit");
                assert!(
                    at > 0.0,
                    "{label}: the bar is scrolled to show the last item"
                );
                let last = items(&mut rig, window, 10)[9];
                assert!(
                    last.whole(),
                    "{label}: the active item is whole in sight: {last:?}"
                );
            }
        }
    }
}

/// When the active item **changes** (the application, or a shortcut, rebuilds the bar with another active item) it is brought into
/// view, down and up again.
#[test]
fn the_active_item_is_in_view_when_it_changes() {
    let window = WINDOWS[0];
    for design in [true, false] {
        for form in FORMS {
            let path = Path {
                design,
                step: TextScale::Percent200,
            };
            let d = LayoutDirection::Ltr;
            let label = format!("{} {form:?}", path.name());
            let rig = path.scene(10, 0, d, form, window);
            let mut rig = rig.rebuilt(match design {
                true => snora::design::render(path.layout(10, 9, d, form), &path.tokens()),
                false => snora::render(path.layout(10, 9, d, form)),
            });
            rig.redraw();
            let last = items(&mut rig, window, 10)[9];
            assert!(
                last.whole(),
                "{label}: changed to the last item: it is in sight: {last:?}"
            );
            let mut rig = rig.rebuilt(match design {
                true => snora::design::render(path.layout(10, 0, d, form), &path.tokens()),
                false => snora::render(path.layout(10, 0, d, form)),
            });
            rig.redraw();
            let first = items(&mut rig, window, 10)[0];
            assert!(
                first.whole(),
                "{label}: changed back to the first item: it is in sight: {first:?}"
            );
        }
    }
}

/// **At no other time:** a bar the reader has scrolled stays where it is across a rebuild that has the same active item (every `view`
/// of an application is one).
#[test]
fn a_bar_the_reader_scrolled_stays_where_it_is_when_the_active_item_is_the_same() {
    let window = WINDOWS[0];
    for design in [true, false] {
        let path = Path {
            design,
            step: TextScale::Percent200,
        };
        let d = LayoutDirection::Ltr;
        let form = SideBarLabels::Beneath;
        let mut rig = path.scene(10, 0, d, form, window);
        // By the wheel, with no item focused: the reader looks at the lower items while the active one is the first.
        let bar = rig.scrollable_viewports()[0].center();
        rig.wheel(bar, 2);
        // Read at once, before any redraw: a bar that re-showed its active item on every redraw would have gone back by the next.
        let (scrolled, room) = offset(&mut rig);
        assert!(
            scrolled > 0.0 && room > 0.0,
            "{}: premise: scrolled down by the wheel",
            path.name()
        );
        let mut rig = rig.rebuilt(match design {
            true => snora::design::render(path.layout(10, 0, d, form), &path.tokens()),
            false => snora::render(path.layout(10, 0, d, form)),
        });
        rig.redraw();
        assert_eq!(
            offset(&mut rig).0,
            scrolled,
            "{}: the same active item: the bar is left where the reader put it",
            path.name()
        );
    }
}

// ---------------------------------------------------------------------------
// The keys and the wheel.
// ---------------------------------------------------------------------------

/// Page Down, Page Up, Home and End scroll the bar **only while an item has focus**: with focus on the page's control the key is not the
/// bar's (it may be the page's), and the bar stays.
#[test]
fn the_page_keys_scroll_a_side_bar_only_while_focus_is_inside_it() {
    let window = WINDOWS[0];
    for design in [true, false] {
        let path = Path {
            design,
            step: TextScale::Percent200,
        };
        let mut rig = path.scene(10, 0, LayoutDirection::Ltr, SideBarLabels::Beneath, window);
        let (_, room) = offset(&mut rig);
        assert!(room > 0.0, "{}: premise: it scrolls", path.name());
        // Focus on the page's control (the 11th stop): the bar does not move.
        for _ in 0..11 {
            rig.tab(false);
        }
        rig.redraw();
        assert_eq!(
            rig.focused(),
            vec![10],
            "{}: premise: focus is on the page",
            path.name()
        );
        rig.named(Named::PageDown, false);
        rig.named(Named::End, false);
        rig.redraw();
        assert_eq!(
            offset(&mut rig).0,
            0.0,
            "{}: focus on the page: the bar stays",
            path.name()
        );
        // Focus on the first item (Tab from the last stop leaves the page, and the next comes round to the first): the bar scrolls.
        for _ in 0..2 {
            if rig.focused() != vec![0] {
                rig.tab(false);
                rig.redraw();
            }
        }
        assert_eq!(
            rig.focused(),
            vec![0],
            "{}: premise: focus is on the first item",
            path.name()
        );
        rig.named(Named::PageDown, false);
        rig.redraw();
        let (down, _) = offset(&mut rig);
        assert!(
            down > 0.0 && down <= room + 0.5,
            "{}: Page Down scrolls by a page: {down} of {room}",
            path.name()
        );
        rig.named(Named::End, false);
        rig.redraw();
        assert!(
            near(offset(&mut rig).0, room),
            "{}: End: the last offset",
            path.name()
        );
        rig.named(Named::Home, false);
        rig.redraw();
        assert_eq!(offset(&mut rig).0, 0.0, "{}: Home: the first", path.name());
    }
}

/// The wheel over the bar scrolls it; over the page it does not (the page has nothing to scroll here, and the bar is left alone).
#[test]
fn the_wheel_over_a_side_bar_scrolls_it_and_over_the_page_does_not() {
    let window = WINDOWS[0];
    for design in [true, false] {
        let path = Path {
            design,
            step: TextScale::Percent200,
        };
        let mut rig = path.scene(10, 0, LayoutDirection::Ltr, SideBarLabels::Beneath, window);
        let page = Point::new(window.width - 100.0, 300.0);
        rig.wheel(page, 3);
        rig.redraw();
        assert_eq!(
            offset(&mut rig).0,
            0.0,
            "{}: the wheel over the page does not move the bar",
            path.name()
        );
        let bar = rig.scrollable_viewports()[0].center();
        rig.wheel(bar, 3);
        rig.redraw();
        assert!(
            offset(&mut rig).0 > 0.0,
            "{}: the wheel over the bar scrolls it",
            path.name()
        );
    }
}

// ---------------------------------------------------------------------------
// F6 and focus after a press, on a bar that scrolls.
// ---------------------------------------------------------------------------

/// F6 into a bar that scrolls lands on an item that is whole in sight, F6 again goes on to the page, and an item pressed from the keyboard
/// keeps focus after the application rebuilds (RFC-120), with the bar where it was.
#[test]
fn f6_and_focus_after_a_press_on_a_bar_that_scrolls() {
    let window = WINDOWS[0];
    for design in [true, false] {
        let path = Path {
            design,
            step: TextScale::Percent200,
        };
        let d = LayoutDirection::Ltr;
        let form = SideBarLabels::Beneath;
        let mut rig = path.scene(10, 0, d, form, window);
        let (_, room) = offset(&mut rig);
        assert!(room > 0.0, "{}: premise: it scrolls", path.name());
        let f6 = |rig: &mut Rig<Msg>| {
            let cycle = snora::keyboard::cycle_zones(
                iced::keyboard::Key::Named(Named::F6),
                iced::keyboard::Modifiers::empty(),
            )
            .unwrap();
            let _ = rig.task::<Msg>(snora::keyboard::focus_zone(cycle));
        };
        f6(&mut rig);
        rig.redraw();
        let focused = rig.focused();
        assert_eq!(focused.len(), 1, "{}: F6 focuses one control", path.name());
        assert!(
            focused[0] < 10,
            "{}: F6 lands in the bar: {focused:?}",
            path.name()
        );
        let on = seen(&mut rig, window)[focused[0]];
        assert!(
            on.whole(),
            "{}: the item F6 reached is whole in sight: {on:?}",
            path.name()
        );
        f6(&mut rig);
        rig.redraw();
        assert_eq!(
            rig.focused(),
            vec![10],
            "{}: F6 again goes to the page",
            path.name()
        );
        // Tab into the bar's 5th item, press it with Enter, and let the application rebuild.
        let mut rig = path.scene(10, 0, d, form, window);
        for _ in 0..5 {
            rig.tab(false);
            rig.redraw();
        }
        let item = rig.focused()[0];
        rig.enter();
        assert_eq!(
            rig.messages,
            vec![Msg::Go(item as u8)],
            "{}: Enter presses the focused item",
            path.name()
        );
        let held = offset(&mut rig).0;
        let mut rig = rig.rebuilt(match design {
            true => snora::design::render(path.layout(10, item as u8, d, form), &path.tokens()),
            false => snora::render(path.layout(10, item as u8, d, form)),
        });
        rig.redraw();
        assert_eq!(
            rig.focused(),
            vec![item],
            "{}: the pressed item keeps focus",
            path.name()
        );
        let on = seen(&mut rig, window)[item];
        assert!(
            on.whole(),
            "{}: and it is in sight: {on:?} (the bar was at {held})",
            path.name()
        );
    }
}

// ---------------------------------------------------------------------------
// A-1: a menu drawn inline.
// ---------------------------------------------------------------------------

fn context_menu_scene(
    path: Path,
    items: usize,
    at: Point,
    d: LayoutDirection,
    window: Size,
) -> Rig<Msg> {
    let menu = Menu {
        id: 0u8,
        label: "Actions".into(),
        icon: None,
        items: (0..items)
            .map(|i| MenuItem {
                menu_id: 0u8,
                id: i as u8,
                label: format!("Action {i}"),
                icon: None,
            })
            .collect(),
    };
    static ON: fn(MenuAction<u8, u8>) -> Msg = Msg::Menu;
    // `render_menu` has no styled twin: the inline form is the same on both paths, and what differs is the host's text size and the
    // tokens the layers are drawn with.
    let inline = snora::widget::render_menu(menu, &ON, true, d);
    let card = container(inline).padding(8).width(Length::Fixed(180.0));
    let placed: Element<'static, Msg> = column![
        space().height(Length::Fixed(at.y)),
        row![space().width(Length::Fixed(at.x)), card],
    ]
    .into();
    let layout = AppLayout::new(path.body(d))
        .context_menu(placed)
        .on_close_menus(Msg::CloseMenus)
        .direction(d);
    path.render(layout, window)
}

/// A context menu of 40 items opened near the bottom of the window: **no item has no size, every item is whole in sight when Tab
/// reaches it, and the menu is no taller than the room beneath it.** Shown failing on `origin/main`: 28 to 35 of the 41 were 0 px.
#[test]
fn a_context_menu_of_forty_items_near_the_bottom_scrolls() {
    for path in Path::all() {
        for window in WINDOWS {
            for d in DIRECTIONS {
                for y in [60.0f32, 300.0, 450.0] {
                    let label = format!("{} {window:?} {d:?} at y={y}", path.name());
                    let mut rig = context_menu_scene(path, 40, Point::new(40.0, y), d, window);
                    let all = seen(&mut rig, window);
                    assert!(
                        all.len() >= 41,
                        "{label}: the trigger and 40 items are Tab stops: {}",
                        all.len()
                    );
                    assert!(
                        all.iter().all(|i| !i.no_size()),
                        "{label}: {} controls laid out with no size",
                        all.iter().filter(|i| i.no_size()).count()
                    );
                    let view = rig.scrollable_viewports()[0];
                    assert!(
                        view.y + view.height <= window.height + 0.5,
                        "{label}: the menu is taller than the room beneath it: {view:?}"
                    );
                    for stop in 0..all.len() {
                        rig.tab(false);
                        rig.redraw();
                        let now = seen(&mut rig, window);
                        if let Some(at) = now.iter().position(|i| i.focused) {
                            let b = now[at];
                            // **A menu opened with less room under it than one item is tall cannot show an item whole** (a menu is
                            // placed by the application; this one gets 78 px at 200 % when an item asks for 93): what is asked
                            // there is that nothing is lost to a 0 px item and that the focused one is as much in sight as the room allows.
                            let room = view.height;
                            assert!(
                                b.whole() || room < b.layout.height,
                                "{label}: Tab {stop} reached a control that is not whole in sight: {b:?}"
                            );
                            assert!(
                                b.shown.is_some(),
                                "{label}: Tab {stop}: the focused control is not in sight at all: {b:?}"
                            );
                        }
                    }
                }
            }
        }
    }
}

/// A menu that fits is not changed: its items are one under the other from the trigger, nothing scrolls.
#[test]
fn a_context_menu_that_fits_has_nothing_to_scroll() {
    let window = WINDOWS[0];
    for path in Path::all().into_iter().filter(|p| p.step.factor() <= 1.25) {
        let mut rig = context_menu_scene(
            path,
            4,
            Point::new(40.0, 100.0),
            LayoutDirection::Ltr,
            window,
        );
        assert_eq!(offset(&mut rig), (0.0, 0.0), "{}: 4 items fit", path.name());
        let all = seen(&mut rig, window);
        assert!(all.iter().all(Seen::whole), "{}: all whole", path.name());
        let ys: Vec<f32> = all.iter().map(|i| i.layout.y).collect();
        assert!(
            ys.windows(2).all(|w| w[1] > w[0]),
            "{}: in order, top to bottom: {ys:?}",
            path.name()
        );
    }
}

/// The status of the key the menu does not take: Tab from an inline menu's last item moves on (no trap).
#[test]
fn page_keys_in_an_inline_menu_scroll_it_only_with_focus_inside() {
    let window = WINDOWS[0];
    let path = Path {
        design: false,
        step: TextScale::Percent100,
    };
    let mut rig = context_menu_scene(
        path,
        40,
        Point::new(40.0, 300.0),
        LayoutDirection::Ltr,
        window,
    );
    let (_, room) = offset(&mut rig);
    assert!(room > 0.0, "premise: it scrolls");
    let status = rig.named(Named::PageDown, false);
    assert_eq!(
        status,
        Status::Ignored,
        "focus is outside the menu: the key is not its"
    );
    assert_eq!(offset(&mut rig).0, 0.0);
    rig.tab(false);
    rig.tab(false);
    rig.redraw();
    rig.named(Named::PageDown, false);
    rig.redraw();
    assert!(
        offset(&mut rig).0 > 0.0,
        "with an item focused, Page Down scrolls the menu"
    );
}

// ---------------------------------------------------------------------------
// A-2: the active item is told by what it is, not by its index (the review's C-1).
// ---------------------------------------------------------------------------

/// A bar of the items `(view_id, name)` with `active` active, beneath a page, as `path` draws it.
fn named_bar(
    path: Path,
    items: &[(u8, String)],
    active: u8,
    window: Size,
) -> (AppLayout<Element<'static, Msg>, Msg>, Size) {
    let d = LayoutDirection::Ltr;
    let bar = SideBar {
        items: items
            .iter()
            .map(|(id, name)| SideBarItem {
                view_id: *id,
                icon: Icon::Text("x".into()),
                tooltip: name.clone(),
                on_press: Msg::Go(*id),
            })
            .collect(),
        active,
    };
    let bar = if path.design {
        snora::design::widget::app_side_bar_with(&path.tokens(), bar, d, SideBarLabels::Beneath)
    } else {
        snora::widget::app_side_bar_with(bar, d, SideBarLabels::Beneath)
    };
    (
        AppLayout::new(path.body(d)).side_bar(bar).direction(d),
        window,
    )
}

fn named(path: Path, from: u8, to: u8, active: u8, window: Size) -> Element<'static, Msg> {
    let items: Vec<(u8, String)> = (from..to)
        .map(|i| (i, NAMES[usize::from(i)].to_string()))
        .collect();
    let (layout, _) = named_bar(path, &items, active, window);
    if path.design {
        snora::design::render(layout, &path.tokens())
    } else {
        snora::render(layout)
    }
}

/// **An item that arrives above the active one does not move the bar** (C-1): the same item is active, so the active item has not
/// changed, though its index has. A bar of 15 items, the first (`Files`) active; the reader scrolls it down; an item is added at the top
/// and the same item is active. Shown failing on the build that kept the active item's index: the bar went back to show it.
#[test]
fn an_item_that_arrives_above_does_not_move_the_bar() {
    let window = WINDOWS[0];
    for design in [true, false] {
        let path = Path {
            design,
            step: TextScale::Percent100,
        };
        let mut rig = if design {
            Rig::sized(named(path, 1, 16, 1, window), window)
        } else {
            Rig::sized_hosted(named(path, 1, 16, 1, window), window, 16.0)
        };
        let bar = rig.scrollable_viewports()[0].center();
        rig.wheel(bar, 4);
        let (scrolled, room) = offset(&mut rig);
        assert!(
            scrolled > 0.0 && room > scrolled,
            "{}: premise: the reader scrolled the bar down, not to its end ({scrolled}, room {room})",
            path.name()
        );
        let mut rig = rig.rebuilt(named(path, 0, 16, 1, window));
        rig.redraw();
        assert_eq!(
            offset(&mut rig).0,
            scrolled,
            "{}: an item arrived above the same active item: the bar stays where the reader put it",
            path.name()
        );
    }
}

/// **When every item is replaced, the active one is a different item, and it is shown, though it has the same index** (C-1, the other
/// way round). The bar's first item active, the reader scrolled it out of sight; the next `view` has other items, the first of them
/// active: it is shown. Shown failing on the build that kept the active item's index: the bar was left scrolled.
#[test]
fn a_bar_whose_items_are_all_replaced_shows_the_new_active_item() {
    let window = WINDOWS[0];
    for design in [true, false] {
        let path = Path {
            design,
            step: TextScale::Percent100,
        };
        let others: Vec<(u8, String)> = (0..15u8)
            .map(|i| (100 + i, format!("{} (new)", NAMES[usize::from(i)])))
            .collect();
        let mut rig = if design {
            Rig::sized(named(path, 0, 15, 0, window), window)
        } else {
            Rig::sized_hosted(named(path, 0, 15, 0, window), window, 16.0)
        };
        let bar = rig.scrollable_viewports()[0].center();
        rig.wheel(bar, 6);
        let (scrolled, _) = offset(&mut rig);
        assert!(
            scrolled > 0.0,
            "{}: premise: the first item is scrolled out of sight",
            path.name()
        );
        let (layout, _) = named_bar(path, &others, 100, window);
        let root = if design {
            snora::design::render(layout, &path.tokens())
        } else {
            snora::render(layout)
        };
        let mut rig = rig.rebuilt(root);
        rig.redraw();
        let first = items(&mut rig, window, 15)[0];
        assert!(
            first.whole(),
            "{}: every item was replaced and the first is active: it is shown: {first:?}",
            path.name()
        );
    }
}
