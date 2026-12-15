//! The two reports `snora-interaction` keeps until 0.76.0, deprecated in 0.73.0: `Control::on_focus_change` and
//! `ToastStack::report` with its `ToastReport`. Nothing in snora calls them since the toast relay they served was removed
//! (RFC-148), so this is the only place that holds the sentence the deprecation notes rest on: **"it works as it did until it
//! is removed"**. The day they go (0.76.0), this file goes with them.
//!
//! They were held before only through the relay (`on_toast_attention`), whose tests went with it.
//!
//! **What it would not catch:** a report that is right for a control or a stack of this shape and wrong for another (a
//! disabled control, a stack with a toast waiting for room, focus changed by a click), and the pointer's half of the relay,
//! which was `on_toast_attention`'s own and is removed.
#![cfg(feature = "widgets")] // the rig needs it, as `toast_overflow.rs` does
#![allow(deprecated)] // the subject: both items are deprecated in 0.73.0 and removed in 0.76.0

mod common;

use common::removal::Rig;
use iced::widget::{button, column, text};
use iced::{Color, Element};
use snora_interaction::{Control, Ring, ToastReport, ToastStack};

#[derive(Debug, Clone, PartialEq)]
enum Msg {
    Gained,
    Lost,
    Pressed(&'static str),
    Report(u64, ToastReport),
}

fn control(label: &'static str) -> Control<'static, Msg> {
    Control::new(
        text(label),
        Box::new(|_theme, _status| button::Style::default()),
        Ring {
            color: Box::new(|_| Color::BLACK),
            width: 2.0,
            offset: 4.0,
        },
    )
    .on_press(Msg::Pressed(label))
}

/// **`on_focus_change` says "gained" when focus arrives and "lost" when it leaves, once each.** Two controls, the first with the
/// report: Tab to it, a redraw, Tab on, a redraw. Premise: before focus is anywhere it says nothing.
#[test]
fn on_focus_change_says_gained_when_focus_arrives_and_lost_when_it_leaves() {
    let both: Element<'static, Msg> = column![
        control("first").on_focus_change(Msg::Gained, Msg::Lost),
        control("second"),
    ]
    .into();
    let mut rig = Rig::new(both);
    rig.redraw();
    assert_eq!(rig.messages, vec![], "premise: no focus, no report");

    rig.tab(false); // the first control
    rig.redraw();
    assert_eq!(rig.messages, vec![Msg::Gained], "focus arrived");
    rig.redraw();
    assert_eq!(
        rig.messages,
        vec![Msg::Gained],
        "said once, not at every redraw"
    );

    rig.messages.clear();
    rig.tab(false); // the second control
    rig.redraw();
    assert_eq!(rig.messages, vec![Msg::Lost], "focus left");
}

/// **`ToastStack::report` says, once, from a stack just built, that focus and the pointer are on none of its toasts.** In the
/// order the toasts are given, focus first. Not at every redraw.
#[test]
fn a_stack_just_built_reports_focus_lost_and_pointer_left_of_each_toast_once() {
    let stack: Element<'static, Msg> = ToastStack::new(
        vec![(1, text("one").into()), (2, text("two").into())],
        true,
        8.0,
    )
    .report(Msg::Report)
    .into();
    let mut rig = Rig::new(stack);
    let want = vec![
        Msg::Report(1, ToastReport::FocusLost),
        Msg::Report(1, ToastReport::PointerLeft),
        Msg::Report(2, ToastReport::FocusLost),
        Msg::Report(2, ToastReport::PointerLeft),
    ];
    assert_eq!(rig.messages, want, "the first frame");
    rig.messages.clear();
    rig.redraw();
    rig.redraw();
    assert_eq!(rig.messages, vec![], "said once, not at each redraw");
}
