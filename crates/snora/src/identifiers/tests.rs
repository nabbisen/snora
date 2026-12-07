//! Tests for RFC-047's stable identifiers.
//!
//! - **Identifiers present**: every surface in scope actually carries its
//!   documented identifier in a genuinely rendered widget tree, verified
//!   with `iced_test::Simulator::find` — the same harness
//!   `render_semantics.rs` uses — not merely asserted from reading the
//!   source.
//! - **Documentation drift**: `docs/src/reference/
//!   rendered-surface-identifiers.md`'s identifier table lists exactly
//!   [`all_static`]'s output — no more, no fewer. This is the test that
//!   earns its keep, per the Handoff: a hand-maintained list drifts, and
//!   a stale reference is worse than none.
//! - **Toast identifier stability**: the same toast id always derives the
//!   same identifier.
//!
//! # RFC-049: `DIALOG_CARD` is conditional, not `ALWAYS_EMITTED`
//!
//! [`identifiers_present_in_rendered_output`] renders through the
//! **default** `crate::render::render` path, so it checks
//! [`ALWAYS_EMITTED`] — which excludes [`DIALOG_CARD`] — and separately
//! asserts the card identifier is genuinely **absent** there, not merely
//! unchecked. Presence of `DIALOG_CARD` on the `design` path, and that it
//! resolves to the actual styled card rather than the centring wrapper,
//! is `design/render/tests.rs`'s job — that is the property this RFC
//! exists to fix, and an identifier-presence check alone cannot catch it
//! (the old, wrong identifier was "present" too).

use super::*;
use iced::Element;
use iced::widget::{Id, button, text};
use iced_test::simulator;
use snora_core::{AppLayout, Dialog, Sheet, SheetEdge, Toast, ToastIntent};

#[derive(Debug, Clone, PartialEq, Eq)]
enum Msg {
    Noop,
}

fn el<'a>() -> Element<'a, Msg> {
    button(text("x")).on_press(Msg::Noop).into()
}

// ---------------------------------------------------------------------------
// Identifiers present in rendered output.
// ---------------------------------------------------------------------------

/// Every documented surface, rendered simultaneously (menu, dialog+sheet
/// coexisting as `render_semantics.rs` already establishes is supported,
/// toasts, and all four skeleton regions), then checked one by one with
/// [`Simulator::find`]. This proves the identifier is actually attached
/// to a real widget in the tree, not just referenced in source.
#[test]
fn identifiers_present_in_rendered_output() {
    let dialog: Dialog<Element<Msg>, Msg> = Dialog::new(el());
    let sheet: Sheet<Element<Msg>, Msg> = Sheet::new(el()).at(SheetEdge::Bottom);
    let toast = Toast::new(7, ToastIntent::Info, "t", "m", Msg::Noop);

    let layout = AppLayout::new(el())
        .header(el())
        .side_bar(el())
        .footer(el())
        .header_menu(el())
        .dialog(dialog)
        .sheet(sheet)
        .toasts(vec![toast])
        .on_close_menus(Msg::Noop)
        .on_close_modals(Msg::Noop);

    let element = crate::render::render(layout);
    let mut sim = simulator(element);

    for name in ALWAYS_EMITTED {
        sim.find(Id::new(name))
            .unwrap_or_else(|_| panic!("expected to find a widget with id {name:?}"));
    }

    // The per-toast identifier, derived from the toast's own id (7 above).
    sim.find(Id::from(toast_id(7)))
        .expect("expected to find the individual toast's identifier");

    // RFC-049: the card identifier must be genuinely absent on the
    // default path — not merely excluded from the check above, but
    // actually unresolvable. A dialog is present in this layout, so a
    // spurious card identifier would have every opportunity to appear.
    assert!(
        sim.find(Id::new(DIALOG_CARD)).is_err(),
        "DIALOG_CARD must not resolve on the default render() path — no card exists there"
    );
}

