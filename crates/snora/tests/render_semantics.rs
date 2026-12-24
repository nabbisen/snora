//! Render-semantics tests for the Snora engine.
//!
//! These tests verify the runtime behavioral contract of [`snora::render`]:
//! z-stack ordering, backdrop dismissal, modal pointer-blocking, and toast
//! visibility. They use [`iced_test::Simulator`] — a CPU-only headless
//! renderer that runs without a display — so they execute in CI the same way
//! they do locally.
//!
//! # Scope
//!
//! These tests cover the *engine's* behavior. Applications should test their
//! own `update` state-machine logic separately (see the testing guide). Snora
//! deliberately does not ship a public `snora-test` crate; all helpers here
//! are private to this integration-test target.
//!
//! # Harness
//!
//! Every test builds an `AppLayout`, passes it through `snora::render`, feeds
//! the resulting `iced::Element` into a fresh `Simulator`, performs
//! interactions (clicks, point-and-press), and asserts on the `Message`
//! values produced.
//!
//! `Simulator::click(selector)` selects a widget by the text it contains and
//! fires a pointer-press + release at its center.
//!
//! `point_at(Point) + simulate(click())` fires at an arbitrary coordinate,
//! allowing tests to hit the backdrop at a corner where no overlay content
//! sits.
//!
//! # Negative pointer-containment assertions (RFC-084)
//!
//! Every containment test before RFC-084 was **positive**: a button inside
//! an overlay is reachable, a corner click dismisses. None asked whether
//! pointer input that should be *blocked* actually is — which is exactly
//! the shape of bug this crate had four instances of at once.
//!
//! The negative assertions added here are derived from [Law
//! 8](https://nabbisen.github.io/snora/reference/overlay-interaction-semantics.html#law-8--modal-focus-trapping-is-staged-not-shipped)'s
//! own table, specifically its unconditional *"Pointer blocking (backdrop
//! capture) — yes"* row, rather than invented independently — so the suite
//! and the law describe the same claim and cannot drift apart. At minimum,
//! that row implies:
//!
//! * a click inside the dialog does not dismiss it
//!   (`dialog_click_does_not_dismiss_modal`);
//! * a click on a toast's own body does not reach content beneath it
//!   (`toast_body_click_does_not_reach_content_beneath`);
//! * a click on the modal dim, with no close sink, does not reach content
//!   beneath it (`modal_with_no_close_sink_still_blocks_pointer_at_dim`) —
//!   Law 5 says a missing sink omits the *dismiss message*, not the
//!   *containment*, and before RFC-084 it wrongly omitted both.
//!
//! Two more were added while measuring, not because the minimum list named
//! them: wheel-scroll is a second pointer-input kind the same "yes" row
//! covers, tested separately for both the with-sink and no-sink dims
//! (`modal_dim_with_close_sink_blocks_wheel_scroll`,
//! `modal_with_no_close_sink_also_blocks_wheel_scroll`) since scroll and
//! click are captured by different mechanisms in this codebase (see their
//! doc comments) and neither should be assumed from the other.
//!
//! **What Law 8 does not imply, and is deliberately not tested here:**
//! its other two rows — keyboard dismissal and focus trapping/zone
//! navigation — are a different axis (keyboard focus, not pointer
//! containment) that RFC-084 explicitly does not touch; they are Law 7's
//! and RFC-060's concerns respectively, already covered where those are
//! tested.

use iced::widget::{button, center, container, mouse_area, space, text};
use iced::{Element, Length, Point};
use iced_test::simulator;

use snora::{AppLayout, Dialog, Sheet, SheetEdge, SheetSize, Toast, ToastIntent, render};

// ---------------------------------------------------------------------------
// Shared message type for all render-semantics tests.
// ---------------------------------------------------------------------------

/// The glyph the toast's close button draws: "×" in every build (RFC-139).
///
/// **Test-local on purpose (RFC-101 Q-3).** An integration test sees only
/// snora's public API, so sharing a constant with the implementation would
/// mean adding a public item to carry a glyph for a test's convenience —
/// what RFC-099's review declined when its fit test mirrored `RAIL_WIDTH`
/// rather than making it public.
///
/// **The two tests below assert reachability**, not which glyph is drawn:
/// that the close button can be found and pressed above a modal, and under
/// RTL. Which glyph it is belongs to
/// `toast_close_button.rs::close_button_draws_the_text_glyph_in_every_build`.
///
/// No font is loaded here, and none is needed: `find` matches a text
/// widget by its **content**, not by whether the font can draw it.
const TOAST_CLOSE_GLYPH: &str = "×";

#[derive(Debug, Clone, PartialEq, Eq)]
enum Msg {
    BodyPressed,
    CloseMenus,
    CloseModals,
    DialogOk,
    SheetAction,
    DismissToast(u64),
    MenuItem,
}

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

fn btn<'a>(label: &'static str, msg: Msg) -> Element<'a, Msg> {
    button(text(label)).on_press(msg).into()
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

/// Body button is reachable when no overlays are present.
///
/// Verifies: skeleton (layer 0) receives clicks.
#[test]
fn body_button_reachable_without_overlays() {
    let layout = AppLayout::new(btn("body", Msg::BodyPressed));
    let element = render(layout);

    let mut ui = simulator(element);
    ui.click("body").expect("body button should be findable");
    let msgs: Vec<Msg> = ui.into_messages().collect();

    assert_eq!(msgs, vec![Msg::BodyPressed]);
}

/// Outside click on a modal dim backdrop emits `on_close_modals`.
///
/// Verifies: layer 4 (modal backdrop with click sink) is installed when a
/// dialog is present and `on_close_modals` is wired.
#[test]
fn outside_click_on_modal_emits_close_modals() {
    let dialog: Dialog<Element<Msg>, Msg> = Dialog::new(btn("OK", Msg::DialogOk));
    let layout = AppLayout::new(btn("body", Msg::BodyPressed))
        .dialog(dialog)
        .on_close_modals(Msg::CloseModals);
    let element = render(layout);

    let mut ui = simulator(element);
    // Click a corner far from the centered dialog content.
    ui.point_at(Point::new(4.0, 4.0));
    let _ = ui.simulate(iced_test::simulator::click());
    let msgs: Vec<Msg> = ui.into_messages().collect();

    assert!(
        msgs.contains(&Msg::CloseModals),
        "corner click should produce CloseModals; got {msgs:?}",
    );
}

