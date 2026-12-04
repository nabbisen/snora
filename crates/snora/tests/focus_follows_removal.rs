//! Where focus goes when the focused control goes away (RFC-120, ruled
//! 2026-11-08).
//!
//! > **When the focused control goes away, focus moves to its nearest neighbour
//! > in the same group: the next one, or else the previous one. Otherwise,
//! > nothing is focused.**
//!
//! Every case here presses the removal control **from the keyboard** (Tab to
//! it, Enter), through the engine's page (`snora::render`, so with its
//! `Inert` tracker and its keyed toast stack), lets the application rebuild
//! without what the press removed, and reads where focus is three ways that
//! must agree: the tree's focus flags, a ring **read from pixels**, and what one
//! more Enter publishes. (A test that only asks `find_focused` can see only what
//! `operate` reports; RFC-119 found the trap.)
//!
//! The raw behaviour these replace, and the stated limit (L-7), are in
//! `focus_after_removal.rs`.
//!
//! The renderer follows `ICED_TEST_BACKEND` (default tiny-skia). A wgpu run must
//! use `--test-threads=1`.

// These drive the relay, deprecated in 0.70 and still working until it is removed.
#![allow(deprecated)]
#![cfg(all(feature = "widgets", feature = "design"))]

mod common;
use common::removal_scenes::{Landing, cases, press_and_rebuild};

/// One test per row of Unit 0's table, against the ruled target.
#[test]
fn every_removal_hands_focus_to_the_neighbour_in_its_group() {
    let mut failures = Vec::new();
    for case in cases() {
        for pressed in case.pressed {
            let want = match (case.expected)(*pressed) {
                Some(name) => Landing::on(name),
                None => Landing::nowhere(),
            };
            let got = press_and_rebuild(&case, *pressed, false);
            if got != want {
                failures.push(format!(
                    "{} pressing {pressed}: expected {want:?}, got {got:?}",
                    case.name
                ));
            }
        }
    }
    assert!(
        failures.is_empty(),
        "{} row(s) off:\n  {}",
        failures.len(),
        failures.join("\n  ")
    );
}

use common::removal::Rig;
use common::removal_scenes::{
    Case, dialog_with_chips, list_of_rows_with_two_controls, msg, names, read, rtl_cases, toasts,
    without,
};

fn assert_landings(cases: Vec<Case>) {
    let mut failures = Vec::new();
    for case in cases {
        for pressed in case.pressed {
            let want = match (case.expected)(*pressed) {
                Some(name) => Landing::on(name),
                None => Landing::nowhere(),
            };
            let got = press_and_rebuild(&case, *pressed, false);
            if got != want {
                failures.push(format!(
                    "{} pressing {pressed}: expected {want:?}, got {got:?}",
                    case.name
                ));
            }
        }
    }
    assert!(failures.is_empty(), "off:\n  {}", failures.join("\n  "));
}

/// **Under RTL as well: the same landings.** The ruled target is the same control as under LTR:
/// the bar's crumb that is still there, the toast that is next. A removal test, not a Tab-order
/// test: it passes under a reversed tree and under the logical one (RFC-132 ran it against both),
/// so it cannot tell them apart. The order is guarded by `mirrored_layout.rs::tab_visits_the_same_controls_in_the_same_order_under_both_directions`.
#[test]
fn right_to_left_follows_the_mirrored_order() {
    assert_landings(rtl_cases());
}

fn the_list() -> Case {
    common::removal_scenes::cases()
        .into_iter()
        .find(|c| c.name.starts_with("application list"))
        .unwrap()
}

/// **The application's own focus wins** (RFC-119's rule A, as `Inert`'s restore
/// has it): a focus task in the same update, and R-1 does nothing.
///
/// Both orders are covered. In a real runtime (measured under niri, native
/// Wayland: `evidence/probe-app-B.log` in the Unit 1 package) the task's
/// operation runs **after `view` and before the first `RedrawRequested`**, so
/// the first order is the real one, and no frame is drawn between the
/// tracker's choice and the application's. The second is kept because nothing
/// in iced promises it.
#[test]
fn the_applications_own_focus_wins_in_either_order() {
    for task_first in [true, false] {
        let case = the_list();
        let view = |ids: &[u8]| case.view(ids, false);
        let mut rig = Rig::new(view(case.ids));
        for _ in 0..2 {
            rig.tab(false); // delete 1
        }
        rig.enter();
        let left = without(case.ids, 1);
        let mut rig = rig.rebuilt_quiet(view(&left));
        if task_first {
            rig.focus_at(0);
            rig.redraw();
        } else {
            rig.redraw();
            rig.focus_at(0);
        }
        assert_eq!(
            rig.focused(),
            vec![0],
            "task first = {task_first}: only the application's choice has focus"
        );
    }
}

