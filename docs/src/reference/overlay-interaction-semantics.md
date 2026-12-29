# Overlay interaction semantics

This page is the normative reference for how snora's overlays coexist, how they are dismissed, what the keyboard and the pointer
reach while one is open, and what stays the application's. Each law names the tests that hold it.

## The laws

### Law 1 — Z-stack order

The engine renders layers from bottom to top. This order is part of the
framework contract; it must not change without an RFC.

```text
0. skeleton       — header + (side_bar | body) + footer
1. menu backdrop  — transparent click sink (if a menu is open)
2. header_menu    — menu content of your own, under the header
3. context_menu   — floating menu at click point
4. modal dim      — dim click sink (if a modal is present), 44% on
                     both paths
5. dialog         — centered; token-styled card via design::render
6. sheet          — edge-anchored panel
7. toasts         — always on top, RTL-aware anchor
```

A dropdown of `app_header` and a select's list are not layers of this stack. Each floats over the layer its own control is in, and
covers the page while it is open.

Layers 1–6 are conditional on the corresponding `AppLayout` fields being
populated. Layer 7 is always evaluated but emits nothing when the toast
queue is empty. It is composed above layers 0–6 as a whole, so that a menu or a
modal coming or going does not rebuild the toasts.

**Held by:** four tests, in `crates/snora/tests/render_semantics.rs`, each of which fails if the two layers it names are pushed the other way round: dialog (5) against sheet (6), `sheet_renders_above_dialog_when_both_overlap`; sheet (6) against the modal dim (4), `sheet_content_button_reachable`; toast (7) against modal state (4–6), `toast_dismiss_reachable_above_modal`; menu backdrop (1) against the modal dim (4), `menu_and_modal_together_menu_is_dominated_but_dialog_still_works`. **Not held:** the full 0–7 sequence as one ordered whole, and the relative order of layers 1–3 (menu backdrop, `header_menu`, `context_menu`): no test builds enough overlap between them to tell their push order. A test of the whole sequence would compare a constant with itself, because every push in `render_with_style` is guarded by a presence condition and none by a reordering one.

### Law 2 — Menus are lightweight and below modal state

Header and context menus are lightweight overlays. If a modal exists, modal
state dominates menus visually and interactively. Recommended app behavior:
close menus before opening a modal; do not intentionally keep menus open
under a modal.

**Held by:** `menu_and_modal_together_menu_is_dominated_but_dialog_still_works` (`render_semantics.rs`): with a header menu and a dialog together, a click aimed at the menu item is captured by the dim and produces `CloseModals`, not the menu's own message, and the dialog's button still fires.

### Law 3 — Dialog and sheet may coexist (advanced)

If both `dialog` and `sheet` are present, both render and the sheet is above
the dialog. This is supported (the z-stack guarantees it), but it is
documented as **advanced**. Prefer one modal surface at a time.

**Held by:** `dialog_and_sheet_coexist_sheet_content_reachable` (`render_semantics.rs`): with a dialog and a sheet both open, the sheet's button is findable and its click produces `SheetAction`, so both render; and `sheet_renders_above_dialog_when_both_overlap`, the test of Law 1's dialog and sheet boundary: a click aimed at the dialog's button, where the sheet covers it, is captured by the sheet and never reaches `DialogOk`, so the sheet is above the dialog.

### Law 4 — One close message per overlay class

There are two close messages:

- `on_close_menus` — dispatched when the user clicks outside an open
  header or context menu.
- `on_close_modals` — dispatched when the user clicks the dim backdrop of
  a dialog or sheet.

Individual overlay values (`Dialog`, `Sheet`) do **not** carry their own
outside-click close messages.

**An open list is not an overlay value, and asks for itself.** A menu of `app_header` sends
`MenuAction::MenuCloseRequested`, and a select `on_open_change(false)`, for a click outside and for Escape. Where
`on_close_menus` is set, that is published instead, and the list sends nothing. In a dialog or a sheet a select always asks for itself.

