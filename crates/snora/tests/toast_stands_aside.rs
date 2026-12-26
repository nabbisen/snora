//! **The toast stack stands aside from the control the keyboard is on** (RFC-160 R-3, Unit 2).
//!
//! > No control, and no focus ring, is covered by a toast when the reader reaches it by the keyboard.
//!
//! What the stack does, as a reader sees it:
//!
//! 1. it moves down (a stack at the top) or up (a stack at the bottom) **by the least distance that clears the control and its ring**;
//! 2. if no move clears it, **it is laid out again no taller than the larger of the two spaces beside the
//!    control**, and moves: its text scrolls, the toasts that no longer fit wait and come back. **A space is room only if a toast can be
//!    read in it** (the title and two lines of the message with the padding, or the whole toast if that is less); if neither is (a text
//!    editor that fills the page), the stack stands at its own place, no taller than half the window;
//! 3. it moves **at once** with the press that moved focus; while a key is **held** (the repeat) it stays, and moves at the release; a window
//!    that loses focus ends the hold; no timer;
//! 4. **the pointer holds it, in place and in height**, from when it moves on the stack until it leaves or a key is pressed; while a button
//!    is down on the stack nothing moves it.
//!
//! Every reading is taken **after the press's own redraw**: `common::toasts::press_tab` sends **one** key event (`repeat` for a held key),
//! asserts that it was taken (`render` answers Tab, RFC-161), and draws once. A walk of the page's stops asserts that each press moved
//! focus to the next stop and that the page has the stops it should (`PAGE_STOPS`).
//!
//! **The reading is validated first** (`the_reading_sees_a_covered_control`): a stack built without being told what to stand aside from
//! covers a control, and the reading says so.
//!
//! Renderer follows `ICED_TEST_BACKEND` (default tiny-skia); wgpu needs `--test-threads=1`.
#![cfg(all(feature = "widgets", feature = "design"))]
mod common;

use std::time::Duration;

use common::crowded::tokens;
use common::removal::Rig;
use common::shown::seen;
use common::sweep::Msg;
use common::toasts::*;
use iced::Size;
use iced::keyboard::key::Named;
use iced::widget::{column, container};
use iced_runtime::core::window;
use snora::{LayoutDirection, ToastPosition};

const STEPS3: [f32; 3] = [1.0, 1.5, 2.0];
const SIZES: [Size; 2] = [WINDOWS[0], WINDOWS[1]];
const LTR: LayoutDirection = LayoutDirection::Ltr;
/// The stops of the page `rig_under` builds (the architect's: 15, with four rows of buttons).
const PAGE_STOPS: usize = 15;

/// The stops of a page the stack covered, as the reader reaches them one by one: the index in Tab order of each page control that was
/// covered (wholly, partly, or by its ring) after the press that reached it.
fn covered_stops(
    k: u64,
    words: usize,
    p: ToastPosition,
    d: LayoutDirection,
    size: Size,
    step: f32,
) -> (usize, Vec<usize>) {
    let mut r = rig_under(k, words, p, d, size, step);
    // The page's own stops come first in Tab order; the toasts' close controls follow (those of the toasts that are shown), and are not
    // read here: with focus on one the stack is at its own place (`focus_on_a_toasts_own_close_control_puts_the_stack_home`).
    let all = seen(&mut r, size).len();
    let n = PAGE_STOPS;
    assert!(
        (n..=n + k as usize).contains(&all),
        "premise: the page has {n} stops and each toast that is built has one more (its close control): {all} stops with {k} toast(s)"
    );
    let mut bad = Vec::new();
    for i in 0..n {
        press_tab(&mut r, false, false);
        // One press, one stop: the walk visits every stop of the page in turn, not every other one (a Tab pressed twice per step would
        // read stops 1, 3, 5 ... and every cell would look as clear as it does here).
        assert_eq!(
            focus_index(&mut r),
            i,
            "press {i} moved focus to another stop than the next"
        );
        if !clear_of_toasts(&mut r, size, step) {
            bad.push(i);
        }
    }
    (n, bad)
}

fn the_box(r: &mut Rig<Msg>) -> iced::Rectangle {
    first_box(r).expect("a toast is shown")
}

// ---- the reading is validated ---------------------------------------------------------------------------------------------------------

/// A toast stack **not told what to stand aside from** lies over a control of the page, and the reading says so: a control covered by 100 %
/// of itself and by its ring. Without this the cells below could pass because the reading cannot see.
#[test]
fn the_reading_sees_a_covered_control() {
    use iced::widget::stack;
    let size = WINDOWS[0];
    // A page of one control, in the corner a stack is at, under a toast built as the engine builds it but with no `stands_aside_from`.
    let make = |t: common::crowded::T, _d: LayoutDirection| -> common::crowded::El {
        let t = t.unwrap();
        let page: common::crowded::El =
            column![snora::design::button::primary(t, "Under", Msg::Go)]
                .padding(24)
                .into();
        let toast = container(iced::widget::text("A toast that covers it"))
            .id(iced_runtime::core::widget::Id::new("snora-toast-0"))
            .width(300)
            .height(120)
            .padding(12);
        let stacked: common::crowded::El =
            snora_interaction::ToastStack::new(vec![(0, toast.into())], true, 8.0).into();
        let layer = container(stacked).padding(20);
        // As an application wraps a window that is not `render` (RFC-161): something has to answer the key.
        common::removal::answered(stack![page, layer].into())
    };
    let mut r = common::crowded::rig_for(&make, false, 1.0, LTR, size);
    press_tab(&mut r, false, false);
    let (area, ring) = covered(&mut r, size, 1.0).expect("a page control has focus");
    assert!(
        area > 0.9 && ring,
        "the reading sees nothing of a control under a toast: {area}, {ring}"
    );
}

