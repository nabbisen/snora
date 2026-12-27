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

/// The same, but B is pressed by Enter (the reader's own press disables it): the press publishes `Go('B')`, and the application's
/// rebuild disables B.
fn disabled_by_its_own_press(l: Layout, redraw: bool) -> Rig<Msg> {
    let mut r = Rig::new(page(l, true));
    r.focus_at(1);
    r.redraw();
    assert_eq!(who(&mut r, [true; 4]), "B", "premise: B has focus");
    r.enter();
    assert!(
        r.messages.contains(&Msg::Go('B')),
        "premise: Enter pressed B"
    );
    let mut r = r.rebuilt_quiet(page(l, false));
    if redraw {
        r.redraw();
    }
    r
}

const OFF: [bool; 4] = [true, false, true, true];

/// **Q-3's table, B disabled by the application, by the reader's own Enter on it, and B clicked then disabled.**
/// Nothing is focused and no ring is drawn; Tab goes to C and Shift+Tab to A; and enabling B again gives nothing back, and Tab
/// still goes to C. Before RFC-157 the same eighteen cases gave five different answers (the top of the page, C focused, B focused
/// again).
#[test]
fn nothing_is_focused_and_tab_carries_on_from_the_disabled_control() {
    let mut failures = Vec::new();
    for l in LAYOUTS {
        for cause in ["the application", "Enter", "a click"] {
            for redraw in [false, true] {
                let start = |cause: &str| match cause {
                    "a click" => disabled_after_a_click(l, redraw),
                    "Enter" => disabled_by_its_own_press(l, redraw),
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

/// **The ends.** The first control disabled while focused and Shift+Tab, the last and Tab: Tab **goes round** (RFC-163), from the place of
/// the control that let go, as it does from a focused control. Before RFC-163 it went nowhere, as after a click on the first or the last
/// control; and before RFC-157, Shift+Tab went to the last control and Tab to the first, as if nothing had been chosen.
#[test]
fn at_the_ends_tab_goes_round_from_the_place_of_the_control_that_let_go() {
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
                // Past the end it goes round to the other end; towards the middle, the neighbour.
                let wanted = match (name, shift) {
                    ("first", true) => "D",
                    ("last", false) => "A",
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

/// **The hazard, as itself** (RFC-157 Q-3, A-1): after a press that disables its own control, one more Enter publishes nothing. Before,
/// focus went to the next control, and with an event between the rebuild and the Enter, it pressed `C`, which nobody chose.
#[test]
fn one_more_enter_after_a_press_that_disables_its_control_publishes_nothing() {
    for l in LAYOUTS {
        for redraw in [false, true] {
            let mut r = disabled_by_its_own_press(l, redraw);
            r.messages.clear();
            r.enter();
            assert!(
                r.messages.is_empty(),
                "{l:?}, event={redraw}: one more Enter published {:?}",
                r.messages
            );
        }
    }
}

/// **A form that is saving** (the case the rule is for): *Save* is pressed by Enter and disables itself, and the application disables
/// other controls with it. Nothing is focused, whatever else changed, and Tab and Shift+Tab carry on from *Save*'s place. The three
/// forms: Save alone is disabled; Save, Cancel and the name field are; only Cancel and the name field are (and *Save*, which was
/// pressed, stays enabled: the recorded limit of RFC-120's count rule, which `keeps_focus` answers, below).
#[test]
fn a_press_that_disables_its_own_control_and_others() {
    // Name field, Save, Cancel: Save is focused and pressed.
    let form = |save: bool, cancel: bool, name: bool| -> Element<'static, Msg> {
        let n = snora::text_input("", Ltr);
        let n: Element<'static, Msg> = if name {
            n.on_input(Msg::Type).into()
        } else {
            n.into()
        };
        snora::render(AppLayout::new(
            column![ctl('A', true), n, ctl('S', save), ctl('C', cancel)].into(),
        ))
    };
    // (label, (save, cancel, name) after, the Tab order after, Tab, Shift+Tab)
    let cases = [
        ("Save only", (false, true, true), "ANC", "C", "N"),
        (
            // Save was the last control and is disabled with the others: only A is left, and Tab goes round to it (RFC-163).
            "Save, Cancel and the name",
            (false, false, false),
            "A",
            "A",
            "A",
        ),
    ];
    for (label, (save, cancel, name), order, tab, back) in cases {
        for redraw in [false, true] {
            let go = || {
                let mut r = Rig::new(form(true, true, true));
                r.focus_at(2);
                r.redraw();
                r.enter();
                assert!(
                    r.messages.contains(&Msg::Go('S')),
                    "premise: Enter pressed Save"
                );
                let mut r = r.rebuilt_quiet(form(save, cancel, name));
                if redraw {
                    r.redraw();
                }
                r
            };
            let read = |r: &mut Rig<Msg>| {
                let f = r.focused();
                if f.is_empty() {
                    "-".to_string()
                } else {
                    f.iter()
                        .map(|i| order.chars().nth(*i).unwrap_or('?'))
                        .collect()
                }
            };
            let mut r = go();
            assert_eq!(
                read(&mut r),
                "-",
                "{label}, event={redraw}: nothing is focused"
            );
            let mut r = go();
            r.tab(false);
            assert_eq!(read(&mut r), tab, "{label}, event={redraw}: Tab");
            let mut r = go();
            r.tab(true);
            assert_eq!(read(&mut r), back, "{label}, event={redraw}: Shift+Tab");
            let mut r = go();
            r.messages.clear();
            r.enter();
            assert!(
                r.messages.is_empty(),
                "{label}, event={redraw}: one more Enter published {:?}",
                r.messages
            );
        }
    }
}

/// **A press that disables only others and stays enabled itself loses focus** (a recorded limit, RFC-157 Q-2): RFC-120's count rule
/// reads two controls fewer as controls that went away. **`keeps_focus` is the application's remedy, and it holds**: this is what the
/// book promises where it explains `keeps_focus`.
#[test]
fn keeps_focus_holds_focus_when_a_press_disables_only_others() {
    let form = |others: bool, keeps: bool| -> Element<'static, Msg> {
        let save = snora::control(text("Save"), Ltr).on_press(Msg::Go('S'));
        let save: Element<'static, Msg> = if keeps {
            save.keeps_focus("save").into()
        } else {
            save.into()
        };
        snora::render(AppLayout::new(
            column![ctl('A', true), ctl('N', others), save, ctl('C', others)].into(),
        ))
    };
    for redraw in [false, true] {
        // Without the declaration: nothing is focused (the limit).
        let mut r = Rig::new(form(true, false));
        r.focus_at(2);
        r.redraw();
        r.enter();
        let mut r = r.rebuilt_quiet(form(false, false));
        r.redraw();
        assert!(
            r.focused().is_empty(),
            "event={redraw}: without `keeps_focus` nothing is focused: {:?}",
            r.focused()
        );
        // With it: Save keeps focus (it is now the second target: A, Save).
        let mut r = Rig::new(form(true, true));
        r.focus_at(2);
        r.redraw();
        r.enter();
        let mut r = r.rebuilt_quiet(form(false, true));
        r.redraw();
        assert_eq!(
            r.focused(),
            vec![1],
            "event={redraw}: with `keeps_focus` Save keeps focus"
        );
    }
}

/// **A press that declares what it does** (`removes(0, 0)`: "I go, and nothing else with me", on a raw `Control`) and whose control is
/// **disabled instead of removed**: the control is still there, so the declaration does not apply: nothing is focused, and Tab carries on
/// from it. (`removes(1, 0)`, which the probe used, passes without the change: its count does not add up, so nothing was focused anyway.)
#[test]
fn a_declared_removal_does_not_apply_to_a_control_that_is_still_there() {
    use snora_interaction::{Control, Ring};
    let ctl = |n: char, on: bool, removes: bool| -> Element<'static, Msg> {
        let b = Control::new(
            text(n.to_string()),
            Box::new(|_, _| iced::widget::button::Style::default()),
            Ring {
                color: Box::new(|_| iced::Color::BLACK),
                width: 2.0,
                offset: 2.0,
            },
        );
        let b = if on { b.on_press(Msg::Go(n)) } else { b };
        if removes {
            b.removes(0, 0).into()
        } else {
            b.into()
        }
    };
    let page = |b_on: bool| -> Element<'static, Msg> {
        let body = column![
            ctl('A', true, false),
            ctl('B', b_on, true),
            ctl('C', true, false),
            ctl('D', true, false)
        ];
        snora::render(AppLayout::new(body.into()))
    };
    for redraw in [false, true] {
        let go = || {
            let mut r = Rig::new(page(true));
            r.focus_at(1);
            r.redraw();
            r.enter();
            assert!(
                r.messages.contains(&Msg::Go('B')),
                "premise: Enter pressed B"
            );
            let mut r = r.rebuilt_quiet(page(false));
            if redraw {
                r.redraw();
            }
            r
        };
        let mut r = go();
        assert!(
            r.focused().is_empty(),
            "event={redraw}: nothing is focused: {:?}",
            r.focused()
        );
        let mut r = go();
        r.tab(false);
        assert_eq!(who(&mut r, OFF), "C", "event={redraw}: Tab");
    }
}

/// **A disabled control takes a removed one's slot** (a recorded limit, RFC-157 Q-2): B is pressed and goes, and the control that
/// takes its place in the tree is disabled. A column keeps state by position, so it reads the disabled control as the pressed one; a
/// `snora::list` keeps it by key, so it reads B as removed, and RFC-120 gives focus to the next control that can have it, `D`. **Both
/// answers are safe, and this holds exactly them: a column and a nested row focus nothing, a list focuses `D`.** Before, a column
/// focused `D` as well.
#[test]
fn a_disabled_control_in_a_removed_ones_slot_is_never_focused() {
    for l in LAYOUTS {
        for redraw in [false, true] {
            // A B C D with C disabled; B is pressed and goes.
            let before = |l: Layout| page_of(l, [true, true, false, true]);
            let after = |l: Layout| -> Element<'static, Msg> {
                let body: Element<'static, Msg> = match l {
                    Layout::Column => {
                        column![ctl('A', true), ctl('C', false), ctl('D', true)].into()
                    }
                    Layout::NestedRow => {
                        column![ctl('A', true), row![ctl('C', false)], ctl('D', true)].into()
                    }
                    Layout::List => snora::list(
                        ['A', 'C', 'D'],
                        |c| *c,
                        |c| column![ctl(c, c != 'C')].into(),
                    )
                    .into(),
                };
                snora::render(AppLayout::new(body))
            };
            let mut r = Rig::new(before(l));
            r.focus_at(1);
            r.redraw();
            r.enter();
            assert!(
                r.messages.contains(&Msg::Go('B')),
                "premise: Enter pressed B"
            );
            let mut r = r.rebuilt_quiet(after(l));
            if redraw {
                r.redraw();
            }
            // The targets now: A, D.
            let wanted: Vec<usize> = if matches!(l, Layout::List) {
                vec![1]
            } else {
                vec![]
            };
            assert_eq!(
                r.focused(),
                wanted,
                "{l:?}, event={redraw}: nothing, or D in a list (the targets are A, D)"
            );
        }
    }
}

