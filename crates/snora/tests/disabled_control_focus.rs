//! Where focus is, and where Tab goes, after the focused control is disabled (RFC-157 Unit 1, F-1, R-1 and Q-3).
//!
//! > **A control that is disabled lets go of focus. Nothing is focused, and the next Tab carries on from that control. Enabling it
//! > again does not give focus back.**
//!
//! It is the same whether the application disabled it or the reader's own press did, with an event between two rebuilds or
//! without one (RFC-157 F-1: the outcome was once a matter of an event's timing).
//!
//! Every case builds the page as an application does (`snora::render`, so with the engine's `Inert` tracker), reads focus **three
//! ways that must agree**, and in every layout it can be asked in: the tree's focus flags, **a ring read from pixels**
//! (`ring_on`: a flag nobody draws is no focus, and a ring nobody's flag explains is two), and where Tab and Shift+Tab go. The
//! layouts are a plain column, a nested row and `snora::list`: one layout is not a rule.
//!
//! **What these would not catch:** a control kind other than `snora::control` and `snora::text_input` (the bars' items reach the
//! same `Control`; they are tested where they are, in `bars_keep_focus`); a page with a scrollable, a menu or a toast between the
//! controls; and the real runtime, which draws after a rebuild on its own: the rig draws only where a test says `redraw`, which
//! is why every case is asked both ways.
//!
//! The renderer follows `ICED_TEST_BACKEND` (default tiny-skia). A wgpu run must use `--test-threads=1`.

#![cfg(all(feature = "widgets", feature = "design"))]

mod common;
use common::removal::{Rig, ring_on};
use iced::Element;
use iced::widget::{column, row, text};
use snora::{AppLayout, LayoutDirection::Ltr};

#[derive(Debug, Clone, PartialEq)]
enum Msg {
    Go(char),
    Type(String),
}

#[derive(Clone, Copy, Debug)]
enum Layout {
    Column,
    NestedRow,
    List,
}
const LAYOUTS: [Layout; 3] = [Layout::Column, Layout::NestedRow, Layout::List];

/// One control of the page: enabled, it has a handler.
fn ctl(n: char, on: bool) -> Element<'static, Msg> {
    let c = snora::control(text(n.to_string()), Ltr);
    if on {
        c.on_press(Msg::Go(n)).into()
    } else {
        c.into()
    }
}

/// A, B, C, D: B is the one the tests disable. `on` says which of the four are enabled.
fn page_of(l: Layout, on: [bool; 4]) -> Element<'static, Msg> {
    let body: Element<'static, Msg> = match l {
        Layout::Column => column![
            ctl('A', on[0]),
            ctl('B', on[1]),
            ctl('C', on[2]),
            ctl('D', on[3])
        ]
        .into(),
        Layout::NestedRow => column![
            ctl('A', on[0]),
            row![ctl('B', on[1]), ctl('C', on[2])],
            ctl('D', on[3])
        ]
        .into(),
        Layout::List => snora::list(
            ['A', 'B', 'C', 'D'],
            |c| *c,
            move |c| {
                let at = "ABCD".find(c).unwrap_or(0);
                column![ctl(c, on[at])].into()
            },
        )
        .into(),
    };
    snora::render(AppLayout::new(body))
}
fn page(l: Layout, b_on: bool) -> Element<'static, Msg> {
    page_of(l, [true, b_on, true, true])
}

/// The names of the focus targets, in Tab order, for the page with these four enabled.
fn names(on: [bool; 4]) -> String {
    "ABCD"
        .chars()
        .zip(on)
        .filter(|(_, o)| *o)
        .map(|(c, _)| c)
        .collect()
}

/// Which control holds focus, by its name; `-` when nothing does.
fn who(r: &mut Rig<Msg>, on: [bool; 4]) -> String {
    let n = names(on);
    let f = r.focused();
    if f.is_empty() {
        "-".into()
    } else {
        f.iter().map(|i| n.chars().nth(*i).unwrap_or('?')).collect()
    }
}

/// Is a focus ring drawn anywhere, read from pixels: this frame against the same page nobody has focused.
fn ring_drawn(r: &mut Rig<Msg>, l: Layout, on: [bool; 4]) -> bool {
    let mut clean = Rig::new(page_of(l, on));
    clean.redraw();
    r.redraw();
    ring_on(r, &mut clean).is_some()
}