/// **The application's focus wins even when nothing runs an operation**: a click
/// into a text input between the press and the redraw focuses it by event, and
/// the tracker must not take focus from it.
///
/// (An operation, a focus task, always finds the removal already settled, since
/// the tracker resolves a pending removal before any operation runs, so the
/// application's operation is the last word and the test above passes either
/// way. This is the path that needs the check itself.)
#[test]
fn a_click_into_a_text_input_wins_too() {
    let view = |ids: &[u8]| {
        common::removal_scenes::page(
            common::removal_scenes::list_and_a_text_input(ids),
            snora::LayoutDirection::Ltr,
        )
    };
    let ids: &[u8] = &[0, 1, 2];
    let mut rig = Rig::new(view(ids));
    for _ in 0..2 {
        rig.tab(false); // delete 1
    }
    rig.enter();
    let left = without(ids, 1);
    let mut rig = rig.rebuilt_quiet(view(&left));
    // The text input is the last focus target, below the two rows. Where it is
    // is read from **another** interface: asking this one would run an
    // operation, and an operation settles the pending removal first.
    let input = Rig::new(view(&left))
        .targets()
        .last()
        .unwrap()
        .bounds
        .center();
    rig.click_at(input);
    rig.redraw();
    let targets = rig.targets();
    let last = targets.len() - 1;
    assert_eq!(
        rig.focused(),
        vec![last],
        "only the text input the application's user clicked has focus"
    );
}

/// A press that removes nothing: the control is still there, so focus stays on
/// it. The tracker took focus off everything to make room for the application's
/// choice, and gives it back.
#[test]
fn a_press_that_removes_nothing_keeps_focus() {
    let case = the_list();
    let view = |ids: &[u8]| case.view(ids, false);
    let mut rig = Rig::new(view(case.ids));
    for _ in 0..2 {
        rig.tab(false);
    }
    rig.enter();
    // The application rebuilt with the same rows: nothing was removed.
    let mut rig = rig.rebuilt(view(case.ids));
    let landing = read(&mut rig, case.ids, &view);
    assert_eq!(landing, Landing::on("delete 1"));
}

/// **The group boundary, the root crumb.** Its group is the bar, which stays
/// and holds no control now, so nothing is focused: never the footer beyond it.
#[test]
fn the_root_crumb_leaves_nothing_focused_and_not_the_footer() {
    let case = common::removal_scenes::cases()
        .into_iter()
        .find(|c| c.name.starts_with("ancestor"))
        .unwrap();
    let got = press_and_rebuild(&case, 0, false);
    assert_eq!(got, Landing::nowhere(), "focus went to {got:?}");
}

/// **The group boundary, the last toast.** The stack is its own layer and group:
/// with no toast left, nothing is focused, and never the page beneath.
#[test]
fn the_last_toast_leaves_nothing_focused_and_not_the_page() {
    let view = |ids: &[u8]| toasts(ids);
    let mut rig = Rig::new(view(&[1]));
    rig.tab(false); // the page's button
    rig.tab(false); // the toast's ×
    rig.enter();
    assert_eq!(rig.messages, vec![msg("toast 1")], "premise: it was the ×");
    let mut rig = rig.rebuilt(view(&[]));
    assert_eq!(rig.focused(), Vec::<usize>::new(), "the page took focus");
}

/// **A removal of more than the pressed control, undeclared:** a row with Edit
/// and Delete goes whole when Delete is pressed. snora cannot tell what went,
/// so nothing is focused, and never a control inherited by position.
#[test]
fn an_undeclared_removal_of_two_controls_leaves_nothing_focused() {
    let view = |ids: &[u8]| {
        common::removal_scenes::page(
            list_of_rows_with_two_controls(ids),
            snora::LayoutDirection::Ltr,
        )
    };
    let ids: &[u8] = &[0, 1, 2];
    let tab_order = names(view, ids);
    let at = tab_order.iter().position(|n| n == "delete 0").unwrap();
    let mut rig = Rig::new(view(ids));
    for _ in 0..=at {
        rig.tab(false);
    }
    rig.enter();
    let left = without(ids, 0);
    let mut rig = rig.rebuilt(view(&left));
    assert_eq!(read(&mut rig, &left, &view), Landing::nowhere());
}

