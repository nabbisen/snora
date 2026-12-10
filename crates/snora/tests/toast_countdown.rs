//! **The toast stack keeps each toast's time** (RFC-148). No test here wires anything: no attention
//! message, no `Holds`, no tick. What a stack publishes is the toast's own `on_dismiss`.
//!
//! Time is whatever the redraw event says, so every instant here is chosen by the test, an hour
//! from now: a stack that read a clock of its own would fail all of them.
// `ToastAttention` is the deprecated relay's message.
#![allow(deprecated)]
#![cfg(feature = "widgets")]
mod common;

use std::time::{Duration, Instant};

use common::removal::Rig;
use iced::widget::{column, space};
use iced::{Element, Event, Point, Size, mouse};
use iced_runtime::core::window::RedrawRequest;
use snora::widget::SideBarLabels;
use snora::{
    AppLayout, Dialog, Icon, LayoutDirection, Menu, MenuAction, MenuItem, Sheet, SideBar,
    SideBarItem, Toast, ToastAttention, ToastIntent, ToastLifetime, ToastPosition,
};

#[derive(Debug, Clone, PartialEq)]
enum Msg {
    Dismiss(u64),
    Attention(u64, ToastAttention),
    Close,
    Menu(MenuAction<u8, u8>),
    Rail,
}

const WINDOW: Size = Size::new(800.0, 600.0);

/// A clock the test owns.
#[derive(Clone, Copy)]
struct Clock(Instant);

impl Clock {
    fn new() -> Self {
        Self(Instant::now() + Duration::from_secs(3600))
    }

    fn at(self, millis: u64) -> Instant {
        self.0 + Duration::from_millis(millis)
    }
}

fn toast(id: u64, seconds: u64) -> Toast<Msg> {
    Toast::new(
        id,
        ToastIntent::Info,
        format!("Toast {id}"),
        "body",
        Msg::Dismiss(id),
    )
    .with_lifetime(ToastLifetime::seconds(seconds))
}

fn layout(toasts: Vec<Toast<Msg>>) -> AppLayout<Element<'static, Msg>, Msg> {
    AppLayout::new(Element::from(space().width(800).height(600)))
        .toasts(toasts)
        .toast_position(ToastPosition::BottomEnd)
}

fn view(toasts: Vec<Toast<Msg>>) -> Element<'static, Msg> {
    snora::render(layout(toasts))
}

fn shown(toasts: Vec<Toast<Msg>>, clock: Clock) -> Rig<Msg> {
    Rig::at(view(toasts), WINDOW, clock.at(0))
}

/// What was published since this was last asked.
fn heard(rig: &mut Rig<Msg>) -> Vec<Msg> {
    std::mem::take(&mut rig.messages)
}

/// The middle of the title of toast `id`.
fn on_toast(rig: &mut Rig<Msg>, id: u64) -> Point {
    let title = format!("Toast {id}");
    let runs = rig.text_runs();
    let (_, bounds) = runs
        .iter()
        .find(|(text, _)| *text == title)
        .unwrap_or_else(|| panic!("toast {id} is not drawn"));
    bounds.center()
}

#[test]
fn a_toast_is_dismissed_when_its_time_is_up_and_only_once() {
    let clock = Clock::new();
    let mut rig = shown(vec![toast(1, 6)], clock);
    rig.redraw_at(clock.at(5_999));
    assert_eq!(heard(&mut rig), vec![], "before its time");
    rig.redraw_at(clock.at(6_000));
    assert_eq!(heard(&mut rig), vec![Msg::Dismiss(1)], "at its time");
    // An application that keeps the toast is not told again.
    rig.redraw_at(clock.at(60_000));
    let mut rig = rig.rebuilt_at(view(vec![toast(1, 6)]), clock.at(61_000));
    rig.redraw_at(clock.at(120_000));
    assert_eq!(heard(&mut rig), vec![], "once");
}

