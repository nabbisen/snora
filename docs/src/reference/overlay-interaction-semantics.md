# Overlay interaction semantics

This page is the normative reference for how Snora's overlay surfaces
coexist, how outside-click dismissal works, and what remains
application-owned. RFC-014-A (keyboard behavior) and RFC-014-B
(accessibility boundaries) — both landed at v0.14.0 — and RFC-060
(frame-level keyboard navigation, landed at v0.35.0) extend this page;
they do not replace it.

## The laws

### Law 1 — Z-stack order

The engine renders layers from bottom to top. This order is part of the
framework contract; it must not change without an RFC.

```text
0. skeleton       — header + (side_bar | body) + footer
1. menu backdrop  — transparent click sink (if a menu is open)
2. header_menu    — dropdown under the header bar
3. context_menu   — floating menu at click point
4. modal dim      — dim click sink (if a modal is present): 44% on
                     both paths (`snora::render` and
                     `snora::design::render`, `DIM_ALPHA`, RFC-065)
5. dialog         — centered; token-styled card via design::render
6. sheet          — edge-anchored panel
7. toasts         — always on top, RTL-aware anchor
```

*(Corrected 2026-11-13, from the 0.62 audit: this said 40% on `snora::render`. Both paths have
drawn 44% since `eb6a544`: an empty page pixel goes from 255 to 143.)*

Layers 1–6 are conditional on the corresponding `AppLayout` fields being
populated. Layer 7 is always evaluated but emits nothing when the toast
queue is empty. It is composed above layers 0–6 as a whole, so that a menu or a
modal coming or going does not rebuild the toasts (0.69).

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

### Law 4 — Close sinks are global per overlay class

Snora exposes exactly two outside-click close sinks:

- `on_close_menus` — dispatched when the user clicks outside an open
  header or context menu.
- `on_close_modals` — dispatched when the user clicks the dim backdrop of
  a dialog or sheet.

Individual overlay values (`Dialog`, `Sheet`) do **not** carry their own
outside-click close messages. This is intentional: it makes wiring
impossible to get subtly wrong, and it means close behavior always has
exactly two channels.

**An open list is not an overlay value, and asks for itself (0.78, RFC-164).** A menu of `app_header` sends
`MenuAction::MenuCloseRequested`, and a select `on_open_change(false)`, for a click outside and for Escape. Where
`on_close_menus` is set, that is published instead, and the list sends nothing. In a dialog or a sheet a select always asks for itself.

**Held by:** `outside_click_on_menu_emits_close_menus` (an outside click with a menu open produces `CloseMenus`) and `outside_click_on_modal_emits_close_modals` (an outside click on the dim produces `CloseModals`), both in `render_semantics.rs`. **Not held by a test:** that an individual overlay carries no close message of its own. `Dialog` and `Sheet` (`crates/snora-core/src/overlay.rs`) have no such field, and the type signature enforces that at compile time.

### Law 5 — Missing close sink does not hide content

If an overlay is populated but its close sink is `None`, the engine still
renders the content:

- **Modal overlays** — the dim layer still paints (to signal "this is
  modal"), **and still blocks pointer input from reaching content
  beneath it** (RFC-084) — clicking or scrolling over the dim does
  nothing rather than reaching whatever is underneath. It just produces
  no dismiss message, since there is none to produce. The application
  must provide explicit close controls inside the overlay content.
  Before 0.41.0, a missing close sink meant the dim did not capture
  input at all — a click over it fell through to the layer beneath,
  which contradicted Law 8's own "Pointer blocking — yes" and is what
  RFC-084 corrected.
- **Menu overlays** (`header_menu`, `context_menu`) — the transparent outside-click backdrop is omitted;
  the menu still renders, and the page stays live.
- **An open list** (`app_header`'s dropdown, a select) — it covers the page all the same, and asks for itself (Law 4). **If it
  asked and is still open in the next view, the page is live again** until it closes, so an application that does not answer locks
  nobody in (0.78, RFC-164).

Content is never silently dropped.

**Held by:** `no_close_sink_means_no_dismiss_but_content_renders` (with no `on_close_modals`, a corner click produces no `CloseModals` and the dialog's button is still findable), `modal_with_no_close_sink_still_blocks_pointer_at_dim` and `modal_with_no_close_sink_also_blocks_wheel_scroll` (the dim still blocks a click and a wheel with no sink), and, for a menu, `menu_with_no_close_sink_still_renders` (with no `on_close_menus`, the menu's content is still findable), all in `render_semantics.rs`.

### Law 6 — Toasts are above modal state

Toasts render above modals (layer 7). Operational feedback stays visible
even during a modal workflow. Use persistent error toasts sparingly — they
visually compete with a simultaneously open modal.

**When the toasts do not all fit the window (0.69),** "visible" holds for the
newest: those that fit whole are shown and the older ones wait
([Toasts](../getting-started/04-toasts.md#when-the-stack-does-not-fit)).

**Held by:** `toast_dismiss_reachable_above_modal` (`render_semantics.rs`): with a dialog open, a click on a toast's × produces its dismiss message. **A stack that does not fit** is held by `the_newest_toast_is_shown_and_can_be_closed_above_a_modal` (`crates/snora/tests/toast_overflow.rs`): fourteen toasts above a dialog, the newest drawn whole and closed by a click, at a top and a bottom position.
*(Corrected 2026-12-03: until 0.69 this law was marked guarded and was false
with a full stack, where at the bottom positions the newest toasts had no
height.)*

<a id="law-7--an-overlay-that-closes-on-a-click-outside-also-closes-on-escape"></a>

### Law 7 — Escape closes an overlay that has an escape or a close message

**(RFC-119.)** When a menu's backdrop or a modal's dim has a close
message (`on_close_menus`, `on_close_modals`), **Escape publishes it**, exactly as a
click on the backdrop does. The engine captures that Escape, so the application's
`iced::keyboard::listen()` never receives it. Order is Law 1's, from the top: an open
modal closes before a menu beneath it. A focused `text_input` inside a dialog takes
the first Escape itself, as iced does; the second closes the dialog.

**Why.** The keyboard cannot reach beneath a backdrop (Law 8),
and the menu's own trigger is beneath it. Without this law, a keyboard user would be
trapped in any overlay whose application had not wired Escape (WCAG 2.1.2). The rule
is the pointer's: **the keyboard leaves the way the pointer can.**

**An escape message of its own (RFC-116 R-2).** `AppLayout::escape(Escape
{ modal, menu })` gives an overlay a message for Escape alone. That is right for an overlay
that should close on Escape but not on a stray click outside, such as a destructive
confirmation. The rule:

> **Escape publishes the overlay's escape message if one is set, and otherwise its
> click-outside close message. The click-outside message still answers clicks.**

It is answered on the overlay's own layer, after the overlay's content, so a focused field
still takes the first Escape. With neither message set, an open header menu or select asks for itself (Law 4), and for any
other overlay Escape does nothing: the
overlay's own close button is the way out, for the pointer and the keyboard alike.
`snora::keyboard::dismiss_on_escape` was deprecated in 0.57.0, and is **removed in 0.60.0**.
Snora installs no subscription.

**A wheel closes nothing (0.60, RFC-125).** What closes an overlay is a press outside it (a
click or a tap) and Escape. A wheel over a dim or a backdrop does nothing at all. *Until
0.60, a wheel over a dialog's or a sheet's dim published `on_close_modals`, once per wheel
event: a scroll that strayed off the card closed the dialog, with whatever had been typed in
it. That was never a ruled behaviour. RFC-084 had asked only that the dim block the wheel.* Its other keys are the shortcuts the application opts into
([Keyboard map](../guides/keyboard.md)).

**Checked (RFC-119, 2026-11-07): the engine's Escape is guarded** in
`crates/snora/tests/modal_keyboard.rs`: once, and `Captured`, for a menu
backdrop and for a modal dim; nothing, and `Ignored`, for a sinkless dim
over a menu; the `text_input` case in two presses at most. Each was shown
failing by its own break.

<a id="law-8--modal-focus-trapping-is-staged-not-shipped"></a>

### Law 8 — The keyboard reaches only what the pointer can press

The modal dim and the menu backdrop provide **visual modality**, **pointer
blocking** and, from 0.55, **keyboard blocking** (RFC-119). Screen-reader modal
semantics are not provided: iced 0.14 has no accessibility tree.

| Concern | Snora provides? |
|---|:--:|
| Visual modality (dim layer) | yes |
| **Pointer blocking** | **yes, and from 0.60 the same as the keyboard's (RFC-125): whatever the keyboard cannot reach, the pointer cannot reach either.** A covered layer gets no cursor: no hover, no hand cursor, no tooltip, and a drag that began before it was covered stops moving (the release still ends it). A wheel that falls through to a covered layer is captured and does nothing: it scrolls nothing beneath and closes nothing (Law 7). A press outside (a click or a tap) still closes what is open. The dialog, the sheet, an open menu and the toasts get the pointer over their own bounds. That holds under a dialog or sheet, with or without a close message (Law 5), under a menu with its backdrop, and under an open `app_header` dropdown. *(Until 0.60 it held for the `app_header` dropdown only, from 0.59. Under a dim or a menu's backdrop the page showed hover and the hand cursor. Under a context menu or an application's `header_menu`, a wheel scrolled the page. Over a dialog's dim, a wheel closed the dialog.)* Guarded in `crates/snora/tests/render_semantics.rs` (RFC-084) and `covered_pointer.rs` (RFC-125) |
| **Keyboard blocking** (what Tab and Enter reach) | **yes, from 0.55 (RFC-119).** Everything beneath the topmost backdrop is out of the keyboard's reach: no focus target, no key press, no text input, and no overlay of its own drawn above it. With a modal up, that is the skeleton and any menu. With a menu up **and** its backdrop (`on_close_menus`), it is the skeleton. A menu **without** a backdrop leaves the page reachable, by pointer and keyboard alike. An open **`app_header` dropdown** or select covers the page the same way, header included (0.59, RFC-124), whether or not `on_close_menus` is set (0.78, RFC-164). **Its own title or trigger stays in reach:** it keeps its focus and its ring, and Enter on it closes the list. The engine sees the open dropdown in the tree, so no empty `header_menu` is needed, and the dropdown floats above the page, anchored to its trigger. **The pointer follows the same rule** (the row above). Toasts stay reachable (Law 6). Independent of whether the modal has a close sink. **Inside an open snora menu (0.60, RFC-123),** ↓ ↑ Home End move between its items while focus is on its trigger, on an item, or nowhere. An arrow it answers is captured, and the application never receives it. An arrow it does not answer goes on as if no menu were open. Guarded in `crates/snora/tests/modal_keyboard.rs` and `menu_arrows.rs` |
| Keyboard dismissal (Escape) | yes: the overlay's escape message, or else its click-outside close message (Law 7; the escape field from 0.57). An open header menu or select with neither asks for itself (0.78) |
| **Where focus goes** | **When a modal closes, focus returns to the control that had it**, unless the page now has a different number of controls, or the application has focused something itself. Then focus is wherever the application put it, or **nowhere** (not the first control): the next Tab starts from the top. **snora's own header menu titles and tab and side bar items** are found by their place and name instead, so the page's controls are not counted (0.69, `bars_keep_focus.rs`); an item renamed alone is still found; moved, gone, or renamed while others of its bar changed, nothing is focused. While the dim is up, a covered control shows no focus ring, and a covered `text_input` has no cursor; both come back on closing |
| **The page's state** | **Kept.** Opening and closing a modal or a menu does not rebuild the page: scroll offsets, a text input's focus and text, and every widget's state survive. When the cover goes, the page scrolls only as far as it takes to show the control focus returns to (0.69, RFC-147). **A text input's cursor comes back at the end of its text**: the page's focus is set aside under the cover and given back by iced's `focus`, which moves the cursor to the end, and iced has no way to read where it was. Guarded in `modal_keyboard.rs` (`opening_and_closing_any_overlay_keeps_the_pages_state`), which also fails the day iced keeps the cursor. *(Corrected in 0.68: this said the cursor survives.)* |
| Frame-level zone navigation | **yes, from 0.61 (RFC-126):** `snora::keyboard::focus_zone(cycle)`, routed by the application with `cycle_zones` (F6 / Shift+F6). It moves focus to the first control of the next or previous zone, counted from the zone that holds focus, and skips a zone with nothing to focus. **F6 lands only on a zone's own controls, never inside an open menu.** **Under a cover it does nothing:** a dialog, a sheet, a menu with its backdrop, an open `app_header` dropdown or select. That is this law's rule, since `Inert` hides the zones' controls. *(Until 0.61 this was a decision only (`next_zone`), which moved no focus and ignored a covering menu. It is deprecated, and removed in 0.64.0.)* |
| Tab inside an open modal | **bounded (RFC-119):** Tab moves through the dialog, the sheet and the toasts, in that order. **It goes round** (0.78, RFC-163): past the last comes the modal's first control, and Shift+Tab goes the other way. This is what RFC-060 Q-1 called a strict trap. *(Until 0.78, nothing was focused for one press at each end.)* |

ABDD is a **layout discipline**, not a complete accessibility or
localization stack.

**Checked row by row (RFC-096, 2026-09-06):**

- **Visual modality (dim layer)** — guarded: `overlay_laws.rs` (since 0.62.0)
  reads the drawn dim from the frame on both paths
  (`the_dim_is_44_percent_with_and_without_a_close_message_on_the_engine_path`
  and its design-path twin), and the drawn suites measure what snora paints
  on both renderers. *(Corrected 2026-11-30, from the 0.68 coverage triage:
  this said nothing in the suite compares pixels, which stopped being true
  when the drawn tests arrived.)*
- **Pointer blocking (backdrop capture)** — guarded, extensively: the
  entire RFC-084 containment family (`dialog_click_does_not_dismiss_modal`,
  `modal_with_no_close_sink_still_blocks_pointer_at_dim`,
  `modal_dim_with_close_sink_blocks_wheel_scroll`,
  `modal_with_no_close_sink_also_blocks_wheel_scroll`,
  `toast_body_click_does_not_reach_content_beneath` and its RTL variant).
  Demonstrated failing originally by RFC-084 and again this session (the
  no-sink dim cases, by removing their `opaque()` wrapper).
- **Keyboard dismissal (Escape)** — guarded from 0.55; see Law 7's
  checked note.
- **Keyboard blocking, where focus goes, the page's state** — guarded
  (RFC-119), in `crates/snora/tests/modal_keyboard.rs`, on both renderers:
  Tab never finds a covered control; Enter on a control focused before the
  dialog opened publishes nothing, with and without a redraw between; a
  menu without a backdrop leaves the page reachable; focus returns, and the
  application's own focus wins; no ring under the dim, compared as whole
  frames; a covered overlay is not drawn; scroll offset and a text input's
  focus survive. Fourteen breakage rows, each shown failing.
  `render_semantics.rs` is unmodified.
- **Frame-level zone navigation** — guarded from 0.61 in
  `crates/snora/tests/f6_zones.rs`: every rule, every cover, RTL and the design path, with
  nine breakage rows each shown failing (RFC-126). `every_control.rs` reaches every zone by F6
  with its ring. *`next_zone` and its tests were removed in 0.64.0. They guarded a decision that
  moved no focus.*
- **Tab inside an open modal** — guarded: the Tab order is dialog, sheet,
  toasts (`modal_keyboard.rs`).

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

### Escape dismissal recipe (by hand; see Law 7 for what the engine does)

```rust,ignore
{{#include ../../../examples/book_snippets/src/reference_overlays.rs:overlays_escape_update}}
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
| a header menu or a select, with no `on_close_menus` | its own: `MenuCloseRequested`, `on_open_change(false)` (0.78) |
| any other overlay with neither message | nothing |
| nothing | nothing |

`dismiss_on_escape`, the helper this section used to show, was deprecated in 0.57.0 and
is **removed in 0.60.0**. For an overlay of your own outside `AppLayout`, match the Escape key
in your `update`; the [Keyboard map](../guides/keyboard.md#escape) shows it.

## What Snora does not do

- **Keys beyond these** — Snora answers Enter and Space on its own controls, ↓ ↑ Home and End
  inside its open menus (0.60), Escape for its overlays (Law 7), and Tab and Shift+Tab (0.77, RFC-161). It answers
  F6 through `focus_zone` (0.61), and the shortcuts, only when the application routes
  or opts into them (RFC-116 R-2, the [Keyboard map](../guides/keyboard.md)). Every other key is
  the application's, and snora installs no subscription. *(Corrected 2026-11-13, from the 0.62
  audit: this listed Escape, Tab and the shortcuts only.)*
- **The first focus in a modal** — Tab inside an open modal goes round within the modal
  and the toasts (Law 8, RFC-119, RFC-163). Where focus *starts* when a modal opens stays the application's:
  `.id(…)` on a control and iced's `operation::focus(id)` (0.61, RFC-127).
- **Per-overlay close hooks** — There is no `on_close` on `Dialog` or
  `Sheet`. Use `AppLayout::on_close_modals` (Law 4).
- **Collision detection for popovers in general** — Not a Snora concept. `app_header`'s dropdown
  is the one exception: it is kept inside the window, its height is capped to the room below,
  and the rest scrolls (0.59). (RFC-013-A is the general design study.) *(Corrected 2026-11-13,
  from the 0.62 audit.)*

## Record

How each law came to be checked, and what the laws said before, kept as it was written (RFC-096, 2026-09-06, and earlier). **What holds each law today is under the law, above.**

### Law 1 — Z-stack order

**Checked (RFC-096, 2026-09-06): guarded for four specific boundaries, not
for the full sequence.** Each is asserted by a test that would fail if the
two layers it names were pushed in the other order — confirmed by actually
swapping them, not by reading the code and assuming:

- **dialog (5) vs sheet (6)** —
  `sheet_renders_above_dialog_when_both_overlap`. Swapping the push order
  makes `DialogOk` fire where the test asserts it must not.
- **sheet (6) vs modal dim (4)** — `sheet_content_button_reachable`.
  Swapping makes the click land on the dim (`CloseModals`) instead of the
  sheet's own button.
- **toast (7) vs modal state (4–6)** — `toast_dismiss_reachable_above_modal`.
  Swapping makes the dim capture the toast's dismiss click instead.
- **menu backdrop (1) vs modal dim (4)** —
  `menu_and_modal_together_menu_is_dominated_but_dialog_still_works`.
  Swapping lets the menu's own message through instead of the dim's.

**Not asserted: the full 0–7 sequence as one ordered whole**, nor the
relative order among layers 1–3 (menu backdrop, `header_menu`,
`context_menu` — no test constructs enough overlap between them to
distinguish push order). RFC-094 Unit 2 considered and rejected a
decision-shaped test for the complete sequence: every push in
`render_with_style` is guarded by a *presence* condition, never a
*reordering* one, so an extracted "order" value would be a constant and a
test comparing it to itself would assert nothing — see
`docs/src/contributing/api-freeze-review.md`'s semantic-contract row for
the full reasoning. The four boundaries above are the ones a real
application layout can make contest the same pointer event; the untested
ones either never spatially overlap in practice or have no test
constructing them together at all.

### Law 2 — Menus are lightweight and below modal state

**Checked (RFC-096, 2026-09-06): guarded.**
`menu_and_modal_together_menu_is_dominated_but_dialog_still_works`
(`crates/snora/tests/render_semantics.rs`) constructs a header menu and a
dialog together and asserts a click aimed at the menu item is captured by
the dim instead — the exact "dominates... interactively" claim, not a
consequence of it. Demonstrated failing twice: RFC-094 Unit 2 found the
combination had never been constructed at all before this test existed;
this RFC additionally swapped the menu/dim push order and confirmed the
menu's own message gets through when the dim no longer sits above it.

### Law 3 — Dialog and sheet may coexist

**Checked (RFC-096, 2026-09-06): guarded, in two parts.** *"Both
render"* — `dialog_and_sheet_coexist_sheet_content_reachable`
(`crates/snora/tests/render_semantics.rs`). Demonstrated failing by
making the sheet push conditional on the dialog's *absence* (a
mutual-exclusivity bug): the sheet stopped rendering at all. *"The sheet
is above the dialog"* — `sheet_renders_above_dialog_when_both_overlap`,
the same test named for Law 1's dialog↔sheet boundary; it is one test
guarding both claims, since "above" here means exactly what Law 1's
z-stack claims for these two layers.

### Law 4 — Close sinks are global per overlay class

**Checked (RFC-096, 2026-09-06): guarded for the functional half, and
the structural half is enforced by the type system rather than a test.**
Each channel firing: `outside_click_on_menu_emits_close_menus` (menu
backdrop) and `outside_click_on_modal_emits_close_modals` (modal dim),
both in `crates/snora/tests/render_semantics.rs`. Demonstrated failing
by dropping each backdrop's `on_press` wiring in turn — each test alone
caught the break it names, with no cross-contamination. *"Individual
overlays do not carry their own close message"* is not a runtime
behavioral claim to assert: `Dialog` and `Sheet`
(`crates/snora-core/src/overlay.rs`) have no such field or method at
all, checked by reading their definitions — an absence the type
signature enforces at compile time, which a passing runtime test could
not add to.

### Law 5 — Missing close sink does not hide content

**Checked (RFC-096, 2026-09-06): guarded, both halves.** Modal:
`no_close_sink_means_no_dismiss_but_content_renders` (no dismiss
message, content still findable),
`modal_with_no_close_sink_still_blocks_pointer_at_dim` and
`modal_with_no_close_sink_also_blocks_wheel_scroll` (still blocks input,
independent of the sink) — all in `render_semantics.rs`. The two
blocking tests were demonstrated failing this session by removing the
`opaque()` wrapper from `dim_without_capture`, reproducing the
pre-RFC-084 F-02 bug exactly.

Menu: `menu_with_no_close_sink_still_renders` (RFC-096 Unit 2) —
constructs a header menu with `on_close_menus` absent and confirms the
content is still findable. Added rather than left as a gap because the
modal-side version of this exact claim was a shipped Critical
(RFC-084 F-02: a missing `on_close_modals` handler blocked nothing at
all, found by an external audit) — this is the untested half of a claim
whose other half was wrong in production once, not merely an
unexercised law. Demonstrated failing by gating the whole menu-content
push on the close sink's presence, the same shape F-02 had on the modal
side; restored once the test caught it.

### Law 6 — Toasts are above modal state

**Checked (RFC-096, 2026-09-06): guarded.** `toast_dismiss_reachable_above_modal`
(`crates/snora/tests/render_semantics.rs`) — the same test named for Law
1's toast↔modal boundary, since "toasts are above modal state" and "the
toast layer is pushed after the modal layers" are the same fact. Swapping
the push order (this RFC's evidence) makes the dim capture the toast's
dismiss click instead of the toast's own button receiving it.


### Law 7 — Escape closes an overlay that has an escape or a close message

*History.* Until 0.55 this law read "Keyboard dismissal is application-owned", and
the engine answered no key at all. RFC-060 had already added a second keyboard
decision of snora's own, frame-level zone cycling (`snora_core::focus::next_zone`, removed in
0.64.0; F6/Shift+F6 via `snora::keyboard::cycle_zones`).

RFC-014-A added a documented recipe and a small opt-in helper,
`snora::keyboard::dismiss_on_escape` (see [Keyboard
dismissal](#keyboard-dismissal) below). It was superseded by `AppLayout::escape` in 0.57
and removed in 0.60.0.


**Checked (RFC-096, 2026-09-06), and superseded in part by 0.55:** the
ownership claim of the time was not a testable behavior, and the recipe it
recommended is guarded. *"Snora does not capture keyboard events"* was an
absence — there is no installed
subscription to assert against, and `render()`'s output (an `Element`)
carries no subscription state at all in iced's model, so nothing in
this workspace's test harness could observe it either way. What *is*
testable and tested: `dismiss_on_escape` itself
(`crates/snora/src/keyboard.rs`), whose 7 unit tests match the state
table below exactly (modal-before-menu priority, no-op with no overlay,
no-op with no sink). Demonstrated failing this session by reversing the
modal-before-menu priority: `both_open_modal_takes_priority` caught it
immediately (`Some("menu")` where `Some("modal")` was expected). *Those tests went with
the function in 0.60.0. The engine's Escape is guarded as above.*