// ---- 1, 2: the 288 cells --------------------------------------------------------------------------------------------------------------

/// **Unit 0's 288 cells** (words {12, 60} × toasts {1, 3} × windows {800 × 600, 480 × 640} × text {100, 150, 200 %} × both directions ×
/// the six positions): Tab through the page, and after each press none of its controls, and none of their rings, is under a toast.
#[test]
fn no_control_or_ring_is_covered_by_the_stack_in_any_of_288_cells() {
    let (mut cells, mut stops, mut bad) = (0, 0, Vec::new());
    for words in [12usize, 60] {
        for k in [1u64, 3] {
            for size in SIZES {
                for step in STEPS3 {
                    for d in common::toasts::DIRS {
                        for p in POSITIONS {
                            let (n, covered) = covered_stops(k, words, p, d, size, step);
                            cells += 1;
                            stops += n;
                            if !covered.is_empty() {
                                bad.push(format!(
                                    "words {words}, {k} toast(s), {}x{}, {}%, {d:?}, {p:?}: stops {covered:?} of {n}",
                                    size.width,
                                    size.height,
                                    step * 100.0
                                ));
                            }
                        }
                    }
                }
            }
        }
    }
    assert_eq!(cells, 288, "premise: the cells of Unit 0");
    assert_eq!(
        stops,
        288 * PAGE_STOPS,
        "premise: every stop of the page was visited, in every cell"
    );
    assert!(
        bad.is_empty(),
        "{} of {cells} cells have a control under a toast:\n{}",
        bad.len(),
        bad.join("\n")
    );
}

/// The stack **does move** in those cells: without this the test above would pass for a page the stack never reaches. In the cells where the
/// stack at home covers a control, it is somewhere else when that control has focus.
#[test]
fn the_stack_moves_for_the_controls_it_would_cover() {
    let size = WINDOWS[0];
    let mut r = rig_under(1, 60, ToastPosition::TopEnd, LTR, size, 1.0);
    let home = the_box(&mut r);
    let n = seen(&mut r, size).len();
    let mut moved = 0;
    for _ in 0..n {
        press_tab(&mut r, false, false);
        if !same(the_box(&mut r), home) {
            moved += 1;
        }
    }
    assert!(
        moved >= 2,
        "the stack moved on {moved} of {n} stops: the page has controls under it at home"
    );
}

// ---- the pointer ---------------------------------------------------------------------------------------------------------------------

/// **A pointer at rest on the stack does not keep it over a control:** a key is pressed, and the pointer's hold is over. The pointer rests
/// on the stack at home, and Tab goes to every control of the page.
#[test]
fn a_pointer_at_rest_on_the_stack_does_not_keep_it_over_the_controls_tab_goes_to() {
    for (size, step) in [(WINDOWS[0], 1.0f32), (WINDOWS[1], 1.5)] {
        for p in [ToastPosition::TopEnd, ToastPosition::BottomStart] {
            let mut r = rig_under(1, 60, p, LTR, size, step);
            let n = seen(&mut r, size).len();
            let on = the_box(&mut r).center();
            r.point_at(Some(on));
            r.redraw();
            for i in 0..n {
                press_tab(&mut r, false, false);
                assert!(
                    clear_of_toasts(&mut r, size, step),
                    "{}x{}, {p:?}: stop {i} is under the stack that the pointer rests on",
                    size.width,
                    size.height
                );
            }
        }
    }
}

/// **The pointer moved on the stack holds it, in place:** the application moves focus (a focus task, no key), and the stack stays where it
/// was. When the pointer leaves, it moves.
#[test]
fn a_pointer_that_moved_on_the_stack_holds_its_place_while_the_application_moves_focus() {
    let size = WINDOWS[0];
    let mut r = rig_under(1, 60, ToastPosition::TopEnd, LTR, size, 1.0);
    let n = seen(&mut r, size).len();
    let home = the_box(&mut r);
    // The last page stop the stack would be moved for, found by a reader with no pointer.
    let mut free = rig_under(1, 60, ToastPosition::TopEnd, LTR, size, 1.0);
    let mut stop = None;
    for i in 0..n {
        press_tab(&mut free, false, false);
        if !same(the_box(&mut free), home) {
            stop = Some(i);
        }
    }
    let stop = stop.expect("premise: some stop moves the stack");
    r.point_at(Some(home.center()));
    r.redraw();
    r.focus_at(stop);
    r.redraw();
    r.redraw();
    assert!(
        same(the_box(&mut r), home),
        "the stack moved from {home:?} to {:?} under a pointer that moved on it",
        the_box(&mut r)
    );
    r.point_at(None);
    r.redraw();
    assert!(
        !same(the_box(&mut r), home),
        "the pointer left and the stack stayed over the control"
    );
    assert!(clear_of_toasts(&mut r, size, 1.0));
}

/// **A pointer that has not moved holds nothing,** though it rests on the stack: the stack arrived under it, or the page moved under it. The
/// application moves focus (no key), and the stack stands aside from the control.
#[test]
fn a_pointer_that_has_not_moved_does_not_hold_the_stack_while_the_application_moves_focus() {
    let size = WINDOWS[0];
    let mut r = rig_under(1, 60, ToastPosition::TopEnd, LTR, size, 1.0);
    let n = seen(&mut r, size).len();
    let home = the_box(&mut r);
    let mut free = rig_under(1, 60, ToastPosition::TopEnd, LTR, size, 1.0);
    let mut stop = None;
    for i in 0..n {
        press_tab(&mut free, false, false);
        if !same(the_box(&mut free), home) {
            stop = Some(i);
        }
    }
    let stop = stop.expect("premise: some stop moves the stack");
    // The cursor is on the stack, and no motion event has told the stack so.
    r.set_cursor(home.center());
    r.redraw();
    r.focus_at(stop);
    r.redraw();
    r.redraw();
    assert!(
        !same(the_box(&mut r), home),
        "a pointer that never moved on the stack held it over the control"
    );
    assert!(clear_of_toasts(&mut r, size, 1.0));
}

