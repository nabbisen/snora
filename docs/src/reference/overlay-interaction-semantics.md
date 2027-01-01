# Overlay interaction semantics

This page is the normative reference for how snora's overlays coexist, how they are dismissed, what the keyboard and the pointer
reach while one is open, and what stays the application's. Each law names the tests that hold it.

## The laws

### Law 1 — Z-stack order

The engine renders layers from bottom to top. This order is part of the
framework contract; it must not change without an RFC.

```text
0. skeleton       — header + (side_bar | body) + footer
1. menu backdrop  — transparent click sink (if header_menu is filled)
2. header_menu    — menu content of your own, under the header
3. menu backdrop  — transparent click sink (if context_menu is filled)
4. context_menu   — a floating panel of your own
5. modal dim      — dim click sink (if a modal is present), 44% on
                     both paths
6. sheet          — edge-anchored panel
7. dialog's dim   — the same dim again, over the sheet (if both a
                     dialog and a sheet are present)
8. dialog         — centered; token-styled card via design::render
9. toasts         — always on top, RTL-aware anchor
```

A dropdown of `app_header` and a select's list are not layers of this stack. Each floats over the layer its own control is in, and
covers the page while it is open. **Under a layer that covers its own, it is not drawn, takes no key and asks nothing,** and is drawn
again when that layer goes. The application is not told: for it, the list is still open.

**A layer keeps its place whether or not the others are open.** One whose `AppLayout` field is not filled is there and empty: it
draws nothing, takes no press and is no Tab stop. So what the reader left in a layer, their focus and their scroll position, is still
there when another layer comes or goes, above it or beneath.

**Held by:** four tests, in `crates/snora/tests/render_semantics.rs`, each of which fails if the two layers it names are pushed the other way round: dialog (8) against sheet (6), `dialog_renders_above_sheet_when_both_overlap`; sheet (6) against the modal dim (5), `sheet_content_button_reachable`; toast (9) against modal state (5–8), `toast_dismiss_reachable_above_modal`; a menu slot (1–4) against the modal dim (5), `menu_and_modal_together_menu_is_dominated_but_dialog_still_works`. In `menu_overlay/slots.rs`, `with_both_slots_filled_the_context_menu_is_the_upper_one` holds which slot is above, and `a_list_open_in_the_page_is_not_drawn_beneath_a_slot` that a covered list is not drawn. A layer's place is held in `covered_pointer/dialog_over_sheet.rs`, by `a_layers_place_is_kept_when_a_menu_slot_beneath_it_is_emptied_or_filled`, `a_dialogs_place_is_kept_when_the_sheet_beneath_it_closes_or_opens` and `an_absent_layer_is_no_pointer_and_no_tab_stop`. **Not held:** the full 0–9 sequence as one ordered whole. The boundaries between neighbors are.

### Law 2 — Menus are lightweight and below modal state

Header and context menus are lightweight overlays. If a modal exists, modal
state dominates menus visually and interactively. Recommended app behavior:
close menus before opening a modal; do not intentionally keep menus open
under a modal.

**Held by:** `menu_and_modal_together_menu_is_dominated_but_dialog_still_works` (`render_semantics.rs`): with a header menu and a dialog together, a click aimed at the menu item is captured by the dim and produces `CloseModals`, not the menu's own message, and the dialog's button still fires.

<a id="law-3--dialog-and-sheet-may-coexist-advanced"></a>

### Law 3 — A dialog is above a sheet, and covers it

If both are present, both are drawn. **The dialog covers the sheet as it covers the page:** the sheet is dimmed, takes no click, no key, no
hover and no wheel, and a list left open in it is not drawn. When the dialog goes, the reader's focus and scroll position in the sheet are
as they were. This is the way to ask a question about what is in the sheet, such as "Discard your changes?".

**The order does not depend on which was opened first.** A sheet that a dialog's button opens is covered by that dialog: close the
dialog first.