/// **A dialog is a layer of its own.** Removing a chip in a dialog hands focus to
/// a control in the dialog, and with none left, nothing: never the page.
#[test]
fn a_removal_in_a_dialog_stays_in_the_dialog() {
    let view = |ids: &[u8]| dialog_with_chips(ids);
    // Two chips: pressing the last one's × lands on the previous one's ×.
    let ids: &[u8] = &[0, 1];
    let order = names(view, ids);
    assert_eq!(
        order,
        ["toggle 0", "remove 0", "toggle 1", "remove 1"],
        "premise: the dialog's controls are what Tab reaches"
    );
    let mut rig = Rig::new(view(ids));
    for _ in 0..4 {
        rig.tab(false);
    }
    rig.enter();
    let left = without(ids, 1);
    let mut rig = rig.rebuilt(view(&left));
    assert_eq!(read(&mut rig, &left, &view), Landing::on("remove 0"));

    // One chip: its × is the last control. Nothing is left in the dialog.
    let ids: &[u8] = &[0];
    let mut rig = Rig::new(view(ids));
    for _ in 0..2 {
        rig.tab(false);
    }
    rig.enter();
    let mut rig = rig.rebuilt(view(&[]));
    assert_eq!(read(&mut rig, &[], &view), Landing::nowhere());
}

/// **Toasts are known by id** (RFC-120 D-2). A toast that expires or is closed
/// somewhere else leaves focus on the toast's × where it was, whatever moves
/// into the vacated place. (Unit 0, case 1b: toast 3 expiring moved focus from
/// toast 2's × to toast 1's, and one more Enter closed a toast nobody was
/// reading.)
#[test]
fn a_toast_that_goes_elsewhere_leaves_focus_on_its_toast() {
    for focus in [1u8, 2, 3] {
        for gone in [1u8, 2, 3] {
            if focus == gone {
                continue;
            }
            let view = |ids: &[u8]| toasts(ids);
            let all: &[u8] = &[1, 2, 3];
            let at = names(view, all)
                .iter()
                .position(|n| *n == format!("toast {focus}"))
                .unwrap();
            let mut rig = Rig::new(view(all));
            for _ in 0..=at {
                rig.tab(false);
            }
            // The next redraw is what the runtime sends before showing the ring.
            rig.redraw();
            let left = without(all, gone);
            let mut rig = rig.rebuilt(view(&left));
            assert_eq!(
                read(&mut rig, &left, &view),
                Landing::on(&format!("toast {focus}")),
                "focus was on toast {focus} and toast {gone} went"
            );
        }
    }
}

// ---- the sources of the hold, as the engine wires them (RFC-120 R-3) --------------

use iced::widget::container;
use snora::design::button;
use snora::{AppLayout, Toast, ToastAttention, ToastIntent};

#[derive(Debug, Clone, PartialEq)]
enum Wired {
    Attention(u64, ToastAttention),
    Closed(u64),
}

fn wired_view() -> iced::Element<'static, Wired> {
    let tokens: &'static snora::design::Tokens =
        Box::leak(Box::new(snora::design::Tokens::light()));
    let body: iced::Element<'static, Wired> =
        container(button::ghost(tokens, "Page", Wired::Closed(0))).into();
    let toast = Toast::new(7, ToastIntent::Info, "Saved", "All good.", Wired::Closed(7));
    let layout = AppLayout::new(body)
        .toasts(vec![toast])
        .on_toast_attention(Wired::Attention);
    snora::render(layout)
}

/// Keyboard focus on a toast's × is reported: gained on Tab, lost on Tab away.
#[test]
fn focus_on_a_toasts_close_control_is_reported() {
    let mut rig = Rig::new(wired_view());
    rig.tab(false); // the page's button
    rig.redraw();
    assert!(
        !rig.messages
            .contains(&Wired::Attention(7, ToastAttention::FocusGained)),
        "premise: focus is on the page, not the toast"
    );
    rig.tab(false); // the toast's ×
    rig.redraw();
    assert!(
        rig.messages
            .contains(&Wired::Attention(7, ToastAttention::FocusGained)),
        "focus arrived on the toast's ×: {:?}",
        rig.messages
    );
    rig.messages.clear();
    rig.tab(true); // back to the page's button
    rig.redraw();
    assert_eq!(
        rig.messages,
        vec![Wired::Attention(7, ToastAttention::FocusLost)],
        "focus left the toast's ×"
    );
}