**Held by:** `outside_click_on_menu_emits_close_menus` (an outside click with a menu open produces `CloseMenus`) and `outside_click_on_modal_emits_close_modals` (an outside click on the dim produces `CloseModals`), both in `render_semantics.rs`. **Not held by a test:** that an individual overlay carries no close message of its own. `Dialog` and `Sheet` (`crates/snora-core/src/overlay.rs`) have no such field, and the type signature enforces that at compile time.

### Law 5 — A missing close message does not hide content

If an overlay is populated but its close message is `None`, the engine still
renders the content:

- **Modal overlays** — the dim layer still paints (to signal "this is
  modal"), **and still blocks pointer input from reaching content
  beneath it**: a click or a scroll over the dim does nothing. The
  application must provide a close control inside the overlay.
- **Menu overlays** (`header_menu`, `context_menu`) — the transparent outside-click backdrop is omitted;
  the menu still renders, and the page stays live.
- **An open list** (`app_header`'s dropdown, a select) — it covers the page all the same, and asks for itself (Law 4). **If it
  asked and is still open in the next view, the page is live again** until it closes, so an application that does not answer locks
  nobody in.

Content is never silently dropped.

**Held by:** `no_close_sink_means_no_dismiss_but_content_renders` (with no `on_close_modals`, a corner click produces no `CloseModals` and the dialog's button is still findable), `modal_with_no_close_sink_still_blocks_pointer_at_dim` and `modal_with_no_close_sink_also_blocks_wheel_scroll` (the dim still blocks a click and a wheel with no sink), and, for a menu, `menu_with_no_close_sink_still_renders` (with no `on_close_menus`, the menu's content is still findable), all in `render_semantics.rs`.

### Law 6 — Toasts are above modal state

Toasts render above modals (layer 7). Operational feedback stays visible
even during a modal workflow. Use persistent error toasts sparingly — they
visually compete with a simultaneously open modal.

**When the toasts do not all fit the window,** "visible" holds for the
newest: those that fit whole are shown and the older ones wait
([Toasts](../getting-started/04-toasts.md#when-the-stack-does-not-fit)).

**Held by:** `toast_dismiss_reachable_above_modal` (`render_semantics.rs`): with a dialog open, a click on a toast's × produces its dismiss message. **A stack that does not fit** is held by `the_newest_toast_is_shown_and_can_be_closed_above_a_modal` (`crates/snora/tests/toast_overflow.rs`): fourteen toasts above a dialog, the newest drawn whole and closed by a click, at a top and a bottom position.

<a id="law-7--an-overlay-that-closes-on-a-click-outside-also-closes-on-escape"></a>

### Law 7 — Escape closes an overlay that has an escape or a close message

When a menu's backdrop or a modal's dim has a close
message (`on_close_menus`, `on_close_modals`), **Escape publishes it**, exactly as a
click on the backdrop does. The engine captures that Escape, so the application's
`iced::keyboard::listen()` never receives it. Order is Law 1's, from the top: an open
modal closes before a menu beneath it. A focused `text_input` inside a dialog takes
the first Escape itself, as iced does; the second closes the dialog.

**Why.** The keyboard cannot reach beneath a backdrop (Law 8),
and the menu's own trigger is beneath it. Without this law, a keyboard user would be
trapped in any overlay whose application had not wired Escape (WCAG 2.1.2). The rule
is the pointer's: **the keyboard leaves the way the pointer can.**

**An escape message of its own.** `AppLayout::escape(Escape
{ modal, menu })` gives an overlay a message for Escape alone. That is right for an overlay
that should close on Escape but not on a stray click outside, such as a destructive
confirmation. The rule:

> **Escape publishes the overlay's escape message if one is set, and otherwise its
> click-outside close message. The click-outside message still answers clicks.**

It is answered on the overlay's own layer, after the overlay's content, so a focused field
still takes the first Escape. With neither message set, an open header menu or select asks for itself (Law 4), and for any
other overlay Escape does nothing: the
overlay's own close button is the way out, for the pointer and the keyboard alike.
Snora installs no subscription.

**A wheel closes nothing.** What closes an overlay is a press outside it (a click or a tap) and Escape. A wheel over a dim or a
backdrop does nothing at all.

**Held by:** `crates/snora/tests/modal_keyboard.rs`. Escape publishes once and is captured, for a menu's backdrop and for a modal's
dim; it does nothing, and is not captured, for a dim with no message over a menu; and with a focused text input in a dialog it takes
two presses at most.

<a id="law-8--modal-focus-trapping-is-staged-not-shipped"></a>

### Law 8 — The keyboard reaches only what the pointer can press

**Whatever a cover hides from the pointer is out of the keyboard's reach too, and the other way round.** The covers are a modal's dim,
a menu slot's backdrop (`on_close_menus`), and an open `app_header` menu or select. Screen-reader semantics are not provided: iced
0.14 has no accessibility tree.

| Open | What is out of reach |
|---|---|
| a dialog or a sheet, with or without a close message | the skeleton and any menu |
| a menu slot with `on_close_menus` | the skeleton |
| a menu slot without it | nothing: the page stays live |
| an `app_header` menu or a select | the page, the header included. **Its own title or trigger stays in the keyboard's reach,** and Enter on it closes the list |

Toasts stay reachable over everything (Law 6).

**The pointer.** A covered layer gets no cursor: no hover, no hand, no tooltip. A drag that began before it was covered stops
moving, and its release still ends it. A wheel scrolls nothing beneath.

**The keyboard.** Beneath a cover there is no focus target, no key press, no text input, and no overlay of its own drawn above it.
Tab moves through the dialog, the sheet and the toasts, in that order, and **goes round:** past the last comes the first, and
Shift+Tab goes the other way. **Inside an open snora menu** ↓ ↑ Home and End move between its items. F6 does nothing under a cover.

**Where focus goes when the cover closes.** It returns to the control that had it, unless the page now has a different number of
controls or the application has focused something itself. Otherwise nothing is focused, and the next Tab starts from the top.
snora's own header menu titles and tab and side bar items are found by their place and name instead, so they get focus back even if
the page's controls changed. [Where focus goes](../guides/focus.md) has every case.

**The page's state is kept.** Opening and closing a modal or a menu does not rebuild the page: scroll offsets, a text input's text
and focus, and every widget's state survive. While the cover is up, a covered control shows no focus ring and a covered text input
no cursor. **A text input's cursor comes back at the end of its text,** because iced has no way to read where it was.

**Held by:** `covered_pointer.rs` and `render_semantics.rs` (the pointer), `modal_keyboard.rs` (the keyboard, focus and the page's
state, among them `opening_and_closing_any_overlay_keeps_the_pages_state`), `bars_keep_focus.rs` (the bars), `menu_arrows.rs` (the
arrows), `f6_zones.rs` (F6) and `overlay_laws.rs` (the dim as drawn, in
`the_dim_is_44_percent_with_and_without_a_close_message_on_the_engine_path` and its twin on the design path), all in
`crates/snora/tests`.

## Combination table

| Combination | Supported? | Recommended? | Notes |
|---|:--:|:--:|---|
| header menu only | ✓ | ✓ | Normal menu use. |
| context menu only | ✓ | ✓ | Normal right-click menu use. |
| header + context menu | ✓ | rare | Usually only one active menu surface. |
| dialog only | ✓ | ✓ | Normal modal use. |
| sheet only | ✓ | ✓ | Normal workflow panel use. |
| dialog + sheet | ✓ | advanced | Sheet renders above dialog. |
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
| a menu | the menu's message |
| a header menu or a select, with no `on_close_menus` | its own: `MenuCloseRequested`, `on_open_change(false)` |
| any other overlay with neither message | nothing |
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
- **Per-overlay close hooks** — There is no `on_close` on `Dialog` or
  `Sheet`. Use `AppLayout::on_close_modals` (Law 4).
- **Collision detection for popovers in general** — Not a Snora concept. `app_header`'s dropdown
  is the one exception: it is kept inside the window, its height is capped to the room below,
  and the rest scrolls. A select's list is kept inside the window too. ([Anchored popover design](../contributing/anchored-popover-design.md) is the general study.)
