//! **The workbench example, held end to end** (RFC-155 Unit 2, P-5, amendment A-5).
//!
//! `docs/src/getting-started/06-workbench.md` lists what the workbench should do (18 items) and says a release holds them
//! "by tests, not by a hand pass". Until this file, no test named the example, so the example's own wiring (a button, its
//! `Message`, `update`, `view`) was held by nothing, whatever the library tests under it held. This file **drives the example's
//! own `update` and `view`** through the rig (`common/removal.rs`): it finds a control by what it says, clicks it or Tabs to it
//! and presses Enter, hands what the interface published to `update`, rebuilds from the new state, and reads the boxes and
//! texts the frame has. **Nothing sleeps**: the timed item runs on the frame's clock (the redraw event's own time).
//!
//! **Why here, and how.** The rule (RFC-155 Unit 0, request B): a test that drives a frame through the rig lives in
//! `crates/snora/tests/`, where the rig is; an example's own unit tests, which need no rig, stay beside it. The example's file is
//! included by path (as `design_card.rs` includes the rig), so no code is copied, and the file runs in every job that runs this
//! directory (`scripts/rendered-targets.sh check` says which). The accepted costs: the `pub(crate)` words in
//! `examples/workbench/src/main.rs`, the `allow` on the include, and the replay-and-leak below.
//!
//! **What is held, by item** (the numbers are the checklist's order; `docs/src/getting-started/06-workbench.md`):
//! - 1, 2, 3, 5, 6, 7, 8, 9: each control **reached by Tab and pressed by Enter**, no pointer (the seven `*_by_*` walks);
//! - 4: the click outside the dialog (the pointer), beside Escape (the walk);
//! - 10: the newest toast is closest to the anchor edge, at a top and a bottom anchor;
//! - 11: a toast held by the pointer **and** by keyboard focus stays while either holds it, and has its whole time again when both
//!   have left (the library tests hold each alone; `toast_countdown.rs`);
//! - 12: the 8 s reading time on the frame's clock: 7 999 ms nothing, 8 000 ms exactly one `DismissToast`, the Error toast at an hour;
//! - 13: "→ RTL" becomes "→ LTR" and back, by the pointer and by Tab and Enter;
//! - 14 to 18: after that flip, by the screen's own sides (left or right), not as a mirror of the other direction.
//!
//! **Limits, stated and not built** (so that "held end to end" is not read as more than it is):
//! - **The subscription (F-9).** These tests send `Message::KeyPressed` to the example's `update`. A headless rig cannot run a
//!   `Subscription`, so the mapping from a real key event (`iced::keyboard::listen()`) to that message is held by nothing: if the
//!   example dropped `.subscription(..)`, every keyboard test here would still pass.
//! - **Item 8, each intent drawing its own pair (F-5).** What is held here is that each button adds a toast of its own name; that the
//!   five intents draw five different, readable pairs is the register's row A2-042 (RFC-155 request C, batch B2).
//! - **Item 12's "8 s" is the example's own message length** (31 to 34 characters: 2 s plus one per six, rounded up); lengthen
//!   the text and the test fails, on purpose.
//! - No real window, screen reader, macOS, Windows or wasm; no pixel is read, only texts and boxes (so it holds under any font).
//!
//! The renderer follows `ICED_TEST_BACKEND` (default tiny-skia).
#![cfg(feature = "widgets")]
#[path = "common/removal.rs"]
mod removal;
// The example's `fn main`, and the messages some of its buttons send, are not used here: this module is the application, not its binary.
#[allow(dead_code, unused)]
#[path = "../../../examples/workbench/src/main.rs"]
mod workbench;

use iced::keyboard::{Key, Modifiers, key::Named};
use iced::time::{Duration, Instant};
use iced::{Point, Rectangle, Size};
use removal::Rig;
use workbench::{Message, Workbench};

const WINDOW: Size = Size::new(1024.0, 768.0);

