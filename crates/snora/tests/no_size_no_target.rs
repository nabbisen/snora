//! **A control with no size is no target** (RFC-159 R-3): not a Tab stop, not pressed by Enter, Space or a shortcut, wherever it is.
//!
//! > Nothing snora draws disappears because there is no room for it, and nothing that cannot be seen can be pressed.
//!
//! R-1, R-2 and RFC-158 remove the cases we know; this is the last defense, for an application's own layout and for the next case
//! nobody has thought of. **It is the control's own size after layout** (architect, 2026-12-23): a control scrolled out of view has
//! its size, still takes focus, and is scrolled to. The bound is **1 px** (Unit 0's review): a sliver of 1 or 2 px is still a target.
//!
//! # How a control with no size is made here
//!
//! A column gives each child what is left, and what is left of a strip as tall as one control is nothing. **Not `Fixed(0.0)`**: iced's
//! `column!` and `row!` drop a child whose fixed size is exactly 0, so the control would not be laid out at all and the test would
//! prove nothing. A height of 0.4 px keeps the child in the layout (Unit 0's review).
//!
//! **What is read:** the control's text run (a text in a control that is 0 px tall is laid out 0 px tall too), the Tab order (the
//! targets the rig finds), and what the application is sent. "Focus is let go" is read as Tab carrying on from the place of the
//! control, and as focus **not coming back to it by its id** when room returns (RFC-157 A-5).
//!
//! Renderer follows `ICED_TEST_BACKEND` (default tiny-skia).
#![cfg(all(feature = "widgets", feature = "design"))]
mod common;

use common::removal::Rig;
use common::shown::seen;
use iced::keyboard::key::{Code, Physical};
use iced::keyboard::{Key, Modifiers};
use iced::widget::{column, container, scrollable, text};
use iced::{Element, Length, Rectangle, Size};
use snora::design::Tokens;
use snora::{AppLayout, LayoutDirection};
use snora_interaction::{Control, Ring, Role};

#[derive(Debug, Clone, PartialEq)]
enum Msg {
    Go(u8),
    Tab(snora::TabAction<u8>),
}

const WINDOW: Size = Size::new(800.0, 600.0);
const DIRECTIONS: [LayoutDirection; 2] = [LayoutDirection::Ltr, LayoutDirection::Rtl];

/// The control of the path being tried: the design path takes its size and ring from the tokens, the engine path from the host.
fn ctl(design: bool, words: String, d: LayoutDirection, n: u8) -> snora::Control<'static, Msg> {
    let content = text(words);
    let c = if design {
        let tokens: &'static Tokens = Box::leak(Box::new(Tokens::light()));
        snora::design::control(tokens, content, d)
    } else {
        snora::control(content, d)
    };
    c.on_press(Msg::Go(n))
}

fn page(body: Element<'static, Msg>, d: LayoutDirection) -> Element<'static, Msg> {
    snora::render(AppLayout::new(body).direction(d))
}

/// Control 1 to `count` in a strip `high` tall. A column gives each what is left: the first has its size, the rest have none.
fn strip(design: bool, count: u8, high: f32, d: LayoutDirection) -> Element<'static, Msg> {
    let mut col = column![].spacing(8);
    for i in 1..=count {
        col = col.push(ctl(design, format!("Control {i}"), d, i));
    }
    page(container(col).height(Length::Fixed(high)).into(), d)
}

fn run_of(rig: &mut Rig<Msg>, words: &str) -> Rectangle {
    rig.text_runs()
        .into_iter()
        .find(|(t, _)| t == words)
        .unwrap_or_else(|| panic!("no text {words:?} in the frame"))
        .1
}

// ---------------------------------------------------------------------------------------------------------------------------------