// ---- F6 -----------------------------------------------------------------------------------------------------------------------

/// A header (`H`, `I`), a body (`1`, `B`, `3`) and a footer (`F`). B is the one disabled, and it is in the body.
fn zones(b_on: bool) -> Element<'static, Msg> {
    let l = AppLayout::new(column![ctl('1', true), ctl('B', b_on), ctl('3', true)].into())
        .header(row![ctl('H', true), ctl('I', true)].into())
        .footer(ctl('F', true));
    snora::render(l)
}
fn zone_names(b_on: bool) -> &'static str {
    if b_on { "HI1B3F" } else { "HI13F" }
}
fn f6(r: &mut Rig<Msg>, shift: bool) {
    use iced::keyboard::{Key, Modifiers, key::Named::F6};
    let mods = if shift {
        Modifiers::SHIFT
    } else {
        Modifiers::empty()
    };
    let cycle = snora::keyboard::cycle_zones(Key::Named(F6), mods).expect("F6 is the zone key");
    let _ = r.task::<Msg>(snora::keyboard::focus_zone(cycle));
}
fn focus_name(r: &mut Rig<Msg>, b_on: bool) -> String {
    let n = zone_names(b_on);
    let f = r.focused();
    if f.is_empty() {
        "-".into()
    } else {
        f.iter().map(|i| n.chars().nth(*i).unwrap_or('?')).collect()
    }
}

