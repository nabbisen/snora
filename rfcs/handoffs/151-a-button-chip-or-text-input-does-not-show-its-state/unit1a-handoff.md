# Developer handoff — RFC-151 Unit 1a: disabled buttons and chips can be read

**Governing RFC.** [RFC-151](../../accepted/151-a-button-chip-or-text-input-does-not-show-its-state.md), its sections
"The look (owner, 2026-12-16)" and "Proposal" (R-1, R-2, R-4, R-9, R-10).
**Status.** Inherited from RFC-151.
**Scheduled.** 0.74, by the owner's scope of 2026-12-16 (Q-2, A-2): Unit 1a starts now; Unit 1b (snora's text input)
starts when Round 4 is ruled. **0.74 is cut when both have landed.**
**You can start now.** `Control::on_key` is already removed (`c543de1`), so `snora-interaction/src/control.rs` is yours.

## What to build

**L-1. One disabled look for every button variant and chip.**
- No fill; the palette's `border` as the edge; a `text_muted` label; and the slash.
- **A disabled control keeps the boundary it had:**
  - `primary` and `danger` turn their fill into the edge;
  - `secondary` keeps its edge;
  - **`ghost` keeps none:** a muted word and the slash, so a disabled ghost is never louder than an enabled one.
- **A disabled chip keeps a muted fill when selected.** For a chip, as for a checkbox, the fill means "on" (RFC-150).
- **No more fade.** `snora-style`'s `disabled_alpha` is used only by the button and chip styles; it goes.
- **The `NotAllowed` pointer** wherever the slash is drawn, as RFC-150's controls have it (`not_allowed_when_disabled`).

**L-2. The slash goes beside words, or across a mark, and never across a word.**
- **A button or chip with words keeps the slash's room on both sides of its label (a-sym):** the slash at 1.25 × the
  label size, so the label stays centered in every state. Unit 0 measured about 40 px wider at 100 % text and 80 px at
  200 %, with 0 of 112 cells moving between states.
- **A control that is only a mark** has the slash across the mark, with the gap the slider's thumb has, and keeps no
  room.

**L-5. One way to say "this control is a mark alone".**
- `snora::control` and `snora::design::control` take any content, so snora cannot tell words from an icon. They keep
  the room by default, because the default must never cross a word.
- **Add one way to say "mark alone":** the control keeps its own size and, if disabled, has the slash across the mark.
  Saying it changes only where the slash goes, never whether it is drawn.
- **snora's own icon-only controls use it,** so none grows. The toast's × stays 24 px. Find every one (inventory, below).
- **Its name and form are yours to design.** Put them in the review request's first lines. **If the form is not the
  obvious one, the architect takes it to the owner before you land.**

**R-9. The guidance.**
- The book recommends a button that stays enabled and says what is missing, over a disabled one (a "Save" that names
  the empty field when pressed).
- A recipe shows it, beside *An option that cannot be chosen* (RFC-150 R-7).
- snora still offers the disabled state, drawn legibly.

**R-10. The sweeps hold it.**
- Disabled buttons and chips leave the exemption list.
- Their label is read at 4.5:1, and their boundary (where they keep one) at 3:1, **from the drawn pixels**, on all
  eight presets and the two stock themes, at 100 % and 200 % text.

## Not in this unit

- **The text input** (Unit 1b): handed off when Round 4 is ruled.
- **The press, L-3** (Unit 2): handed off separately; it never holds 0.74.
- **iced's own widgets used directly:** unchanged; the book names them already.

## Step 0: the inventory and the evidence plan, before any code

In the review request's first section:
1. **Every snora control that can be disabled and is drawn as a button or chip.** At least: `design::button::{primary,
   secondary, ghost, danger}` and their `_maybe` forms, `link`, `chip::{filter, tag, removable,
   removable_with_tooltip}`, `snora::control` and `snora::design::control`. Say for each whether it holds words, a mark
   alone, or either.
2. **Every place snora itself draws an icon-only control** (the toast's ×, and any other you find), each of which takes
   "mark alone".
3. **The evidence plan:** which question each test or crop answers (the owner's GUI rules).

## Tests (each shown able to fail)

For each test, show it failing on the code before your change (or with the behaviour broken on purpose: named `cp`
backups and `sha256sum -c`, never `git checkout` or `restore`), and passing after. **Check each assertion can fail
before writing it.** Three handoffs in a row specified a test that could not fail; if one here cannot, replace it and
say so.
- **Legible:** the label and the boundary of every disabled variant and chip meet the levels above, on every preset,
  both text sizes, from the drawn pixels.
- **Nothing moves:** size, label position and wrap are the same enabled, disabled, hovered and pressed, in every
  variant (R-4).
- **Never across a word:** for every control with words, the slash's pixels do not overlap the label's.
- **A mark alone keeps its size:** the toast's × is 24 px enabled and disabled.
- **The ghost has no edge** when disabled.
- **A selected disabled chip has a fill; an unselected one has none.**
- **Keyboard:** a disabled button or chip is not a focus target, and an enabled one is reached by Tab. Unchanged, but
  this unit changes the drawing around both, so the test runs on it.
- **Right to left:** the slash's room mirrors; the label stays centered.
- **Both renderers** run in CI. Locally, run tiny-skia; run wgpu with one test thread.

## Book, CHANGELOG, guide

- **The book:** the theme page's disabled lines; the guidance and the recipe (R-9); the "mark alone" form. **Every new
  line says "from 0.74"** (A-2): the site is deployed from `main`, and its readers are on 0.73 until the cut.
- **The CHANGELOG `[Unreleased]`:** under Changed, **disabled buttons and chips are no longer faded**, and **buttons and
  chips with words are wider in every state** (by about 40 px at 100 % text), so **screenshots and tight layouts
  change.** Name only public items.
- **The migration guide** is the architect's, at the cut. Put what it needs in the review request.
- **The color spelling is `color`.**

## The owner's machine rules (2026-12-16, `.git-exclude/rules/`)

- **Locally, only:** `cargo fmt --all --check`, clippy on the changed crates, and the changed crates' tests. CI runs
  the full matrix after landing.
- **Every heavy run through `.git-exclude/tools/heat-guard.sh <command>`:** it waits for load and heat, runs at
  `nice -n 19 ionice -c 3` with 16 jobs, pauses at 85 °C until under 70 °C, and reports the duration and peak
  temperature. **Report both for each heavy run.**
- **One target directory per working copy;** remove any extra one you made.
- **No real windows.** On this machine every window, a nested X server included, joins the owner's desktop (the 0.73
  cut). Crops come from the headless renderer.
- **Questions and proposals go in the review request,** never as a chat question.

## Review request and landing

- **Review request:** `.git-exclude/review-request/rfc151-unit1a/README.md`, with the inventory, the "mark alone" form,
  the evidence plan, each test's failing-first output, the crops (enabled beside disabled, every variant and chip, all
  eight presets, 100 % and 200 %, in color, grey and blurred), and the heavy runs' durations and peaks.
- **Commits:** local, with the noreply identity. Land on `main` once approved (the owner's push authority,
  2026-11-18).
