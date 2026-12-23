# Developer handoff — RFC-151 Unit 2: a press shows, by pointer, touch and key

**Governing RFC.** [RFC-151](../../accepted/151-a-button-chip-or-text-input-does-not-show-its-state.md): R-3, R-4 and
"The look (owner, 2026-12-16)", L-3.
**Status.** Inherited from RFC-151.
**Scheduled.** 0.75 (ROADMAP, "Now"). It ships at the first cut after it is ready and holds no release.
**You can start now.** RFC-153 Unit 1 lands first; it changes the focus color, not `Control`'s events. Rebase on it before
you draw the evidence.

## What to build

**A pressed control draws an inner ring:** 2 px wide, in the label's color, the same for pointer, touch and key: **3 px inside
the control's edge, or 1 px where the control's padding is under 4.5 px on any side** (owner, 2026-12-23; RFC-151, "The
ring's place"). Everything else a press draws today stays.

**1. The drawing, once, in `snora_interaction::Control`.**
- Every snora control that publishes on a press goes through it, so no style and no call site can forget the ring.
- **The color is the drawn style's `text_color`,** so it follows an application's own `.style` too.
- **The corner follows the control's:** its radius less the ring's inset (3 or 1 px), never under 0.
- **It is drawn above the content,** as the focus ring is, so an opaque content cannot hide it. It stays inside the control,
  so it needs no layer of its own unless you find one does.
- **It takes no room** (R-4): no size, label position or wrap changes.
- **A `focus_only` control draws none.** A radio group and a slider publish nothing on Enter or Space, and a ring would
  say something was pressed.

**2. The key press,** in Unit 0 §4's "cleared" form.
- **Set** on the key-down that publishes: focused, enabled, Enter or Space with no Ctrl, Alt or logo key, **not a repeat**.
- **The status is `Pressed`** while it is set, wherever the cursor is, so the fill and an application's own style see a key
  press exactly as they see a pointer's.
- **Cleared,** never only hidden, on each of:
  - the release of **the key that set it** (another key's release leaves it);
  - losing focus, by an operation too (an operation raises no event);
  - the window's `Unfocused`;
  - being disabled, **at the rebuild that disables it** (`Control::diff`; RFC-157 R-1, accepted 2026-12-22), not at the next event;
  - a pointer press elsewhere;
  - a layer covering the control.
- **Publishing does not change:** once, on key-down. A key-up is not captured.
- **The held key is the control's, not the place's.** When a press removes its own row, focus may pass to the control that
  takes the place (RFC-120, RFC-147, RFC-149). That control was not pressed and must not draw the ring.

**Places in today's code to watch** (`crates/snora-interaction/src/control.rs`):
- `status_now` gives `Pressed` only with the cursor over the control.
- `update` returns early when an event is already captured. A release, or an `Unfocused`, must be read before that return.
- iced's `KeyReleased` carries `physical_key`. The logical `key` can change between down and up with a modifier; check
  which one identifies the key safely, and say so.

## Step 0: before any code, in the review request's first section

1. **The inventory: every snora control that is pressed,** found by drawing, not by searching. For each: its height at
   100 % and 200 % text, what it holds, and **whether the ring would touch its words or its mark.** At least: the four button
   variants, `link`, the chips and their ×, tabs, side bar items (three forms), menu items, breadcrumbs, the header's
   trigger, the notice's buttons, the toast's ×, the dropdown and select, checkbox and switch rows, `snora::control` and
   `snora::design::control`.
2. **Where it does touch, stop and propose.** A 24 px mark leaves 14 px inside the ring, and a link has little or no
   padding. L-3 was ruled on six kinds of button and chip, all with room, so **what a control without that room draws is
   not ruled.** Draw the candidates at 100 % and 200 %, on `light`, `dark_aaa` and `high_contrast_dark`, and put your
   recommendation first. I take it to the owner. **Build the rest meanwhile;** the two do not depend on each other.
3. **The evidence plan:** which question each test or crop answers.

## Tests, each shown able to fail

Show each failing before the change, or with the behavior broken on purpose (named `cp` backups and `sha256sum -c`; never
`git checkout` or `git restore`). **If one here cannot fail, replace it and say so.**

- **Pressed differs from hovered, not only from rest,** on all eight presets and both stock themes, for every variant.
  `design_control_variants.rs` compares with rest on purpose, because of `light_aaa` and `dark_aaa` (P28): change that
  comparison and its comment.
- **The ring is read from the drawn pixels:** 2 px, at its inset (3 or 1 px), and 3:1 or more against the fill it is drawn on, at 100 %
  and 200 % text. The levels come from the palette under test, not from the token the drawing reads.
- **Pointer, touch and key draw the same inner ring.** A key press also has the focus ring; a pointer press has none.
- **Nothing moves,** and the ring never overlaps the label's pixels, except the three meetings
  RFC-151 names ("The ring's place"), listed by name so that a fourth fails.
- **The key press, one test per way it is cleared,** each ending with the control seen at rest **after focus returns**, so a
  flag that was only hidden is caught. Include:
  - a dialog opened by the press and then closed;
  - `Unfocused` with the release never arriving;
  - Tab while Space is held, then back;
  - Enter released while Space is still held.
- **A held key's repeats** publish once, and never set the look on a control that focus moved to.
- **The row that takes a removed row's place** does not draw the ring.
- **Ctrl+Enter, Alt+Space and the logo key** draw nothing.
- **A disabled control and a `focus_only` control** draw no ring.
- **No release's number in an edit of a live file.** Take the minor from `CARGO_PKG_VERSION` (the 0.74 cut's lesson).
- **Both renderers in CI.** Locally tiny-skia; wgpu with one test thread. `press_on` sends no `text`.

## The held row of RFC-155

**H1 (V2-115) is unblocked by this unit.** Build it in its own commit, after the press, in the same landing. It is the last
row, and RFC-155 closes with it.

## Not in this unit

- **When a message is published.** R-3 keeps it on key-down.
- **A minimum time for the look.** A device that sends key-down and key-up at once, such as a switch or an on-screen
  keyboard, may show nothing. That is not measured. The book names it as a limit.
- **iced's own widgets used directly.** Unchanged.

## Book, CHANGELOG, guide

- **`design/buttons.md`, "Hovered and pressed":** the ring; the same for a key; pressed differs from hovered. The accessibility
  guide's keyboard section says a key press shows. **Every new line says "from 0.75".**
- **Name two limits there:** the one above, and that **on outline kinds (secondary, ghost, an unselected chip) the inner
  ring and the focus ring are the same color** and are told apart by place alone (Unit 0: 48 of 56 cells).
- **CHANGELOG `[Unreleased]`, Changed.** Screenshots of a pressed control change; nothing at rest does.
- **The migration guide** is mine, at the cut. Put what it needs in the review request.
- **The spelling is `color`.**

## The owner's machine rules (`.git-exclude/rules/`)

- **Locally, only** `cargo fmt --all --check`, clippy on the changed crates, and their tests, default features too. CI runs
  the full matrix.
- **Every heavy run through `.git-exclude/tools/heat-guard.sh`;** report duration and peak.
- **One target directory per working copy. No real windows. Never touch the owner's settings.**
- **Questions and proposals go in the review request,** never as a chat question.

## Review request and landing

- **Two sends are fine:** Step 0 with its proposal first, then the build.
- **`.git-exclude/review-request/rfc151-unit2/README.md`:** Step 0; each test's failing-first output; crops of rest, hover,
  pointer-pressed, focused and key-pressed, on all eight presets, at 100 % and 200 %, in color, gray and blurred; the heavy
  runs; any red run and its fix.
- **Commits:** local, with the noreply identity; each one builds on its own. Land on `main` once approved (the owner's push
  authority, 2026-11-18).
