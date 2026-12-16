//! The edges of "focus stays on a control with the same id" (RFC-149, part 1): what following must
//! **not** do, and the moments around the rebuild.
//!
//! - **An application's own `focus(id)` wins** (R-3), before or after the redraw.
//! - **A pointer press wins**, and the control it focused is the one that is followed.
//! - **Letting go is not undone** (Escape; an application that takes focus away).
//! - **Following never scrolls** (R-4).
//! - **An id that is gone counts as none** (R-2): one made in `view` behaves as it did.
//! - **An id on two controls focuses nothing** rather than another control.
//! - **An operation or a key after the rebuild and before the redraw** starts from the chosen control.
//! - **The caret of a followed input goes to its end.**
//!
//! The controls are read by the id they registered with, so "which control" cannot disagree with what
//! is drawn or pressed.
#![cfg(all(feature = "widgets", feature = "design"))]
mod common;

use std::sync::{Arc, Mutex};

use common::removal::Rig;
use iced::keyboard::key::Named;
use iced::widget::{column, keyed_column, scrollable, text, text_input};
use iced::{Element, Rectangle, Vector};
use iced_runtime::core::widget::operation::{Focusable, Scrollable};
use iced_runtime::core::widget::{Id, Operation};
use snora::AppLayout;

#[derive(Debug, Clone, PartialEq)]
enum Msg {
    Press(u32),
    Edited(u32, String),
}

fn id(n: u32) -> Id {
    Id::from(format!("c{n}"))
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    Control,
    Input,
}
const KINDS: [Kind; 2] = [Kind::Control, Kind::Input];

/// An item with an id that stays the same.
fn item(kind: Kind, n: u32, value: &str) -> Element<'static, Msg> {
    match kind {
        Kind::Control => snora::control(text(format!("item {n}")), snora::LayoutDirection::Ltr)
            .id(id(n))
            .on_press(Msg::Press(n))
            .into(),
        Kind::Input => text_input("type", value)
            .id(id(n))
            .on_input(move |s| Msg::Edited(n, s))
            .on_submit(Msg::Press(n))
            .into(),
    }
}

fn page(kind: Kind, keyed: bool, ns: &[u32]) -> Element<'static, Msg> {
    let body: Element<'static, Msg> = if keyed {
        keyed_column(ns.iter().map(|&n| (n, item(kind, n, "")))).into()
    } else {
        column(ns.iter().map(|&n| item(kind, n, ""))).into()
    };
    snora::render(AppLayout::new(scrollable(body).into()))
}

/// Items 0 to 9, with `above` more put in before them.
fn with_rows_above(above: u32) -> Vec<u32> {
    (100..100 + above).chain(0..10).collect()
}

/// The id the focused target registered with.
fn focused_id(rig: &mut Rig<Msg>) -> Option<Id> {
    struct Reading(Arc<Mutex<Option<Id>>>);
    impl Operation for Reading {
        fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
            operate(self);
        }
        fn focusable(&mut self, id: Option<&Id>, _bounds: Rectangle, state: &mut dyn Focusable) {
            if state.is_focused() {
                *self.0.lock().unwrap() = id.cloned();
            }
        }
    }
    let found = Arc::new(Mutex::new(None));
    rig.run(Box::new(Reading(found.clone())));
    found.lock().unwrap().take()
}

/// Tabs until item `n` of the page holds focus: every item is one target.
fn tabbed_to(rig: &mut Rig<Msg>, targets: usize) {
    for _ in 0..targets {
        rig.tab(false);
        rig.redraw();
    }
}

fn focus_task(rig: &mut Rig<Msg>, n: u32) {
    let _: Vec<()> = rig.task(iced::widget::operation::focus(id(n)));
}

fn first_scrollable_offset(rig: &mut Rig<Msg>) -> f32 {
    struct Reading(Arc<Mutex<Option<f32>>>);
    impl Operation for Reading {
        fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
            operate(self);
        }
        fn scrollable(
            &mut self,
            _id: Option<&Id>,
            _bounds: Rectangle,
            _content: Rectangle,
            translation: Vector,
            _state: &mut dyn Scrollable,
        ) {
            self.0.lock().unwrap().get_or_insert(translation.y);
        }
    }
    let found = Arc::new(Mutex::new(None));
    rig.run(Box::new(Reading(found.clone())));
    found.lock().unwrap().expect("a scrollable")
}

// ---- R-3: what an application or the reader chose wins ---------------------------------------------

/// The application's own `focus(id)` is not undone by following: before the redraw that would follow
/// the old control, and after it.
#[test]
fn an_applications_own_focus_wins() {
    let mut off = Vec::new();
    for kind in KINDS {
        for keyed in [false, true] {
            for task_first in [false, true] {
                let mut rig = Rig::new(page(kind, keyed, &with_rows_above(0)));
                tabbed_to(&mut rig, 7);
                assert_eq!(focused_id(&mut rig), Some(id(6)), "premise");
                let mut rig = rig.rebuilt_quiet(page(kind, keyed, &with_rows_above(3)));
                if !task_first {
                    rig.redraw();
                }
                focus_task(&mut rig, 2);
                rig.redraw();
                if focused_id(&mut rig) != Some(id(2)) {
                    off.push(format!(
                        "{kind:?} keyed {keyed} task first {task_first}: focus is on {:?}",
                        focused_id(&mut rig)
                    ));
                }
            }
        }
    }
    assert!(off.is_empty(), "{}", off.join("\n"));
}