/// Dialog content button is reachable while a modal is open.
///
/// Verifies: layer 5 (dialog) is rendered above the dim; interactive
/// content inside the dialog fires its own message.
#[test]
fn dialog_content_button_reachable() {
    let dialog: Dialog<Element<Msg>, Msg> = Dialog::new(center(btn("OK", Msg::DialogOk)).into());
    let layout = AppLayout::new(btn("body", Msg::BodyPressed))
        .dialog(dialog)
        .on_close_modals(Msg::CloseModals);
    let element = render(layout);

    let mut ui = simulator(element);
    ui.click("OK").expect("dialog OK button should be findable");
    let msgs: Vec<Msg> = ui.into_messages().collect();

    assert_eq!(
        msgs,
        vec![Msg::DialogOk],
        "clicking dialog content should produce DialogOk only",
    );
}

/// A click inside the dialog — on its own padding or plain text, not on any
/// interactive content — must not dismiss the modal (RFC-084 F-01).
///
/// Before the fix: `render_dialog` wraps content in `center(...)` with no
/// `opaque`, so a click that the content itself does not capture falls
/// through the dialog layer to the modal backdrop beneath it and fires
/// `on_close_modals` — a click on the dialog's own body dismisses it.
///
/// Verifies Law 8 ("pointer blocking — yes"): the dialog is part of what
/// pointer input must not fall through, not just the backdrop.
#[test]
fn dialog_click_does_not_dismiss_modal() {
    let content: Element<Msg> = container(text("Are you sure…")).padding(80).into();
    let dialog: Dialog<Element<Msg>, Msg> = Dialog::new(content);
    let layout = AppLayout::new(btn("body", Msg::BodyPressed))
        .dialog(dialog)
        .on_close_modals(Msg::CloseModals);
    let element = render(layout);

    let mut ui = simulator(element);
    // Dead centre of the default 1024x768 window — inside the dialog's
    // padded content, not on any interactive widget.
    ui.point_at(Point::new(512.0, 384.0));
    let _ = ui.simulate(iced_test::simulator::click());
    let msgs: Vec<Msg> = ui.into_messages().collect();

    assert!(
        !msgs.contains(&Msg::CloseModals),
        "a click inside the dialog's own content must not dismiss it; got {msgs:?}",
    );
}

/// When `on_close_modals` is `None`, outside click produces no dismiss message.
///
/// Verifies Law 5 (RFC-011-E): missing close sink omits the backdrop click
/// capture but still renders the content. The dialog remains visible (its
/// button is still findable).
#[test]
fn no_close_sink_means_no_dismiss_but_content_renders() {
    let dialog: Dialog<Element<Msg>, Msg> = Dialog::new(btn("OK", Msg::DialogOk));
    let layout = AppLayout::new(btn("body", Msg::BodyPressed)).dialog(dialog);
    // on_close_modals intentionally absent.
    let element = render(layout);

    let mut ui = simulator(element);

    // Corner click should not produce CloseModals.
    ui.point_at(Point::new(4.0, 4.0));
    let _ = ui.simulate(iced_test::simulator::click());
    let msgs_after_corner: Vec<Msg> = ui.into_messages().collect();
    assert!(
        !msgs_after_corner.contains(&Msg::CloseModals),
        "no close sink → corner click must not produce CloseModals; got {msgs_after_corner:?}",
    );

    // Dialog content still renders.
    let rebuild: Dialog<Element<Msg>, Msg> = Dialog::new(btn("OK", Msg::DialogOk));
    let layout2 = AppLayout::new(btn("body", Msg::BodyPressed)).dialog(rebuild);
    let element2 = render(layout2);
    let mut ui2 = simulator(element2);
    ui2.find("OK")
        .expect("dialog content should still be renderable with no close sink");
}

/// A modal with no `on_close_modals` sink must still block pointer input
/// from reaching content beneath it (RFC-084 F-02 / Law 8).
///
/// Before the fix: `dim_without_capture` is a plain `container(space())` —
/// it neither captures clicks nor reports a `mouse_interaction`, so a click
/// over the dim reaches whatever is beneath it. This contradicts Law 8's
/// unconditional "Pointer blocking — yes": blocking must not depend on
/// whether a dismiss message was provided.
///
/// The body is a full-window `mouse_area` (rather than a small `button`) so
/// a click at any point within the window tests capture, independent of
/// where a button widget would happen to lay itself out.
#[test]
fn modal_with_no_close_sink_still_blocks_pointer_at_dim() {
    let body: Element<Msg> = mouse_area(space().width(Length::Fill).height(Length::Fill))
        .on_press(Msg::BodyPressed)
        .into();
    let dialog: Dialog<Element<Msg>, Msg> = Dialog::new(btn("OK", Msg::DialogOk));
    let layout = AppLayout::new(body).dialog(dialog);
    // on_close_modals intentionally absent.
    let element = render(layout);

    let mut ui = simulator(element);
    // Corner, away from the centered dialog content — over the dim only.
    ui.point_at(Point::new(4.0, 4.0));
    let _ = ui.simulate(iced_test::simulator::click());
    let msgs: Vec<Msg> = ui.into_messages().collect();

    assert!(
        !msgs.contains(&Msg::BodyPressed),
        "a modal dim with no close sink must still block pointer input \
         from reaching content beneath it; got {msgs:?}",
    );
}

/// Measures whether the modal dim blocks wheel-scroll input the same way
/// it blocks clicks (RFC-084 F-03 / Q-2). Same cause as F-02, different
/// input: measured, not assumed, and the first reading of the source was
/// wrong. `opaque`'s own `update` only captures
/// `mouse::Event::ButtonPressed` (checked via `is_mouse_press`) — reading
/// only that method suggests it would not stop `WheelScrolled`. But
/// `iced_widget::Stack::update` dispatches top-down and, after each layer,
/// checks that layer's `mouse_interaction()`: if it is not `None` while the
/// cursor is over it, the cursor **levitates** for every layer beneath —
/// which makes `cursor.is_over(...)` false for them, for *any* event, not
/// only the one that triggered the check. `opaque`'s `mouse_interaction`
/// unconditionally returns `Idle` (never `None`) whenever hovered, so it
/// triggers this regardless of event type. The empirical test below (run
/// against the F-01/F-02 fix, before any scroll-specific change) confirmed
/// this: it failed as "known gap" on first write and had to be corrected —
/// see its own doc comment.
///
/// **With a close sink**, `dim_backdrop`'s `mouse_area` is additionally
/// given an explicit `on_scroll` handler using the same message it already
/// has for `on_press` (`Message: Clone` is already required there) —
/// `mouse_area` does *not* get the same unconditional `mouse_interaction`
/// treatment `opaque` does (its own `mouse_interaction` only overrides when
/// `.interaction(...)` was explicitly set, which this call site does not
/// do), so it needs the explicit handler rather than inheriting capture
/// from Stack's dispatch.
#[test]
fn modal_dim_with_close_sink_blocks_wheel_scroll() {
    let body: Element<Msg> = mouse_area(space().width(Length::Fill).height(Length::Fill))
        .on_scroll(|_delta| Msg::BodyPressed)
        .into();
    let dialog: Dialog<Element<Msg>, Msg> = Dialog::new(btn("OK", Msg::DialogOk));
    let layout = AppLayout::new(body)
        .dialog(dialog)
        .on_close_modals(Msg::CloseModals);
    let element = render(layout);

    let mut ui = simulator(element);
    ui.point_at(Point::new(4.0, 4.0));
    let _ = ui.simulate([iced::Event::Mouse(iced::mouse::Event::WheelScrolled {
        delta: iced::mouse::ScrollDelta::Lines { x: 0.0, y: 1.0 },
    })]);
    let msgs: Vec<Msg> = ui.into_messages().collect();

    assert!(
        !msgs.contains(&Msg::BodyPressed),
        "modal dim with a close sink must also block wheel scroll from \
         reaching content beneath it; got {msgs:?}",
    );
}