/// `dim_without_capture` (no `on_close_modals` wired) is a distinct code
/// path from `dim_backdrop` — both must carry [`MODAL_DIM`]. The test
/// above only exercises the click-capturing variant (since it sets
/// `on_close_modals`); this one exercises the other, per the Handoff's
/// explicit instruction not to skip either dim variant "because they look
/// alike."
#[test]
fn modal_dim_present_without_close_handler() {
    let dialog: Dialog<Element<Msg>, Msg> = Dialog::new(el());
    let layout = AppLayout::new(el()).dialog(dialog);
    // on_close_modals intentionally absent — triggers dim_without_capture.

    let element = crate::render::render(layout);
    let mut sim = simulator(element);

    sim.find(Id::new(MODAL_DIM))
        .expect("dim_without_capture must also carry MODAL_DIM");
}

/// **0.68 G17 (C3-I-07, C3-I-13): a slot's identifier exists only when its slot is filled.** The menu backdrop is there for a menu
/// **with** `on_close_menus` and nowhere else (a `header_menu` or a `context_menu` without it, and `on_close_menus` with no menu at
/// all, have none), and it is the window's size when it is; the toast stack is there for one toast and not for an empty queue.
/// (That the backdrop is transparent over the page is read on pixels, in `tests/overlay_laws.rs`.)
#[test]
fn a_slots_identifier_exists_only_when_its_slot_is_filled() {
    let window = iced::window::Settings::default().size;
    let found = |layout: AppLayout<Element<'_, Msg>, Msg>, id: &'static str| {
        let mut sim = simulator(crate::render::render(layout));
        sim.find(Id::new(id)).ok().map(|target| target.bounds())
    };
    let toast = || Toast::new(7, ToastIntent::Info, "t", "m", Msg::Noop);

    // Without the close message, no backdrop, for either kind of menu.
    assert_eq!(
        found(AppLayout::new(el()).header_menu(el()), MENU_BACKDROP),
        None,
        "a header_menu with no on_close_menus"
    );
    assert_eq!(
        found(AppLayout::new(el()).context_menu(el()), MENU_BACKDROP),
        None,
        "a context_menu with no on_close_menus"
    );
    // The close message with no menu to close: nothing to put a backdrop behind.
    assert_eq!(
        found(
            AppLayout::new(el()).on_close_menus(Msg::Noop),
            MENU_BACKDROP
        ),
        None,
        "on_close_menus with no menu"
    );
    // With it, there is one, and it is the whole window.
    for (what, layout) in [
        (
            "header_menu",
            AppLayout::new(el())
                .header_menu(el())
                .on_close_menus(Msg::Noop),
        ),
        (
            "context_menu",
            AppLayout::new(el())
                .context_menu(el())
                .on_close_menus(Msg::Noop),
        ),
    ] {
        let bounds = found(layout, MENU_BACKDROP)
            .unwrap_or_else(|| panic!("{what} with on_close_menus has no backdrop"));
        assert_eq!(
            (bounds.x, bounds.y, bounds.width, bounds.height),
            (0.0, 0.0, window.width, window.height),
            "{what}: the backdrop is not the window's size"
        );
    }

    // The toast stack: an empty queue has none, a toast makes it.
    assert_eq!(
        found(AppLayout::new(el()).toasts(Vec::new()), TOAST_STACK),
        None,
        "an empty toast queue"
    );
    assert_eq!(
        found(AppLayout::new(el()), TOAST_STACK),
        None,
        "no toasts set"
    );
    assert!(
        found(AppLayout::new(el()).toasts(vec![toast()]), TOAST_STACK).is_some(),
        "one toast has a stack"
    );
}

// ---------------------------------------------------------------------------
// Documentation drift.
// ---------------------------------------------------------------------------

/// Extracts every identifier listed in the reference page's table —
/// lines of the form `` | `snora-...` | ... `` — rather than scanning the
/// whole document loosely, so a prose mention of the dynamic
/// `snora-toast-{id}` pattern elsewhere on the page cannot accidentally
/// match.
fn documented_identifiers() -> Vec<String> {
    let doc = include_str!("../../../../docs/src/reference/rendered-surface-identifiers.md");
    doc.lines()
        .filter_map(|line| {
            let rest = line.trim().strip_prefix("| `")?;
            let end = rest.find('`')?;
            let name = &rest[..end];
            name.starts_with("snora-").then(|| name.to_string())
        })
        .collect()
}