/// Three controls in a strip as tall as one: **Tab stops on the one that has its size and on no other, and Enter presses that one.**
/// Shown failing on `origin/main`: Tab stopped on all three, and Enter sent the messages of two controls nobody could see.
#[test]
fn a_control_with_no_size_is_no_tab_stop_and_enter_does_not_press_it() {
    for design in [true, false] {
        for d in DIRECTIONS {
            let label = format!("{} {d:?}", if design { "design" } else { "engine" });
            let mut rig = Rig::sized(strip(design, 3, 31.0, d), WINDOW);
            assert!(
                run_of(&mut rig, "Control 1").height >= 1.0,
                "{label}: premise: the first has its size"
            );
            for i in [2, 3] {
                let run = run_of(&mut rig, &format!("Control {i}"));
                assert!(
                    run.height < 1.0 || run.width < 1.0,
                    "{label}: premise: Control {i} has no size: {run:?}"
                );
            }
            assert_eq!(
                rig.targets().len(),
                1,
                "{label}: the strip has one Tab stop"
            );
            let mut order = Vec::new();
            for _ in 0..4 {
                rig.tab(false);
                order.push(rig.focused());
                rig.enter();
            }
            assert!(
                order
                    .iter()
                    .all(|f| f.len() <= 1 && f.iter().all(|i| *i == 0)),
                "{label}: Tab stopped somewhere other than the control with a size: {order:?}"
            );
            assert!(
                rig.messages.iter().all(|m| *m == Msg::Go(1)),
                "{label}: Enter pressed a control nobody can see: {:?}",
                rig.messages
            );
            assert!(
                !rig.messages.is_empty(),
                "{label}: premise: Enter presses the one that has its size"
            );
        }
    }
}

/// A shortcut to a control with no size does not press it either: Ctrl+1 to Ctrl+4 choose tabs, and the last three are no room.
#[test]
fn a_shortcut_does_not_press_a_control_with_no_size() {
    use snora::keyboard::{Digits, Platform, Shortcuts};
    let codes = [Code::Digit1, Code::Digit2, Code::Digit3, Code::Digit4];
    let bar = snora::TabBar {
        tabs: (0..4u8)
            .map(|i| snora::Tab {
                id: i,
                label: format!("T{i}"),
                icon: None,
            })
            .collect(),
        active: 0,
    };
    let on_tab: fn(snora::TabAction<u8>) -> Msg = Msg::Tab;
    let mut col = column![].spacing(8);
    for i in 0..4u8 {
        col = col.push(
            Control::new(
                text(format!("T{i}")),
                Box::new(iced::widget::button::primary),
                Ring {
                    color: Box::new(|_| iced::Color::BLACK),
                    width: 2.0,
                    offset: 2.0,
                },
            )
            .tag(Role::Tab, usize::from(i))
            .on_press(Msg::Tab(snora::TabAction::Pressed(i))),
        );
    }
    let body: Element<'static, Msg> = container(col).height(Length::Fixed(31.0)).into();
    let layout = AppLayout::new(body).shortcuts(
        Shortcuts::new()
            .platform(Platform::Other)
            .digits(Digits::Tabs)
            .tabs(&bar, &on_tab),
    );
    let mut rig = Rig::sized(snora::render(layout), WINDOW);
    assert!(
        run_of(&mut rig, "T0").height >= 1.0,
        "premise: the first has its size"
    );
    assert!(
        run_of(&mut rig, "T1").height < 1.0,
        "premise: the second has none"
    );
    for (i, code) in codes.iter().enumerate() {
        rig.messages.clear();
        rig.press_on(
            Key::Character((i + 1).to_string().into()),
            Physical::Code(*code),
            Modifiers::CTRL,
        );
        let pressed = !rig.messages.is_empty();
        assert_eq!(
            pressed,
            i == 0,
            "Ctrl+{}: only the control with a size is pressed by its shortcut ({:?})",
            i + 1,
            rig.messages
        );
    }
}