/// **F6 carries on from the disabled control's zone, as it does after a click** (RFC-157 A-6). B is in the body. F6 goes to the next
/// zone, the footer (`F`); Shift+F6 to the one before, the header (`H`; there is no side bar). Disabled by the application, by the
/// reader's own Enter, and (for what "as after a click" means) B clicked and left enabled. Before, F6 after the application's disabling
/// went back to the first zone, and after Enter it went on from `3`, the control that had been given focus.
#[test]
fn f6_carries_on_from_the_disabled_controls_zone_as_after_a_click() {
    for shift in [false, true] {
        let wanted = if shift { "H" } else { "F" };
        for cause in ["the application", "Enter", "a click"] {
            for redraw in [false, true] {
                let b_on_after = cause == "a click";
                let mut r = Rig::new(zones(true));
                match cause {
                    "a click" => {
                        let b = r.targets()[3].bounds;
                        r.click_at(b.center());
                        r.point_at(None);
                    }
                    _ => {
                        r.focus_at(3);
                        r.redraw();
                        assert_eq!(focus_name(&mut r, true), "B", "premise");
                        if cause == "Enter" {
                            r.enter();
                            assert!(
                                r.messages.contains(&Msg::Go('B')),
                                "premise: Enter pressed B"
                            );
                        }
                    }
                }
                let mut r = r.rebuilt_quiet(zones(b_on_after));
                if redraw {
                    r.redraw();
                }
                assert_eq!(
                    focus_name(&mut r, b_on_after),
                    "-",
                    "{cause}, event={redraw}: nothing is focused"
                );
                f6(&mut r, shift);
                assert_eq!(
                    focus_name(&mut r, b_on_after),
                    wanted,
                    "{cause}, event={redraw}, shift={shift}: F6 goes to the zone {} the body",
                    if shift { "before" } else { "after" }
                );
            }
        }
    }
}