/// A modal with **no** close sink also blocks wheel-scroll input, the same
/// as it blocks clicks (RFC-084 F-03 / Q-2).
///
/// **This is the corrected version of a wrong first assumption**, kept
/// visible rather than quietly rewritten: reading only `opaque`'s own
/// `update` method (it checks for `ButtonPressed` and nothing else)
/// suggested scroll would fall through here uncaught, the same as the
/// `mouse_area`-without-`on_scroll` case. Written first as a "known,
/// deferred gap" test asserting exactly that. **It failed on the very
/// first run** — the actual result was `[]`, not `[BodyPressed]` — which is
/// what measuring instead of assuming is for. The real mechanism is
/// `iced_widget::Stack`'s own dispatch: it consults each layer's
/// `mouse_interaction()` after every event, not just clicks, and `opaque`
/// reports non-`None` interaction unconditionally whenever hovered — see
/// the sibling test's doc comment for the full mechanism. `opaque`'s
/// click-only-looking `update` method was never the whole story.
#[test]
fn modal_with_no_close_sink_also_blocks_wheel_scroll() {
    let body: Element<Msg> = mouse_area(space().width(Length::Fill).height(Length::Fill))
        .on_scroll(|_delta| Msg::BodyPressed)
        .into();
    let dialog: Dialog<Element<Msg>, Msg> = Dialog::new(btn("OK", Msg::DialogOk));
    let layout = AppLayout::new(body).dialog(dialog);
    // on_close_modals intentionally absent.
    let element = render(layout);

    let mut ui = simulator(element);
    ui.point_at(Point::new(4.0, 4.0));
    let _ = ui.simulate([iced::Event::Mouse(iced::mouse::Event::WheelScrolled {
        delta: iced::mouse::ScrollDelta::Lines { x: 0.0, y: 1.0 },
    })]);
    let msgs: Vec<Msg> = ui.into_messages().collect();

    assert!(
        !msgs.contains(&Msg::BodyPressed),
        "a modal dim with no close sink must also block wheel scroll from \
         reaching content beneath it; got {msgs:?}",
    );
}

/// A click on a toast's own body — its title or message text, not the `×`
/// button — must not reach content beneath it (RFC-084 F-04 / Law 8).
///
/// Before the fix: `render_single_toast`'s outer `container(body)` has no
/// capture; only the `×` button captures, because it is a button. A click
/// anywhere else on the toast surface falls through to whatever renders
/// beneath it. The body here is a full-window `mouse_area` so the test does
/// not depend on exactly where the toast anchors on screen.
#[test]
fn toast_body_click_does_not_reach_content_beneath() {
    let body: Element<Msg> = mouse_area(space().width(Length::Fill).height(Length::Fill))
        .on_press(Msg::BodyPressed)
        .into();
    let toast = Toast::new(
        7,
        ToastIntent::Info,
        "Saved",
        "All good.",
        Msg::DismissToast(7),
    );
    let layout = AppLayout::new(body).toasts(vec![toast]);
    let element = render(layout);

    let mut ui = simulator(element);
    ui.click("Saved")
        .expect("toast title text should be findable");
    let msgs: Vec<Msg> = ui.into_messages().collect();

    assert!(
        !msgs.contains(&Msg::BodyPressed),
        "a click on the toast's own body must not reach content beneath it; got {msgs:?}",
    );
}

/// Toast dismiss button fires its message even while a modal is open.
///
/// Verifies Law 6 (RFC-011-E): toasts (layer 7) render above modal state
/// (layers 4–6) and remain interactive during a modal workflow.
#[test]
fn toast_dismiss_reachable_above_modal() {
    let toast = Toast::new(
        7,
        ToastIntent::Info,
        "Saved",
        "All good.",
        Msg::DismissToast(7),
    );
    let dialog: Dialog<Element<Msg>, Msg> = Dialog::new(btn("OK", Msg::DialogOk));
    let layout = AppLayout::new(btn("body", Msg::BodyPressed))
        .dialog(dialog)
        .on_close_modals(Msg::CloseModals)
        .toasts(vec![toast]);
    let element = render(layout);

    let mut ui = simulator(element);
    ui.click(TOAST_CLOSE_GLYPH)
        .expect("the toast close button should be findable above the modal");
    let msgs: Vec<Msg> = ui.into_messages().collect();

    assert!(
        msgs.contains(&Msg::DismissToast(7)),
        "toast dismiss should fire even while a modal is present; got {msgs:?}",
    );
}

/// Sheet content is reachable (sheet body uses `opaque`, preventing click
/// fall-through to the modal dim).
///
/// This also implicitly verifies z-order: sheet (layer 6) renders above
/// the modal dim (layer 4), and the `opaque` wrapper captures clicks.
#[test]
fn sheet_content_button_reachable() {
    let sheet: Sheet<Element<Msg>, Msg> =
        Sheet::new(btn("Sheet action", Msg::SheetAction)).at(SheetEdge::Bottom);
    let layout = AppLayout::new(btn("body", Msg::BodyPressed))
        .sheet(sheet)
        .on_close_modals(Msg::CloseModals);
    let element = render(layout);

    let mut ui = simulator(element);
    ui.click("Sheet action")
        .expect("sheet action button should be findable");
    let msgs: Vec<Msg> = ui.into_messages().collect();

    assert_eq!(
        msgs,
        vec![Msg::SheetAction],
        "clicking sheet content should produce SheetAction only",
    );
}