/// Three controls in a column; the second can be given no room by a rebuild. **Focus is let go as a disabled control lets it go**
/// (RFC-157): nothing is focused, Enter does nothing, and **Tab carries on from where the control was**, both ways.
#[test]
fn a_control_that_loses_its_size_while_focused_lets_go_and_tab_carries_on_from_it() {
    let page_of = |squeezed: bool| -> Element<'static, Msg> {
        let b: Element<'static, Msg> = if squeezed {
            container(ctl(false, "Control 2".into(), LayoutDirection::Ltr, 2))
                .height(Length::Fixed(0.4))
                .clip(true)
                .into()
        } else {
            ctl(false, "Control 2".into(), LayoutDirection::Ltr, 2).into()
        };
        page(
            column![
                ctl(false, "Control 1".into(), LayoutDirection::Ltr, 1),
                b,
                ctl(false, "Control 3".into(), LayoutDirection::Ltr, 3)
            ]
            .spacing(8)
            .into(),
            LayoutDirection::Ltr,
        )
    };
    for shift in [false, true] {
        let mut rig = Rig::sized(page_of(false), WINDOW);
        rig.tab(false);
        rig.tab(false);
        assert_eq!(
            rig.focused(),
            vec![1],
            "premise: the second control has focus"
        );
        let mut rig = rig.rebuilt(page_of(true));
        assert!(
            run_of(&mut rig, "Control 2").height < 1.0,
            "premise: it has no size now"
        );
        assert_eq!(rig.targets().len(), 2, "it is no target now");
        assert!(
            rig.focused().is_empty(),
            "shift={shift}: focus is let go: {:?}",
            rig.focused()
        );
        rig.messages.clear();
        rig.enter();
        assert!(
            rig.messages.is_empty(),
            "Enter presses nothing: {:?}",
            rig.messages
        );
        rig.tab(shift);
        // Between the first and the third control: Tab goes to the third, Shift+Tab to the first.
        let want = if shift { vec![0] } else { vec![1] };
        assert_eq!(
            rig.focused(),
            want,
            "shift={shift}: Tab carries on from where it was"
        );
    }
}

/// **Focus does not come back to the control by the application's id when its room returns** (RFC-157 A-5, as for a disabled control).
///
/// **No `let_go` is set for a control with no size, and none is needed** (review of Unit 3, Q-2): the id's choice is dropped by following
/// itself (`Inert::follow_id`) at the first walk in which the control is no target, since a control with no size registers no focus
/// target to match it; so when its room returns there is nothing to give focus back to. This guards that behaviour, which is what the
/// reader sees. (A `let_go` line was tried and could not be told from its absence by any order of rebuilds, redraws and tasks.)
#[test]
fn focus_does_not_come_back_by_the_applications_id_when_the_room_returns() {
    use iced::widget::Id;
    let page_of = |room: bool| -> Element<'static, Msg> {
        let c = ctl(false, "Control 2".into(), LayoutDirection::Ltr, 2).id(Id::new("two"));
        let b: Element<'static, Msg> = if room {
            c.into()
        } else {
            container(c).height(Length::Fixed(0.4)).clip(true).into()
        };
        page(
            column![
                ctl(false, "Control 1".into(), LayoutDirection::Ltr, 1),
                b,
                ctl(false, "Control 3".into(), LayoutDirection::Ltr, 3)
            ]
            .spacing(8)
            .into(),
            LayoutDirection::Ltr,
        )
    };
    let mut rig = Rig::sized(page_of(true), WINDOW);
    rig.tab(false);
    rig.tab(false);
    // The redraw is where the application's id is followed from (RFC-149): without it nothing could bring focus back.
    rig.redraw();
    assert_eq!(
        rig.focused(),
        vec![1],
        "premise: the second control has focus"
    );
    // **No redraw between the rebuilds**: a redraw while it has no size drops the application's choice of the id by itself, which is
    // not what a `let_go` would be for (the same shape as `enabling_a_control_with_an_id_does_not_give_focus_back`). Reading the targets is the
    // operation that lays the control out with no size and lets go of its focus.
    let mut rig = rig.rebuilt_quiet(page_of(false));
    assert!(rig.targets().len() == 2, "premise: it is no target");
    let mut rig = rig.rebuilt_quiet(page_of(true));
    rig.redraw();
    assert_eq!(rig.targets().len(), 3, "premise: it has its room again");
    assert!(
        rig.focused().is_empty(),
        "the control's id did not bring focus back: {:?}",
        rig.focused()
    );
}