#[test]
fn documented_identifiers_match_emitted_set() {
    let mut documented = documented_identifiers();
    documented.sort();
    documented.dedup();

    let mut emitted: Vec<String> = all_static().iter().map(|s| (*s).to_string()).collect();
    emitted.sort();

    assert_eq!(
        documented, emitted,
        "docs/src/reference/rendered-surface-identifiers.md's identifier table must list \
         exactly the union of ALWAYS_EMITTED and DESIGN_PATH_ONLY — no more, no fewer. \
         A stale reference is worse than none."
    );
}

/// 0.67 follow-up, Unit 2 (guard 4): the identifiers are **pinned by literals typed here**, independent of the constants and
/// of the page.
///
/// [`documented_identifiers_match_emitted_set`] compares the page with the code, so a rename that edits both passes it, and
/// the identifiers are what an application's tests find widgets by (`Simulator::find`, an end-to-end driver): a rename is a
/// break for them. This test fails on that rename and names it. Renaming an identifier on purpose is then three edits (the
/// constant, the page, and the literal below) in a change whose review sees all three, and a CHANGELOG line.
///
/// The literals are the 0.66 identifiers, copied from the page as published, not derived from [`all_static`].
#[test]
fn identifiers_are_pinned_by_literal_strings() {
    let pinned: [(&str, &str); 10] = [
        ("MENU_BACKDROP", "snora-menu-backdrop"),
        ("MODAL_DIM", "snora-modal-dim"),
        ("DIALOG", "snora-dialog"),
        ("DIALOG_CARD", "snora-dialog-card"),
        ("SHEET_PANEL", "snora-sheet-panel"),
        ("TOAST_STACK", "snora-toast-stack"),
        ("HEADER_REGION", "snora-header"),
        ("SIDEBAR_REGION", "snora-sidebar"),
        ("BODY_REGION", "snora-body"),
        ("FOOTER_REGION", "snora-footer"),
    ];
    let constants = [
        MENU_BACKDROP,
        MODAL_DIM,
        DIALOG,
        DIALOG_CARD,
        SHEET_PANEL,
        TOAST_STACK,
        HEADER_REGION,
        SIDEBAR_REGION,
        BODY_REGION,
        FOOTER_REGION,
    ];
    for ((name, literal), actual) in pinned.iter().zip(constants) {
        assert_eq!(
            actual, *literal,
            "{name} was renamed: applications find the widget by this identifier, so a rename is a breaking change"
        );
    }

    let mut literals: Vec<&str> = pinned.iter().map(|(_, l)| *l).collect();
    literals.sort_unstable();

    let mut emitted = all_static();
    emitted.sort_unstable();
    assert_eq!(
        emitted, literals,
        "an identifier was added to (or removed from) the emitted set: pin it here, with the page and the CHANGELOG"
    );

    let mut documented = documented_identifiers();
    documented.sort();
    documented.dedup();
    assert_eq!(
        documented, literals,
        "the page lists a different set from the pinned literals"
    );

    // The dynamic one: `snora-toast-{id}`, with the number in decimal.
    assert_eq!(toast_id(0), "snora-toast-0");
    assert_eq!(toast_id(7), "snora-toast-7");
    assert_eq!(toast_id(u64::MAX), "snora-toast-18446744073709551615");

    // And the toast's close mark (RFC-149 round 3): the toast's, and `-close`, so it is never another toast's.
    assert_eq!(toast_close_id(7), "snora-toast-7-close");
    assert_ne!(toast_close_id(1), toast_close_id(2));
    assert_ne!(toast_close_id(7), toast_id(7));
}

// ---------------------------------------------------------------------------
// Toast identifier stability.
// ---------------------------------------------------------------------------

#[test]
fn toast_id_is_stable_and_derived_deterministically() {
    assert_eq!(
        toast_id(42),
        toast_id(42),
        "the same toast id must always derive the same identifier"
    );
    assert_eq!(toast_id(42), "snora-toast-42");
    assert_ne!(
        toast_id(1),
        toast_id(2),
        "different toast ids must derive different identifiers"
    );
}