/// **One report per crossing.** The pointer's crossings go to `on_toast_attention`,
/// once each way, so a toast is held exactly once and released exactly once.
/// (Until 0.59 this was `with_both_callbacks_set_a_crossing_reports_once`, beside the
/// deprecated pointer-only callback; the crossing is the same, with one callback.)
#[test]
fn a_pointer_crossing_reports_once() {
    let mut rig = Rig::new(wired_view());
    // A stack just built releases what it cannot know was held (0.69), before anyone touches the toast.
    assert_eq!(
        std::mem::take(&mut rig.messages),
        vec![
            Wired::Attention(7, ToastAttention::FocusLost),
            Wired::Attention(7, ToastAttention::PointerLeft),
        ]
    );
    // Onto the toast's × (it is the last focus target; its box is on the toast).
    let on = rig.targets().last().unwrap().bounds.center();
    rig.point_at(Some(on));
    assert_eq!(
        rig.messages,
        vec![Wired::Attention(7, ToastAttention::PointerEntered)],
        "one report per crossing"
    );
    rig.messages.clear();
    rig.point_at(None);
    assert_eq!(
        rig.messages,
        vec![Wired::Attention(7, ToastAttention::PointerLeft)]
    );
}

// ---- RFC-130: only a press can remove a control ---------------------------------------------