**Held by:** `dialog_and_sheet_coexist_the_dialog_is_reachable_and_the_sheet_is_covered` (`render_semantics.rs`): with a dialog and a sheet both open, the dialog's button is pressed, the sheet's button is findable, and a click aimed at it is the dim's and never produces `SheetAction`; and `dialog_renders_above_sheet_when_both_overlap`, the test of Law 1's dialog and sheet boundary: a click aimed at the dialog's button, where the sheet lies beneath it, reaches `DialogOk`, so the dialog is above the sheet. In `covered_pointer/dialog_over_sheet.rs`, among others, `a_dialogs_buttons_are_wholly_drawn_over_a_sheet_in_every_cell` and `a_sheets_place_is_kept_while_a_dialog_comes_and_goes_over_it`.

### Law 4 — Each overlay says how it closes, where it is shown

- **A menu slot has its own.** `header_menu(menu, on_close)` and `context_menu(menu, on_close)` take it with the menu. It is
  published for a click outside that menu.
- **A dialog and a sheet each take a `Closes`:** `dialog(dialog, closes)`, `sheet(sheet, closes)`. A click on the dim publishes the message
  of `OutsideOrEscape`, and nothing with `EscapeOnly` or `FromInside`. **With both open the dialog answers alone,** whatever the sheet's says.

The values (`Dialog`, `Sheet`) carry no message. The call that shows them does, and there is no call without it.

**An open list is not an overlay value, and asks for itself.** A menu of `app_header` sends
`MenuAction::MenuCloseRequested`, and a select `on_open_change(false)`, for a click outside and for Escape. **Inside a menu slot, a
dialog or a sheet, an open select is closed first:** that click or Escape does nothing else, and the next one is the overlay's. The
deprecated `on_close_menus` (removed in 0.82.0), where it is set, is published instead for a list that is open in the page.