/// The application as the runtime has it after `history`: every message replayed into a fresh `Workbench`, which is then **leaked**.
/// The rig takes an `Element<'static>` and `Workbench::view` borrows `&self`; a `'static` view does not compile under
/// `iced::application` (RFC-155 request B), and the rig is not to grow a borrowing form for this. The cost is a few kilobytes
/// a message, in a test process.
fn replay(history: &[Message]) -> (&'static Workbench, iced::Task<Message>) {
    let mut app = Workbench::default();
    let mut last = iced::Task::none();
    for m in history {
        last = app.update(m.clone());
    }
    (Box::leak(Box::new(app)), last) // LEAK
}

/// The application, the rig that shows it, and the frame's clock.
struct Flow {
    history: Vec<Message>,
    rig: Option<Rig<Message>>,
    /// Where the clock started. **Nothing here sleeps**: every instant is `base` plus what a test says.
    base: Instant,
    /// The frame's clock now: what every redraw this harness sends says.
    now: Instant,
}

impl Flow {
    fn new() -> Self {
        let base = Instant::now() + Duration::from_secs(3600);
        let (app, _) = replay(&[]);
        Self {
            history: Vec::new(),
            rig: Some(Rig::at(app.view(), WINDOW, base)),
            base,
            now: base,
        }
    }

    fn rig(&mut self) -> &mut Rig<Message> {
        self.rig.as_mut().unwrap()
    }

    /// What the application's `update` and `view` do with one message, then the runtime's own order: rebuild, run the task,
    /// redraw at the frame's time.
    fn send(&mut self, m: Message) {
        self.history.push(m);
        let (app, task) = replay(&self.history);
        let rig = self.rig.take().unwrap().rebuilt_quiet(app.view());
        self.rig = Some(rig);
        let now = self.now;
        let rig = self.rig();
        // `Rig::task` panics on a task with no work in it (it says so), and most messages return `Task::none()`: so ask first.
        if task.units() > 0 {
            let _ = rig.task(task);
        }
        rig.redraw_at(now);
    }

    /// What the interface published since it was last asked, handed to `update`.
    fn deliver(&mut self) {
        let heard = std::mem::take(&mut self.rig().messages);
        for m in heard {
            self.send(m);
        }
    }

    /// The frame's clock moves to `ms` after the start, and the interface is redrawn then. **What it publishes stays in
    /// `rig().messages`**: it is not handed to `update` until a test says so.
    fn at(&mut self, ms: u64) {
        self.now = self.base + Duration::from_millis(ms);
        let now = self.now;
        self.rig().redraw_at(now);
    }

    /// The frame's clock moves to `ms` after the start **without** a redraw: the next message sent redraws at it.
    fn set_clock(&mut self, ms: u64) {
        self.now = self.base + Duration::from_millis(ms);
    }

    /// What the interface published since it was last asked, as text, **without** handing it to `update`.
    fn heard(&mut self) -> Vec<String> {
        std::mem::take(&mut self.rig().messages)
            .iter()
            .map(|m| format!("{m:?}"))
            .collect()
    }

    /// The box of the text `label`, where the frame draws it.
    fn run_of(&mut self, label: &str) -> Rectangle {
        let runs = self.rig().text_runs();
        runs.iter()
            .find(|(t, _)| t == label)
            .unwrap_or_else(|| panic!("no text {label:?} is drawn: {runs:?}"))
            .1
    }

    fn drawn(&mut self, label: &str) -> bool {
        self.rig().text_runs().iter().any(|(t, _)| t == label)
    }

    /// How many times the frame draws the text `label`.
    fn count(&mut self, label: &str) -> usize {
        self.rig()
            .text_runs()
            .iter()
            .filter(|(t, _)| t == label)
            .count()
    }

    /// A click on the control whose label is `label`: found by what it says, and delivered as a pointer would.
    fn press(&mut self, label: &str) {
        let at = self.run_of(label).center();
        self.rig().click_at(at);
        self.deliver();
    }

    /// Tab (through the application's own `update`, which asks `snora::keyboard::traverse`) until the focused control
    /// says `label`.
    fn tab_to(&mut self, label: &str) {
        let mut visited: Vec<String> = Vec::new();
        for _ in 0..60 {
            self.tab();
            match focused_label(self) {
                Some(held) if held.split('+').any(|t| t == label) => return,
                Some(held) => visited.push(held),
                None => visited.push("(nothing)".into()),
            }
        }
        panic!("Tab never reached {label:?}; it visited {visited:?}");
    }