/// A press of the pointer on an input focuses it, and **that** input is the one followed.
#[test]
fn a_pointer_press_is_the_new_choice() {
    let mut rig = Rig::new(page(Kind::Input, false, &with_rows_above(0)));
    tabbed_to(&mut rig, 7);
    let at = rig.targets()[2].bounds.center();
    rig.click_at(at);
    rig.redraw();
    assert_eq!(
        focused_id(&mut rig),
        Some(id(2)),
        "premise: the click focused it"
    );
    let mut rig = rig.rebuilt(page(Kind::Input, false, &with_rows_above(3)));
    assert_eq!(
        focused_id(&mut rig),
        Some(id(2)),
        "followed, not the one Tab chose"
    );
}

/// An input that lets go of focus (Escape) is not given it back when rows arrive, in a layout where
/// the rows replace the input's state (so a state made again can sit at the old one's address).
#[test]
fn letting_go_is_not_undone() {
    let mut off = Vec::new();
    for keyed in [false, true] {
        let mut rig = Rig::new(page(Kind::Input, keyed, &with_rows_above(0)));
        tabbed_to(&mut rig, 7);
        rig.key(Named::Escape);
        rig.redraw();
        assert_eq!(
            focused_id(&mut rig),
            None,
            "premise: Escape lets an input go"
        );
        for above in [1, 3] {
            rig = rig.rebuilt(page(Kind::Input, keyed, &with_rows_above(above)));
            if focused_id(&mut rig).is_some() {
                off.push(format!(
                    "keyed {keyed}, {above} above: focus is on {:?}",
                    focused_id(&mut rig)
                ));
            }
        }
    }
    assert!(off.is_empty(), "{}", off.join("\n"));
}

/// An operation that takes focus from everything (an application clearing focus) is a choice too.
#[test]
fn an_application_that_takes_focus_away_is_not_overruled() {
    struct Clear;
    impl Operation for Clear {
        fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
            operate(self);
        }
        fn focusable(&mut self, _id: Option<&Id>, _bounds: Rectangle, state: &mut dyn Focusable) {
            state.unfocus();
        }
    }
    for kind in KINDS {
        let mut rig = Rig::new(page(kind, false, &with_rows_above(0)));
        tabbed_to(&mut rig, 7);
        rig.run(Box::new(Clear));
        rig.redraw();
        let mut rig = rig.rebuilt(page(kind, false, &with_rows_above(3)));
        assert_eq!(focused_id(&mut rig), None, "{kind:?}");
    }
}

// ---- R-4: never scrolls ----------------------------------------------------------------------------

/// Rows arrive above a focused item the reader has scrolled away from: focus is kept, and the page
/// does not move.
#[test]
fn following_never_scrolls() {
    struct Away;
    impl Operation for Away {
        fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
            operate(self);
        }
        fn scrollable(
            &mut self,
            _id: Option<&Id>,
            _bounds: Rectangle,
            _content: Rectangle,
            _translation: Vector,
            state: &mut dyn Scrollable,
        ) {
            state.scroll_to(
                iced_runtime::core::widget::operation::scrollable::AbsoluteOffset {
                    x: None,
                    y: Some(0.0),
                },
            );
        }
    }
    let long = |above: u32| -> Vec<u32> { (100..100 + above).chain(0..60).collect() };
    for kind in KINDS {
        let mut rig = Rig::new(page(kind, false, &long(0)));
        tabbed_to(&mut rig, 41);
        assert_eq!(focused_id(&mut rig), Some(id(40)), "{kind:?}: premise");
        // The reader scrolled back to the top; the focused item is far below.
        rig.run(Box::new(Away));
        rig.redraw();
        let before = first_scrollable_offset(&mut rig);
        assert!(before.abs() < 0.5, "premise: scrolled away ({before})");
        let mut rig = rig.rebuilt(page(kind, false, &long(5)));
        assert_eq!(focused_id(&mut rig), Some(id(40)), "{kind:?}: followed");
        let after = first_scrollable_offset(&mut rig);
        assert!(
            (after - before).abs() < 0.5,
            "{kind:?}: the page moved from {before} to {after}"
        );
    }
}

// ---- R-2: an id that is gone counts as none --------------------------------------------------------