/// **The latest starting point counts for F6 too**: a click on `H` (header) and then B, in the body, is disabled while focused. B is the
/// latest, so F6 goes on from the body, to the footer (before, the first mark in the tree, `H`, won, and F6 went to the body).
#[test]
fn f6_counts_from_the_latest_starting_point() {
    let mut r = Rig::new(zones(true));
    let h = r.targets()[0].bounds;
    r.click_at(h.center());
    r.point_at(None);
    r.focus_at(3);
    r.redraw();
    assert_eq!(focus_name(&mut r, true), "B", "premise");
    let mut r = r.rebuilt(zones(false));
    f6(&mut r, false);
    assert_eq!(
        focus_name(&mut r, false),
        "F",
        "F6 from B's zone, the body, goes to the footer"
    );
}

// ---- A control with an application id (RFC-157 A-5) ----------------------------------------------------------------------------

/// How B is built: with an id the application chose (`id`), or one that also declares it keeps focus (`keeps_focus`).
#[derive(Clone, Copy, Debug)]
enum Named {
    Id,
    KeepsFocus,
}
fn b_named(kind: Named, on: bool) -> Element<'static, Msg> {
    let b = snora::control(text("B"), Ltr);
    let b = match kind {
        Named::Id => b.id("let-go-b"),
        Named::KeepsFocus => b.keeps_focus("let-go-b"),
    };
    if on {
        b.on_press(Msg::Go('B')).into()
    } else {
        b.into()
    }
}
fn page_named(l: Layout, kind: Named, b_on: bool) -> Element<'static, Msg> {
    let body: Element<'static, Msg> = match l {
        Layout::Column => column![
            ctl('A', true),
            b_named(kind, b_on),
            ctl('C', true),
            ctl('D', true)
        ]
        .into(),
        Layout::NestedRow => column![
            ctl('A', true),
            row![b_named(kind, b_on), ctl('C', true)],
            ctl('D', true)
        ]
        .into(),
        Layout::List => snora::list(
            ['A', 'B', 'C', 'D'],
            |c| *c,
            move |c| {
                if c == 'B' {
                    column![b_named(kind, b_on)].into()
                } else {
                    column![ctl(c, true)].into()
                }
            },
        )
        .into(),
    };
    snora::render(AppLayout::new(body))
}