**Held by:** `outside_click_on_menu_emits_close_menus` (an outside click with a menu open produces `CloseMenus`) and `outside_click_on_modal_emits_close_modals` (an outside click on the dim produces `CloseModals`), both in `render_semantics.rs`; and, in `menu_overlay/slots.rs`, `a_press_outside_a_slot_publishes_its_message_and_nothing_reaches_the_page` (each slot's own message) and `a_list_open_in_a_slot_closes_before_the_slot_does`. In `covered_pointer/closes.rs`: `a_dialog_closes_as_its_name_says`, `a_sheet_closes_as_its_name_says` and `with_both_open_only_the_dialog_answers_in_all_nine_pairs`. **Not held by a test:** that an individual overlay carries no close message of its own. `Dialog` and `Sheet` (`crates/snora-core/src/overlay.rs`) have no such field, and the type signature enforces that at compile time.

### Law 5 — An overlay that a press does not close is still drawn, and still covers the page

- **A dialog or a sheet with `EscapeOnly` or `FromInside`** — the content is drawn; the dim layer still paints (to signal "this is
  modal"), **and still blocks pointer input from reaching content
  beneath it**: a click or a scroll over the dim does nothing. With
  `FromInside` the application must provide a close control inside the overlay.
- **An open list** (`app_header`'s dropdown, a select) — it covers the page all the same, and asks for itself (Law 4). **If it
  asked and is still open in the next view, the page is live again** until it closes, so an application that does not answer locks
  nobody in.

Content is never silently dropped.

**Held by:** `no_close_sink_means_no_dismiss_but_content_renders` (with a `FromInside` dialog, a corner click produces no `CloseModals` and the dialog's button is still findable), `modal_with_no_close_sink_still_blocks_pointer_at_dim` and `modal_with_no_close_sink_also_blocks_wheel_scroll` (the dim still blocks a click and a wheel with no sink), and, for a menu, `context_menu_content_reachable` (a menu slot's content is findable and reachable), all in `render_semantics.rs`.

### Law 6 — Toasts are above modal state

Toasts render above modals (layer 9). Operational feedback stays visible
even during a modal workflow. Use persistent error toasts sparingly — they
visually compete with a simultaneously open modal.

**When the toasts do not all fit the window,** "visible" holds for the
newest: those that fit whole are shown and the older ones wait
([Toasts](../getting-started/04-toasts.md#when-the-stack-does-not-fit)).

**Held by:** `toast_dismiss_reachable_above_modal` (`render_semantics.rs`): with a dialog open, a click on a toast's × produces its dismiss message. **A stack that does not fit** is held by `the_newest_toast_is_shown_and_can_be_closed_above_a_modal` (`crates/snora/tests/toast_overflow.rs`): fourteen toasts above a dialog, the newest drawn whole and closed by a click, at a top and a bottom position.

<a id="law-7--an-overlay-that-closes-on-a-click-outside-also-closes-on-escape"></a>

### Law 7 — Escape closes an overlay that was given a message

Where a click outside an overlay publishes a message (a menu slot's own, or `OutsideOrEscape`'s), **Escape publishes it**, exactly as
that click does, **and with `EscapeOnly` Escape alone does.** The engine captures that Escape, so the application's
`iced::keyboard::listen()` never receives it. Order is Law 1's, from the top: an open
dialog closes before a sheet beneath it, and either before a menu. A focused `text_input` inside a dialog takes
the first Escape itself, as iced does; the second closes the dialog.

**Why.** The keyboard cannot reach beneath a backdrop (Law 8),
and the menu's own trigger is beneath it. Without this law, a keyboard user would be
trapped in any overlay whose application had not wired Escape (WCAG 2.1.2). The rule
is the pointer's: **the keyboard leaves the way the pointer can.**

**There is no overlay that a click closes and Escape does not.** `EscapeOnly` is for the other case, a question that a stray click must
not answer. `FromInside` is closed by neither: a control inside it is the way out, for the pointer and the keyboard alike.

An open header menu or select asks for itself (Law 4). Snora installs no subscription.

**A wheel closes nothing.** What closes an overlay is a press outside it (a click or a tap) and Escape. A wheel over a dim or a
backdrop does nothing at all.

**Held by:** `crates/snora/tests/modal_keyboard.rs`. Escape publishes once and is captured, for a menu's backdrop and for a modal's
dim; it does nothing, and is not captured, for a dim with no message over a menu; and with a focused text input in a dialog it takes
two presses at most. In `covered_pointer/closes.rs`, `escape_twice_is_the_dialogs_message_and_then_the_sheets` and
`an_unanswered_escape_asks_the_dialog_again_and_never_the_sheet`.

<a id="law-8--modal-focus-trapping-is-staged-not-shipped"></a>

### Law 8 — The keyboard reaches only what the pointer can press

**Whatever a cover hides from the pointer is out of the keyboard's reach too, and the other way round.** The covers are a modal's dim,
a filled menu slot, and an open `app_header` menu or select. Screen-reader semantics are not provided: iced
0.14 has no accessibility tree.

| Open | What is out of reach |
|---|---|
| a dialog or a sheet, with or without a close message | the skeleton and any menu |
| a dialog, with a sheet open too | the sheet as well |
| the `header_menu` slot | the skeleton |
| the `context_menu` slot | the skeleton and the `header_menu` slot |
| an `app_header` menu or a select | the page, the header included. **Its own title or trigger stays in the keyboard's reach,** and Enter on it closes the list |
| a control's [context menu](../guides/menus.md#a-controls-context-menu) | the page, and the control itself: Enter on it would press it, which the pointer cannot |

Toasts stay reachable over everything (Law 6).

**The pointer.** A covered layer gets no cursor: no hover, no hand, no tooltip. A drag that began before it was covered stops
moving, and its release still ends it. A wheel scrolls nothing beneath.

**The keyboard.** Beneath a cover there is no focus target, no key press, no text input, and no overlay of its own drawn above it.
Tab moves through the upper overlay (the dialog, or the sheet where there is no dialog) and then the toasts, and **goes round:** past the last comes the first, and
Shift+Tab goes the other way. **Inside an open snora menu** ↓ ↑ Home and End move between its items. F6 does nothing under a cover.

**Where focus goes when the cover closes.** It returns to the control that had it, unless the page now has a different number of
controls or the application has focused something itself. Otherwise nothing is focused, and the next Tab starts from the top.
snora's own header menu titles and tab and side bar items are found by their place and name instead, so they get focus back even if
the page's controls changed. [Where focus goes](../guides/focus.md) has every case.

**The page's state is kept.** Opening and closing a modal or a menu does not rebuild the page: scroll offsets, a text input's text
and focus, and every widget's state survive. While the cover is up, a covered control shows no focus ring and a covered text input
no cursor. **A text input's cursor comes back at the end of its text,** because iced has no way to read where it was.

**Held by:** `covered_pointer.rs`, `render_semantics.rs` and `menu_overlay/slots.rs` (the pointer), `modal_keyboard.rs` (the keyboard, focus and the page's
state, among them `opening_and_closing_any_overlay_keeps_the_pages_state`), `bars_keep_focus.rs` (the bars), `menu_arrows.rs` (the
arrows), `f6_zones.rs` (F6) and `overlay_laws.rs` (the dim as drawn, in
`the_dim_is_44_percent_with_and_without_a_close_message_on_the_engine_path` and its twin on the design path), all in
`crates/snora/tests`.

## Combination table

| Combination | Supported? | Recommended? | Notes |
|---|:--:|:--:|---|
| header menu only | ✓ | ✓ | Normal menu use. |
| context menu only | ✓ | ✓ | A panel of your own. |
| header + context menu | ✓ | rare | The context menu is the upper one, and closes first. |
| dialog only | ✓ | ✓ | Normal modal use. |
| sheet only | ✓ | ✓ | Normal workflow panel use. |
| dialog + sheet | ✓ | for a question about the sheet | The dialog is above the sheet, and covers it. |
| menu + dialog/sheet | ✓ | discouraged | Modal dim dominates menus; close menus first. |
| toast + anything | ✓ | ✓ | Toasts always on top; use persistent toasts sparingly. |

## Recommended state transitions

### Opening a modal (close menus first)

```rust,ignore
{{#include ../../../examples/book_snippets/src/reference_overlays.rs:overlays_laws_update}}
```

## Keyboard dismissal

**Nothing to wire for snora's overlays** (Law 7): Escape publishes an overlay's escape
message, or else its click-outside close message.

```rust,ignore
{{#include ../../../examples/book_snippets/src/reference_overlays.rs:overlays_layout}}
```

| Open | Escape publishes |
|---|---|
| a dialog or sheet, and a menu beneath | the modal's message (the top layer first) |
| a menu in a slot | the slot's message; the context menu's first, if both are filled |
| an `app_header` menu, a control's context menu or a select, in the page or in an overlay | its own, before the overlay's: `MenuCloseRequested`, `on_open_change(false)` |
| a dialog or sheet with neither message | nothing |
| nothing | nothing |

For an overlay of your own outside `AppLayout`, match the Escape key
in your `update`; the [Keyboard map](../guides/keyboard.md#escape) shows it.

## What Snora does not do

- **Keys beyond these** — Snora answers Enter and Space on its own controls, ↓ ↑ Home and End
  inside its open menus, Escape for its overlays (Law 7), and Tab and Shift+Tab. It answers
  F6 through `focus_zone`, and the shortcuts, only when the application routes
  or opts into them (the [Keyboard map](../guides/keyboard.md)). Every other key is
  the application's, and snora installs no subscription.
- **The first focus in a modal** — Tab inside an open modal goes round within the modal
  and the toasts (Law 8). Where focus *starts* when a modal opens stays the application's:
  `.id(…)` on a control and iced's `operation::focus(id)` ([Overlays](../guides/overlays.md#where-focus-starts-in-a-dialog)).
- **Per-overlay close hooks** — There is no `on_close` on the values `Dialog` and
  `Sheet`. The call that shows them takes a `Closes` (Law 4).
- **Collision detection for popovers in general** — Not a Snora concept. `app_header`'s dropdown
  is the one exception: it is kept inside the window, its height is capped to the room below,
  and the rest scrolls. A select's list is kept inside the window too. ([Anchored popover design](../contributing/anchored-popover-design.md) is the general study.)
