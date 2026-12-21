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

/// The page's table, as (identifier, the file its "Source" column names): lines of the form `` | `snora-...` | ... | `file.rs` | ``.
fn documented_sources(doc: &str) -> Vec<(String, String)> {
    doc.lines()
        .filter_map(|line| {
            let cells: Vec<&str> = line
                .trim()
                .trim_matches('|')
                .split(" | ")
                .map(str::trim)
                .collect();
            let id = cells.first()?.strip_prefix('`')?.strip_suffix('`')?;
            let source = cells.last()?.strip_prefix('`')?.strip_suffix('`')?;
            id.starts_with("snora-")
                .then(|| (id.to_owned(), source.to_owned()))
        })
        .collect()
}

/// The constants `identifiers.rs` declares, as (name, value): lines `pub(crate) const NAME: &str = "value";`.
fn declared_constants(source: &str) -> Vec<(String, String)> {
    source
        .lines()
        .filter_map(|line| {
            let rest = line.trim().strip_prefix("pub(crate) const ")?;
            let (name, rest) = rest.split_once(": &str = \"")?;
            let (value, _) = rest.split_once("\";")?;
            Some((name.to_owned(), value.to_owned()))
        })
        .collect()
}

/// The problems with the page's "Source" column: for each row, the file it names must put the identifier on a widget, i.e. contain
/// `.id(identifiers::NAME` (or `.id(crate::identifiers::NAME`), whitespace aside. `read` gives a file's text by its name under `src/`.
fn source_column_problems(
    doc: &str,
    constants: &[(String, String)],
    read: &dyn Fn(&str) -> String,
) -> Vec<String> {
    let mut problems = Vec::new();
    let rows = documented_sources(doc);
    if rows.is_empty() {
        return vec!["the page's table was not read".to_owned()];
    }
    for (id, source) in rows {
        let Some((name, _)) = constants.iter().find(|(_, value)| *value == id) else {
            problems.push(format!(
                "`{id}` is on the page and no constant of identifiers.rs has that value"
            ));
            continue;
        };
        let text: String = read(&source).split_whitespace().collect();
        let emitted = text.contains(&format!(".id(identifiers::{name}"))
            || text.contains(&format!(".id(crate::identifiers::{name}"));
        if !emitted {
            problems.push(format!(
                "the page says `{id}` is emitted by `{source}`, and `src/{source}` has no `.id(identifiers::{name})`: the Source column is wrong, or the identifier moved"
            ));
        }
    }
    problems
}