/// **G16 (A3-023): a click in a sheet's body reaches neither the dim nor the page.** A sheet of text and empty space (no control
/// anywhere in it), with `on_close_modals` wired, over a page that is one big press target: a click inside the sheet publishes
/// no `CloseModals` and no `BodyPressed`. (Only the `opaque` wrapper keeps a sheet's own empty area from being the dim.)
/// Premise: a click above the sheet, on the dim, does publish `CloseModals`, so the sink is live.
#[test]
fn a_click_in_a_sheets_body_reaches_neither_the_dim_nor_the_page() {
    let build = || {
        let page: Element<Msg> = mouse_area(space().width(Length::Fill).height(Length::Fill))
            .on_press(Msg::BodyPressed)
            .into();
        let content: Element<Msg> = container(text("Sheet text"))
            .width(Length::Fill)
            .height(Length::Fill)
            .into();
        let sheet: Sheet<Element<Msg>, Msg> = Sheet::new(content)
            .at(SheetEdge::Bottom)
            .with_size(SheetSize::Ratio(0.5));
        render(
            AppLayout::new(page)
                .sheet(sheet)
                .on_close_modals(Msg::CloseModals),
        )
    };
    let click = |at: Point| -> Vec<Msg> {
        let mut ui = simulator(build());
        ui.point_at(at);
        let _ = ui.simulate(iced_test::simulator::click());
        ui.into_messages().collect()
    };
    // The default window is 1024 x 768: the sheet is the bottom half.
    assert_eq!(
        click(Point::new(512.0, 100.0)),
        vec![Msg::CloseModals],
        "the premise: a click on the dim, above the sheet, closes it"
    );
    let inside = click(Point::new(512.0, 600.0));
    assert!(
        inside.is_empty(),
        "a click in the sheet's own body published {inside:?}: it reached the dim or the page"
    );
}

// ---------------------------------------------------------------------------
// v0.17 expansion — RTL / LayoutDirection integration coverage
// ---------------------------------------------------------------------------

/// Sheet content is reachable when `LayoutDirection::Rtl` is active.
///
/// Under RTL the `End` edge resolves to the left physical side. The
/// engine must still render the sheet content and make it interactive.
/// This test verifies that direction mirroring does not break the
/// interactive surface of a sheet overlay.
///
/// Verifies: ABDD render path — `SheetEdge::End` under RTL.
#[test]
fn sheet_end_edge_reachable_under_rtl() {
    use snora::LayoutDirection;
    let sheet: Sheet<Element<Msg>, Msg> =
        Sheet::new(btn("RTL Sheet", Msg::SheetAction)).at(SheetEdge::End);
    let layout = AppLayout::new(btn("body", Msg::BodyPressed))
        .sheet(sheet)
        .direction(LayoutDirection::Rtl)
        .on_close_modals(Msg::CloseModals);
    let element = render(layout);

    let mut ui = simulator(element);
    ui.find("RTL Sheet")
        .expect("sheet content must be findable under RTL direction");
    ui.click("RTL Sheet")
        .expect("sheet action button should be clickable under RTL");
    let msgs: Vec<Msg> = ui.into_messages().collect();

    assert!(
        msgs.contains(&Msg::SheetAction),
        "sheet button must fire SheetAction under RTL layout; got {msgs:?}",
    );
}

/// Toast dismiss button is reachable when `LayoutDirection::Rtl` is active.
///
/// Under RTL `ToastPosition::TopEnd` anchors toasts to the top-left corner.
/// The horizontal mirroring must not interfere with the dismiss button's
/// interactivity.
///
/// Verifies: ABDD render path — toast dismiss under RTL.
#[test]
fn toast_dismiss_reachable_under_rtl() {
    use snora::{LayoutDirection, ToastPosition};
    let toast = Toast::new(
        42,
        ToastIntent::Success,
        "Done",
        "Task complete.",
        Msg::DismissToast(42),
    );
    let layout = AppLayout::new(btn("body", Msg::BodyPressed))
        .toasts(vec![toast])
        .toast_position(ToastPosition::TopEnd)
        .direction(LayoutDirection::Rtl);
    let element = render(layout);

    let mut ui = simulator(element);
    ui.click(TOAST_CLOSE_GLYPH)
        .expect("the toast close button should be findable under RTL");
    let msgs: Vec<Msg> = ui.into_messages().collect();

    assert!(
        msgs.contains(&Msg::DismissToast(42)),
        "toast dismiss must fire under RTL direction; got {msgs:?}",
    );
}

/// A click on a toast's own body must not reach content beneath it under
/// RTL — gate 5's last positive-only dimension.
///
/// Mirrors [`toast_body_click_does_not_reach_content_beneath`] exactly,
/// with `LayoutDirection::Rtl` and `ToastPosition::TopEnd` added so the
/// toast actually moves to the opposite side. RTL mirrors layout
/// geometry; the containment wrapper (`opaque`) is itself
/// direction-agnostic, but the wrapper's *position* is not — every other
/// containment test in this suite runs LTR, so a containment wrapper
/// mispositioned only under a mirrored layout would pass all of them.
/// Both existing RTL tests
/// ([`sheet_end_edge_reachable_under_rtl`],
/// [`toast_dismiss_reachable_under_rtl`]) assert only reachability, the
/// exact shape that let gate 5 stay wrongly ✅ for 24 minors (RFC-084)
/// before three of its four dimensions gained negative coverage. This is
/// the fourth.
#[test]
fn toast_body_click_does_not_reach_content_beneath_under_rtl() {
    use snora::{LayoutDirection, ToastPosition};
    let body: Element<Msg> = mouse_area(space().width(Length::Fill).height(Length::Fill))
        .on_press(Msg::BodyPressed)
        .into();
    let toast = Toast::new(
        7,
        ToastIntent::Info,
        "Saved",
        "All good.",
        Msg::DismissToast(7),
    );
    let layout = AppLayout::new(body)
        .toasts(vec![toast])
        .toast_position(ToastPosition::TopEnd)
        .direction(LayoutDirection::Rtl);
    let element = render(layout);

    let mut ui = simulator(element);
    ui.click("Saved")
        .expect("toast title text should be findable under RTL");
    let msgs: Vec<Msg> = ui.into_messages().collect();

    assert!(
        !msgs.contains(&Msg::BodyPressed),
        "a click on the toast's own body must not reach content beneath it \
         under RTL; got {msgs:?}",
    );
}