    /// One Tab, as the application gets it.
    fn tab(&mut self) {
        self.send(Message::KeyPressed(
            Key::Named(Named::Tab),
            Modifiers::empty(),
        ));
    }

    /// Enter on the focused control.
    fn enter(&mut self) {
        self.rig().enter();
        self.deliver();
    }

    /// Escape, which the engine answers (it needs no listener).
    fn escape(&mut self) {
        self.rig()
            .press(Key::Named(Named::Escape), Modifiers::empty());
        self.deliver();
    }

    /// The direction button, by the pointer: whatever it says now.
    fn flip(&mut self) {
        let label = if self.drawn("→ RTL") {
            "→ RTL"
        } else {
            "→ LTR"
        };
        self.press(label);
    }
}

/// The label of the control that has focus: the texts whose centres are inside it, joined with `+`.
fn focused_label(f: &mut Flow) -> Option<String> {
    let tx = f.rig().text_runs();
    let focused = f.rig().focused();
    let targets = f.rig().targets();
    let b = targets[*focused.first()?].bounds;
    Some(
        tx.iter()
            .filter(|(_, r)| b.contains(r.center()))
            .map(|(t, _)| t.as_str())
            .collect::<Vec<_>>()
            .join("+"),
    )
}

/// Which half of the window a box is in: the screen's own sides, not the reading direction's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Side {
    Left,
    Right,
}

fn side(b: Rectangle) -> Side {
    if b.center_x() < WINDOW.width / 2.0 {
        Side::Left
    } else {
        Side::Right
    }
}

// ---- 13: the direction button ----------------------------------------------------------------------------------------------

/// **"→ RTL" button toggles the label to "→ LTR" and vice versa** (item 13), by the pointer: the label reads "→ RTL", "→ LTR",
/// "→ RTL". Would not catch: that the page mirrors (14 to 18 below hold that), or a press by the keyboard (the next test).
#[test]
fn the_direction_button_flips_its_label_and_back_by_the_pointer() {
    let mut f = Flow::new();
    assert!(
        f.drawn("→ RTL") && !f.drawn("→ LTR"),
        "premise: it starts left to right"
    );
    f.press("→ RTL");
    assert!(f.drawn("→ LTR") && !f.drawn("→ RTL"), "after one press");
    f.press("→ LTR");
    assert!(f.drawn("→ RTL") && !f.drawn("→ LTR"), "after two");
}

/// **Item 13 by the keyboard alone:** Tab until the focused control says "→ RTL", then Enter. Would not catch: the key mapping
/// of the subscription (F-9 above): the Tab here is sent to `update`.
#[test]
fn the_direction_button_flips_its_label_by_the_keyboard() {
    let mut f = Flow::new();
    f.tab_to("→ RTL");
    f.enter();
    assert!(f.drawn("→ LTR") && !f.drawn("→ RTL"), "after Enter");
}

// ---- 12, 11: toasts on the frame's clock -----------------------------------------------------------------------------------

/// **Transient toasts dismiss themselves after their reading time (the workbench's are 8 s); an Error toast stays until closed**
/// (item 12). An Info and an Error toast are added from the Toast Lab; at 7 999 ms the interface has published nothing, at 8 000 ms
/// exactly one `DismissToast` (the Info toast's), at an hour none for the Error toast; the message is delivered and the Info toast
/// is gone. Would not catch: a toast whose reading time is not 8 s in another application (the figure is this example's message
/// length), or the time on a real clock (the frame's own time is the clock, as in the library).
#[test]
fn a_transient_toast_goes_at_its_reading_time_and_an_error_toast_stays() {
    let mut f = Flow::new();
    f.press("Toast Lab");
    f.press("Info");
    f.press("Error");
    assert!(
        f.drawn("Info toast") && f.drawn("Error toast"),
        "premise: both toasts are drawn"
    );
    f.at(0);
    assert_eq!(f.heard(), Vec::<String>::new(), "premise: nothing yet");
    f.at(7_999);
    assert_eq!(f.heard(), Vec::<String>::new(), "at 7 999 ms");
    f.at(8_000);
    assert_eq!(
        f.heard(),
        vec!["DismissToast(1)"],
        "at 8 000 ms: the Info toast, and not the Error one"
    );
    f.at(3_600_000);
    let at_an_hour = f.heard();
    assert!(
        !at_an_hour.iter().any(|m| m == "DismissToast(2)"),
        "an Error toast stays: {at_an_hour:?}"
    );
    f.send(Message::DismissToast(1));
    assert!(
        !f.drawn("Info toast") && f.drawn("Error toast"),
        "the Info toast is gone, the Error one stays"
    );
}