/// **A control with an application's `id` does not get focus back when it is enabled again** (RFC-157 A-5, Q-3: "enabling it again
/// does not give focus back", with no exception for an id). RFC-149 follows the id the application chose, and it chose B's while B had
/// focus: with no redraw between the disabling and the enabling it gave B focus back. B is disabled by the application or by its own
/// Enter, with and without a redraw before it is enabled again, in three layouts and for both ways of having an id. And **a
/// redraw while it is disabled** drops the choice, as it did before.
#[test]
fn enabling_a_control_with_an_id_does_not_give_focus_back() {
    let mut failures = Vec::new();
    for l in LAYOUTS {
        for kind in [Named::Id, Named::KeepsFocus] {
            for cause in ["the application", "Enter"] {
                for redraw in [false, true] {
                    let start = || {
                        let mut r = Rig::new(page_named(l, kind, true));
                        r.focus_at(1);
                        r.redraw();
                        if cause == "Enter" {
                            r.enter();
                            assert!(
                                r.messages.contains(&Msg::Go('B')),
                                "premise: Enter pressed B"
                            );
                        }
                        let mut r = r.rebuilt_quiet(page_named(l, kind, false));
                        if redraw {
                            r.redraw();
                        }
                        r
                    };
                    let again = || {
                        let mut r = start().rebuilt_quiet(page_named(l, kind, true));
                        r.redraw();
                        r
                    };
                    let at = format!("{l:?}, {kind:?}, {cause}, event={redraw}");
                    let mut r = again();
                    let focus = who(&mut r, [true; 4]);
                    let ring = ring_drawn_named(&mut r, l, kind);
                    let mut r = again();
                    r.tab(false);
                    let tab = who(&mut r, [true; 4]);
                    if (focus.as_str(), ring, tab.as_str()) != ("-", false, "C") {
                        failures.push(format!("{at}: enabled again: focus={focus}, ring drawn={ring}, Tab->{tab} (wanted -, false, C)"));
                    }
                    // While it is disabled: nothing focused, Tab to C.
                    let mut r = start();
                    r.tab(false);
                    let tab = who(&mut r, OFF);
                    if tab != "C" {
                        failures.push(format!("{at}: disabled: Tab->{tab} (wanted C)"));
                    }
                }
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

fn ring_drawn_named(r: &mut Rig<Msg>, l: Layout, kind: Named) -> bool {
    let mut clean = Rig::new(page_named(l, kind, true));
    clean.redraw();
    r.redraw();
    ring_on(r, &mut clean).is_some()
}

/// **RFC-149's following by id still works** for what it is for: the application focuses B by its id, the page is rebuilt with B
/// elsewhere, and focus is where B is. (A control that is still enabled is not let go: `let_go` is for one that was disabled.)
#[test]
fn the_ids_choice_is_still_followed_for_a_control_that_stayed_enabled() {
    for l in LAYOUTS {
        for kind in [Named::Id, Named::KeepsFocus] {
            let mut r = Rig::new(page_named(l, kind, true));
            r.focus_at(1);
            r.redraw();
            let mut r = r.rebuilt_quiet(page_named(l, kind, true));
            r.redraw();
            assert_eq!(
                who(&mut r, [true; 4]),
                "B",
                "{l:?}, {kind:?}: B is still focused after an ordinary rebuild"
            );
        }
    }
}

// ---- The text input (RFC-157 A-4) ----------------------------------------------------------------------------------------------

/// B is a `snora::text_input` (it has an id of its own, `name`), the other three are controls. `on`: whether B can be typed in.
fn page_input(l: Layout, on: bool) -> Element<'static, Msg> {
    let field = || -> Element<'static, Msg> {
        let i = snora::text_input("abc", Ltr).id(iced::widget::Id::new("name"));
        if on {
            i.on_input(Msg::Type).into()
        } else {
            i.into()
        }
    };
    let body: Element<'static, Msg> = match l {
        Layout::Column => column![ctl('A', true), field(), ctl('C', true), ctl('D', true)].into(),
        Layout::NestedRow => column![
            ctl('A', true),
            row![field(), ctl('C', true)],
            ctl('D', true)
        ]
        .into(),
        Layout::List => snora::list(
            ['A', 'B', 'C', 'D'],
            |c| *c,
            move |c| {
                if c == 'B' {
                    column![field()].into()
                } else {
                    column![ctl(c, true)].into()
                }
            },
        )
        .into(),
    };
    snora::render(AppLayout::new(body))
}

/// **A disabled text input obeys the same rule** (RFC-157 A-4): focused by the application, or by a click into it, and then
/// disabled, nothing is focused and Tab carries on from it: C; Shift+Tab goes to A; enabling it again gives nothing back, though it
/// has an id. **A disabled field is still no Tab stop** (the targets are A, C, D). Before, Tab went to the top.
#[test]
fn a_disabled_text_input_is_where_tab_carries_on_from() {
    let mut failures = Vec::new();
    for l in LAYOUTS {
        for cause in ["the application", "a click"] {
            for redraw in [false, true] {
                let start = || {
                    let mut r = Rig::new(page_input(l, true));
                    if cause == "a click" {
                        let b = r.targets()[1].bounds;
                        r.click_at(b.center());
                        r.point_at(None);
                    } else {
                        r.focus_at(1);
                    }
                    r.redraw();
                    assert_eq!(
                        who(&mut r, [true; 4]),
                        "B",
                        "premise: the field has focus ({l:?}, {cause})"
                    );
                    let mut r = r.rebuilt_quiet(page_input(l, false));
                    if redraw {
                        r.redraw();
                    }
                    r
                };
                let at = format!("{l:?}, {cause}, event={redraw}");
                let mut r = start();
                let (focus, targets) = (who(&mut r, OFF), r.targets().len());
                let mut r = start();
                r.tab(false);
                let tab = who(&mut r, OFF);
                let mut r = start();
                r.tab(true);
                let back = who(&mut r, OFF);
                let mut r = start().rebuilt_quiet(page_input(l, true));
                r.redraw();
                let again = who(&mut r, [true; 4]);
                let mut r = start().rebuilt_quiet(page_input(l, true));
                r.redraw();
                r.tab(false);
                let again_tab = who(&mut r, [true; 4]);
                if (
                    focus.as_str(),
                    targets,
                    tab.as_str(),
                    back.as_str(),
                    again.as_str(),
                    again_tab.as_str(),
                ) != ("-", 3, "C", "A", "-", "C")
                {
                    failures.push(format!("{at}: focus={focus}, {targets} targets, Tab->{tab}, Shift+Tab->{back}; enabled again: focus={again}, Tab->{again_tab}"));
                }
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// **The field's own tree is iced's input's child, and nothing of iced's input is lost by it** (the cost of RFC-157 A-4's choice):
/// the caret and the selection survive a rebuild (a rebuild that echoes the typed value, as an application does), typing goes where
/// the caret is, and a rebuild that did not keep the state would not be focused at all.
#[test]
fn the_typed_value_the_caret_and_the_selection_survive_a_rebuild() {
    use iced::keyboard::{Key, Modifiers, key::Named};
    let view = |value: &str| -> Element<'static, Msg> {
        snora::render(AppLayout::new(
            column![
                snora::text_input(value, Ltr)
                    .id(iced::widget::Id::new("name"))
                    .on_input(Msg::Type),
                ctl('C', true)
            ]
            .into(),
        ))
    };
    // The caret: Home, rebuild, type X: it goes in front.
    let mut r = Rig::new(view("abc"));
    r.focus_at(0);
    r.redraw();
    r.press(Key::Named(Named::Home), Modifiers::empty());
    let mut r = r.rebuilt(view("abc"));
    r.messages.clear();
    r.press(Key::Character("X".into()), Modifiers::empty());
    assert_eq!(
        r.messages,
        vec![Msg::Type("Xabc".into())],
        "the caret is where it was, after a rebuild"
    );
    // The selection: Home, Shift+End, rebuild, type X: it replaces all of it.
    let mut r = Rig::new(view("abc"));
    r.focus_at(0);
    r.redraw();
    r.press(Key::Named(Named::Home), Modifiers::empty());
    // Shift is announced first, as a window does: iced's field reads it from there.
    let end = Key::Named(Named::End);
    let physical =
        iced::keyboard::key::Physical::Unidentified(iced::keyboard::key::NativeCode::Unidentified);
    r.press_typing(
        end,
        physical,
        Modifiers::SHIFT,
        None,
        &mut iced_runtime::core::clipboard::Null,
    );
    let mut r = r.rebuilt(view("abc"));
    r.messages.clear();
    r.press(Key::Character("X".into()), Modifiers::empty());
    assert_eq!(
        r.messages,
        vec![Msg::Type("X".into())],
        "the selection is what it was, after a rebuild"
    );
    // A value the application changed meanwhile: the caret stays where it was.
    let mut r = Rig::new(view("abc"));
    r.focus_at(0);
    r.redraw();
    r.press(Key::Named(Named::End), Modifiers::empty());
    let mut r = r.rebuilt(view("abcd"));
    r.messages.clear();
    r.press(Key::Character("X".into()), Modifiers::empty());
    assert_eq!(
        r.messages,
        vec![Msg::Type("abcXd".into())],
        "a longer value: the caret stays where it was (after `abc`)"
    );
}

/// B is a `snora::text_input` **with no `id`** holding `value`, and it can be typed in. Before RFC-157 it gave iced no id; now it gives
/// itself a new one every time the page is built, and an application builds the page at every key typed.
fn page_input_no_id(l: Layout, value: &str) -> Element<'static, Msg> {
    let field =
        || -> Element<'static, Msg> { snora::text_input(value, Ltr).on_input(Msg::Type).into() };
    let body: Element<'static, Msg> = match l {
        Layout::List => snora::list(
            ['A', 'B', 'C', 'D'],
            |c| *c,
            move |c| {
                if c == 'B' {
                    column![field()].into()
                } else {
                    column![ctl(c, true)].into()
                }
            },
        )
        .into(),
        _ => column![ctl('A', true), field(), ctl('C', true), ctl('D', true)].into(),
    };
    snora::render(AppLayout::new(body))
}

/// **A field with no `id` is typed into across rebuilds, and keeps focus** (RFC-157 review 2): its id is new at every build, the
/// application rebuilds the page from each message with a redraw between, and the id the follow rule saw before is gone. A gone id is
/// "none" to `follow::judge`, so the field's state, which iced carries by place, keeps its focus and its caret. Two characters are typed;
/// both arrive (`a`, then `ab`), the field is the one focused target, a third lands after the second, and Tab goes on from it.
///
/// **What this would not catch:** a field whose application gives the id and changes it (the id tests above), a rebuild that re-orders
/// the controls before the field, and a real window's text events (the rig sends the key's text, as `press` does elsewhere).
#[test]
fn a_text_input_with_no_id_is_typed_into_across_rebuilds_and_keeps_focus() {
    use iced::keyboard::{Key, Modifiers};
    let key = |c: &str| Key::Character(c.into());
    for l in [Layout::Column, Layout::List] {
        let mut r = Rig::new(page_input_no_id(l, ""));
        r.focus_at(1);
        r.redraw();
        assert_eq!(r.focused(), vec![1], "premise: the field has focus ({l:?})");
        r.messages.clear();
        r.press(key("a"), Modifiers::empty());
        assert_eq!(
            r.messages,
            vec![Msg::Type("a".into())],
            "{l:?}: the first character arrives"
        );
        let mut r = r.rebuilt(page_input_no_id(l, "a"));
        assert_eq!(
            r.focused(),
            vec![1],
            "{l:?}: the field keeps focus after the first rebuild"
        );
        r.messages.clear();
        r.press(key("b"), Modifiers::empty());
        assert_eq!(
            r.messages,
            vec![Msg::Type("ab".into())],
            "{l:?}: the second character arrives, after the first"
        );
        let mut r = r.rebuilt(page_input_no_id(l, "ab"));
        assert_eq!(
            r.focused(),
            vec![1],
            "{l:?}: the field keeps focus after the second rebuild"
        );
        r.messages.clear();
        r.press(key("c"), Modifiers::empty());
        assert_eq!(
            r.messages,
            vec![Msg::Type("abc".into())],
            "{l:?}: the caret is after the second character"
        );
        let mut r = r.rebuilt(page_input_no_id(l, "abc"));
        r.tab(false);
        assert_eq!(
            r.focused(),
            vec![2],
            "{l:?}: Tab goes on to the control after the field"
        );
    }
}

/// **A focus task by the field's id still reaches it** (iced's `focus(id)` goes through the operation the inner input answers, which the
/// child tree does not change), and a disabled field is not reached by it.
#[test]
fn a_focus_task_by_the_fields_id_reaches_it_and_not_a_disabled_one() {
    let focus = || iced::widget::operation::focus::<Msg>(iced::widget::Id::new("name"));
    for l in LAYOUTS {
        let mut r = Rig::new(page_input(l, true));
        r.redraw();
        let _ = r.task(focus());
        assert_eq!(
            who(&mut r, [true; 4]),
            "B",
            "{l:?}: the task focused the field"
        );
        let mut r = Rig::new(page_input(l, false));
        r.redraw();
        let _ = r.task(focus());
        assert_eq!(who(&mut r, OFF), "-", "{l:?}: and not a disabled one");
    }
}

// ---- A cover closing over a disabled control (RFC-157 A-6) --------------------------------------------------------------------

/// The page of `page_of`, and a dialog (`X`, `Y`) over it when `dialog` is set.
fn page_cover(l: Layout, on: [bool; 4], dialog: bool) -> Element<'static, Msg> {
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
    let mut layout = AppLayout::new(body);
    if dialog {
        layout = layout
            .dialog(snora::Dialog::new(
                column![ctl('X', true), ctl('Y', true)].into(),
            ))
            .on_close_modals(Msg::Go('!'));
    }
    snora::render(layout)
}

/// **When a dialog closes over a disabled control that would have had its focus back, Tab carries on from it** (RFC-157 A-6):
/// *Save* is focused, opens a confirmation, the reader confirms, and *Save* is disabled while it saves. Nothing is focused; Tab goes
/// to the next control, Shift+Tab to the one before. In three layouts, whether the control is disabled **as the dialog closes** (one
/// rebuild) or **while it is open** (two). Before, Tab went to the top of the page (the count had changed, so nothing was restored,
/// and nothing was remembered).
#[test]
fn a_dialog_closing_over_a_disabled_control_leaves_tab_carrying_on_from_it() {
    let mut failures = Vec::new();
    for l in LAYOUTS {
        for (how, steps) in [
            (
                "disabled as the dialog closes",
                vec![(true, true), (false, false)],
            ),
            (
                "disabled under the dialog, then it closes",
                vec![(true, true), (false, true), (false, false)],
            ),
        ] {
            for shift in [false, true] {
                let go = || {
                    let mut r = Rig::new(page_cover(l, [true; 4], false));
                    r.focus_at(1);
                    r.redraw();
                    assert_eq!(who(&mut r, [true; 4]), "B", "premise: B has focus ({l:?})");
                    for (b_on, dialog) in steps.clone() {
                        r = r.rebuilt(page_cover(l, [true, b_on, true, true], dialog));
                    }
                    r
                };
                let mut r = go();
                let focus = who(&mut r, OFF);
                r.tab(shift);
                let moved = who(&mut r, OFF);
                let wanted = if shift { "A" } else { "C" };
                if (focus.as_str(), moved.as_str()) != ("-", wanted) {
                    failures.push(format!("{l:?}, {how}, shift={shift}: focus={focus}, Tab->{moved} (wanted -, {wanted})"));
                }
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// **Under the cover it still gives none** (RFC-119), **the application's own choice wins**, and **enabling it again under the cover
/// gives focus back as before** (that is the dialog giving focus back, not the enabling).
#[test]
fn under_the_cover_the_disabled_control_gives_none_and_the_applications_choice_and_the_dialogs_return_still_win()
 {
    for l in LAYOUTS {
        let focused_b = || {
            let mut r = Rig::new(page_cover(l, [true; 4], false));
            r.focus_at(1);
            r.redraw();
            r
        };
        // The dialog opens over B (B keeps its focus parked), then B is disabled under it.
        let covered = || {
            focused_b()
                .rebuilt(page_cover(l, [true; 4], true))
                .rebuilt(page_cover(l, OFF, true))
        };
        // Under the cover: Tab goes into the dialog, from the top of it (X), Shift+Tab from the end (Y): B's place is nobody's while
        // its layer is covered.
        let mut r = covered();
        r.tab(false);
        assert_eq!(
            r.focused(),
            vec![0],
            "{l:?}: under the dialog Tab goes to its first control, X"
        );
        let mut r = covered();
        r.tab(true);
        assert_eq!(
            r.focused(),
            vec![1],
            "{l:?}: under the dialog Shift+Tab goes to its last control, Y"
        );
        // Disabled and enabled again under the cover, then it closes: B gets focus back (the dialog gives it back).
        let r = covered().rebuilt(page_cover(l, [true; 4], true));
        let mut r = r.rebuilt(page_cover(l, [true; 4], false));
        assert_eq!(
            who(&mut r, [true; 4]),
            "B",
            "{l:?}: disabled and enabled again under the cover: focus returns"
        );
        // Enabled again under the cover, but the page has one control fewer when it closes (D is disabled), so focus is not given back
        // (RFC-119's count rule): and no starting point was left behind by the disabling. Tab goes to the top, as it did.
        let mut r = covered();
        // Something asks the page for its targets while B is disabled under the cover (a Tab, a screen reader): the disabled control is
        // read then, and must not leave a place behind when it is enabled again.
        let _ = r.targets();
        let r = r.rebuilt(page_cover(l, [true; 4], true));
        let mut r = r.rebuilt(page_cover(l, [true, true, true, false], false));
        if matches!(l, Layout::List) {
            // A list keeps focus by the row's key, not by the count: B is found again, as it was before this change.
            assert_eq!(
                who(&mut r, [true, true, true, false]),
                "B",
                "{l:?}: a keyed row is found again"
            );
        } else {
            assert_eq!(
                who(&mut r, [true, true, true, false]),
                "-",
                "{l:?}: nothing is given back when the count changed"
            );
            r.tab(false);
            assert_eq!(
                who(&mut r, [true, true, true, false]),
                "A",
                "{l:?}: and Tab goes to the top: no place was made by a disabling that was undone"
            );
        }
        // The application's own choice wins: it focuses D, the control after C, as the dialog closes.
        let mut r = covered().rebuilt_quiet(page_cover(l, OFF, false));
        r.focus_at(2);
        r.redraw();
        assert_eq!(
            who(&mut r, OFF),
            "D",
            "{l:?}: focus the application sets itself wins over the starting point"
        );
    }
}

/// **The stale case at the cover**: B is disabled as the dialog closes, so it is the starting point; the reader then clicks `D`, which is a
/// later starting point and wins (Tab carries on from D, so Shift+Tab goes to C).
#[test]
fn a_click_after_the_cover_is_later_than_the_starting_point_it_made() {
    for l in LAYOUTS {
        let mut r = Rig::new(page_cover(l, [true; 4], false));
        r.focus_at(1);
        r.redraw();
        let r = r.rebuilt(page_cover(l, [true; 4], true));
        let mut r = r.rebuilt(page_cover(l, OFF, false));
        let d = r.targets()[2].bounds;
        r.click_at(d.center());
        r.point_at(None);
        r.tab(true);
        assert_eq!(
            who(&mut r, OFF),
            "C",
            "{l:?}: Shift+Tab from the control last clicked, D"
        );
    }
}