/// Context menu content (layer 3) is findable and interactive.
///
/// Verifies: the `context_menu` field uses a separate code path from
/// `header_menu` in render.rs (both are pushed after the menu backdrop
/// but as distinct stack entries). This test confirms layer 3 renders
/// correctly and does not regress if the push order changes.
#[test]
fn context_menu_content_reachable() {
    let context_el: Element<Msg> = btn("Context action", Msg::DialogOk);
    let layout = AppLayout::new(btn("body", Msg::BodyPressed))
        .context_menu(context_el)
        .on_close_menus(Msg::CloseMenus);
    let element = render(layout);

    let mut ui = simulator(element);
    ui.find("Context action")
        .expect("context_menu content must be findable (layer 3)");
    ui.click("Context action")
        .expect("context_menu content must be clickable");
    let msgs: Vec<Msg> = ui.into_messages().collect();

    assert!(
        msgs.contains(&Msg::DialogOk),
        "context_menu action must fire; got {msgs:?}",
    );
}

/// Outside click emits `on_close_menus` when a menu is open and no modal
/// is present.
///
/// Verifies: layer 1 (menu backdrop) dispatches `on_close_menus` on any
/// click outside the menu area.
#[test]
fn outside_click_on_menu_emits_close_menus() {
    // A menu element rendered at a fixed position (top-left corner area).
    // The backdrop covers the whole window; clicking the opposite corner
    // should hit the backdrop.
    let menu_el: Element<Msg> = btn("File item", Msg::BodyPressed);
    let layout = AppLayout::new(btn("body", Msg::BodyPressed))
        .header_menu(menu_el)
        .on_close_menus(Msg::CloseMenus);
    let element = render(layout);

    let mut ui = simulator(element);
    // Click a point far from where a menu item would typically render.
    ui.point_at(Point::new(4.0, 500.0));
    let _ = ui.simulate(iced_test::simulator::click());
    let msgs: Vec<Msg> = ui.into_messages().collect();

    assert!(
        msgs.contains(&Msg::CloseMenus),
        "outside click with menu open should produce CloseMenus; got {msgs:?}",
    );
}

/// A header menu with no `on_close_menus` sink still renders and is
/// findable — Law 5's menu-side claim: the transparent outside-click
/// backdrop is omitted, but the menu content is not.
///
/// The modal-side version of this exact claim was a shipped Critical
/// (RFC-084 F-02: a modal shown with no `on_close_modals` handler
/// blocked nothing at all). Checked here for the first time on the menu
/// side (RFC-096), which had never been constructed in any test.
#[test]
fn menu_with_no_close_sink_still_renders() {
    let menu_el: Element<Msg> = btn("File item", Msg::MenuItem);
    let layout = AppLayout::new(btn("body", Msg::BodyPressed)).header_menu(menu_el);
    // on_close_menus intentionally absent.
    let element = render(layout);

    let mut ui = simulator(element);
    ui.find("File item")
        .expect("menu content should still render with no close sink");
}

/// When both dialog and sheet are present, both render and both contain
/// interactive content.
///
/// Verifies Law 3 (RFC-011-E): dialog+sheet coexistence is supported.
/// The sheet (layer 6) is above the dialog (layer 5); both wrap their
/// content in `opaque` (RFC-084), so each captures clicks within its own
/// area regardless of which is on top. We verify the sheet content is
/// findable and clickable in this coexistence layout specifically.
#[test]
fn dialog_and_sheet_coexist_sheet_content_reachable() {
    let dialog: Dialog<Element<Msg>, Msg> = Dialog::new(btn("Dialog btn", Msg::DialogOk));
    let sheet: Sheet<Element<Msg>, Msg> =
        Sheet::new(btn("Sheet action", Msg::SheetAction)).at(SheetEdge::Bottom);
    let layout = AppLayout::new(btn("body", Msg::BodyPressed))
        .dialog(dialog)
        .sheet(sheet)
        .on_close_modals(Msg::CloseModals);
    let element = render(layout);

    let mut ui = simulator(element);
    // Sheet content must be findable (sheet is topmost modal surface).
    ui.find("Sheet action")
        .expect("sheet content must be findable when both dialog and sheet are present");
    ui.click("Sheet action")
        .expect("sheet action button should be clickable");
    let msgs: Vec<Msg> = ui.into_messages().collect();

    assert!(
        msgs.contains(&Msg::SheetAction),
        "sheet button click must produce SheetAction in coexistence layout; got {msgs:?}",
    );
}

/// Dialog (layer 5) and sheet (layer 6) actually overlap here — unlike
/// [`dialog_and_sheet_coexist_sheet_content_reachable`], whose centered
/// dialog and bottom-edge sheet never occupy the same screen space and
/// so cannot distinguish push order between the two (RFC-094 Unit 1's
/// own finding: that test proves both are reachable, not that layer 6
/// paints over layer 5).
///
/// A near-full-height sheet (`SheetSize::Ratio(1.0)`, `SheetEdge::Bottom`
/// — the sheet's own `Length::Fill` width plus a spacer portion of 1 vs.
/// the sheet's 100, see `render.rs`'s `portions`) covers the dialog's
/// own button location. The sheet's opaque surface, pushed after the
/// dialog's in `render_with_style`, must intercept a click aimed at the
/// dialog before it reaches the button beneath it — this is the
/// **order** claim itself, not a consequence of one, RFC-094's z-stack
/// row can name again once this exists.
#[test]
fn sheet_renders_above_dialog_when_both_overlap() {
    let dialog: Dialog<Element<Msg>, Msg> = Dialog::new(btn("Dialog btn", Msg::DialogOk));
    let sheet: Sheet<Element<Msg>, Msg> = Sheet::new(btn("Sheet action", Msg::SheetAction))
        .at(SheetEdge::Bottom)
        .with_size(SheetSize::Ratio(1.0));
    let layout = AppLayout::new(btn("body", Msg::BodyPressed))
        .dialog(dialog)
        .sheet(sheet)
        .on_close_modals(Msg::CloseModals);
    let element = render(layout);

    let mut ui = simulator(element);
    ui.click("Dialog btn").expect(
        "dialog button must still be findable in the tree, even though \
         the overlapping sheet covers it",
    );
    let msgs: Vec<Msg> = ui.into_messages().collect();

    assert!(
        !msgs.contains(&Msg::DialogOk),
        "a click aimed at the dialog, where an overlapping sheet also \
         renders, must be captured by the sheet (pushed after the \
         dialog) rather than reaching the dialog's own button; got {msgs:?}",
    );
}