/// **A toast that arrives over the control the keyboard is on moves aside, though the pointer rests there.** The pointer rests on the
/// control (it moved there before the toasts came); it is not on the stack, so it holds nothing.
#[test]
fn a_toast_that_arrives_over_the_focused_control_stands_aside_though_the_pointer_rests_there() {
    let size = WINDOWS[0];
    let (words, step, p) = (12usize, 1.0f32, ToastPosition::TopEnd);
    // A page control that three toasts cover and one does not, at home.
    let mut probe1 = rig_under(1, words, p, LTR, size, step);
    let mut probe3 = rig_under(3, words, p, LTR, size, step);
    let one = boxes(&mut probe1);
    let three = boxes(&mut probe3);
    let n = seen(&mut probe3, size).len();
    let hits =
        |b: &[iced::Rectangle], r: iced::Rectangle| b.iter().any(|b| b.intersection(&r).is_some());
    let stops = seen(&mut probe3, size);
    let pick = (0..n.saturating_sub(3))
        .find(|i| {
            let r = stops[*i].shown.unwrap_or_default();
            hits(&three, r) && !hits(&one, r)
        })
        .expect("premise: a control that three toasts cover and one does not");
    let mut r = rig_under(1, words, p, LTR, size, step);
    for _ in 0..=pick {
        press_tab(&mut r, false, false);
    }
    let spot = seen(&mut r, size)[pick].shown.unwrap().center();
    r.point_at(Some(spot));
    r.redraw();
    let mut r = r.rebuilt(page_under(Some(tokens(step)), LTR, 3, words, p, 4, None));
    r.redraw();
    assert!(
        clear_of_toasts(&mut r, size, step),
        "two toasts arrived over the control, and the stack stayed over it"
    );
}

/// **A press on the close control is a press on it, though a key is pressed before the release.** The button goes down on ×; a key moves
/// focus to a control the stack would move for; while the button is down nothing moves the stack, so the release lands on ×, and nothing
/// else is pressed.
#[test]
fn a_press_on_the_close_control_lands_though_a_key_is_pressed_before_the_release() {
    let size = WINDOWS[0];
    let p = ToastPosition::TopEnd;
    let mut free = rig_under(1, 60, p, LTR, size, 1.0);
    let home = the_box(&mut free);
    let n = seen(&mut free, size).len();
    let mut stop = None;
    for i in 0..n {
        press_tab(&mut free, false, false);
        if !same(the_box(&mut free), home) {
            stop = Some(i);
            break;
        }
    }
    let stop = stop.expect("premise: some stop moves the stack");
    let mut r = rig_under(1, 60, p, LTR, size, 1.0);
    for _ in 0..stop {
        press_tab(&mut r, false, false);
    }
    let before = the_box(&mut r);
    let close = seen(&mut r, size)
        .last()
        .and_then(|c| c.shown)
        .expect("the last stop is the toast's close control")
        .center();
    r.point_at(Some(close));
    r.left_button(true);
    press_tab(&mut r, false, false);
    r.redraw();
    assert!(
        same(the_box(&mut r), before),
        "the stack moved under a button that is down on it"
    );
    r.left_button(false);
    assert_eq!(
        r.messages.len(),
        1,
        "the release should press the close control, and only it: {} messages",
        r.messages.len()
    );
}

// ---- the key held -----------------------------------------------------------------------------------------------------------------

/// Tab held down through the page's controls: the first press, then the repeats, up to the page's last control (the toast's own close
/// control is the last stop after it, and puts the stack home, which is not what is read here). `note` is called after each press.
fn hold_tab(r: &mut Rig<Msg>, size: Size, note: &mut dyn FnMut(&mut Rig<Msg>)) {
    let n = seen(r, size).len();
    press_tab(r, false, false);
    note(r);
    for _ in 2..n {
        press_tab(r, false, true);
        note(r);
    }
}

/// **Tab held down through the page: the stack moves at the press and at the release, and in between it stays.** At most twice, and at the
/// end the control is clear. (A reader who presses once at each stop moves it seven times in this page.)
#[test]
fn tab_held_down_moves_the_stack_at_the_press_and_at_the_release_and_no_more() {
    let size = WINDOWS[0];
    let p = ToastPosition::TopEnd;
    let free_moves = {
        let mut f = rig_under(1, 60, p, LTR, size, 1.0);
        let n = seen(&mut f, size).len();
        let mut last = the_box(&mut f);
        let mut count = 0;
        for _ in 1..n {
            press_tab(&mut f, false, false);
            key_up(&mut f, Named::Tab);
            if !same(the_box(&mut f), last) {
                count += 1;
                last = the_box(&mut f);
            }
        }
        count
    };
    assert!(
        free_moves > 4,
        "premise: {free_moves} moves with one press per stop"
    );
    let mut r = rig_under(1, 60, p, LTR, size, 1.0);
    let mut last = the_box(&mut r);
    let mut count = 0;
    hold_tab(&mut r, size, &mut |r| {
        let now = the_box(r);
        if !same(now, last) {
            count += 1;
            last = now;
        }
    });
    key_up(&mut r, Named::Tab);
    if !same(the_box(&mut r), last) {
        count += 1;
    }
    assert!(
        count <= 2,
        "the stack moved {count} times for one held key (at most 2)"
    );
    assert!(
        clear_of_toasts(&mut r, size, 1.0),
        "the control Tab stopped on is under the stack after the release"
    );
}