fn source_file(name: &str) -> String {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("src")
        .join(name);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

const IDENTIFIERS_PAGE: &str =
    include_str!("../../../../docs/src/reference/rendered-surface-identifiers.md");

/// **RFC-155 S1 (C3-I-16): the table's "Source" column names the file that puts each identifier on a widget.**
/// `reference/rendered-surface-identifiers.md`: `snora-header` | `render.rs`, `snora-dialog-card` | `overlay/dialog.rs`,
/// `snora-sheet-panel` | `overlay/sheet.rs`, `snora-toast-stack` | `toast.rs`. [`documented_identifiers_match_emitted_set`] reads
/// the first column only, so moving an identifier to another file left the second one wrong without a test noticing.
///
/// **What it would not catch:** that the file *reaches* the widget in every build (it holds the text `.id(identifiers::X)`, not a
/// render: presence in a rendered tree is [`identifiers_present_in_rendered_output`]); an identifier emitted from two files, one of
/// them the named one; a column that names a file correctly but not its directory (`dialog.rs` for `overlay/dialog.rs` is a missing
/// file, which fails).
#[test]
fn the_source_column_names_the_file_that_emits_each_identifier() {
    let constants = declared_constants(&source_file("identifiers.rs"));
    // The premise: the reader found the constants the page's rows are about.
    assert!(
        constants.len() >= 10,
        "identifiers.rs: the reader found only {} constants",
        constants.len()
    );
    assert_eq!(
        documented_sources(IDENTIFIERS_PAGE).len(),
        10,
        "the page's table has ten rows"
    );
    let problems = source_column_problems(IDENTIFIERS_PAGE, &constants, &source_file);
    assert!(problems.is_empty(), "\n  {}\n", problems.join("\n  "));
}

/// The rule above shown to see what it is for: a Source cell naming another file, a file that no longer emits, and an identifier
/// moved to a second file each fail it; the page's own table and the real sources pass.
#[test]
fn the_source_column_rule_fails_a_wrong_file_and_a_moved_identifier() {
    let constants = declared_constants(&source_file("identifiers.rs"));
    // Positive control: the rule sees a correct row (a rule that never sees a row passes everything).
    let ok = "| `snora-header` | The header region. | `render.rs` |";
    assert_eq!(
        documented_sources(ok),
        [("snora-header".to_owned(), "render.rs".to_owned())]
    );
    assert!(source_column_problems(ok, &constants, &source_file).is_empty());

    // The page names another file than the one that emits.
    let wrong = ok.replace("`render.rs`", "`toast.rs`");
    let found = source_column_problems(&wrong, &constants, &source_file);
    assert!(
        found
            .iter()
            .any(|f| f.contains("`snora-header`") && f.contains("src/toast.rs")),
        "{found:?}"
    );
    // The page is right and the identifier moved: the file no longer holds it.
    let moved = |name: &str| {
        source_file(name).replace("identifiers::HEADER_REGION", "identifiers::BODY_REGION")
    };
    let found = source_column_problems(ok, &constants, &moved);
    assert!(
        found.iter().any(|f| f.contains("src/render.rs")),
        "{found:?}"
    );
    // A mention that does not put the identifier on a widget (a comment or a `use`) is not emitting it.
    let mentioned = |_: &str| {
        "// identifiers::HEADER_REGION\nuse crate::identifiers::HEADER_REGION;\n".to_owned()
    };
    assert!(!source_column_problems(ok, &constants, &mentioned).is_empty());
    // A row whose identifier no constant has.
    let unknown = ok.replace("snora-header", "snora-no-such");
    assert!(
        source_column_problems(&unknown, &constants, &source_file)
            .iter()
            .any(|f| f.contains("no constant"))
    );
    // A page whose table was not read.
    assert!(!source_column_problems("no table here", &constants, &source_file).is_empty());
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

/// **A skeleton region's identifier labels the slot snora composes, not the application's content** (C3-I-37; the page's table:
/// "the header **region** — the skeleton slot, not the application's header content", `docs/src/reference/rendered-surface-identifiers.md:43`,
/// and the `snora-body`, `snora-sidebar` and `snora-footer` rows beside it; `HEADER_REGION`'s own doc, RFC-047 Q-3). With a header, a side bar
/// and a footer whose content is 40 x 20 and nothing else, in both directions: the header's and the footer's identifier have the
/// **window's whole width** and the content's height; the side bar's has the content's width and **all the height between the two**; the
/// body's has the rest. The boxes are read from the identifiers, not from the content, and are equalities against the window (no text is drawn).
/// The control inside it: the content is 40 x 20, so a region whose identifier sat on the content would read 40 wide here, and the equalities
/// fail. **Would not catch** a slot that is the right size and holds the wrong content, or the identifier of a slot that is empty (that is
/// `a_slots_identifier_exists_only_when_its_slot_is_filled`).
#[test]
fn a_regions_identifier_labels_its_slot_and_not_its_content() {
    use snora_core::LayoutDirection;
    let window = iced::window::Settings::default().size;
    let small = || -> Element<'static, Msg> {
        iced::widget::container(text("c"))
            .width(40.0)
            .height(20.0)
            .into()
    };
    for dir in [LayoutDirection::Ltr, LayoutDirection::Rtl] {
        let layout = AppLayout::new(iced::widget::container(text("body")).into())
            .header(small())
            .side_bar(small())
            .footer(small())
            .direction(dir);
        let mut sim = simulator(crate::render::render(layout));
        let mut bounds = |id: &'static str| {
            sim.find(Id::new(id))
                .unwrap_or_else(|_| panic!("{dir:?}: no widget with the identifier {id:?}"))
                .bounds()
        };
        let header = bounds(HEADER_REGION);
        let side = bounds(SIDEBAR_REGION);
        let footer = bounds(FOOTER_REGION);
        let body = bounds(BODY_REGION);
        let between = window.height - 20.0 - 20.0;
        assert_eq!(
            (header.width, header.height),
            (window.width, 20.0),
            "{dir:?}: the header's identifier is the slot: the window's width, not the content's 40"
        );
        assert_eq!(
            (footer.width, footer.height),
            (window.width, 20.0),
            "{dir:?}: the footer's identifier is the slot: the window's width, not the content's 40"
        );
        assert_eq!(
            (side.width, side.height),
            (40.0, between),
            "{dir:?}: the side bar's identifier is the slot: all the height between header and footer, not the content's 20"
        );
        assert_eq!(
            (body.width, body.height),
            (window.width - 40.0, between),
            "{dir:?}: the body is what the other three leave"
        );
        // And on the side of the window the direction says.
        let side_x = if dir == LayoutDirection::Ltr {
            0.0
        } else {
            window.width - 40.0
        };
        assert_eq!(side.x, side_x, "{dir:?}: the side bar is on the start side");
    }
}

/// **The same toast id derives the same identifier across every render, whatever else is queued** (C3-I-19; the page,
/// `docs/src/reference/rendered-surface-identifiers.md:52-55`: "the same toast id always derives the same identifier, so the same
/// logical toast carries the same identifier across every render"). `toast_id_is_stable_and_derived_deterministically` reads the
/// function; this reads **renders**: queues `[1, 2, 3]`, `[3, 1, 2]`, `[2, 3]` and `[3]` are each rendered, and every toast in each is
/// found as `snora-toast-<its id>`, wherever it sits in the queue. The control inside it: an id that is not queued is not found, so the
/// find can say no. **Would not catch** a toast whose identifier is right but sits on the wrong widget (the toast tests read each card's
/// bounds), or an identifier that changes between two renders of one queue (a render is rebuilt here, so the queues stand in for that).
#[test]
fn a_toast_keeps_its_identifier_across_renders_whatever_is_queued_with_it() {
    for ids in [vec![1u64, 2, 3], vec![3, 1, 2], vec![2, 3], vec![3]] {
        let toasts = ids
            .iter()
            .map(|&id| Toast::new(id, ToastIntent::Info, "t", "m", Msg::Noop))
            .collect::<Vec<_>>();
        let mut sim = simulator(crate::render::render(AppLayout::new(el()).toasts(toasts)));
        for id in &ids {
            assert!(
                sim.find(Id::from(toast_id(*id))).is_ok(),
                "queue {ids:?}: toast {id} is not found as {:?}",
                toast_id(*id)
            );
        }
        assert!(
            sim.find(Id::from(toast_id(99))).is_err(),
            "queue {ids:?}: an id that is not queued must not be found (the control: the find can say no)"
        );
    }
}