/// One page, focus put on B by the application, then B is disabled. `redraw`: an event reaches the tree between the rebuild and the
/// reading.
fn disabled_after_the_application_focused_it(l: Layout, redraw: bool) -> Rig<Msg> {
    let mut r = Rig::new(page(l, true));
    r.focus_at(1);
    r.redraw();
    assert_eq!(who(&mut r, [true; 4]), "B", "premise: B has focus");
    let mut r = r.rebuilt_quiet(page(l, false));
    if redraw {
        r.redraw();
    }
    r
}

/// The same, with B clicked first (a click presses and focuses nothing, and makes B Tab's starting point) and then disabled.
fn disabled_after_a_click(l: Layout, redraw: bool) -> Rig<Msg> {
    let mut r = Rig::new(page(l, true));
    let b = r.targets()[1].bounds;
    r.click_at(b.center());
    assert!(
        r.messages.contains(&Msg::Go('B')),
        "premise: the click pressed B"
    );
    assert_eq!(
        who(&mut r, [true; 4]),
        "-",
        "premise: a click focuses nothing"
    );
    // The pointer leaves: a control under it is drawn hovered, and the pixels would call that a ring.
    r.point_at(None);
    let mut r = r.rebuilt_quiet(page(l, false));
    if redraw {
        r.redraw();
    }
    r
}

const OFF: [bool; 4] = [true, false, true, true];