/// A redraw that comes late (a window in the background) dismisses then.
#[test]
fn a_late_redraw_dismisses_a_toast_late_and_not_never() {
    let clock = Clock::new();
    let mut rig = shown(vec![toast(1, 6)], clock);
    rig.redraw_at(clock.at(3_600_000));
    assert_eq!(heard(&mut rig), vec![Msg::Dismiss(1)]);
}

/// The stack asks for the wake-up at the earliest deadline, **on every update it gets**, and asks for
/// nothing once there is none. iced keeps one pending time for a window: a stack that asked only on a
/// redraw would lose its wake-up to any widget that asked for a later one after it.
#[test]
fn the_wake_up_is_asked_for_on_every_update() {
    let clock = Clock::new();
    let mut rig = shown(vec![toast(1, 9), toast(2, 6)], clock);
    let wake = RedrawRequest::At(clock.at(6_000));
    assert_eq!(rig.redraw_at(clock.at(100)), wake, "on a redraw");
    let away = Event::Mouse(mouse::Event::CursorMoved {
        position: Point::new(5.0, 5.0),
    });
    rig.set_cursor(Point::new(5.0, 5.0));
    assert_eq!(rig.asked(away), wake, "on a pointer move");
    let wheel = Event::Mouse(mouse::Event::WheelScrolled {
        delta: mouse::ScrollDelta::Lines { x: 0.0, y: -1.0 },
    });
    assert_eq!(rig.asked(wheel), wake, "on a wheel");

    rig.redraw_at(clock.at(6_000));
    assert_eq!(
        rig.redraw_at(clock.at(6_100)),
        RedrawRequest::At(clock.at(9_000)),
        "then the next"
    );
    rig.redraw_at(clock.at(9_000));
    assert_eq!(
        rig.redraw_at(clock.at(9_100)),
        RedrawRequest::Wait,
        "none left"
    );
}

#[test]
fn a_persistent_toast_never_expires_and_asks_for_nothing() {
    let clock = Clock::new();
    let mut rig = shown(vec![toast(1, 6).persistent()], clock);
    assert_eq!(rig.redraw_at(clock.at(100)), RedrawRequest::Wait);
    rig.redraw_at(clock.at(3_600_000));
    assert_eq!(heard(&mut rig), vec![]);
}

#[test]
fn a_toast_under_the_pointer_stays_and_then_has_its_whole_time() {
    let clock = Clock::new();
    let mut rig = shown(vec![toast(1, 6)], clock);
    let at = on_toast(&mut rig, 1);
    rig.set_cursor(at);
    let onto = Event::Mouse(mouse::Event::CursorMoved { position: at });
    assert_eq!(
        rig.asked(onto),
        RedrawRequest::NextFrame,
        "a redraw to stop the time"
    );
    rig.redraw_at(clock.at(3_000));
    rig.redraw_at(clock.at(60_000));
    assert_eq!(heard(&mut rig), vec![], "held");

    rig.set_cursor(Point::new(5.0, 5.0));
    let off = Event::Mouse(mouse::Event::CursorMoved {
        position: Point::new(5.0, 5.0),
    });
    assert_eq!(
        rig.asked(off),
        RedrawRequest::NextFrame,
        "a redraw to start the time"
    );
    rig.redraw_at(clock.at(61_000));
    rig.redraw_at(clock.at(66_999));
    assert_eq!(heard(&mut rig), vec![], "the whole time again");
    rig.redraw_at(clock.at(67_000));
    assert_eq!(heard(&mut rig), vec![Msg::Dismiss(1)]);
}

#[test]
fn a_toast_with_keyboard_focus_on_its_close_control_stays_and_then_has_its_whole_time() {
    let clock = Clock::new();
    let mut rig = shown(vec![toast(1, 6)], clock);
    rig.tab(false);
    assert!(
        rig.targets().iter().any(|t| t.focused),
        "premise: the × is focused"
    );
    rig.redraw_at(clock.at(3_000));
    rig.redraw_at(clock.at(60_000));
    assert_eq!(heard(&mut rig), vec![], "held");

    rig.tab(false);
    assert!(
        rig.targets().iter().all(|t| !t.focused),
        "premise: focus left"
    );
    rig.redraw_at(clock.at(61_000));
    rig.redraw_at(clock.at(66_999));
    assert_eq!(heard(&mut rig), vec![], "the whole time again");
    rig.redraw_at(clock.at(67_000));
    assert_eq!(heard(&mut rig), vec![Msg::Dismiss(1)]);
}