/// **A window that loses focus with a key held does not leave the stack waiting for a release it will not get.**
#[test]
fn a_window_that_loses_focus_with_a_key_held_does_not_leave_the_stack_waiting() {
    let size = WINDOWS[0];
    let p = ToastPosition::TopEnd;
    // With the release: where the stack ends up, and that it had stayed for the hold.
    let mut a = rig_under(1, 60, p, LTR, size, 1.0);
    hold_tab(&mut a, size, &mut |_| {});
    let held = the_box(&mut a);
    key_up(&mut a, Named::Tab);
    let released = the_box(&mut a);
    assert!(
        !same(held, released),
        "premise: the release moves the stack"
    );
    // With the window losing focus instead: the same place.
    let mut b = rig_under(1, 60, p, LTR, size, 1.0);
    hold_tab(&mut b, size, &mut |_| {});
    assert!(same(the_box(&mut b), held), "premise: the same hold");
    b.asked(iced::Event::Window(window::Event::Unfocused));
    b.redraw();
    assert!(
        same(the_box(&mut b), released),
        "the window lost focus and the stack is still where the held key left it: {:?}",
        the_box(&mut b)
    );
    assert!(clear_of_toasts(&mut b, size, 1.0));
}

// ---- the stack comes home / does not chase -------------------------------------------------------------------------------------------

/// **The view built again does not send the stack home.** The application's `view` runs after each message: the stack's own state is kept,
/// and the place with it. A stack standing aside from a control still does after a rebuild, in the redraw that follows it.
#[test]
fn a_rebuilt_view_does_not_send_the_stack_back_over_the_control() {
    let size = WINDOWS[0];
    let mut r = rig_under(1, 60, ToastPosition::TopEnd, LTR, size, 1.0);
    let home = the_box(&mut r);
    let n = seen(&mut r, size).len();
    let mut at = None;
    for i in 0..n {
        press_tab(&mut r, false, false);
        if !same(the_box(&mut r), home) {
            at = Some(i);
            break;
        }
    }
    at.expect("premise: some stop moves the stack");
    let aside = the_box(&mut r);
    let mut r = r.rebuilt_quiet(page_under(
        Some(tokens(1.0)),
        LTR,
        1,
        60,
        ToastPosition::TopEnd,
        4,
        None,
    ));
    // The layout the rebuild makes, before any redraw has told the stack where focus is.
    assert!(
        same(the_box(&mut r), aside),
        "the rebuilt view laid the stack out at {:?}, not at {aside:?}",
        the_box(&mut r)
    );
    r.redraw();
    assert!(same(the_box(&mut r), aside));
    assert!(clear_of_toasts(&mut r, size, 1.0));
}

/// **Focus on a toast's own close control puts the stack back.** There is nothing for it to stand aside from.
#[test]
fn focus_on_a_toasts_own_close_control_puts_the_stack_home() {
    let size = WINDOWS[0];
    let mut r = rig_under(1, 60, ToastPosition::TopEnd, LTR, size, 1.0);
    let home = the_box(&mut r);
    let n = seen(&mut r, size).len();
    let mut moved = false;
    for _ in 0..n {
        press_tab(&mut r, false, false);
        moved |= !same(the_box(&mut r), home);
    }
    assert!(moved, "premise: the stack stood aside on the way");
    assert!(
        focused_id(&mut r).is_some_and(|id| id.contains("-close")),
        "premise: the last stop is the close control"
    );
    assert!(
        same(the_box(&mut r), home),
        "the stack is not home with focus on its own ×"
    );
}

/// **Scrolling a page whose controls move does not make the stack chase them:** the stack's place after the press's redraw is its place after
/// two more (a stack that follows a control that scrolls into view would be somewhere else each time).
#[test]
fn a_page_that_scrolls_to_the_focused_control_does_not_make_the_stack_chase_it() {
    let size = WINDOWS[0];
    let mut r = common::crowded::rig_for(
        &|t, d| page_under(t, d, 1, 60, ToastPosition::TopEnd, 30, None),
        false,
        1.0,
        LTR,
        size,
    );
    let n = seen(&mut r, size).len();
    assert!(n > 50, "premise: {n} stops");
    let mut chased = 0;
    let mut covered_stops = 0;
    for i in 0..n {
        press_tab(&mut r, false, false);
        let first = the_box(&mut r);
        r.redraw();
        r.redraw();
        if !same(first, the_box(&mut r)) {
            chased += 1;
        }
        if !clear_of_toasts(&mut r, size, 1.0) {
            covered_stops += 1;
            let _ = i;
        }
    }
    assert_eq!(
        chased, 0,
        "the stack moved after the press's redraw on {chased} of {n} stops"
    );
    assert_eq!(
        covered_stops, 0,
        "{covered_stops} of {n} stops are under the stack"
    );
}

/// **An application that moves focus with a task (`focus(id)`) is stood aside from too.**
#[test]
fn focus_moved_by_the_application_is_stood_aside_from() {
    let size = WINDOWS[0];
    let mut r = rig_under(1, 60, ToastPosition::TopEnd, LTR, size, 1.0);
    let n = seen(&mut r, size).len();
    for at in 0..n.saturating_sub(1) {
        r.focus_at(at);
        r.redraw();
        assert!(
            clear_of_toasts(&mut r, size, 1.0),
            "control {at} was given focus by the application and is under the stack"
        );
    }
}

/// **A dialog is stood aside from too** (480 x 640, a dialog of six buttons over the page): Tab through the dialog, then the toasts.
#[test]
fn the_controls_of_a_dialog_are_stood_aside_from() {
    let size = WINDOWS[1];
    for p in POSITIONS {
        let make = move |t: common::crowded::T, d: LayoutDirection| {
            let tk = t.unwrap();
            let dialog: common::crowded::El = column((0..6).map(|i| {
                snora::design::button::primary(tk, format!("Dialog button {i}"), Msg::Go).into()
            }))
            .spacing(8)
            .into();
            page_under(t, d, 1, 60, p, 4, Some(dialog))
        };
        let mut r = common::crowded::rig_for(&make, false, 1.0, LTR, size);
        let n = seen(&mut r, size).len();
        assert!(n >= 7, "premise: {n} stops");
        for i in 0..n {
            press_tab(&mut r, false, false);
            assert!(
                clear_of_toasts(&mut r, size, 1.0),
                "{p:?}: stop {i} of the dialog's page is under the stack"
            );
        }
    }
}