/// A toast on screen, added from the Toast Lab at the clock's start: the Info one (id 1).
fn with_a_toast() -> Flow {
    let mut f = Flow::new();
    f.press("Toast Lab");
    f.press("Info");
    assert!(f.drawn("Info toast"), "premise: the toast is drawn");
    f
}

/// Which of the two holds a toast leaves first.
#[derive(Debug, Clone, Copy)]
enum Leaves {
    Pointer,
    Focus,
}

impl Flow {
    /// The pointer on the toast, and keyboard focus on its ×: both hold it.
    fn hold_toast_by_both(&mut self) {
        let on = self.run_of("Info toast").center();
        self.rig().point_at(Some(on));
        self.tab_to("×");
        assert_eq!(
            focused_label(self).as_deref(),
            Some("×"),
            "premise: focus is on the ×"
        );
    }

    fn leave(&mut self, who: Leaves) {
        match who {
            Leaves::Pointer => self.rig().point_at(None),
            Leaves::Focus => {
                self.tab();
                assert_ne!(
                    focused_label(self).as_deref(),
                    Some("×"),
                    "premise: focus left the ×"
                );
            }
        }
    }
}

/// **A toast does not dismiss while the pointer rests on it or the keyboard is on its ×** (item 11, first half), **the two
/// together**: held by both, then one of them leaves, in each order, and it stays; an hour passes in each state. Would not catch:
/// the whole time afterwards (the next test), or a toast held by only one (`toast_countdown.rs` holds each alone).
#[test]
fn a_toast_held_by_the_pointer_and_by_focus_stays_while_either_holds_it() {
    for first in [Leaves::Pointer, Leaves::Focus] {
        let mut f = with_a_toast();
        f.hold_toast_by_both();
        f.at(3_000);
        f.at(60_000);
        assert_eq!(
            f.heard(),
            Vec::<String>::new(),
            "{first:?} first: held by both"
        );
        f.leave(first);
        f.at(61_000);
        f.at(3_600_000);
        assert_eq!(
            f.heard(),
            Vec::<String>::new(),
            "{first:?} first: one of the two has left, the other still holds it"
        );
    }
}

/// **Its whole reading time starts again when both have left** (item 11, second half): held by both, one leaves, then the other;
/// the toast is dismissed 8 000 ms after the redraw that found neither holding it, not before (7 999 ms), not at once.
/// Would not catch: a hold that ends by the toast being removed.
#[test]
fn a_toast_held_by_the_pointer_and_by_focus_has_its_whole_time_again_when_both_have_left() {
    for (first, second) in [
        (Leaves::Pointer, Leaves::Focus),
        (Leaves::Focus, Leaves::Pointer),
    ] {
        let mut f = with_a_toast();
        f.hold_toast_by_both();
        f.at(3_000);
        f.at(60_000);
        f.leave(first);
        f.at(61_000);
        // The redraw that finds neither hold is what starts the time, so the clock is moved *before* the second one leaves: a
        // keyboard Tab redraws at once, a pointer that goes does not.
        f.set_clock(100_000);
        f.leave(second);
        f.at(100_000);
        assert_eq!(
            f.heard(),
            Vec::<String>::new(),
            "{first:?} then {second:?}: the redraw that finds both gone starts the time"
        );
        f.at(107_999);
        assert_eq!(
            f.heard(),
            Vec::<String>::new(),
            "{first:?} then {second:?}: 7 999 ms after it"
        );
        f.at(108_000);
        assert_eq!(
            f.heard(),
            vec!["DismissToast(1)"],
            "{first:?} then {second:?}: 8 000 ms after it"
        );
    }
}