/// **A plain Enter that removes a control is observed; a `Ctrl+Enter` is not a press.** Three
/// `snora::control`s through the engine, the last one focused:
/// - plain Enter publishes its message, and when the application then removes it focus goes to the
///   previous one (RFC-120's rule: the removal was observed);
/// - `Ctrl+Enter` publishes nothing and is not captured, so nothing was observed: when the same
///   control is removed anyway (the application's own reason) focus goes where iced's positional
///   state leaves it, nowhere.
///
/// The pair is the contrast: the same removal, with and without the observation. (The removal
/// observer reads the same predicate the control does, `press::is_press`, so the two cannot drift;
/// `snora-interaction`'s `the_control_and_the_removal_observer_share_the_predicate` pins that.)
#[test]
fn a_plain_enter_that_removes_a_control_is_observed_and_a_chord_is_not() {
    use iced::keyboard::key::Named;
    use iced::keyboard::{Key, Modifiers};
    use iced::widget::text;
    use iced_runtime::core::event::Status;

    #[derive(Debug, Clone, PartialEq)]
    struct M(&'static str);
    let view = |labels: &[&'static str]| -> iced::Element<'static, M> {
        let mut c = iced::widget::column![].spacing(8);
        for l in labels {
            c = c.push(snora::control(text(*l)).on_press(M(l)));
        }
        snora::render(AppLayout::new(
            iced::widget::container(c).padding(30).into(),
        ))
    };
    let all = ["one", "two", "three"];
    let left = ["one", "two"];

    let run = |mods: Modifiers| {
        let mut rig = Rig::new(view(&all));
        for _ in 0..3 {
            rig.tab(false);
        }
        assert_eq!(rig.focused(), vec![2], "the premise: 'three' has focus");
        let status = rig.press(Key::Named(Named::Enter), mods);
        let published = rig.messages.clone();
        let mut rig = rig.rebuilt(view(&left));
        rig.redraw();
        (status, published, rig.focused())
    };

    let (status, published, focus) = run(Modifiers::empty());
    assert_eq!(status, Status::Captured);
    assert_eq!(published, vec![M("three")], "plain Enter presses");
    assert_eq!(
        focus,
        vec![1],
        "plain Enter: the removal was observed, focus to 'two'"
    );

    let (status, published, focus) = run(Modifiers::CTRL);
    assert_eq!(
        status,
        Status::Ignored,
        "Ctrl+Enter is left for the application"
    );
    assert!(published.is_empty(), "Ctrl+Enter pressed: {published:?}");
    assert!(
        focus.is_empty(),
        "Ctrl+Enter triggered an observation: focus went to {focus:?}"
    );
}

/// **A change earlier in the page never hands focus to a stranger** (RFC-137 review, B-1, found in the
/// removal path). iced keeps a control's state by its place in the **tree**; when a press also changes
/// the number of controls before the removed one (a toolbar that grows), the focus its state carries can
/// land on a control that was never pressed, at a different Tab index, and one more Enter presses it.
/// The tracker recognises the inherited focus by a flag the press leaves on that state, not by its Tab
/// index, so what it finds is its own to move.
///
/// Where focus goes then is the neighbour **or nothing**, never anything else: nothing is what RFC-120
/// answers when it cannot tell, and some rows land there because the group's number is taken by
/// traversal order, which an earlier control shifts (a stated limit, L-7). **The last row is a press
/// that adds exactly as many controls before as it removes** (RFC-137 review, R-1): the count is
/// unchanged, and the same-count rule goes back to the old place only if the pressed control's own
/// state, found by its flag, is still there. It is not, so nothing is focused, never `above`.
#[test]
fn a_change_earlier_in_the_page_never_hands_focus_to_a_stranger_in_a_removal_either() {
    use common::disclosure_scenes::pressed;
    use iced::widget::{column, row, text};
    const TOOL2: u8 = 50;
    const ABOVE: u8 = 100;

    let plain = |name: &str| -> iced::Element<'static, common::removal_scenes::Msg> {
        snora::control(text(name.to_owned()))
            .on_press(msg(name))
            .into()
    };
    let view = |items: &[u8]| {
        let t = common::removal_scenes::tokens();
        let mut tools = row![plain("tool 1")].spacing(8);
        if items.contains(&TOOL2) {
            tools = tools.push(plain("tool 2"));
        }
        let mut chips = row![].spacing(8);
        for i in items.iter().filter(|i| **i < 10) {
            chips = chips.push(snora::design::chip::removable(
                t,
                format!("chip {i}"),
                false,
                msg(format!("toggle {i}")),
                msg(format!("remove {i}")),
                snora::LayoutDirection::Ltr,
            ));
        }
        let mut col = column![tools].spacing(16);
        if items.contains(&ABOVE) {
            col = col.push(plain("above"));
        }
        common::removal_scenes::page(col.push(chips).into(), snora::LayoutDirection::Ltr)
    };
    let mut off = Vec::new();
    for (what, before, press, after, neighbour) in [
        (
            "an earlier row grows",
            &[0u8, 1, 2][..],
            "remove 0",
            &[TOOL2, 1, 2][..],
            "toggle 1",
        ),
        (
            "an earlier row grows, middle chip",
            &[0, 1, 2][..],
            "remove 1",
            &[TOOL2, 0, 2][..],
            "toggle 2",
        ),
        (
            "a control is inserted earlier",
            &[0, 1, 2][..],
            "remove 0",
            &[ABOVE, 1, 2][..],
            "toggle 1",
        ),
        (
            "an earlier row shrinks",
            &[TOOL2, 0, 1, 2][..],
            "remove 0",
            &[1, 2][..],
            "toggle 1",
        ),
        (
            "the count is unchanged: two go, two are added before",
            &[0, 1, 2][..],
            "remove 0",
            &[TOOL2, ABOVE, 1, 2][..],
            "toggle 1",
        ),
    ] {
        let rig = pressed(&view, before, press);
        let mut rig = rig.rebuilt(view(after));
        let got = read(&mut rig, after, &view);
        if got != Landing::on(neighbour) && got != Landing::nowhere() {
            off.push(format!(
                "{what}: pressing {press}: expected {neighbour:?} or nothing, got {got:?}"
            ));
        }
    }
    assert!(
        off.is_empty(),
        "{} row(s) off:\n  {}",
        off.len(),
        off.join("\n  ")
    );
}

/// **A control replaced by one of the same kind in the same place keeps the focus** (RFC-137 review,
/// R-1, stated): Play becomes Pause, the count is unchanged, and the pressed control's own state is
/// still at that place in Tab order, so the same-count rule gives focus to the replacement. That is
/// what a toggle-shaped control is expected to do, and no rule without an identity could do otherwise.
#[test]
fn a_control_replaced_by_one_of_its_kind_in_its_place_keeps_focus() {
    use common::removal::Rig;
    use iced::widget::text;
    let view = |playing: bool| -> iced::Element<'static, common::removal_scenes::Msg> {
        let plain = |name: &str| -> iced::Element<'static, common::removal_scenes::Msg> {
            snora::control(text(name.to_owned()))
                .on_press(msg(name))
                .into()
        };
        let toggle = plain(if playing { "Pause" } else { "Play" });
        common::removal_scenes::page(
            iced::widget::column![plain("Previous"), toggle, plain("Next")].into(),
            snora::LayoutDirection::Ltr,
        )
    };
    let mut rig = Rig::new(view(false));
    for _ in 0..2 {
        rig.tab(false); // Previous, then Play
    }
    assert_eq!(rig.focused(), vec![1]);
    rig.enter();
    let mut rig = rig.rebuilt(view(true));
    assert_eq!(rig.focused(), vec![1], "Pause, where Play was");
}