// ---- when no move clears: the stack is shortened -----------------------------------------------------------------------------------

/// What the reader has of the stack: how many toasts, how tall the stack is, and the scroll areas that have more to read.
fn stack_now(r: &mut Rig<Msg>) -> (usize, f32, usize) {
    let found = look(r);
    let top = found
        .boxes
        .iter()
        .map(|(_, b)| b.y)
        .fold(f32::MAX, f32::min);
    let bottom = found
        .boxes
        .iter()
        .map(|(_, b)| b.y + b.height)
        .fold(0.0f32, f32::max);
    let scrolling = found
        .scrolls
        .iter()
        .filter(|s| s.more() && found.boxes.iter().any(|(_, b)| b.contains(s.view.center())))
        .count();
    (found.boxes.len(), (bottom - top).max(0.0), scrolling)
}

/// **A control as tall as the window: the stack is laid out again in the larger of the two spaces, and moves.** A radio group of twelve
/// options (one Tab stop, 370 px in a 600 px window): the control is clear, the stack is shorter than at home, its text scrolls, and when
/// focus leaves for a button far from it, the stack is as it was.
#[test]
fn a_control_no_move_clears_shortens_the_stack_and_it_comes_back() {
    let size = WINDOWS[0];
    for p in [ToastPosition::TopEnd, ToastPosition::BottomEnd] {
        for k in [1u64, 3] {
            let mut r = rig_tall(k, 60, p, LTR, size, 1.0, 12);
            let home = stack_now(&mut r);
            let at_home = boxes(&mut r);
            press_tab(&mut r, false, false); // First
            press_tab(&mut r, false, false); // the group
            assert!(
                clear_of_toasts(&mut r, size, 1.0),
                "{p:?}, {k} toast(s): the tall control is under the stack"
            );
            let now = stack_now(&mut r);
            assert!(
                now.1 < home.1 - 1.0,
                "{p:?}, {k} toast(s): the stack is {} px tall beside the control, and {} at home",
                now.1,
                home.1
            );
            assert!(now.0 >= 1, "at least one toast is shown");
            assert!(
                now.2 >= 1,
                "{p:?}, {k} toast(s): the shortened toast's text scrolls"
            );
            if k == 3 {
                assert!(
                    now.0 < home.0,
                    "{p:?}: three toasts do not all fit beside the control: {} shown, {} at home",
                    now.0,
                    home.0
                );
            }
            // Focus goes to the last button: all that waited comes back, where it was.
            press_tab(&mut r, false, false); // Last
            let back = boxes(&mut r);
            assert_eq!(
                back.len(),
                at_home.len(),
                "{p:?}, {k}: the toasts that waited are not back"
            );
            assert!(clear_of_toasts(&mut r, size, 1.0));
        }
    }
}

/// **The pointer holds the stack's height as well as its place.** The stack is shortened beside a tall control; the pointer moves on it;
/// the application moves focus to a button, which would let it grow: it stays as tall as it is until the pointer leaves.
#[test]
fn the_pointer_holds_the_stack_as_tall_as_it_is_and_not_only_where_it_is() {
    let size = WINDOWS[0];
    let mut r = rig_tall(1, 60, ToastPosition::TopEnd, LTR, size, 1.0, 12);
    let home = stack_now(&mut r);
    press_tab(&mut r, false, false);
    press_tab(&mut r, false, false);
    let short = the_box(&mut r);
    assert!(
        short.height < home.1 - 1.0,
        "premise: the stack is shortened"
    );
    r.point_at(Some(short.center()));
    r.redraw();
    r.focus_at(0); // the first button: nothing to stand aside from at the stack's height
    r.redraw();
    r.redraw();
    assert!(
        same(the_box(&mut r), short),
        "the stack under the pointer went from {short:?} to {:?}",
        the_box(&mut r)
    );
    r.point_at(None);
    r.redraw();
    assert!(
        (the_box(&mut r).height - home.1).abs() < 1.0,
        "the pointer left and the stack is {} tall, not {}",
        the_box(&mut r).height,
        home.1
    );
}

/// **A toast the reader had scrolled keeps the reader's place** when the stack is shortened and grows back.
#[test]
fn a_toast_scrolled_by_the_reader_keeps_its_place_when_the_stack_is_shortened_and_grows_back() {
    let size = WINDOWS[0];
    let mut r = rig_tall(1, 200, ToastPosition::TopEnd, LTR, size, 1.0, 12);
    let b = the_box(&mut r);
    r.wheel(b.center(), 6);
    r.point_at(None);
    r.redraw();
    let scrolled = look(&mut r)
        .scroll_in(the_box(&mut r))
        .expect("a scroll area")
        .offset
        .y;
    assert!(scrolled > 10.0, "premise: scrolled {scrolled}");
    press_tab(&mut r, false, false);
    press_tab(&mut r, false, false);
    let during = look(&mut r)
        .scroll_in(the_box(&mut r))
        .expect("a scroll area")
        .offset
        .y;
    press_tab(&mut r, false, false);
    let after = look(&mut r)
        .scroll_in(the_box(&mut r))
        .expect("a scroll area")
        .offset
        .y;
    assert!(
        (during - scrolled).abs() < 1.0 && (after - scrolled).abs() < 1.0,
        "the reader was {scrolled} px into the text, then {during} while shortened, then {after}"
    );
}