/// Nine toasts in a window that holds seven: the two that wait are not dismissed, and have their
/// whole time from when they are shown.
#[test]
fn a_toast_waiting_for_room_does_not_expire_and_then_has_its_whole_time() {
    let clock = Clock::new();
    let nine = || (0..9).map(|i| toast(i, 6)).collect::<Vec<_>>();
    let mut rig = shown(nine(), clock);
    rig.redraw_at(clock.at(6_000));
    let mut gone = heard(&mut rig);
    gone.sort_by_key(|m| match m {
        Msg::Dismiss(id) => *id,
        _ => u64::MAX,
    });
    assert_eq!(
        gone,
        (2..9).map(Msg::Dismiss).collect::<Vec<_>>(),
        "the seven that were shown"
    );
    let two = vec![toast(0, 6), toast(1, 6)];
    let mut rig = rig.rebuilt_at(view(two), clock.at(7_000));
    rig.redraw_at(clock.at(12_999));
    assert_eq!(heard(&mut rig), vec![]);
    rig.redraw_at(clock.at(13_000));
    assert_eq!(heard(&mut rig), vec![Msg::Dismiss(0), Msg::Dismiss(1)]);
}

/// The layers under the toasts come and go with a dialog; the stack and its count are kept.
#[test]
fn a_dialog_opening_does_not_restart_a_toasts_time() {
    let clock = Clock::new();
    let rig = shown(vec![toast(1, 6)], clock);
    let behind = snora::render(
        layout(vec![toast(1, 6)])
            .dialog(Dialog::new(Element::from(iced::widget::text("A dialog"))))
            .on_close_modals(Msg::Close),
    );
    let mut rig = rig.rebuilt_at(behind, clock.at(3_000));
    rig.redraw_at(clock.at(6_000));
    assert_eq!(heard(&mut rig), vec![Msg::Dismiss(1)]);
}

/// A time follows its toast's id: closing another toast, or adding one, moves nothing.
#[test]
fn each_toast_keeps_its_own_time_as_others_come_and_go() {
    let clock = Clock::new();
    let rig = shown(vec![toast(1, 6), toast(2, 10)], clock);
    let rig = rig.rebuilt_at(view(vec![toast(2, 10)]), clock.at(3_000));
    let mut rig = rig.rebuilt_at(view(vec![toast(2, 10), toast(3, 6)]), clock.at(5_000));
    rig.redraw_at(clock.at(9_999));
    assert_eq!(heard(&mut rig), vec![]);
    rig.redraw_at(clock.at(10_000));
    assert_eq!(heard(&mut rig), vec![Msg::Dismiss(2)]);
    rig.redraw_at(clock.at(11_000));
    assert_eq!(heard(&mut rig), vec![Msg::Dismiss(3)]);
}

/// A toast the layout is not given has no time running: given again, it has the whole of it.
#[test]
fn a_toast_taken_out_of_the_layout_and_put_back_has_its_whole_time() {
    let clock = Clock::new();
    let rig = shown(vec![toast(1, 6)], clock);
    let mut rig = rig.rebuilt_at(view(Vec::new()), clock.at(3_000));
    rig.redraw_at(clock.at(60_000));
    assert_eq!(heard(&mut rig), vec![], "not drawn, not expired");
    let mut rig = rig.rebuilt_at(view(vec![toast(1, 6)]), clock.at(61_000));
    rig.redraw_at(clock.at(66_999));
    assert_eq!(heard(&mut rig), vec![]);
    rig.redraw_at(clock.at(67_000));
    assert_eq!(heard(&mut rig), vec![Msg::Dismiss(1)]);
}