// ---- 10: where the newest toast is ------------------------------------------------------------------------------------------

/// **Newest toast is closest to the anchor edge** (item 10), at a top anchor (the example's start) and at a bottom one: an Info
/// toast, then a Success toast; the Success toast is above the Info toast at the top anchor and below it at the bottom anchor.
/// Would not catch: more than two toasts, or the stack's room (`toast_overflow.rs`).
#[test]
fn the_newest_toast_is_closest_to_the_anchor_edge_at_a_top_and_a_bottom_anchor() {
    let mut f = Flow::new();
    f.press("Toast Lab");
    f.press("Info");
    f.press("Success");
    let (old, new) = (f.run_of("Info toast"), f.run_of("Success toast"));
    assert!(
        new.y < old.y,
        "top anchor: the newest is above: {new:?} against {old:?}"
    );
    f.press("↘");
    let (old, new) = (f.run_of("Info toast"), f.run_of("Success toast"));
    assert!(
        new.y > old.y,
        "bottom anchor: the newest is below: {new:?} against {old:?}"
    );
}

// ---- 4: the pointer outside the dialog -------------------------------------------------------------------------------------

/// **Outside click on dim dismisses dialog** (item 4), by the pointer: a click inside the dialog's card leaves it open (so the
/// test can tell the two apart), a click on the dim beside it closes it. Would not catch: that nothing under the dim is pressed
/// by that click (`menu_overlay.rs`, `covered_pointer.rs`), or Escape (the walk below).
#[test]
fn a_click_on_the_dim_beside_the_dialog_closes_it_and_a_click_inside_does_not() {
    let mut f = Flow::new();
    f.press("Dialog");
    assert!(
        f.drawn("About Snora Workbench"),
        "premise: the dialog is open"
    );
    let inside = f.run_of("About Snora Workbench").center();
    f.rig().click_at(inside);
    f.deliver();
    assert!(
        f.drawn("About Snora Workbench"),
        "a click inside the card leaves it open"
    );
    f.rig().click_at(Point::new(40.0, 700.0));
    f.deliver();
    assert!(
        !f.drawn("About Snora Workbench"),
        "a click on the dim closes it"
    );
}

// ---- 14 to 18, after the flip, by the screen's own sides ---------------------------------------------------------------------

/// **Sidebar moves to the right edge under RTL** (item 14): the rail's first item is in the left half of the window before the
/// flip and in the right half after it. Would not catch: the rail's own order (`sidebar_labels.rs`).
#[test]
fn the_sidebar_is_on_the_left_and_then_on_the_right_after_the_flip() {
    let mut f = Flow::new();
    let before = side(f.run_of("🏠"));
    f.flip();
    assert!(f.drawn("→ LTR"), "premise: the flip happened");
    let after = side(f.run_of("🏠"));
    assert_eq!(
        (before, after),
        (Side::Left, Side::Right),
        "the rail, before and after the flip"
    );
}

/// **Sheet opens at the End edge** (item 5) **and appears on the left under RTL** (item 15): the sheet's text is in the right half
/// before the flip and in the left half after it. Would not catch: the sheet's size (`sheet_geometry.rs`).
#[test]
fn the_sheet_is_on_the_right_and_then_on_the_left_after_the_flip() {
    let mut f = Flow::new();
    f.press("Sheet");
    let before = side(f.run_of("Settings Sheet"));
    f.press("Close sheet");
    f.flip();
    f.press("Sheet");
    let after = side(f.run_of("Settings Sheet"));
    assert_eq!(
        (before, after),
        (Side::Right, Side::Left),
        "the sheet, before and after the flip"
    );
}