/// **A toast that waits while the stack is shortened does not run out, and comes back with its whole time.** Two toasts of five seconds,
/// both shown at home; focus goes to a tall control (one of them waits, the other is shown) and, later, off it (both are shown again).
/// The time of a toast that is not shown does not run (RFC-148), so the one that waited starts its five seconds when it comes back.
#[test]
fn a_toast_that_waits_beside_a_tall_control_does_not_run_out_and_comes_back_with_its_whole_time() {
    use snora::{AppLayout, Toast, ToastIntent, ToastLifetime};
    let size = WINDOWS[0];
    let base = std::time::Instant::now() + Duration::from_secs(3600);
    let at = |ms: u64| base + Duration::from_millis(ms);
    let make = |t: common::crowded::T, d: LayoutDirection| -> common::crowded::El {
        let t = t.unwrap();
        let group: common::crowded::El = container(snora::design::radio_group(
            t,
            (0..12).map(|i| format!("Option {i}")).collect::<Vec<_>>(),
            Some(&"Option 0".to_owned()),
            |_| Msg::Go,
            d,
        ))
        .width(iced::Length::Fill)
        .center_x(iced::Length::Fill)
        .into();
        let body: common::crowded::El = column![
            snora::design::button::secondary(t, "First", Msg::Go),
            group,
            snora::design::button::secondary(t, "Last", Msg::Go)
        ]
        .spacing(8)
        .padding(12)
        .into();
        let toasts = (0..2u64)
            .map(|i| {
                Toast::new(
                    i,
                    ToastIntent::Error,
                    "Could not save",
                    message(Kind::English, 60),
                    Msg::Go,
                )
                .with_lifetime(ToastLifetime::seconds(5))
            })
            .collect::<Vec<_>>();
        snora::design::render(
            AppLayout::new(body)
                .direction(d)
                .toasts(toasts)
                .toast_position(ToastPosition::TopEnd),
            t,
        )
    };
    let press = |r: &mut Rig<Msg>, ms: u64| {
        // One key event, answered by `render`, taken; then the redraw at the time the test chooses.
        let taken = r.batch(&[common::removal::key_event(
            Named::Tab,
            false,
            iced::keyboard::Modifiers::empty(),
        )]);
        assert_eq!(taken, vec![iced_runtime::core::event::Status::Captured]);
        r.redraw_at(at(ms));
        key_released(r, Named::Tab);
    };
    let mut r = Rig::at(make(Some(tokens(1.0)), LTR), size, at(0));
    assert_eq!(boxes(&mut r).len(), 2, "premise: both toasts fit at home");
    r.redraw_at(at(100));
    press(&mut r, 1_000); // First
    press(&mut r, 1_100); // the group
    assert_eq!(
        boxes(&mut r).len(),
        1,
        "premise: one toast waits beside the group"
    );
    r.redraw_at(at(6_000));
    assert_eq!(
        r.messages.len(),
        1,
        "the toast that is shown ran out at 5 s; the one that waits did not: {} published",
        r.messages.len()
    );
    press(&mut r, 7_000); // Last: both are shown again
    r.redraw_at(at(7_050)); // the redraw a window draws after the layout has changed: the time of the toast that is back starts here
    assert_eq!(boxes(&mut r).len(), 2, "premise: both are back");
    r.redraw_at(at(11_000));
    assert_eq!(
        r.messages.len(),
        1,
        "four seconds after it came back the toast that waited has not run out: {}",
        r.messages.len()
    );
    r.redraw_at(at(12_500));
    assert_eq!(
        r.messages.len(),
        2,
        "five seconds after it came back it has: {}",
        r.messages.len()
    );
}

// ---- a page that is one editor: a space is room only if a toast can be read in it (R-3, 2) ---------------------------------------------

/// The three pages of the architect's probe: the editor alone, with a header, and with a header and a column beside it.
const EDITOR_LAYOUTS: [(bool, bool); 3] = [(false, false), (true, false), (true, true)];
/// One short error, one long, and three long ones.
const EDITOR_TOASTS: [(u64, usize); 3] = [(1, 5), (1, 25), (3, 25)];

fn editor_rig(
    engine: bool,
    step: f32,
    size: Size,
    p: ToastPosition,
    (k, words): (u64, usize),
    (header, side): (bool, bool),
) -> Rig<Msg> {
    common::crowded::rig_for(
        &move |t, d| editor_page(t, d, k, words, p, header, side),
        engine,
        step,
        LTR,
        size,
    )
}