/// A header menu and a modal (dialog) present at the same time —
/// checked here for the first time (RFC-094 Unit 2's own closing note:
/// no test in this suite previously constructed the two together at
/// all, so what was unverified was not their relative order but
/// whether the combination even works).
///
/// Nothing is broken, and this confirms
/// [Law 2](https://nabbisen.github.io/snora/reference/overlay-interaction-semantics.html#law-2--menus-are-lightweight-and-below-modal-state)'s
/// claim rather than assuming it: *"modal state dominates menus
/// visually and interactively."* Both render — the menu item and the
/// dialog button are both findable in the tree — but only the dialog is
/// interactively reachable: the menu backdrop and content (layers 1–2)
/// sit beneath the modal dim (layer 4), so a click aimed at the menu
/// item is captured by the dim instead and produces `CloseModals`
/// rather than the menu's own message, while the dialog (layer 5, above
/// the dim) fires normally.
#[test]
fn menu_and_modal_together_menu_is_dominated_but_dialog_still_works() {
    let menu_el: Element<Msg> = btn("File item", Msg::MenuItem);
    let dialog: Dialog<Element<Msg>, Msg> = Dialog::new(btn("Dialog btn", Msg::DialogOk));
    let layout = AppLayout::new(btn("body", Msg::BodyPressed))
        .header_menu(menu_el)
        .on_close_menus(Msg::CloseMenus)
        .dialog(dialog)
        .on_close_modals(Msg::CloseModals);
    let element = render(layout);

    let mut ui = simulator(element);
    ui.find("File item")
        .expect("menu item must still render even though a modal is also present");
    ui.click("File item")
        .expect("menu item must still be findable in the tree");
    let menu_click_msgs: Vec<Msg> = ui.into_messages().collect();
    assert!(
        !menu_click_msgs.contains(&Msg::MenuItem),
        "a click aimed at the menu item must be captured by the modal \
         dim above it (Law 2: modal dominates menus interactively), not \
         reach the menu's own message; got {menu_click_msgs:?}",
    );
    assert!(
        menu_click_msgs.contains(&Msg::CloseModals),
        "the intercepted click should land on the modal dim, producing \
         its own close message; got {menu_click_msgs:?}",
    );

    // The dialog itself, above the dim, must remain fully interactive —
    // the menu's mere presence does not also break the modal.
    let element = render(
        AppLayout::new(btn("body", Msg::BodyPressed))
            .header_menu(btn("File item", Msg::MenuItem))
            .on_close_menus(Msg::CloseMenus)
            .dialog(Dialog::new(btn("Dialog btn", Msg::DialogOk)))
            .on_close_modals(Msg::CloseModals),
    );
    let mut ui = simulator(element);
    ui.click("Dialog btn")
        .expect("dialog content must be clickable while a menu is also present");
    let dialog_click_msgs: Vec<Msg> = ui.into_messages().collect();
    assert!(
        dialog_click_msgs.contains(&Msg::DialogOk),
        "dialog must remain fully interactive when a menu is also \
         present; got {dialog_click_msgs:?}",
    );
}

// ---- P38 (C3-P-15): snora caps nothing; every list-taking prefab draws every item ------------------------------

#[cfg(feature = "widgets")]
mod common;

#[cfg(feature = "widgets")]
mod every_item {
    use super::common::removal::Rig;
    use iced::Element;
    use snora::LayoutDirection::Ltr;
    use snora::{
        BreadcrumbAction, Crumb, Icon, Menu, MenuAction, MenuItem, SideBar, SideBarItem, Tab,
        TabAction, TabBar,
    };

    /// How many items each prefab is given: far more than any of them shows in an 800 x 600 window.
    const N: usize = 1_000;

    #[derive(Debug, Clone, PartialEq)]
    enum Msg {
        Tab(TabAction<usize>),
        Crumb(BreadcrumbAction<usize>),
        Menu(MenuAction<usize, usize>),
        Go(usize),
        Pick(String),
        Open(bool),
    }
    static ON_TAB: fn(TabAction<usize>) -> Msg = Msg::Tab;
    static ON_CRUMB: fn(BreadcrumbAction<usize>) -> Msg = Msg::Crumb;
    static ON_MENU: fn(MenuAction<usize, usize>) -> Msg = Msg::Menu;

    fn label(i: usize) -> String {
        format!("Item {i}")
    }

    /// How many of `Item 0` .. `Item 999` the tree reports a text for, each counted once, and how many focus targets
    /// it has.
    fn drawn(element: Element<'static, Msg>) -> (usize, usize) {
        let mut rig = Rig::new(element);
        let runs = rig.text_runs();
        let found = (0..N)
            .filter(|i| runs.iter().any(|(t, _)| *t == label(*i)))
            .count();
        (found, rig.targets().len())
    }

    /// **P38 (C3-P-15). snora caps nothing: each list-taking prefab draws every item it is passed**
    /// (`performance-envelope.md`). 1,000 items to each; the tree reports a text for every one of `Item 0` .. `Item 999`, and the focus targets are written out
    /// from each prefab's keyboard route (`docs/src/keyboard.md` and the rustdoc):
    ///
    /// | prefab | targets |
    /// |---|---|
    /// | tab bar | 1,000: each tab |
    /// | breadcrumb | 999: each ancestor; the leaf is plain text |
    /// | side bar | 1,000: each item |
    /// | menu, open (`render_menu`) | 1,001: the trigger and each item |
    /// | select, open | 1,001: the select and each option |
    /// | radio group | 1: the group is one stop |
    ///
    /// **The sentence this holds** (`docs/src/reference/performance-envelope.md`, since `9aad88a`): "the list prefabs
    /// (tab bar, breadcrumb, side bar, menu, select, radio group) render every item the caller passes". The six rows
    /// above are exactly that list.
    ///
    /// **The toast stack is not here, on purpose:** the same page names it as the one exception. It shows the newest
    /// toasts that fit whole and the others wait (`04-toasts.md`, `snora-interaction/src/toast_stack.rs`); 1,000 toasts
    /// in an 800 x 600 window draw 7. That rule is held by `toast_overflow.rs`.
    ///
    /// **What it would not catch:** an item laid out but drawn outside what a reader can scroll to (this reads the
    /// tree, not the pixels), and a cap above 1,000.
    #[test]
    fn each_list_taking_prefab_but_the_toast_stack_draws_all_1000_items() {
        let tabs = snora::widget::app_tab_bar(
            TabBar {
                tabs: (0..N)
                    .map(|i| Tab {
                        id: i,
                        label: label(i),
                        icon: None,
                    })
                    .collect(),
                active: 0,
            },
            &ON_TAB,
            Ltr,
        );
        let side_bar = snora::widget::app_side_bar(
            SideBar {
                items: (0..N)
                    .map(|i| SideBarItem {
                        view_id: i,
                        icon: Icon::Text("•".into()),
                        tooltip: label(i),
                        on_press: Msg::Go(i),
                    })
                    .collect(),
                active: 0,
            },
            Ltr,
        );
        let menu = snora::widget::render_menu(
            Menu {
                id: 0,
                label: "File".into(),
                icon: None,
                items: (0..N)
                    .map(|i| MenuItem {
                        menu_id: 0,
                        id: i,
                        label: label(i),
                        icon: None,
                    })
                    .collect(),
            },
            &ON_MENU,
            true,
            Ltr,
        );
        let options: Vec<String> = (0..N).map(label).collect();
        let select: Element<'static, Msg> = snora::select(options.clone(), None, Msg::Pick, Ltr)
            .opened(true)
            .on_open_change(Msg::Open)
            .into();
        let radios: Element<'static, Msg> =
            snora::radio_group(options, None, Msg::Pick, Ltr).into();

        for (prefab, element, targets) in [
            ("tab bar", tabs, N),
            // The breadcrumb has its own test below: its leaf is no button, so it is 999 targets, not 1000.
            ("side bar", side_bar, N),
            ("menu, open", menu, N + 1),
            ("select, open", select, N + 1),
            ("radio group", radios, 1),
        ] {
            let (found, got) = drawn(element);
            assert_eq!(
                found, N,
                "{prefab}: {found} of the {N} items passed are drawn: snora caps nothing, and every item passed is drawn"
            );
            assert_eq!(
                got, targets,
                "{prefab}: {got} focus targets for {N} items, {targets} expected"
            );
        }
    }