// ---- 0.68 tranche 2, commit H: the rest of where focus goes, and the toasts' clock ------------------------------------

/// Tab to the control that publishes `removal`, press it from the keyboard, rebuild with `left`, and read where focus is (three
/// ways: the flags, a ring from pixels, one more Enter).
fn landing_after(
    view: &dyn Fn(&[u8]) -> iced::Element<'static, common::removal_scenes::Msg>,
    ids: &[u8],
    removal: &str,
    left: &[u8],
) -> Landing {
    let order = names(view, ids);
    let at = order
        .iter()
        .position(|n| n == removal)
        .unwrap_or_else(|| panic!("no control publishes {removal:?} in {order:?}"));
    let mut rig = Rig::new(view(ids));
    for _ in 0..=at {
        rig.tab(false);
    }
    assert_eq!(rig.focused().len(), 1, "the premise: {removal:?} has focus");
    rig.enter();
    assert_eq!(
        rig.messages,
        vec![msg(removal)],
        "the premise: Enter pressed it"
    );
    rig.messages.clear();
    let mut rig = rig.rebuilt(view(left));
    read(&mut rig, left, &view)
}

/// **H2 (A-087): an emptied application container falls to the control around it.** `container(column![B, C])` between "A" and "Z":
/// B pressed and removed, the container still there with C in it: focus on C. Then B alone in the container: the container is left with
/// no control and is treated as gone, so focus goes to the control around it: "Z" after it, and with no "Z", "A" before it.
#[test]
fn an_emptied_application_container_falls_to_the_control_around_it() {
    let view = |ids: &[u8]| {
        common::removal_scenes::page(
            common::removal_scenes::emptied_container(ids),
            snora::LayoutDirection::Ltr,
        )
    };
    assert_eq!(
        names(view, &[0, 1, 2, 3]),
        ["a", "remove b", "c", "z"],
        "the premise: Tab order"
    );
    // B goes, C stays in its container.
    assert_eq!(
        landing_after(&view, &[0, 1, 2, 3], "remove b", &[0, 2, 3]),
        Landing::on("c")
    );
    // B is alone in its container, and the container is left with no control: "Z", the next one around it.
    assert_eq!(
        landing_after(&view, &[0, 1, 3], "remove b", &[0, 3]),
        Landing::on("z")
    );
    // And with nothing after it, the one before.
    assert_eq!(
        landing_after(&view, &[0, 1], "remove b", &[0]),
        Landing::on("a")
    );
}

/// **H3 (A-088): a removed non-snora target leaves nothing focused.** An application's `text_input` has focus and is removed in the
/// next rebuild, with a snora control right after it that could inherit its place: nothing is focused afterwards, no ring is drawn, and
/// one more Enter publishes nothing.
#[test]
fn a_removed_non_snora_target_leaves_nothing_focused() {
    let view = |ids: &[u8]| {
        common::removal_scenes::page(
            common::removal_scenes::input_between(ids),
            snora::LayoutDirection::Ltr,
        )
    };
    let mut rig = Rig::new(view(&[0]));
    rig.tab(false); // Top
    rig.tab(false); // the text input
    assert_eq!(
        rig.focused(),
        vec![1],
        "the premise: the text input has focus"
    );
    let mut rig = rig.rebuilt(view(&[]));
    assert_eq!(read(&mut rig, &[], &view), Landing::nowhere());
}

/// **H4 (A-086): a removal in a sheet stays in the sheet.** Two chips in a `Sheet`: the last × pressed lands on the previous chip's ×; one
/// chip: nothing is focused, and never the page's "Open" button beneath.
#[test]
fn a_removal_in_a_sheet_stays_in_the_sheet() {
    let view = |ids: &[u8]| common::removal_scenes::sheet_with_chips(ids);
    let ids: &[u8] = &[0, 1];
    assert_eq!(
        names(view, ids),
        ["toggle 0", "remove 0", "toggle 1", "remove 1"],
        "the premise: the sheet's controls are what Tab reaches"
    );
    assert_eq!(
        landing_after(&view, ids, "remove 1", &[0]),
        Landing::on("remove 0")
    );
    assert_eq!(
        landing_after(&view, &[0], "remove 0", &[]),
        Landing::nowhere()
    );
}