/// **A text editor that fills the page is one focused control as tall as the page, and the toasts stay readable.** Three windows, 100 and
/// 200 % text, both paths, top and bottom, one and three toasts, the editor alone and with a header and a column beside it: with the editor
/// focused, (1) the first toast is as tall as a toast needs to be read in (the title and two lines of the message with the padding, or the whole
/// toast if that is less), (2) the stack is no taller than half the window, (3) the message is read whole by the wheel, (4) a line or more of the
/// editor is seen. Without the rule a short error was 0 to 9 px tall for as long as the person typed.
#[test]
fn an_editor_that_fills_the_page_does_not_hide_a_toast_that_can_be_read() {
    let (mut cells, mut bad) = (0, Vec::new());
    for size in WINDOWS {
        for step in [1.0f32, 2.0] {
            for engine in [false, true] {
                let (title, body) = toast_text_sizes(engine, step);
                let need = readable_height(title, body);
                for p in [ToastPosition::TopEnd, ToastPosition::BottomEnd] {
                    for toasts in EDITOR_TOASTS {
                        for layout in EDITOR_LAYOUTS {
                            let mut r = editor_rig(engine, step, size, p, toasts, layout);
                            let home = the_box(&mut r);
                            focus_editor(&mut r);
                            assert!(
                                seen(&mut r, size).iter().any(|s| s.focused),
                                "premise: the editor has focus"
                            );
                            cells += 1;
                            let cell = format!(
                                "{}x{}, {}%, {}, {p:?}, {} toast(s) of {} words, header {}, column {}",
                                size.width,
                                size.height,
                                step * 100.0,
                                if engine { "engine" } else { "design" },
                                toasts.0,
                                toasts.1,
                                layout.0,
                                layout.1
                            );
                            let first = the_box(&mut r);
                            let stack = stack_now(&mut r).1;
                            let seen_of_it = uncovered_height(&mut r, size);
                            if first.height < home.height.min(need) - 0.5 {
                                bad.push(format!(
                                    "{cell}: the first toast is {:.0} px tall, a toast is read in {:.0} (it is {:.0} at home)",
                                    first.height, need, home.height
                                ));
                            }
                            if stack > size.height / 2.0 + 0.5 {
                                bad.push(format!(
                                    "{cell}: the stack is {stack:.0} px tall, over half the window"
                                ));
                            }
                            if seen_of_it < 20.0 {
                                bad.push(format!(
                                    "{cell}: {seen_of_it:.0} px of the editor are seen"
                                ));
                            }
                            if !read_to_the_end_by_the_wheel(&mut r) {
                                bad.push(format!("{cell}: the message cannot be read to its end"));
                            }
                        }
                    }
                }
            }
        }
    }
    assert_eq!(cells, 3 * 2 * 2 * 2 * 3 * 3, "premise: the cells");
    assert!(
        bad.is_empty(),
        "{} faults in {cells} cells:\n{}",
        bad.len(),
        bad.iter().take(40).cloned().collect::<Vec<_>>().join("\n")
    );
}

/// A page of one editor with `space` px between the layer's margin and the editor's ring on the stack's side, for `k` toasts of `words` words
/// at `p`: the stack at the top has the space above the editor, and the editor to the bottom edge of the window (nothing below it); the stack at
/// the bottom has the editor at the top edge, and the space below it.
fn editor_with_space(
    engine: bool,
    p: ToastPosition,
    (k, words): (u64, usize),
    space: f32,
    size: Size,
) -> Rig<Msg> {
    let reach = if engine { 4.0 } else { ring_reach(1.0) };
    let margin = 24.0;
    let (above, height) = if p.is_top() {
        let above = space + reach + margin;
        (above, size.height - above)
    } else {
        (0.0, size.height - margin - space - reach)
    };
    common::crowded::rig_for(
        &move |t, d| editor_in_a_page(t, d, (k, words), p, above, height, false),
        engine,
        1.0,
        LTR,
        size,
    )
}

/// **A space is room only if a toast can be read in it** (RFC-160 R-3, 2), at the limit. With the space 2 px above the limit the stack is laid out
/// in it and clears the editor; with it 2 px below, **the stack stands at its own place** (as many toasts, as tall, as at home) and covers part of
/// the editor. The limit is what a toast needs to be read in, and for a toast that needs less, **the whole toast**: two short toasts show the
/// difference (in a space just above one of them, one is shown and the other waits; just below, both are shown over the editor).
#[test]
fn a_space_just_above_the_limit_is_room_and_just_below_it_is_not() {
    let size = WINDOWS[0];
    for engine in [false, true] {
        let (title, body) = toast_text_sizes(engine, 1.0);
        let need = readable_height(title, body);
        let reach = if engine { 4.0 } else { ring_reach(1.0) };
        for p in [ToastPosition::TopEnd, ToastPosition::BottomEnd] {
            for toasts in [(1u64, 5usize), (1, 25), (2, 5)] {
                // The toast at home, which is also the whole toast the limit may be.
                let mut home = editor_with_space(engine, p, toasts, 300.0, size);
                let natural = the_box(&mut home).height;
                let limit = natural.min(need);
                assert!(
                    (toasts.1 == 5) == (natural < need),
                    "premise: the short toast is the one shorter than the limit ({natural} against {need})"
                );
                let label = format!(
                    "{p:?}, {} toast(s) of {} words, {}",
                    toasts.0,
                    toasts.1,
                    if engine { "engine" } else { "design" }
                );

                // Room: the stack is in the space, clear of the editor, no taller than the space.
                let mut r = editor_with_space(engine, p, toasts, limit + 2.0, size);
                focus_editor(&mut r);
                let (shown, stack, _) = stack_now(&mut r);
                assert!(
                    stack <= limit + 2.0 + 0.5 && the_box(&mut r).height >= limit - 0.5,
                    "{label}: a space of {} is room, and the stack is {stack} tall ({shown} toast(s))",
                    limit + 2.0
                );
                assert!(
                    clear_with_reach(&mut r, size, reach),
                    "{label}: the editor is covered by the stack that stood aside into room"
                );

                // Not room: the stack is at its own place, as it is at home, over the editor.
                let mut r = editor_with_space(engine, p, toasts, limit - 2.0, size);
                let at_home = (boxes(&mut r).len(), the_box(&mut r));
                focus_editor(&mut r);
                let now = (boxes(&mut r).len(), the_box(&mut r));
                assert!(
                    now.0 == at_home.0 && same(now.1, at_home.1),
                    "{label}: a space of {} is not room, and the stack is {now:?}, not at its own place {at_home:?}",
                    limit - 2.0
                );
                assert!(
                    uncovered_height(&mut r, size) > 0.0,
                    "{label}: nothing of the editor is seen"
                );
            }
        }
    }
}