/// An id made afresh in `view` is gone at every frame: focus stays where iced leaves it, and every
/// key arrives. The same as before RFC-149.
#[test]
fn an_id_made_in_view_behaves_as_it_did() {
    for kind in KINDS {
        let view = move || -> Element<'static, Msg> {
            let rows = (0..10).map(|n| -> Element<'static, Msg> {
                match kind {
                    Kind::Control => {
                        snora::control(text(format!("item {n}")), snora::LayoutDirection::Ltr)
                            .id(Id::unique())
                            .on_press(Msg::Press(n))
                            .into()
                    }
                    Kind::Input => text_input("t", "")
                        .id(Id::unique())
                        .on_input(move |s| Msg::Edited(n, s))
                        .into(),
                }
            });
            snora::render(AppLayout::new(scrollable(column(rows)).into()))
        };
        let mut rig = Rig::new(view());
        tabbed_to(&mut rig, 7);
        let mut kept = 0;
        for _ in 0..3 {
            rig = rig.rebuilt(view());
            rig.messages.clear();
            match kind {
                Kind::Control => rig.key(Named::Enter),
                Kind::Input => {
                    let _ = rig.batch(&[iced_test::simulator::press_key(
                        iced::keyboard::Key::Character("x".into()),
                        Some("x".into()),
                    )]);
                }
            }
            kept += rig
                .messages
                .iter()
                .filter(|m| matches!(m, Msg::Press(6) | Msg::Edited(6, _)))
                .count();
            // A press is a change of its own: let it settle before the next.
            rig = rig.rebuilt(view());
        }
        assert_eq!(
            kept, 3,
            "{kind:?}: the reader's focus stayed on item 6 in every rebuild"
        );
    }
}

/// An id on two controls cannot say which was chosen: nothing is focused, rather than another.
#[test]
fn an_id_on_two_controls_focuses_nothing_rather_than_another() {
    let build = |ns: &[&str]| -> Element<'static, Msg> {
        let rows = ns
            .iter()
            .enumerate()
            .map(|(i, name)| -> Element<'static, Msg> {
                snora::control(text(name.to_string()), snora::LayoutDirection::Ltr)
                    .id(Id::from(name.to_string()))
                    .on_press(Msg::Press(i as u32))
                    .into()
            });
        snora::render(AppLayout::new(scrollable(column(rows)).into()))
    };
    let mut rig = Rig::new(build(&["a", "dup", "b", "dup"]));
    tabbed_to(&mut rig, 2);
    assert_eq!(focused_id(&mut rig), Some(Id::from("dup")), "premise");
    let mut rig = rig.rebuilt(build(&["n", "a", "dup", "b", "dup"]));
    assert_eq!(focused_id(&mut rig), None, "focus is not left on `a`");
}

// ---- the gap between a rebuild and its redraw --------------------------------------------------------

/// Rows arrive, and Tab comes before the redraw: it starts from the chosen control, not from the one
/// that now holds its state.
#[test]
fn a_tab_after_the_rebuild_starts_from_the_chosen_control() {
    for kind in KINDS {
        let mut rig = Rig::new(page(kind, false, &with_rows_above(0)));
        tabbed_to(&mut rig, 7);
        let mut rig = rig.rebuilt_quiet(page(kind, false, &with_rows_above(2)));
        rig.tab(false);
        rig.redraw();
        assert_eq!(focused_id(&mut rig), Some(id(7)), "{kind:?}");
    }
}

/// The same for Enter: it presses the chosen control, though the redraw has not come.
#[test]
fn a_key_after_the_rebuild_reaches_the_chosen_control() {
    let mut rig = Rig::new(page(Kind::Control, false, &with_rows_above(0)));
    tabbed_to(&mut rig, 7);
    let mut rig = rig.rebuilt_quiet(page(Kind::Control, false, &with_rows_above(2)));
    rig.messages.clear();
    rig.key(Named::Enter);
    assert_eq!(rig.messages, vec![Msg::Press(6)]);
}

// ---- the caret ---------------------------------------------------------------------------------------

/// A followed input is focused where it now is, and its caret goes to its end: the caret lives in
/// the state that was paired by place, and no operation can read it.
#[test]
fn the_caret_of_a_followed_input_goes_to_its_end() {
    let build = |above: u32| -> Element<'static, Msg> {
        let ns = with_rows_above(above);
        let rows = ns.iter().map(|&n| -> Element<'static, Msg> {
            if above > 0 && n >= 100 {
                // Controls above: another widget at the input's old place.
                snora::control(text(format!("item {n}")), snora::LayoutDirection::Ltr)
                    .on_press(Msg::Press(n))
                    .into()
            } else {
                item(Kind::Input, n, "ab")
            }
        });
        snora::render(AppLayout::new(scrollable(column(rows)).into()))
    };
    let mut rig = Rig::new(build(0));
    tabbed_to(&mut rig, 7);
    // The caret to the front: typing would then give "xab".
    let _: Vec<()> = rig.task(iced::widget::operation::move_cursor_to_front(id(6)));
    let mut rig = rig.rebuilt(build(2));
    assert_eq!(focused_id(&mut rig), Some(id(6)), "premise: followed");
    rig.messages.clear();
    let _ = rig.batch(&[iced_test::simulator::press_key(
        iced::keyboard::Key::Character("x".into()),
        Some("x".into()),
    )]);
    assert_eq!(rig.messages, vec![Msg::Edited(6, "abx".to_owned())]);
}
