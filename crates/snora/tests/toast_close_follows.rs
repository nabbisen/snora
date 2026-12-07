//! **A toast's × stays on its own toast** (RFC-149 part 1, round 3).
//!
//! The × is a control snora draws, and an application cannot give it an id. Its id is made from
//! `Toast::id`, so a reader on one toast's × stays on it when toasts arrive above it or leave. This
//! matters more than most: a × that quietly became another toast's × would dismiss the wrong
//! message, by Enter, with nothing on the screen to say so.
//!
//! Every cell is read by what Enter dismisses.
#![cfg(feature = "widgets")]

mod common;

use iced::Element;
use iced::keyboard::key::Named;
use snora::{AppLayout, Toast, ToastIntent, ToastPosition, render};

use common::removal::Rig;

#[derive(Debug, Clone, PartialEq, Eq)]
enum Msg {
    Dismiss(u64),
}

/// The toast a reader is on.
const CHOSEN: u64 = 2;

const POSITIONS: [ToastPosition; 4] = [
    ToastPosition::TopStart,
    ToastPosition::TopEnd,
    ToastPosition::BottomStart,
    ToastPosition::BottomEnd,
];

/// A stack of toasts, oldest first, as an application keeps its queue.
fn stack(ids: &[u64], position: ToastPosition) -> Element<'static, Msg> {
    let toasts = ids
        .iter()
        .map(|&id| {
            Toast::new(
                id,
                ToastIntent::Info,
                format!("Toast {id}"),
                "Saved.",
                Msg::Dismiss(id),
            )
        })
        .collect();
    render(
        AppLayout::new(Element::from(iced::widget::text("page")))
            .toasts(toasts)
            .toast_position(position),
    )
}

/// What Enter dismisses now.
fn enter(rig: &mut Rig<Msg>) -> Option<u64> {
    rig.messages.clear();
    rig.key(Named::Enter);
    rig.messages.first().map(|Msg::Dismiss(n)| *n)
}

/// The stack with the chosen toast's × focused, by Tab. Which Tab reaches it is found on rigs of
/// their own, because pressing Enter dismisses, which is a change in itself (RFC-120).
fn chosen_rig(ids: &[u64], position: ToastPosition) -> Rig<Msg> {
    let after = |tabs: usize| {
        let mut rig = Rig::new(stack(ids, position));
        for _ in 0..tabs {
            rig.tab(false);
            rig.redraw();
        }
        rig
    };
    let tabs = (1..=ids.len())
        .find(|&tabs| enter(&mut after(tabs)) == Some(CHOSEN))
        .unwrap_or_else(|| panic!("premise: {position:?}: Tab reaches toast {CHOSEN}'s ×"));
    after(tabs)
}

/// What a stack does around the chosen toast, as `(label, ids after)` from `[1, 2, 3]`.
const CHANGES: [(&str, &[u64]); 5] = [
    ("a newer toast arrives", &[1, 2, 3, 4]),
    ("an older toast arrives", &[0, 1, 2, 3]),
    ("the oldest leaves", &[2, 3]),
    ("the newest leaves", &[1, 2]),
    ("one on each side leaves", &[2]),
];

/// **Focus stays on the chosen toast's ×**, in every position and under every change that leaves the
/// toast on the screen. Which side is "above" depends on the position (a top stack puts the newest
/// first, a bottom stack last), so the changes are named by age, and all four positions run.
#[test]
fn a_toasts_close_mark_keeps_focus_when_toasts_come_and_go_around_it() {
    let mut wrong = Vec::new();
    let mut cells = 0;
    for position in POSITIONS {
        for (label, after) in CHANGES {
            let mut rig = chosen_rig(&[1, 2, 3], position).rebuilt(stack(after, position));
            rig.redraw();
            cells += 1;
            let got = enter(&mut rig);
            if got != Some(CHOSEN) {
                wrong.push(format!(
                    "{position:?}, {label}: Enter dismisses {got:?}, not toast {CHOSEN}"
                ));
            }
        }
    }
    assert_eq!(cells, 20, "premise: the inventory ran");
    assert!(
        wrong.is_empty(),
        "{} of {cells}:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}