    /// **A breadcrumb of 1000 crumbs keeps a Tab stop for each of the 999 that can be pressed** (the leaf is no button), and draws them
    /// all. It passed before RFC-159 R-3 only because a crumb laid out with no size was still a Tab stop; now that it is not, what keeps
    /// all 999 is the breadcrumb wrapping onto further rows (RFC-158 Unit 1), so that no crumb is laid out with no room.
    /// **The number stays 999** (Unit 0's ruling).
    #[test]
    fn the_breadcrumb_of_1000_crumbs_keeps_999_targets() {
        let crumbs = snora::widget::app_breadcrumb(
            (0..N)
                .map(|i| {
                    if i + 1 < N {
                        Crumb::ancestor(i, label(i))
                    } else {
                        Crumb::leaf(i, label(i))
                    }
                })
                .collect(),
            &ON_CRUMB,
            Ltr,
        );
        let (found, got) = drawn(crumbs);
        assert_eq!(
            found, N,
            "breadcrumb: {found} of the {N} crumbs passed are drawn"
        );
        assert_eq!(
            got,
            N - 1,
            "breadcrumb: {got} focus targets for {N} crumbs, {} expected",
            N - 1
        );
    }
}

// ---- P56 (audit 0.69 C, T-1): `header_menu` set with no menu open covers the page, as documented -------------------

#[cfg(feature = "widgets")]
mod header_menu_set_while_closed {
    use super::Msg;
    use super::common::removal::Rig;
    use iced::Element;
    use iced::widget::{column, space, text};
    use snora::{AppLayout, render};

    /// The page: two `snora::control`s, each a focus target; the first publishes `BodyPressed`.
    fn page() -> Element<'static, Msg> {
        column![
            snora::control(text("Page"), snora::LayoutDirection::Ltr).on_press(Msg::BodyPressed),
            snora::control(text("Other"), snora::LayoutDirection::Ltr).on_press(Msg::DialogOk),
        ]
        .spacing(8)
        .into()
    }

    /// A click on the page's `Page` control, and the focus targets the window offers.
    fn click_page(layout: AppLayout<Element<'static, Msg>, Msg>) -> (Vec<Msg>, usize) {
        let mut rig = Rig::new(render(layout));
        let at = rig
            .text_runs()
            .into_iter()
            .find(|(t, _)| t == "Page")
            .expect("the page's control is drawn")
            .1
            .center();
        let targets = rig.targets().len();
        rig.click_at(at);
        (rig.messages.clone(), targets)
    }

    /// **P56 (audit 0.69 C, T-1; the C review's ruling 1). The documented rule, not a guess at "empty":** with
    /// `header_menu` set and no menu open, a click on a page control publishes `on_close_menus`' message and the page
    /// offers no focus target. The sentence it holds (`AppLayout::header_menu`'s field, `snora-core/src/layout.rs`, since
    /// `a544eab`): "**Set while no menu is open, with [`Self::on_close_menus`] set, any element here covers the page:** a
    /// click on the page closes a menu that is not there, and the page takes no focus. Without `on_close_menus` nothing
    /// is covered." The setter says to leave it unset while the menu is closed; the engine is
    /// not taught to tell an "empty" element from a real one (it cannot), so `space()` here is an element like any.
    ///
    /// The premise is the same layout without `header_menu`: the click publishes `BodyPressed`, and the page's two
    /// controls are the window's two focus targets.
    ///
    /// **Which layer answers, found by behaviour (the c7 review's question):** the two halves are two layers. The click
    /// is taken by the menus' transparent backdrop, which `render` pushes above the page when a menu slot is set and
    /// `on_close_menus` is; the page takes no focus because its own `Inert` is on, which a separate line of `render`
    /// decides on the same condition. With the page's `Inert` decided by `context_menu` alone (commit 7's plant), the
    /// backdrop still answers (`[CloseMenus]`) and the page offers its two targets, which is why only the targets half
    /// failed there; with the backdrop not pushed as well, the click reaches the page (`[BodyPressed]`). With the
    /// backdrop not pushed and the page's `Inert` on, the click presses nothing (`[]`, no target). With no
    /// `on_close_menus`, neither is on: the click publishes `[BodyPressed]` and the page offers two targets.
    ///
    /// **What it would not catch:** what a key does under the backdrop (Tab and Escape are `overlay_laws.rs`' and
    /// `shortcuts.rs`'); a `context_menu` set while closed (the same rule, by the same two lines of the engine, not read here).
    #[test]
    fn header_menu_set_with_no_menu_open_covers_the_page_as_documented() {
        let without = AppLayout::new(page()).on_close_menus(Msg::CloseMenus);
        assert_eq!(
            click_page(without),
            (vec![Msg::BodyPressed], 2),
            "premise: without `header_menu`, the click reaches the page and both its controls are focus targets"
        );
        let with = AppLayout::new(page())
            .on_close_menus(Msg::CloseMenus)
            .header_menu(space().into());
        assert_eq!(
            click_page(with),
            (vec![Msg::CloseMenus], 0),
            "with `header_menu` set and no menu open, the documented rule is that a click on the page publishes the \
             close message and the page takes no focus (the C review's ruling 1); an engine that treats this element \
             as no menu breaks that sentence"
        );
    }
}