/// **Toast TopEnd anchor appears on the left under RTL** (item 16): a toast added at the example's start position is in the right
/// half before the flip and in the left half after it. Would not catch: the other five positions (`mirrored_layout.rs`).
#[test]
fn a_top_end_toast_is_on_the_right_and_then_on_the_left_after_the_flip() {
    let mut f = Flow::new();
    f.press("Toast Lab");
    f.press("Info");
    let before = side(f.run_of("Info toast"));
    f.flip();
    let after = side(f.run_of("Info toast"));
    assert_eq!(
        (before, after),
        (Side::Right, Side::Left),
        "the toast, before and after the flip"
    );
}

/// **Header start/end controls swap sides** (item 17), by the screen's own sides: the File menu (the start) is in the left half and
/// the four buttons at the end are in the right half before the flip, and the other way round after it. A mirror of two frames
/// alone would pass if both were wrong (`mirrored_layout.rs` holds the library header the same way). Would not catch: the header
/// of another application.
#[test]
fn the_headers_start_and_end_controls_swap_sides_after_the_flip() {
    let mut f = Flow::new();
    let ends = |f: &mut Flow, direction_button: &str| {
        [direction_button, "Dialog", "Sheet", "Context menu"]
            .map(|l| (l.to_owned(), side(f.run_of(l))))
    };
    let start = side(f.run_of("File"));
    let end = ends(&mut f, "→ RTL");
    assert_eq!(start, Side::Left, "before: File");
    assert!(
        end.iter().all(|(_, s)| *s == Side::Right),
        "before: the end controls {end:?}"
    );
    f.flip();
    let start = side(f.run_of("File"));
    let end = ends(&mut f, "→ LTR");
    assert_eq!(start, Side::Right, "after: File");
    assert!(
        end.iter().all(|(_, s)| *s == Side::Left),
        "after: the end controls {end:?}"
    );
}

/// **Breadcrumb separator flips from › to ‹ under RTL** (item 18): the frame draws one `›` and no `‹` before the flip, one `‹` and
/// no `›` after it. Would not catch: the order of the crumbs (`mirrored_layout.rs`).
#[test]
fn the_breadcrumb_separator_is_a_right_pointing_and_then_a_left_pointing_after_the_flip() {
    let mut f = Flow::new();
    assert_eq!((f.count("›"), f.count("‹")), (1, 0), "before the flip");
    f.flip();
    assert_eq!((f.count("›"), f.count("‹")), (0, 1), "after the flip");
}

// ---- the keyboard route of the checklist's items (A-5): each control reached by Tab and pressed by Enter ---------------------

/// **Every control of the start page is a Tab stop** (the order is printed with `--nocapture`). Would not catch: the order being
/// a good one, or a control that is a stop and does nothing (the tests below press them).
#[test]
fn the_start_page_is_reached_by_tab() {
    let mut f = Flow::new();
    let n = f.rig().targets().len();
    let order: Vec<String> = (0..n)
        .map(|_| {
            f.tab();
            focused_label(&mut f).unwrap_or_else(|| "(nothing)".into())
        })
        .collect();
    println!("START PAGE TAB ORDER: {order:?}");
    for want in ["File", "→ RTL", "Dialog", "Sheet", "Context menu"] {
        assert!(
            order.iter().any(|l| l == want),
            "{want:?} is not a Tab stop: {order:?}"
        );
    }
}

/// **File menu opens and closes** (item 1), by the keyboard: Enter on the trigger opens it, Escape closes it. Would not catch: the
/// outside click (`menu_overlay.rs`).
#[test]
fn file_menu_opens_by_enter_and_closes_by_escape() {
    let mut f = Flow::new();
    f.tab_to("File");
    f.enter();
    assert!(
        f.drawn("New") && f.drawn("Close menu"),
        "Enter on File opens the menu"
    );
    f.escape();
    assert!(!f.drawn("New"), "Escape closes it");
}

/// **Context menu opens and closes** (item 2), by the keyboard.
#[test]
fn context_menu_opens_by_enter_and_closes_by_escape() {
    let mut f = Flow::new();
    f.tab_to("Context menu");
    f.enter();
    assert!(f.drawn("Action A"), "Enter on Context menu opens it");
    f.escape();
    assert!(!f.drawn("Action A"), "Escape closes it");
}