/// "Saving…" replaced by "Saved" under one id is read from the start.
#[test]
fn a_toast_replaced_under_its_id_has_its_whole_time() {
    let clock = Clock::new();
    let said = |title: &str| {
        Toast::new(1, ToastIntent::Info, title, "body", Msg::Dismiss(1))
            .with_lifetime(ToastLifetime::seconds(6))
    };
    let rig = shown(vec![said("Saving")], clock);
    let mut rig = rig.rebuilt_at(view(vec![said("Saved")]), clock.at(4_000));
    rig.redraw_at(clock.at(9_999));
    assert_eq!(heard(&mut rig), vec![]);
    rig.redraw_at(clock.at(10_000));
    assert_eq!(heard(&mut rig), vec![Msg::Dismiss(1)]);
}

/// The same view wrapped differently builds a new stack, which cannot know what was left.
fn wrapped(toasts: Vec<Toast<Msg>>) -> Element<'static, Msg> {
    column![space().height(2), view(toasts)].into()
}

#[test]
fn a_rebuilt_stack_gives_every_toast_its_whole_time() {
    let clock = Clock::new();
    let rig = shown(vec![toast(1, 6)], clock);
    let mut rig = rig.rebuilt_at(wrapped(vec![toast(1, 6)]), clock.at(5_000));
    rig.redraw_at(clock.at(10_999));
    assert_eq!(heard(&mut rig), vec![]);
    rig.redraw_at(clock.at(11_000));
    assert_eq!(heard(&mut rig), vec![Msg::Dismiss(1)]);
}

/// **A written limit:** a `view` that rebuilds the stack again and again starts the time each time, so a
/// toast stays. Pinned so that a change is seen.
#[test]
fn a_view_that_rebuilds_the_stack_every_few_seconds_keeps_a_toast() {
    let clock = Clock::new();
    let mut rig = shown(vec![toast(1, 6)], clock);
    for step in 1..=8u64 {
        let root = if step % 2 == 0 {
            view(vec![toast(1, 6)])
        } else {
            wrapped(vec![toast(1, 6)])
        };
        rig = rig.rebuilt_at(root, clock.at(step * 5_000));
        // Drawn again just before the next rebuild: a deadline kept from an earlier stack would be due.
        rig.redraw_at(clock.at(step * 5_000 + 4_999));
    }
    assert_eq!(heard(&mut rig), vec![]);
}

/// An application that still sweeps, deprecated, and also handles `on_dismiss`: each toast is removed
/// once, by the message, whichever of the two comes first.
#[test]
#[allow(deprecated)]
fn an_application_that_still_sweeps_sees_each_toast_removed_once() {
    use snora::toast::Holds;
    for sweep_first in [false, true] {
        let clock = Clock::new();
        let mut toasts = vec![toast(1, 6).with_created_at(clock.at(0))];
        let mut holds = Holds::default();
        let mut rig = shown(toasts.clone(), clock);
        let now = clock.at(6_000);
        if sweep_first {
            holds.sweep(&mut toasts, now);
            assert_eq!(toasts.len(), 1, "the sweep does nothing");
        }
        rig.redraw_at(now);
        let said = heard(&mut rig);
        assert_eq!(said, vec![Msg::Dismiss(1)], "sweep first: {sweep_first}");
        toasts.retain(|t| t.id != 1);
        holds.sweep(&mut toasts, now);
        let mut rig = rig.rebuilt_at(view(toasts.clone()), now);
        rig.redraw_at(clock.at(60_000));
        assert_eq!(heard(&mut rig), vec![], "sweep first: {sweep_first}");
        assert!(toasts.is_empty());
    }
}