/// **H5 (A1-075): a toast removed from the keyboard hands focus on, at every anchor and in both directions.** The three-toast scene at
/// each of the six `ToastPosition`s, LTR and RTL: Tab order is written out by anchor (top anchors list the newest first, bottom anchors
/// the oldest first), and each × pressed lands on the next toast in that order, or the previous one when it was the last, read three ways.
#[test]
fn a_toast_removed_from_the_keyboard_hands_focus_on_at_every_anchor_and_direction() {
    use snora::{LayoutDirection, ToastPosition};
    let positions = [
        (ToastPosition::TopEnd, true),
        (ToastPosition::TopStart, true),
        (ToastPosition::TopCenter, true),
        (ToastPosition::BottomEnd, false),
        (ToastPosition::BottomStart, false),
        (ToastPosition::BottomCenter, false),
    ];
    let mut failures = Vec::new();
    for (position, top) in positions {
        for direction in [LayoutDirection::Ltr, LayoutDirection::Rtl] {
            let view =
                move |ids: &[u8]| common::removal_scenes::toasts_at(ids, position, direction);
            let all: &[u8] = &[1, 2, 3];
            // Written from the book: the toast nearest the anchor's edge is the newest, and Tab goes through the stack in order.
            let order: [&str; 3] = if top {
                ["toast 3", "toast 2", "toast 1"]
            } else {
                ["toast 1", "toast 2", "toast 3"]
            };
            let tab = names(view, all);
            if tab[1..] != order {
                failures.push(format!("{position:?} {direction:?}: Tab order {tab:?}, expected the page then {order:?}"));
                continue;
            }
            for (k, pressed) in order.iter().enumerate() {
                let id: u8 = pressed[6..].parse().unwrap();
                let want = match (order.get(k + 1), k.checked_sub(1).map(|p| order[p])) {
                    (Some(next), _) => Landing::on(next),
                    (None, Some(previous)) => Landing::on(previous),
                    (None, None) => Landing::nowhere(),
                };
                let got = landing_after(&view, all, pressed, &without(all, id));
                if got != want {
                    failures.push(format!("{position:?} {direction:?}: pressing {pressed}: expected {want:?}, got {got:?}"));
                }
            }
        }
    }
    assert!(
        failures.is_empty(),
        "{} row(s) off:\n  {}",
        failures.len(),
        failures.join("\n  ")
    );
}

// ---- the toasts' clock: `Holds`, as an application wires it ----------------------------------------------------------

use snora::toast::Holds;
use std::time::{Duration, Instant};

/// The toasts of `ids`, toast 2 born an hour ago (so it has expired by any sweep now) and the others now.
fn aged(ids: &[u8], t0: Instant) -> Vec<Toast<common::removal_scenes::Msg>> {
    ids.iter()
        .map(|i| {
            let born = if *i == 2 {
                t0 - Duration::from_secs(3600)
            } else {
                t0
            };
            Toast::new(
                u64::from(*i),
                ToastIntent::Info,
                "Saved",
                "All good.",
                msg(format!("toast {i}")),
            )
            .with_created_at(born)
        })
        .collect()
}

fn page_with(
    toasts: Vec<Toast<common::removal_scenes::Msg>>,
) -> iced::Element<'static, common::removal_scenes::Msg> {
    let body = common::removal_scenes::tokens();
    snora::render(
        AppLayout::new(snora::design::button::ghost(body, "Page", msg("page"))).toasts(toasts),
    )
}

/// The ids that stay after `Holds::sweep` at `now`.
fn swept(ids: &[u8], t0: Instant, now: Instant) -> Vec<u8> {
    let mut toasts = aged(ids, t0);
    Holds::default().sweep(&mut toasts, now);
    toasts.iter().map(|t| u8::try_from(t.id).unwrap()).collect()
}