/// **Dialog opens, close button works** (item 3), by the keyboard: Enter opens it; its Close button, by Tab and Enter, closes it;
/// so does Escape.
#[test]
fn dialog_opens_by_enter_and_closes_by_its_button_or_escape() {
    let mut f = Flow::new();
    f.tab_to("Dialog");
    f.enter();
    assert!(f.drawn("About Snora Workbench"), "Enter on Dialog opens it");
    f.tab_to("Close");
    f.enter();
    assert!(
        !f.drawn("About Snora Workbench"),
        "its Close button, by Enter"
    );
    let mut f = Flow::new();
    f.tab_to("Dialog");
    f.enter();
    f.escape();
    assert!(!f.drawn("About Snora Workbench"), "Escape");
}

/// **Sheet opens, close button works** (item 5), by the keyboard.
#[test]
fn sheet_opens_by_enter_and_closes_by_its_button_or_escape() {
    let mut f = Flow::new();
    f.tab_to("Sheet");
    f.enter();
    assert!(f.drawn("Settings Sheet"), "Enter on Sheet opens it");
    f.tab_to("Close sheet");
    f.enter();
    assert!(!f.drawn("Settings Sheet"), "its Close button, by Enter");
    let mut f = Flow::new();
    f.tab_to("Sheet");
    f.enter();
    f.escape();
    assert!(!f.drawn("Settings Sheet"), "Escape");
}

/// **All five intent buttons add a toast, all six position buttons reanchor** (items 8 and 9), by the keyboard. What an intent
/// button adds is held by its name here, not by the color it draws (F-5, above).
#[test]
fn the_toast_lab_is_driven_by_tab_and_enter() {
    let mut f = Flow::new();
    f.tab_to("Toast Lab");
    f.enter();
    assert!(
        f.drawn("Add by intent:"),
        "the Toast Lab tab opens by Enter"
    );
    for (button, toast) in [
        ("Debug", "Debug toast"),
        ("Info", "Info toast"),
        ("Success", "Success toast"),
        ("Warning", "Warning toast"),
        ("Error", "Error toast"),
    ] {
        f.tab_to(button);
        f.enter();
        assert!(f.drawn(toast), "{button} by Enter adds {toast:?}");
    }
    for (button, position) in [
        ("↖", "TopStart"),
        ("↑", "TopCenter"),
        ("↗", "TopEnd"),
        ("↙", "BottomStart"),
        ("↓", "BottomCenter"),
        ("↘", "BottomEnd"),
    ] {
        f.tab_to(button);
        f.enter();
        assert!(
            f.drawn(&format!("Position: {position}")),
            "{button} by Enter anchors at {position}"
        );
    }
}

/// **Toasts are visible above an open dialog, and the toast's × fires while it is open** (items 6 and 7), by the keyboard: the ×
/// is reached by Tab after the dialog's controls, and Enter on it closes the toast while the dialog stays.
#[test]
fn a_toasts_close_is_reached_by_tab_above_an_open_dialog() {
    let mut f = Flow::new();
    f.tab_to("Toast Lab");
    f.enter();
    f.tab_to("Info");
    f.enter();
    f.tab_to("Dialog");
    f.enter();
    assert!(
        f.drawn("About Snora Workbench") && f.drawn("Info toast"),
        "premise: a dialog and a toast"
    );
    f.tab_to("×");
    f.enter();
    assert!(
        !f.drawn("Info toast"),
        "the toast is closed by Enter on its ×"
    );
    assert!(f.drawn("About Snora Workbench"), "the dialog stays");
}

// ---- the rig ------------------------------------------------------------------------------------------------------------------

/// **`Rig::task` on a task with no work says so** (F-8): a harness that sends many messages meets `Task::none()` (what `update`
/// returns for most of them), and the panic must say what to do. Would not catch: any other panic of the rig.
#[test]
#[should_panic(expected = "this task has no work in it; check `task.units()` first")]
fn a_task_with_no_work_in_it_says_so() {
    let mut f = Flow::new();
    let _ = f.rig().task(iced::Task::<()>::none());
}