/// **Upgrading alone is enough** (S-1). An application wired as `starter` was until 0.69, sweeping on
/// every tick, loses neither the toast under the pointer nor a toast waiting for room. With the
/// attention relay and without it: the sweep removes nothing either way.
#[test]
#[allow(deprecated)]
fn an_application_that_still_sweeps_every_tick_keeps_the_toasts_the_stack_holds() {
    use snora::toast::Holds;
    const HOVERED: u64 = 6;
    const IDLE: u64 = 3;
    let mut failures = Vec::new();
    for relay in [true, false] {
        let clock = Clock::new();
        // Nine toasts: the newest seven fit, so 0 and 1 wait. Those two, the one under the pointer
        // and an idle one last six seconds; the rest stay.
        let mut toasts: Vec<Toast<Msg>> = (0..9)
            .map(|id| {
                let made = toast(id, 6).with_created_at(clock.at(0));
                if [0, 1, IDLE, HOVERED].contains(&id) {
                    made
                } else {
                    made.persistent()
                }
            })
            .collect();
        let wired = |toasts: &[Toast<Msg>]| {
            let layout = layout(toasts.to_vec());
            snora::render(if relay {
                layout.on_toast_attention(Msg::Attention)
            } else {
                layout
            })
        };
        let mut holds = Holds::default();
        let mut rig = Rig::at(wired(&toasts), WINDOW, clock.at(0));
        assert!(
            !rig.text_runs().iter().any(|(text, _)| text == "Toast 1"),
            "premise: toast 1 waits"
        );
        let at = on_toast(&mut rig, HOVERED);
        rig.point_at(Some(at));
        for tick in 1..=23 {
            let now = clock.at(tick * 500);
            for message in heard(&mut rig) {
                match message {
                    Msg::Dismiss(id) => toasts.retain(|t| t.id != id),
                    Msg::Attention(id, what) => holds.attend(id, what, &mut toasts, now),
                    _ => {}
                }
            }
            holds.sweep(&mut toasts, now);
            rig = rig.rebuilt_at(wired(&toasts), now);
        }
        let left: Vec<u64> = toasts.iter().map(|t| t.id).collect();
        assert!(
            !left.contains(&IDLE),
            "premise: time passed, and a shown toast nobody was on ended: {left:?}"
        );
        for (id, what) in [
            (0, "waiting"),
            (1, "waiting"),
            (HOVERED, "under the pointer"),
        ] {
            if !left.contains(&id) {
                failures.push(format!("relay {relay}: toast {id}, {what}, was removed"));
            }
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

/// **No menu, cover or tooltip of snora's takes the wake-up away.** iced gives an event to an overlay
/// first, and one that keeps it and asks for a later redraw would replace the stack's time. snora's
/// menus and covers are layers under the toasts; its only overlays are iced tooltips, which ask for
/// the next frame. (An application's own overlay is a written limit.)
#[test]
fn no_menu_cover_or_tooltip_of_snoras_takes_the_wake_up_away() {
    const RAIL: Point = Point::new(32.0, 40.0);
    const MIDDLE: Point = Point::new(400.0, 200.0);
    let base = || {
        layout(vec![toast(1, 6)])
            .on_close_menus(Msg::Close)
            .on_close_modals(Msg::Close)
    };
    let menu = || Menu {
        id: 0u8,
        label: "File".into(),
        icon: None,
        items: vec![MenuItem {
            menu_id: 0,
            id: 0u8,
            label: "Open".into(),
            icon: None,
        }],
    };
    static ON_MENU: fn(MenuAction<u8, u8>) -> Msg = Msg::Menu;
    let rail = || {
        snora::widget::app_side_bar_with(
            SideBar {
                items: vec![SideBarItem {
                    view_id: 0u8,
                    icon: Icon::Text("S".into()),
                    tooltip: "Settings".into(),
                    on_press: Msg::Rail,
                }],
                active: 0,
            },
            LayoutDirection::Ltr,
            SideBarLabels::Tooltip,
        )
    };
    let words = || Element::from(iced::widget::text("words"));
    let cases = [
        ("a dialog", base().dialog(Dialog::new(words())), MIDDLE),
        (
            "a sheet",
            base().sheet(Sheet::new(words())),
            Point::new(780.0, 100.0),
        ),
        (
            "a context menu",
            base().context_menu(snora::widget::render_menu(
                menu(),
                &ON_MENU,
                true,
                LayoutDirection::Ltr,
            )),
            MIDDLE,
        ),
        (
            "an open header menu",
            base()
                .header(snora::widget::app_header(
                    "App",
                    vec![menu()],
                    &ON_MENU,
                    Some(&0u8),
                    None,
                    LayoutDirection::Ltr,
                ))
                .header_menu(space().into()),
            MIDDLE,
        ),
        ("the rail's tooltip", base().side_bar(rail()), RAIL),
    ];
    let mut taken = Vec::new();
    for (what, shown_with, at) in cases {
        let clock = Clock::new();
        let mut rig = Rig::at(snora::render(shown_with), WINDOW, clock.at(0));
        rig.set_cursor(at);
        let moved = Event::Mouse(mouse::Event::CursorMoved { position: at });
        rig.asked(moved.clone());
        rig.redraw_at(clock.at(100));
        let wake = RedrawRequest::At(clock.at(6_000));
        if rig.asked(moved) != wake {
            taken.push((what, "a pointer move"));
        }
        let wheel = Event::Mouse(mouse::Event::WheelScrolled {
            delta: mouse::ScrollDelta::Lines { x: 0.0, y: -1.0 },
        });
        if rig.asked(wheel) != wake {
            taken.push((what, "a wheel"));
        }
        if what == "the rail's tooltip" {
            // Premise: the pointer is on the item, where `caller_text.rs` sees its tooltip drawn.
            heard(&mut rig);
            rig.click_at(at);
            assert_eq!(heard(&mut rig), vec![Msg::Rail]);
        }
    }
    assert_eq!(taken, vec![], "the wake-up was not asked for");
}

/// **P48 (A1-067): `.with_lifetime(ToastLifetime::seconds(10))` is a custom auto-dismiss, on an `Error` toast too.** The book's
/// table: "`.with_lifetime(ToastLifetime::seconds(10))` | Custom auto-dismiss", and "Errors are persistent by default"
/// (`docs/src/getting-started/04-toasts.md`). A default is what the override overrides: an `Error` toast given ten seconds is
/// dismissed by the stack at **10,000 ms and not at 9,999 ms**, through its own `on_dismiss`, once. (The 10 s boundary of an `Info`
/// toast is `each_toast_keeps_its_own_time_as_others_come_and_go`'s.) Premise: the same `Error` toast **without** the override is
/// not dismissed after an hour.
///
/// **What it would not catch:** an override that works for ten seconds and not another length, and one that `.persistent()` called
/// after it should undo (the builders' order is `snora-core`'s doctests').
#[test]
fn an_error_toast_given_a_lifetime_is_dismissed_when_it_is_up() {
    let error = |lifetime: Option<u64>| {
        let t = Toast::new(
            4,
            ToastIntent::Error,
            "Upload failed",
            "Try again",
            Msg::Dismiss(4),
        );
        match lifetime {
            Some(s) => t.with_lifetime(ToastLifetime::seconds(s)),
            None => t,
        }
    };

    let clock = Clock::new();
    let mut rig = shown(vec![error(None)], clock);
    rig.redraw_at(clock.at(3_600_000));
    assert_eq!(
        heard(&mut rig),
        vec![],
        "premise: an Error toast with no lifetime of its own stays"
    );

    let clock = Clock::new();
    let mut rig = shown(vec![error(Some(10))], clock);
    rig.redraw_at(clock.at(9_999));
    assert_eq!(
        heard(&mut rig),
        vec![],
        "an Error toast given 10 s, at 9.999 s"
    );
    rig.redraw_at(clock.at(10_000));
    assert_eq!(
        heard(&mut rig),
        vec![Msg::Dismiss(4)],
        "an Error toast given 10 s is dismissed at 10 s: the persistent default is overridden"
    );
    rig.redraw_at(clock.at(60_000));
    assert_eq!(heard(&mut rig), vec![], "once");
}