/// **Q-3's table, B disabled by the application and B clicked then disabled** (the Enter row is in the tracker's test, below).
/// Nothing is focused and no ring is drawn; Tab goes to C and Shift+Tab to A; and enabling B again gives nothing back, and Tab
/// still goes to C. Before RFC-157 the same eighteen cases gave five different answers (the top of the page, C focused, B focused
/// again).
#[test]
fn nothing_is_focused_and_tab_carries_on_from_the_disabled_control() {
    let mut failures = Vec::new();
    for l in LAYOUTS {
        for cause in ["the application", "a click"] {
            for redraw in [false, true] {
                let start = |cause: &str| match cause {
                    "a click" => disabled_after_a_click(l, redraw),
                    _ => disabled_after_the_application_focused_it(l, redraw),
                };
                let at = format!("{l:?}, {cause}, event={redraw}");
                let mut r = start(cause);
                let focus = who(&mut r, OFF);
                let ring = ring_drawn(&mut r, l, OFF);
                let mut r = start(cause);
                r.tab(false);
                let tab = who(&mut r, OFF);
                let mut r = start(cause);
                r.tab(true);
                let back = who(&mut r, OFF);
                // Enabled again: nothing comes back, and Tab still carries on from the same place.
                let again = |tab_back: Option<bool>| {
                    let mut r = start(cause).rebuilt_quiet(page(l, true));
                    if redraw {
                        r.redraw();
                    }
                    let focus = who(&mut r, [true; 4]);
                    let ring = ring_drawn(&mut r, l, [true; 4]);
                    if let Some(shift) = tab_back {
                        r.tab(shift);
                    }
                    (focus, ring, who(&mut r, [true; 4]))
                };
                let (again_focus, again_ring, _) = again(None);
                let (_, _, again_tab) = again(Some(false));
                let (_, _, again_back) = again(Some(true));
                let got = (focus.as_str(), ring, tab.as_str(), back.as_str());
                if got != ("-", false, "C", "A") {
                    failures.push(format!("{at}: disabled: focus={focus}, ring drawn={ring}, Tab->{tab}, Shift+Tab->{back} (wanted -, false, C, A)"));
                }
                let got = (
                    again_focus.as_str(),
                    again_ring,
                    again_tab.as_str(),
                    again_back.as_str(),
                );
                if got != ("-", false, "C", "A") {
                    failures.push(format!("{at}: enabled again: focus={again_focus}, ring drawn={again_ring}, Tab->{again_tab}, Shift+Tab->{again_back} (wanted -, false, C, A)"));
                }
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// **F-1's cells** (RFC-157): the first control is focused and disabled, with and without an event before it is enabled again, and
/// with and without the application focusing something meanwhile. Whatever the timing, nothing the reader did not choose is focused:
/// a disabled control does not keep focus until an event happens to clear it (before: `[0]` and `[0, 1]`, a ring on a control nobody
/// can use, and two rings).
#[test]
fn a_disabled_control_does_not_keep_focus_until_an_event_comes() {
    let two = |first_on: bool| -> Element<'static, Msg> {
        let first = snora::control(text("Prune"), Ltr);
        let first: Element<'static, Msg> = if first_on {
            first.on_press(Msg::Go('x')).into()
        } else {
            first.into()
        };
        column![first, ctl('o', true)].into()
    };
    let mut failures = Vec::new();
    for redraw in [false, true] {
        for moved in [false, true] {
            let mut r = Rig::new(two(true));
            r.focus_at(0);
            r.redraw();
            assert_eq!(r.focused(), vec![0], "premise");
            let mut r = r.rebuilt_quiet(two(false));
            if redraw {
                r.redraw();
            }
            if moved {
                // The application focuses the only target there is, `Other`.
                r.focus_at(0);
            }
            let mut r = r.rebuilt_quiet(two(true));
            let wanted: Vec<usize> = if moved { vec![1] } else { vec![] };
            if r.focused() != wanted {
                failures.push(format!("event={redraw}, focus moved meanwhile={moved}: focused {:?}, wanted {wanted:?}", r.focused()));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// The same four cells for `snora::text_input`, which let go already: this passes on the code before, so it tells nothing about the
/// change, and says what must stay true.
#[test]
fn a_disabled_text_input_does_not_keep_focus_either() {
    let two = |on: bool| -> Element<'static, Msg> {
        let i = snora::text_input("a", Ltr);
        let i: Element<'static, Msg> = if on {
            i.on_input(Msg::Type).into()
        } else {
            i.into()
        };
        column![i, ctl('o', true)].into()
    };
    for redraw in [false, true] {
        for moved in [false, true] {
            let mut r = Rig::new(two(true));
            r.focus_at(0);
            r.redraw();
            assert_eq!(r.focused(), vec![0], "premise");
            let mut r = r.rebuilt_quiet(two(false));
            if redraw {
                r.redraw();
            }
            if moved {
                r.focus_at(0);
            }
            let r2 = r.rebuilt_quiet(two(true));
            let mut r2 = r2;
            assert_eq!(
                r2.focused(),
                if moved { vec![1] } else { vec![] },
                "event={redraw}, moved={moved}"
            );
        }
    }
}

/// **The ends.** The first control disabled while focused and Shift+Tab, the last and Tab: nothing, as after a click on the first or
/// the last control (before: Shift+Tab went to the last control and Tab to the first, as if nothing had been chosen).
#[test]
fn at_the_ends_tab_goes_nowhere_as_after_a_click() {
    let mut failures = Vec::new();
    for (name, at, on) in [
        ("first", 0usize, [false, true, true, true]),
        ("last", 3, [true, true, true, false]),
    ] {
        for redraw in [false, true] {
            for shift in [false, true] {
                let mut r = Rig::new(page_of(Layout::Column, [true; 4]));
                r.focus_at(at);
                r.redraw();
                let mut r = r.rebuilt_quiet(page_of(Layout::Column, on));
                if redraw {
                    r.redraw();
                }
                r.tab(shift);
                let got = who(&mut r, on);
                // Past the end there is nothing to go to; towards the middle, the neighbour.
                let wanted = match (name, shift) {
                    ("first", true) | ("last", false) => "-",
                    ("first", false) => "B",
                    _ => "C",
                };
                if got != wanted {
                    failures.push(format!("{name} disabled, event={redraw}, shift={shift}: Tab went to {got}, wanted {wanted}"));
                }
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// **The latest starting point wins.** One starting point at a time: the most recent of a click and a control letting go.
/// (a) a click on D, then the application focuses B, then B is disabled: Tab goes to C (B is the latest). (b) B is disabled, then the
/// reader clicks D: the click is later, Shift+Tab from nothing at D. (c) B is disabled and Tab goes to C: Tab ended B's place, so Shift+Tab
/// goes to A, from C.
#[test]
fn the_latest_starting_point_wins() {
    for redraw in [false, true] {
        let l = Layout::Column;
        // (a)
        let mut r = Rig::new(page(l, true));
        let d = r.targets()[3].bounds;
        r.click_at(d.center());
        r.focus_at(1);
        r.redraw();
        let mut r = r.rebuilt_quiet(page(l, false));
        if redraw {
            r.redraw();
        }
        r.tab(false);
        assert_eq!(
            who(&mut r, OFF),
            "C",
            "(a) event={redraw}: a click on D, B focused by the application, B disabled: Tab"
        );
        // (b)
        let mut r = Rig::new(page(l, true));
        r.focus_at(1);
        r.redraw();
        let mut r = r.rebuilt_quiet(page(l, false));
        if redraw {
            r.redraw();
        }
        let d = r.targets()[2].bounds;
        r.click_at(d.center());
        r.tab(true);
        assert_eq!(
            who(&mut r, OFF),
            "C",
            "(b) event={redraw}: B disabled, then a click on D: Shift+Tab goes to the control before D"
        );
        // (c)
        let mut r = Rig::new(page(l, true));
        r.focus_at(1);
        r.redraw();
        let mut r = r.rebuilt_quiet(page(l, false));
        if redraw {
            r.redraw();
        }
        r.tab(false);
        assert_eq!(who(&mut r, OFF), "C", "(c) event={redraw}: B disabled, Tab");
        r.tab(true);
        assert_eq!(
            who(&mut r, OFF),
            "A",
            "(c) event={redraw}: and Shift+Tab from C"
        );
    }
}

/// **A stale starting point** (the architect's question): B is disabled and is Tab's starting point, the application focuses D,
/// then D is removed with nothing else focused. Where Tab goes is **what a clicked control's mark does today** (a click on B, the same
/// steps): the mark stays, since only a Tab, a click elsewhere or a focus the keyboard takes ends it. This test holds the two equal,
/// and the value (Tab goes on from B: to C).
#[test]
fn a_stale_starting_point_does_what_a_clicked_controls_does() {
    let without_d = |l: Layout, b_on: bool| page_of_without_d(l, b_on);
    for l in LAYOUTS {
        let mut ends = Vec::new();
        for how in ["B disabled while focused", "B clicked"] {
            let mut r = Rig::new(page(l, true));
            if how == "B clicked" {
                let b = r.targets()[1].bounds;
                r.click_at(b.center());
            } else {
                r.focus_at(1);
                r.redraw();
            }
            let mut r = r.rebuilt(if how == "B clicked" {
                page(l, true)
            } else {
                page(l, false)
            });
            // The application focuses D (the last target), then D goes.
            let last = r.targets().len() - 1;
            r.focus_at(last);
            r.redraw();
            let mut r = r.rebuilt(without_d(l, how == "B clicked"));
            assert!(
                r.focused().is_empty(),
                "premise: nothing is focused after D went ({l:?}, {how}): {:?}",
                r.focused()
            );
            r.tab(false);
            let names = if how == "B clicked" { "ABC" } else { "AC" };
            let f = r.focused();
            ends.push(if f.is_empty() {
                "-".to_string()
            } else {
                f.iter()
                    .map(|i| names.chars().nth(*i).unwrap_or('?'))
                    .collect()
            });
        }
        assert_eq!(
            ends[0], ends[1],
            "{l:?}: Tab after a stale disabled starting point equals Tab after a stale clicked one"
        );
        assert_eq!(ends[0], "C", "{l:?}: Tab goes on from B, to C");
    }
}

fn page_of_without_d(l: Layout, b_on: bool) -> Element<'static, Msg> {
    let body: Element<'static, Msg> = match l {
        Layout::Column => column![ctl('A', true), ctl('B', b_on), ctl('C', true)].into(),
        Layout::NestedRow => column![ctl('A', true), row![ctl('B', b_on), ctl('C', true)]].into(),
        Layout::List => snora::list(
            ['A', 'B', 'C'],
            |c| *c,
            move |c| column![ctl(c, c != 'B' || b_on)].into(),
        )
        .into(),
    };
    snora::render(AppLayout::new(body))
}