// ---- RFC-155 batch B3: the hello body, and the toast stack's geometry -------------------------------------------------

#[cfg(feature = "widgets")]
mod geometry_b3 {
    use super::common::removal::Rig;
    use iced::widget::text;
    use iced::{Element, Rectangle};
    use snora::LayoutDirection::{self, Ltr, Rtl};
    use snora::{AppLayout, Toast, ToastIntent, ToastPosition};

    #[derive(Debug, Clone, PartialEq)]
    enum Msg {
        Go,
    }

    /// **A1-045. "Wrapped your body in a full-window container"** (`docs/src/getting-started/02-hello-world.md:19`). The hello layout,
    /// `AppLayout::new(text("hi"))` and nothing else, at the rig's 800 x 600: the container the engine names `snora-body` is exactly the
    /// window, `Rectangle { x: 0, y: 0, width: 800, height: 600 }`, on the engine's `render` and on the design path's. (The sibling reads
    /// of `snora-body` in `mirrored_layout.rs` are about its mirroring.) The control inside it: the same read with a header added is
    /// **not** the window (it starts below the header), so the equality is not what any layout gives. **Would not catch** a body that
    /// is the window's size and drawn elsewhere, or a hello layout at another window size (the rig has one).
    #[test]
    fn the_hello_layouts_body_is_the_whole_window_on_both_paths() {
        let window = Rectangle {
            x: 0.0,
            y: 0.0,
            width: 800.0,
            height: 600.0,
        };
        let hello = || AppLayout::new(text("hi").into());
        #[cfg(feature = "design")]
        let design_tokens = snora::design::Tokens::light();
        #[cfg(feature = "design")]
        let paths: Vec<(&str, Element<'static, Msg>)> = vec![
            ("engine", snora::render(hello())),
            ("design", snora::design::render(hello(), &design_tokens)),
        ];
        #[cfg(not(feature = "design"))]
        let paths: Vec<(&str, Element<'static, Msg>)> = vec![("engine", snora::render(hello()))];
        for (name, el) in paths {
            let mut rig = Rig::new(el);
            assert_eq!(
                rig.container_bounds("snora-body"),
                Some(window),
                "{name}: the hello layout's body is not the whole window"
            );
        }
        let mut with_header = Rig::new(snora::render(hello().header(text("head").into())));
        assert_ne!(
            with_header.container_bounds("snora-body"),
            Some(window),
            "the control: a header takes its height from the body, so the read can tell"
        );
    }

    fn stack(position: ToastPosition, dir: LayoutDirection, tall: bool) -> Element<'static, Msg> {
        let toasts = (1..=3u64)
            .map(|id| {
                let message = if tall && id == 2 {
                    "x".repeat(300)
                } else {
                    "message".to_owned()
                };
                Toast::new(id, ToastIntent::Info, format!("T{id}"), message, Msg::Go)
            })
            .collect::<Vec<_>>();
        snora::render(
            AppLayout::new(text("page").into())
                .toasts(toasts)
                .toast_position(position)
                .direction(dir),
        )
    }

    /// **A1-058. "a small, auto-stacking notification"** (`docs/src/getting-started/04-toasts.md:3`: the *auto-stacking* is what is
    /// measured; "small" is descriptive). Three toasts, ids 1, 2, 3 queued in that order, at each of the six `ToastPosition`s, in both
    /// directions, and with the middle toast's message 300 characters long: the three cards (`snora-toast-<id>`) are ordered
    /// **newest at the anchored edge** (3 on top at a top position, 3 at the bottom at a bottom one; the others after it in order, away
    /// from the edge), **do not overlap**, and are **8 px apart** (within 0.6). The 8 is `toast.rs`'s spacing, written out here as
    /// the number, not read from it. The control inside it: the 300-character message is a taller card than the others, so the gap does not
    /// come from equal cards. **Would not catch** a stack that overflows the window (that is `toast_overflow.rs`), or the gap to the window's
    /// edge (the stack's margin is not in the sentence).
    #[test]
    fn three_toasts_stack_newest_at_the_edge_without_overlap_8_px_apart_at_every_position() {
        let positions = [
            ToastPosition::TopStart,
            ToastPosition::TopCenter,
            ToastPosition::TopEnd,
            ToastPosition::BottomStart,
            ToastPosition::BottomCenter,
            ToastPosition::BottomEnd,
        ];
        let mut checked = 0;
        for position in positions {
            for dir in [Ltr, Rtl] {
                let mut heights = Vec::new();
                for tall in [false, true] {
                    let mut rig = Rig::new(stack(position, dir, tall));
                    let cards: Vec<Rectangle> = ["snora-toast-1", "snora-toast-2", "snora-toast-3"]
                        .iter()
                        .map(|id| {
                            rig.container_bounds(id)
                                .unwrap_or_else(|| panic!("{position:?} {dir:?}: no {id}"))
                        })
                        .collect();
                    let what = format!(
                        "{position:?} {dir:?}{}",
                        if tall {
                            " (a 300-character middle toast)"
                        } else {
                            ""
                        }
                    );
                    let top = matches!(
                        position,
                        ToastPosition::TopStart | ToastPosition::TopCenter | ToastPosition::TopEnd
                    );
                    let mut by_y = [0usize, 1, 2];
                    by_y.sort_by(|a, b| cards[*a].y.total_cmp(&cards[*b].y));
                    let order: Vec<usize> = by_y.iter().map(|i| i + 1).collect();
                    let want: Vec<usize> = if top { vec![3, 2, 1] } else { vec![1, 2, 3] };
                    assert_eq!(
                        order, want,
                        "{what}: the cards, from the top of the window down"
                    );
                    for pair in by_y.windows(2) {
                        let (upper, lower) = (cards[pair[0]], cards[pair[1]]);
                        let gap = lower.y - (upper.y + upper.height);
                        assert!(
                            (gap - 8.0).abs() <= 0.6,
                            "{what}: toast {} and toast {} are {gap} px apart, not 8 (negative is an overlap)",
                            pair[0] + 1,
                            pair[1] + 1
                        );
                    }
                    heights.push(cards[1].height);
                    checked += 1;
                }
                assert!(
                    heights[1] > heights[0] + 10.0,
                    "{position:?} {dir:?}: the control: the 300-character middle toast is a taller card ({} against {})",
                    heights[1],
                    heights[0]
                );
            }
        }
        assert_eq!(checked, 24, "six positions, two directions, two toast sets");
    }
}
