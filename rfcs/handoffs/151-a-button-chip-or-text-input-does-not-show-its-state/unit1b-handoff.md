# Developer handoff: RFC-151 Unit 1b, snora's own text input

**Governing RFC.** [RFC-151](../../accepted/151-a-button-chip-or-text-input-does-not-show-its-state.md):
- "Amended after Unit 0" (Q-R1 to Q-R3');
- "The look" (L-2 with the start, L-4, L-5);
- "Proposal" (R-1, R-4 to R-7, R-10).

**Status.** Inherited from RFC-151.

**Scheduled.** 0.74, by the owner's scope of 2026-12-16 (A-1, A-2). **0.74 is cut when Units 1a and 1b have both
landed.** If this unit slips by more than a few days, the architect tells the owner, with dates.

**You can start now.** The last look question was ruled on 2026-12-16 (L-Q6': the start).
- Unit 1a is in progress and edits the button and chip styles and `snora-interaction/src/control.rs`. **This unit
  touches neither.** Whichever unit lands second rebases on the first.
- RFC-152's correction batch edits book pages this unit also edits (`guides/accessibility.md`,
  `reference/architecture.md`, `getting-started/05-when-to-use.md`). The same rule applies: whichever lands second
  rebases.

## What to build

**One text input, on both paths, like the five form controls** (`checkbox`, `toggler`, `radio_group`, `select`,
`slider`, RFC-150).
- **The engine path:** `snora_widgets::form`, re-exported by `snora` beside the five (`crates/snora/src/lib.rs:223`).
- **The design path:** `snora::design`, beside `snora::design::{checkbox, …}` (`crates/snora/src/design.rs:216`).
- On each path its colors come from where the five take theirs: the host theme on the engine path, the tokens on the
  design path.
- **snora re-exports no iced `text_input`,** so this is the only text input in snora's API (Q-R1).

**R-5. The edge holds 3:1 in every state.**
- On the design path the edge comes from the palette's checked `border`, or something stronger.
- Hover and focus may draw a stronger edge, never a weaker one.
- A disabled field keeps its edge (L-1: a disabled control keeps the boundary it had).

**R-6 and L-4. The hint can be read, and cannot be taken for typed text.**
- **Italic, at full size, in `text_muted`** (on the engine path, the level the five use for a muted label). It holds the
  preset's text level against the field's fill: 4.5:1, or 7:1 on the AAA presets.
- **A font with no italic face draws it upright, with no error.** iced 0.14 asks for no synthetic slant.
- **Nothing moves** when the hint appears or goes (R-4).
- **One structure.** Unit 0 drew the hint with snora's own text, because iced 0.14.2 draws the hint in the value's font
  and size. Choose one structure that does this, and describe it in Step 0.
  - **Keep the hint as the iced input's own placeholder, if your structure allows it.** Then an accessibility tree,
    once iced has one (REQ-001), can report it as the field's hint rather than as loose text.
  - If the structure cannot keep it there, say what it does instead.

**R-7 and L-2. A disabled field can be read, and shows the slash.**
- **The value holds 4.5:1.** No accent anywhere.
- **The slash sits at the start, beside the words** (L-Q6'), at 1.25 × the value's size, in the room the field keeps in
  **every** state. The room is about 21 px at 100 % text and 37 px at 200 %, and it grows with the text size.
- The value, the hint and the caret all start after the room. **The slash never crosses a word.**
- **The `NotAllowed` pointer** where the slash is drawn, as on the five.
- **A disabled field is not a Tab stop,** as the five are not. First check what iced 0.14.2's `text_input` does with no
  `on_input`, and state it.

**R-4. Nothing moves.**
- The field's size, and where its text starts, are the same in every state: enabled and disabled, hovered, focused,
  empty and filled.
- **A focused field with a value longer than the field,** caret at the end: the scrolled text is clipped at the room's
  edge, never drawn under the room or the slash.

**The keyboard route** (the owner's 2026-11-04 rule; state it in the rustdoc):
- Tab and Shift+Tab reach it.
- A focused field keeps every arrow (RFC-132 R-5).
- Typing and editing keys are iced's. Enter publishes only if the application asks for it (`on_submit` or your name
  for it).
- Inside a modal, Tab is bounded to the modal (Law 8).

**Right to left.**
- The room is on the start side, so on the right in RTL, and it mirrors.
- **Draw real Arabic or Hebrew text,** in a font this machine has, not only Latin laid out right to left.
- **A value that runs the other way from the layout** (Latin in an RTL layout, Arabic in an LTR layout) stays clear of
  the room too.

**The surface: less is more.**
- Propose the methods in Step 0, each with the reason an application needs it. At least: the value, the message on
  input, the hint, disabled, an `id` for focus (as the five have).
- **For each iced `text_input` method you leave out,** say what an application moving from iced's input loses. Name
  `secure` (password fields) and `on_paste` explicitly: keep or leave out, with a reason.
- **If the surface is not the obvious one,** the architect takes it to the owner before you build past Step 0.
- **No end-aligned value option.** If one is ever wanted, it is a later RFC.

## A-1: one text input on the path people copy

- **Move every example and book snippet that uses iced's `text_input` to snora's.** Today there are two:
  `examples/multi_view/src/main.rs:165` and `examples/book_snippets/src/guide_keyboard.rs:117`. Search again at your
  base.
- **The book recommends snora's input alone.** iced's own inputs stay named as iced's, with their fixes (Q-R2):
  `text_input`, `combo_box`, `text_editor` (which iced 0.14.2 never draws disabled), and `pick_list`'s hint.
- **The pages that name a text input today** (`git grep -l text_input -- docs/src`, outside the migration guides):
  `design/theme.md`, `design/high-contrast.md`, `design/text-and-target-size.md`, `getting-started/05-when-to-use.md`,
  `guides/accessibility.md`, `guides/keyboard.md`, `guides/overlays.md`, `reference/architecture.md`,
  `reference/overlay-interaction-semantics.md`, `contributing/semantic-accessibility.md`,
  `contributing/api-freeze-review.md`. **Leave `api-freeze-review.md` to the architect,** and list what it needs in the
  review request.
- **Sentences that become false when this lands** (the cut notes C-3, C-9 and C-12):
  - `guides/accessibility.md:310` ("dimmed … until its own change");
  - `getting-started/05-when-to-use.md:39-43` ("snora has no field widgets of its own");
  - `reference/architecture.md:237-239` ("Use iced's `text_input`").
  - Rewrite each one in this unit. **Every new line says "from 0.74"** (A-2): the site is deployed from `main`, and its
    readers are on 0.73 until the cut.
- **The book also says:**
  - the italic fallback (upright, no error);
  - **the dyslexia trade-off:** italic is harder for some readers with dyslexia in running text, but a hint is a few
    words, and it keeps its reading level;
  - **a hint is not a label:** what the reader must know goes in a label (R-6).

## Not in this unit

- Buttons and chips (Unit 1a). The press, L-3 (Unit 2, handed off separately; it never holds 0.74).
- **iced's own inputs used directly:** unchanged. The book names them and their fixes.

## Step 0, before any code (the review request's first section)

1. **The structure:** how the hint is drawn in italic, how the room is kept, and where the slash is drawn.
   - The hint question above: can it stay the iced input's placeholder?
   - What iced 0.14.2 does with no `on_input`: focus, caret, selection, copy.
2. **The surface** (above), with what an application loses for each iced method you leave out.
3. **The inventory:** every example, snippet and book page to change (A-1), and C-3, C-9 and C-12.
4. **The evidence plan:** which question each test or crop answers (the owner's GUI rules).

**Post Step 0 to the review request and wait for the architect's answer before you build.**

## Tests (each shown able to fail)

For each test, show it failing on the code before your change, or with the behavior broken on purpose, and passing
after. To break something on purpose, use named `cp` backups and `sha256sum -c`, never `git checkout` or `restore`.
**Check that each assertion can fail before you write it.** Three earlier handoffs specified a test that could not fail;
if one here cannot, replace it and say so.
- **Legible:** the edge at 3:1 and the hint at the preset's text level in every state, and the disabled value at
  4.5:1, read **from the drawn pixels**:
  - on all eight presets and the two stock themes;
  - at 100 % and 200 % text;
  - left to right and right to left.
- **The sweeps (R-10):**
  - the edge joins the non-text sweep, and the hint and the disabled value join the text sweep;
  - **a disabled text input leaves the exemption list** (`crates/snora/tests/nontext_sweep.rs:29, 1969`). Unit 1a
    removes buttons and chips from the same list, so coordinate the wording.
- **Nothing moves:** the field's size and where its text starts, across every state and empty against filled.
- **Never across a word:** the slash's pixels do not overlap the value's.
- **A long, focused value:** no text pixel inside the room.
- **The hint is told apart from a value** by shape: an italic hint differs from the same words typed, in a font with an
  italic face.
- **The fallback:** a font with no italic face draws the hint upright, with no error.
- **Keyboard:**
  - Tab reaches an enabled field, in LTR and RTL, and not a disabled one;
  - inside a modal, Tab stays in the modal;
  - a focused field keeps ← and →.
  - **The test rig's `press_on` sends no `text`** (a blind spot found in 0.72). Type with real text events, and show
    that a typed character arrives.
- **The `NotAllowed` pointer** over a disabled field.
- **Both renderers** run in CI. Locally, run tiny-skia, and wgpu with one test thread.

## CHANGELOG and guide

- **The CHANGELOG `[Unreleased]`:**
  - Added: snora's text input, on both paths, with its keyboard route.
  - Changed: examples and the book now use it.
  - Name only public items. The spelling is `color`.
- **The migration guide** is the architect's, at the cut. In the review request, write what it needs:
  - how to move from iced's `text_input`, method by method;
  - **why every field's text starts about 21 px in:** so that the slash, when drawn, sits beside the words, and
    nothing moves.

## The owner's machine rules (2026-12-16, `.git-exclude/rules/`)

- **Locally, run only:** `cargo fmt --all --check`, clippy on the changed crates, and the changed crates' tests. CI
  runs the full matrix after landing.
- **Anything that builds, tests, renders, or works on pictures goes through `.git-exclude/tools/heat-guard.sh
  <command>`.** The guard waits for load and heat, runs at `nice -n 19 ionice -c 3` with 16 jobs, and pauses at 85 °C
  until under 70 °C. **Report each heavy run's duration and peak temperature.**
- **One target directory per working copy.** Remove any extra one you made.
- **No real windows.** Crops come from the headless renderer.
- **Questions and proposals go in the review request,** never as a chat question.

## Review request and landing

- **Review request:** `.git-exclude/review-request/rfc151-unit1b/README.md`. Step 0 goes first. Then:
  - each test's failing-first output;
  - the heavy runs' durations and peaks;
  - **the crops:**
    - enabled, focused, hovered, empty with the hint, filled, and disabled;
    - all eight presets and the two stock themes;
    - 100 % and 200 % text;
    - LTR, and RTL with real Arabic or Hebrew text;
    - in color, grey and blurred;
    - the long focused value.
- **Commits:** local, with the noreply identity. Land on `main` once approved (the owner's push authority,
  2026-11-18).