/// **It is the control's own size, not what is in sight** (architect, 2026-12-23): 30 controls in a scroll area 300 px tall, each
/// reached by Tab and scrolled to. Shown to hold on `origin/main` too: this is the guard against going too far.
#[test]
fn a_control_scrolled_out_of_view_is_still_a_tab_stop_and_is_scrolled_to() {
    let window = Size::new(800.0, 300.0);
    for design in [true, false] {
        let mut col = column![].spacing(8);
        for i in 0..30u8 {
            col = col.push(ctl(design, format!("Control {i}"), LayoutDirection::Ltr, i));
        }
        let body = scrollable(col).height(Length::Fill);
        let mut rig = Rig::sized(page(body.into(), LayoutDirection::Ltr), window);
        assert_eq!(
            rig.targets().len(),
            30,
            "design={design}: every control is a Tab stop, in sight or not"
        );
        for stop in 0..30 {
            rig.tab(false);
            rig.redraw();
            let now = seen(&mut rig, window);
            let at = now.iter().position(|s| s.focused);
            assert_eq!(at, Some(stop), "design={design}: Tab {stop}");
            assert!(
                now[stop].whole(),
                "design={design}: Tab {stop} scrolled it into view: {:?}",
                now[stop]
            );
        }
    }
}

/// **The bound is 1 px:** a control laid out 1 px wide or tall is a target, as it was; 0.4 px is none.
#[test]
fn a_sliver_of_one_pixel_is_still_a_target_and_less_is_not() {
    for (size, targets) in [(1.0f32, 1usize), (2.0, 1), (0.99, 0), (0.4, 0)] {
        for tall in [true, false] {
            let c = ctl(false, "Sliver".into(), LayoutDirection::Ltr, 1);
            let boxed: Element<'static, Msg> = if tall {
                container(c).height(Length::Fixed(size)).clip(true).into()
            } else {
                container(c).width(Length::Fixed(size)).clip(true).into()
            };
            let mut rig = Rig::sized(page(boxed, LayoutDirection::Ltr), WINDOW);
            assert_eq!(
                rig.targets().len(),
                targets,
                "{size} px {}: a target only if it is at least a pixel",
                if tall { "tall" } else { "wide" }
            );
        }
    }
}

/// **The text input is the one focus target of snora's that is not a `Control`** (the others, a select, a radio group, a slider, are
/// controls with their own keys). It holds the same rule: laid out with no size it is no Tab stop, lets go of the focus it had, and Tab
/// carries on from it.
#[test]
fn a_text_input_with_no_size_is_no_tab_stop_and_lets_go_of_focus() {
    let inputs = |high: f32| -> Element<'static, Msg> {
        let mut col = column![].spacing(8);
        for i in 1..=3 {
            col = col.push(
                snora::text_input(&format!("Field {i}"), LayoutDirection::Ltr)
                    .on_input(|_| Msg::Go(0)),
            );
        }
        page(
            container(col).height(Length::Fixed(high)).into(),
            LayoutDirection::Ltr,
        )
    };
    let mut rig = Rig::sized(inputs(600.0), WINDOW);
    assert_eq!(
        rig.targets().len(),
        3,
        "premise: three fields, three Tab stops, when there is room"
    );
    rig.tab(false);
    rig.tab(false);
    assert_eq!(
        rig.focused(),
        vec![1],
        "premise: the second field has focus"
    );
    let mut rig = rig.rebuilt(inputs(36.0));
    assert!(
        run_of(&mut rig, "Field 2").height < 1.0,
        "premise: the second field has no size now"
    );
    assert_eq!(rig.targets().len(), 1, "only the first is a Tab stop");
    assert!(
        rig.focused().is_empty(),
        "focus is let go: {:?}",
        rig.focused()
    );
}