/// **The pointer holds the stack at its own place, and shortened.** The editor has focus and the stack is at its own place (no readable space) or
/// shortened (a readable space); the pointer moves on the stack; the application moves focus to the button, which would let the stack grow; it stays as it
/// is until the pointer leaves, and then grows to its height at home.
#[test]
fn the_pointer_holds_a_stack_at_its_own_place_and_one_that_is_shortened() {
    let size = WINDOWS[0];
    // An editor that fills the page down to the button (no room beside it), and one 300 px tall with room above it.
    for (name, above, height) in [
        ("at its own place", 40.0f32, 0.0f32),
        ("shortened", 190.0, 300.0),
    ] {
        let mut r = common::crowded::rig_for(
            &move |t, d| {
                editor_in_a_page(t, d, (1, 120), ToastPosition::TopEnd, above, height, true)
            },
            false,
            1.0,
            LTR,
            size,
        );
        let natural = the_box(&mut r);
        focus_editor(&mut r);
        let held = the_box(&mut r);
        let (title, body) = toast_text_sizes(false, 1.0);
        assert!(
            held.height >= natural.height.min(readable_height(title, body)) - 0.5,
            "{name}: premise: the toast can be read ({} px tall)",
            held.height
        );
        assert!(
            held.height < natural.height - 10.0 && held.height <= size.height / 2.0 + 0.5,
            "{name}: premise: the stack is shorter than at home ({} against {}) and no taller than half the window",
            held.height,
            natural.height
        );
        r.point_at(Some(held.center()));
        r.redraw();
        r.focus_at(1); // the button after the editor: nothing under the stack, which could grow
        r.redraw();
        r.redraw();
        assert!(
            same(the_box(&mut r), held),
            "{name}: the stack under the pointer went from {held:?} to {:?}",
            the_box(&mut r)
        );
        r.point_at(None);
        r.redraw();
        assert!(
            the_box(&mut r).height > held.height + 10.0,
            "{name}: the pointer left and the stack is {} tall, as it was held",
            the_box(&mut r).height
        );
    }
}

// ---- a window too low for a toast that can be read: never more than half the room less the ring (R-3, 2) --------------------------------

/// Whether any of the editor is seen, with the stack where it stands, and whether the stack covers some of it (so that the reading is not
/// vacuous): `(seen, covered)`.
fn editor_seen_at(
    engine: bool,
    step: f32,
    size: Size,
    p: ToastPosition,
    toasts: (u64, usize),
    y: f32,
    height: f32,
) -> (f32, bool) {
    let mut r = common::crowded::rig_for(
        &move |t, d| editor_in_a_page(t, d, toasts, p, y, height, false),
        engine,
        step,
        LTR,
        size,
    );
    focus_editor(&mut r);
    let seen_of_it = uncovered_height(&mut r, size);
    (seen_of_it, seen_of_it < height - 0.5)
}

/// **In a window so low that a toast that can be read is more than half of it, the stack still never hides the whole control.** The limit is
/// never more than half the room less the ring's reach: a control that has less than that on both sides reaches past a stack half as tall as
/// the room. A few low windows (320 x 256 at 100, 150 and 200 %: the size WCAG's reflow test uses; 800 x 360 at 200 %), top and bottom, both paths,
/// a control of 40 and of 96 px moved down the page in steps of 8 px: some of it is seen at every step.
#[test]
fn in_a_low_window_the_stack_never_hides_the_whole_control() {
    let windows = [
        (Size::new(320.0, 256.0), 1.0f32),
        (Size::new(320.0, 256.0), 1.5),
        (Size::new(320.0, 256.0), 2.0),
        (Size::new(800.0, 360.0), 2.0),
    ];
    let (mut readings, mut covered, mut hidden) = (0, 0, Vec::new());
    for (size, step) in windows {
        for engine in [false, true] {
            for p in [ToastPosition::TopEnd, ToastPosition::BottomEnd] {
                for toasts in [(1u64, 60usize), (3, 25)] {
                    for height in [40.0f32, 96.0] {
                        let mut y = 0.0;
                        while y + height <= size.height {
                            let (seen_of_it, part) =
                                editor_seen_at(engine, step, size, p, toasts, y, height);
                            readings += 1;
                            covered += usize::from(part);
                            if seen_of_it < 0.5 {
                                hidden.push(format!(
                                    "{}x{}, {}%, {}, {p:?}, {} toast(s) of {} words, a control {height} px tall at y = {y}",
                                    size.width,
                                    size.height,
                                    step * 100.0,
                                    if engine { "engine" } else { "design" },
                                    toasts.0,
                                    toasts.1
                                ));
                            }
                            y += 8.0;
                        }
                    }
                }
            }
        }
    }
    assert!(
        covered > 100,
        "premise: the stack covers part of the control in {covered} of {readings} readings, or the test sees nothing"
    );
    assert!(
        hidden.is_empty(),
        "{} of {readings} readings have nothing of the control in sight:\n{}",
        hidden.len(),
        hidden
            .iter()
            .take(30)
            .cloned()
            .collect::<Vec<_>>()
            .join("\n")
    );
}

/// **The ring's reach is part of the limit:** a control 40 px tall at y = 60 in a window 200 px high, the stack at the top, 100 % text. Half
/// the room alone leaves the control wholly under the stack on the design path (whose ring reaches 4 px): the room is 152, half is 76, the
/// stack at its own place ends at 24 + 76 = 100 and the ring's top is at 56.
#[test]
fn a_control_40_px_tall_at_y_60_in_a_window_200_px_high_is_not_wholly_covered() {
    let size = Size::new(320.0, 200.0);
    for engine in [false, true] {
        for toasts in [(1u64, 60usize), (1, 5)] {
            let (seen_of_it, _) =
                editor_seen_at(engine, 1.0, size, ToastPosition::TopEnd, toasts, 60.0, 40.0);
            assert!(
                seen_of_it > 0.5,
                "{}, {} toast(s) of {} words: nothing of the control is seen",
                if engine { "engine" } else { "design" },
                toasts.0,
                toasts.1
            );
        }
    }
}