/// **H6 (A1-077): a toast that goes leaves focus where it was.** Toast 2 has expired and a `Holds::sweep` takes it out, while focus is
/// (a) on the page's control: it stays there, with its ring; and (b) on toast 1's ×: it stays there too, whatever moves into the place.
#[test]
fn a_toast_that_goes_by_the_clock_leaves_focus_where_it_was() {
    let t0 = Instant::now();
    let view = move |ids: &[u8]| page_with(aged(ids, t0));
    let all: &[u8] = &[1, 2];
    let left = swept(all, t0, t0);
    assert_eq!(
        left,
        vec![1],
        "the premise: the sweep takes out toast 2 and only that"
    );
    for focus in ["page", "toast 1"] {
        let at = names(view, all).iter().position(|n| n == focus).unwrap();
        let mut rig = Rig::new(view(all));
        for _ in 0..=at {
            rig.tab(false);
        }
        rig.redraw();
        let mut rig = rig.rebuilt(view(&left));
        assert_eq!(
            read(&mut rig, &left, &view),
            Landing::on(focus),
            "focus was on {focus:?} and toast 2 expired"
        );
    }
}

// ---- H7: the hold, end to end ----------------------------------------------------------------------------------------

fn attended_view(toasts: &[Toast<Wired>]) -> iced::Element<'static, Wired> {
    let tokens: &'static snora::design::Tokens =
        Box::leak(Box::new(snora::design::Tokens::light()));
    let body: iced::Element<'static, Wired> =
        container(button::ghost(tokens, "Page", Wired::Closed(0))).into();
    snora::render(
        AppLayout::new(body)
            .toasts(toasts.to_vec())
            .on_toast_attention(Wired::Attention),
    )
}

/// What an application's `update` does with the messages the rig collected: every attention message goes to `Holds::attend`, at `now`.
fn attend_all(rig: &mut Rig<Wired>, holds: &mut Holds, toasts: &mut [Toast<Wired>], now: Instant) {
    for m in std::mem::take(&mut rig.messages) {
        if let Wired::Attention(id, attention) = m {
            holds.attend(id, attention, toasts, now);
        }
    }
}

/// **H7 (A-026, A1-073): a toast held by the pointer or by focus does not expire, end to end.** `on_toast_attention` wired to
/// `Holds::attend` as `examples/starter` does, driven by real events: the pointer rests on a toast (a real `CursorMoved`), and
/// separately Tab goes to its ×. A sweep an hour on leaves it. When the reader moves away the lifetime **restarts**: still there a
/// second before it ends, gone a second after, counted from the moment they left.
#[test]
fn a_toast_held_by_the_pointer_or_by_focus_does_not_expire_end_to_end() {
    for by in ["the pointer", "focus"] {
        let t0 = Instant::now();
        let hour = Duration::from_secs(3600);
        let mut toasts = vec![
            Toast::new(7, ToastIntent::Info, "Saved", "All good.", Wired::Closed(7))
                .with_created_at(t0),
        ];
        let lifetime = match toasts[0].lifetime {
            snora::ToastLifetime::Transient(d) => d,
            other => panic!("the premise: a toast with a lifetime, got {other:?}"),
        };
        let mut holds = Holds::default();
        let mut rig = Rig::new(attended_view(&toasts));

        // Held.
        if by == "the pointer" {
            let on = rig.targets().last().unwrap().bounds.center();
            rig.point_at(Some(on));
        } else {
            rig.tab(false); // the page
            rig.tab(false); // the toast's ×
            rig.redraw();
        }
        assert!(
            !rig.messages.is_empty(),
            "{by}: the premise: the toast reported attention"
        );
        attend_all(&mut rig, &mut holds, &mut toasts, t0);
        let mut held = toasts.clone();
        holds.sweep(&mut held, t0 + hour);
        assert_eq!(held.len(), 1, "{by}: a held toast expired an hour on");

        // Released: the lifetime restarts from now.
        let left_at = t0 + hour;
        if by == "the pointer" {
            rig.point_at(None);
        } else {
            rig.tab(true);
            rig.redraw();
        }
        attend_all(&mut rig, &mut holds, &mut toasts, left_at);
        let mut before_end = toasts.clone();
        holds
            .clone()
            .sweep(&mut before_end, left_at + lifetime - Duration::from_secs(1));
        assert_eq!(
            before_end.len(),
            1,
            "{by}: the toast went before its restarted lifetime ended"
        );
        let mut after_end = toasts.clone();
        holds.sweep(&mut after_end, left_at + lifetime + Duration::from_secs(1));
        assert!(
            after_end.is_empty(),
            "{by}: the toast outlived its restarted lifetime (a hold that was never released)"
        );
    }
}
