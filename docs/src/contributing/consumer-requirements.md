# Consumer requirements register

Requirements stated by application teams, recorded as they were stated and
assessed against the tree. **This is not a commitment list.** It is the place a
requirement lives between "a team told us" and "an RFC decided it", so that it
is neither lost in correspondence nor mistaken for a promise.

Each entry records the team's own words, its status at the version it was
assessed against, the evidence, and what would satisfy it. When an RFC acts on
one, the entry links to it. When the status changes, the entry is updated in the
same change. Every entry was last re-derived at 0.78.0, on 2026-12-30.

**Layout, one rule for every entry:** the team's words; then **the current status
first**, labelled with the release it describes ("Status at 0.78.0"); then what would
satisfy the requirement. The earlier statuses, **newest to oldest** and each with the release it
described, are in the [Record](#record) at the end of the page. Work on `main` for the next
release is marked "on main, for 0.NN".

*Status terms:* each status is one of these five, and may be followed by its limit
in the same sentence: **met** (true, and asserted by a test) · **met by inspection**
(true, but nothing would fail if it stopped being true) · **partly** · **not
met** · **blocked** (snora cannot act alone).

---

## From tekstide — 2026-09-26, assessed at 0.51.0

tekstide evaluated snora at 0.33.1 and did not adopt it. This letter states what
would have to be true for adoption, as *"requirements, not requests"*.

### REQ-001 — Accessible names, roles and states

> *"If snora shipped accessible names, roles and states on its interactive
> components — backed by an accessibility tree rather than by tooltips — …
> it alone would reopen adoption here."*

**Status at 0.78.0: blocked.** iced 0.14 exposes no accessibility tree, and no AccessKit or AT-SPI crate is in snora's resolved
graph (`Cargo.lock` has no `accesskit` or `atspi` entry; 2026-12-30). Keyboard reach and operation, the part snora can deliver
without one, is met: every control snora draws is a focus target with a ring, pressed by Enter and Space, and its text input is one
too. Names, roles and states wait on iced.

- **Satisfied by:** an iced release with an accessibility tree, followed by
  snora exposing name, role and state for every interactive component.
- **Possible now:** an inventory of each component's name, role and state and
  their source (caller label, snora text, none), so the work is sized before
  iced moves. *(Theme D.)*
- **Decisive for tekstide's adoption.**

### REQ-002 — Nothing hardcoded that users configure

*Proposed as **RFC-104** (2026-09-26).*

> *"Font size, font family and every theme color come from the host."*

**Status at 0.78.0: met, with one color still fixed.** Every label size comes from the host (`default_text_size` on the engine path,
`Typography` on the design path), and `scripts/check-literal-sizes.sh` fails the build on a literal one, with an empty allow-list.
snora sets no font family for its own text; its marks and the `lucide-icons` feature's icons are drawn from two bundled fonts that draw
no text. Colors come from the theme or the tokens. **The limit:** on the design path a raised card's shadow is black. Its strength is a
token (`Tokens::elevation.shadow_alpha`), and none in the two high-contrast presets.

- **Satisfied by:** every chrome label size taken from the host (tokens on the
  styled path; an explicit input or an accepted default on the unstyled path,
  since iced 0.14 sizes are absolute), and the toast's colors from the theme.
  *(Theme A.)*
- **tekstide, second letter:** this is *"the single item that would keep us out
  regardless of the others"*. The shape that worked for them: *"no component reads
  a size or a color directly — every one takes them from a theme value the host
  supplies"*, plus **a scan that fails the build on a literal size in a surface
  file**, which is *"what keeps the rule true a year later"*. That fits snora's
  existing `scripts/check-*.sh` family.

### REQ-003 — Display text rendered verbatim

*Proposed as **RFC-105** (2026-09-26).*

> *"A component must not re-escape, re-wrap or re-interpret them."*

**Status at 0.78.0: met.** Caller text wraps inside a word when it must, on the toast, the notice and every tooltip. A toast grows with
its text, and scrolls when it is too tall for the window. **Verbatim** is asserted with tekstide's fixture (a bidi override, a newline
and a control character), found by exact content in every caller-text surface. The glyphs drawn for those characters are iced's and
cosmic-text's, and are not asserted.

- **Satisfied by:** caller text shown whole (breaking inside a word when it must),
  and a test that renders escaped markers and finds each by **exact** content.
  *(Theme E.)*
- **tekstide's acceptance criterion** (second letter, 2026-09-26): *"a fixture
  string containing a bidi override, a newline and a control character, passed in
  and read back from what the component draws."*
- **Mechanism note, measured.** A clipped text is **not** detectable by
  `visible_bounds() ≠ bounds()`. The unbroken string measured 288.0 × 18.2 for
  both, because the text widget's box is its constrained layout and the glyphs
  overflow inside it. What detects it is comparing the string's natural
  (unconstrained) size with its rendered box, the natural-size technique the
  RFC-099/100 tests already use.

<!-- The heading said "colour" until 0.72; the old anchor still works. -->
<a id="req-004--never-colour-alone"></a>

### REQ-004 — Never color alone

*Proposed as **RFC-103** (2026-09-26).*

> *"Every state that matters also carries a word or shape."*

**Status at 0.78.0: partly.** By snora's own rule (every state snora draws carries an asserted non-color cue) it is met. By
tekstide's bar (a word or a shape) two states fall short:
- **A selected chip and the sidebar's active item are told by luminance** (at least 3.0:1), not by a word or a shape. For a chip the
  caller can put a mark in the label, which is documented.
- Everything else carries a shape: the active tab's underline, a disabled button, chip or form control's slash
  (`disabled_button_look.rs`, `disabled_look.rs`), the form controls' tick, thumb, dot and chevron, and a mark for each toast intent and
  notice tone, on by default. A progress bar prints its value.
- **Held by** the state register (`snora-widgets/src/state_register.rs`) for the chrome: a state added to its list without a cue fails to
  compile; one never added to the list is not caught. The form controls are held by their own tests.

- **Satisfied by:** every snora-drawn state carrying an asserted non-color cue,
  or a documented, asserted division of labour for it. *(Theme B.)*

### REQ-005 — Contrast asserted on both renderers

> *"We ship where the GPU path may not start, so a figure from one renderer does
> not transfer."*

**Status at 0.78.0: met, for what CI renders.** CI runs the rendered tests on tiny-skia and on wgpu (through lavapipe, a software
Vulkan driver), and a parity job compares the elements both record. Contrast is read from the drawn frame, for words and non-text
elements, in every preset (`text_sweep.rs`, `nontext_sweep.rs`), and for the form controls on the engine path
(`form_unstyled_drawn.rs`). **The limits:** no hardware GPU driver is in CI; the drawn tests render at a scale factor of 2; and a
parity failure says that the renderers differ, never which one moved.

- **Satisfied by:** a guard against renderer-divergent primitives, plus the
  rendered suite running on both renderers in CI. *(Theme C.)*

### REQ-006 — Bounded work on hostile input

*Proposed as **RFC-105** (2026-09-26).*

> *"Our file explorer caps a directory at 256 drawn entries and must not stall on
> a 100,000-entry one."*

**Status at 0.78.0: met.** `bounded_work.rs`'s `laying_out_toasts_is_not_quadratic` runs in release on every push (tiny-skia): ten
times the toasts must cost under thirty times the layout time. The measured figures are in the
[performance envelope](../reference/performance-envelope.md).

- **Satisfied by:** that measurement recorded in `performance-envelope.md`, plus
  a ratio assertion (e.g. 10× input costs well under 100× time), which stays
  machine-independent. *(Theme E.)*

### From tekstide's second letter — substrate note, not a requirement

tekstide pointed at iced 0.14's `iced_selector` (`id`, `is_focused`,
`Target::bounds`, `visible_bounds`). **snora already uses it:** `iced_test`
re-exports it as `iced_test::selector`, and the rendered tests (sidebar fit,
close controls, toast target, tab bar edges) are built on those calls. **The part
not yet used is `is_focused()`**, which could assert keyboard-focus reachability.

---

## Record

The statuses before the newest, each with the release it described. They are kept as they were written
(with their dated corrections), newest first.

### REQ-001: Accessible names, roles and states

**Status at 0.73.0: blocked.** iced 0.14 still exposes no accessibility tree, and no
AccessKit or AT-SPI crate is in snora's resolved graph (`Cargo.lock` has no `accesskit` or
`atspi` entry, and none of iced 0.14's crates mentions either; 2026-12-16). Keyboard reach and operation, the part snora can deliver
without one, is met: every control snora draws is a focus target, pressed by Enter and
Space, with a ring (RFC-116, 1.0 gate 11), and the five form controls joined them in
0.65 (RFC-134). Names, roles and states still wait on iced.

**Earlier statuses, newest first:**

- **Status at 0.66.0: blocked.** iced 0.14 still exposes no accessibility tree, and no
  AccessKit or AT-SPI crate is in snora's resolved graph (`cargo tree -p snora
  --all-features`, 2026-11-28). Keyboard reach and operation, the part snora can deliver
  without one, is met: every control snora draws is a focus target, pressed by Enter and
  Space, with a ring (RFC-116, 1.0 gate 11), and the five form controls joined them in
  0.65 (RFC-134). Names, roles and states still wait on iced.
- **Status at 0.55.0: still blocked; keyboard reach delivered.** Every
  control snora draws is a focus target, pressed by Enter and Space, with a ring
  (RFC-116, gate 11 met). Names, roles and states still wait on iced.
- **Status at 0.54.0: still blocked, and one adjacent claim corrected.** The book
  said snora's controls were keyboard-reachable through iced. In iced 0.14 a
  `button` takes no keyboard input, so they are not. That is withdrawn in 0.54.0
  (migration guide §6). Keyboard *reach and operation* (WCAG 2.1.1) is not an
  accessibility tree, but it is the part snora can deliver without one: RFC-116
  plans it for 0.55.0 as 1.0 gate 11. Names, roles and states still wait on iced.
- **Status at 0.51.0 (the first assessment): blocked.** iced 0.14 exposes no accessibility tree, and no AccessKit
  or AT-SPI crate is in snora's resolved graph. snora's position (RFC-045) is to
  integrate one when iced exposes it and not to build a parallel abstraction.

### REQ-002: Nothing hardcoded that users configure

**Status at 0.73.0: met, with one color still fixed.** Every chrome label size comes
from the host (`default_text_size` on the engine path, `Typography` on the design path),
and so do the five form controls' labels (0.65). `scripts/check-literal-sizes.sh` fails
the build on a literal text size in non-test source; its allow-list has been empty since
RFC-116 Unit 3. Font family: snora sets none for its own text, which is the part of the
requirement about text. Its marks (the tick, the chevron, the × and the slash) are drawn from
`snora-marks`, a font it bundles (RFC-145, 0.69), and the `lucide-icons` feature's icons from
`lucide`; neither font draws any text. Colors come from the theme or the tokens. **The limit:** on the
design path, a raised card's shadow is black; its strength is a token
(`Tokens::elevation.shadow_alpha`: 0.12, and none in the two high-contrast presets), not chosen
against the theme. Contrast is asserted partly on style functions and partly from the drawn frame
(the drawn sweeps, RFC-131 and RFC-135).

**Earlier statuses, newest first:**

- **Status at 0.66.0: met, with one color still fixed.** Every chrome label size comes
  from the host (`default_text_size` on the engine path, `Typography` on the design path),
  and so do the five form controls' labels (0.65). `scripts/check-literal-sizes.sh` fails
  the build on a literal text size in non-test source; its allow-list has been empty since
  RFC-116 Unit 3. Font family: snora sets none for its own text, and since 0.66 (RFC-139) none
  for its own marks either. Colors come from the theme or the tokens. **The limit:** on the
  design path, a raised card's shadow is black at 12 % alpha (`snora-style`'s
  `container.rs`), not chosen against the theme. Contrast is asserted partly on style
  functions and partly from the drawn frame (the drawn sweeps, RFC-131 and RFC-135).
- **Status at 0.53.0: met (RFC-104, RFC-110, RFC-111).** The last host-independent colors are gone. The unstyled modal dim takes the pole opposite the theme's page (RFC-110), and the toast's Info text, a literal `Color::BLACK`, now follows the theme with a fallback (RFC-111). The only color literals left in non-test source are black and white chosen *against* the theme's own color (the dim's pole and the toast's fallback), and `TRANSPARENT`. Toast text is asserted ≥ 4.5:1 for every intent over all 22 built-in iced themes and the four presets' themes on the unstyled path, not only the stock two. *(Dated 2026-11-28: "the only color literals left" was not an inventory. A raised
  card's shadow, black at 12 % alpha, was not in it.)*
- **Status at 0.52.0: met for sizes and toast colors, with one color left (RFC-104).** Every chrome label size comes from the host: `default_text_size` on the unstyled path, and `Typography` roles on the styled path (tab, crumb and menu labels → `label`; header and toast title → `title`; toast message → `body`). The toast's Warning fill comes from the theme or tokens, with contrast asserted for every intent on both paths. *(Corrected 2026-10-19: asserted on the two stock themes and the four presets only. Measured over all 22 built-in iced themes, the unstyled toast misses AA on six of them, at worst Info on Kanagawa Dragon, 2.42:1, whose text is a literal `Color::BLACK`. See RFC-111.)* **`scripts/check-literal-sizes.sh` fails the build on a literal text size** in any non-test source file. It allow-lists one named constant, `CLOSE_GLYPH_SIZE`, with its reason, and rejects path-qualified wrappers such as `iced::Pixels(13.0)`. This is the scan tekstide described. **Not met: the unstyled modal dim** is still a literal 40 % black (`crates/snora/src/render.rs`); the design path derives it from tokens. RFC-104 listed it in its finding but its proposal did not cover it, and the 0.52.0 status line first said "met" without it (corrected the same day). *(Dated 2026-11-28: the allow-list's one entry, `CLOSE_GLYPH_SIZE`, was removed by
  RFC-116 Unit 3; the list is empty today.)*
- **Status at 0.51.0 (the first assessment): not met.** Chrome label sizes are literals **in both the unstyled and
  the styled variants**: tab 13, crumb 13, menu 14, header 16 (bold), and toast
  title and message 16 / 14. The styled variants pass no text size, so a host's
  `Typography` does not reach them. Color exceptions: the toast's Warning fill
  (`WARNING_COLOR`), the fixed black/white text on toast fills, and the
  default-path modal dim. Font family is met; snora sets none except for lucide
  glyphs.
  **Also a defect for current consumers:** an application's text-size setting
  does not move snora's chrome labels.

### REQ-003: Display text rendered verbatim

**Status at 0.73.0: met.** Caller text wraps inside a word when it must
(`Wrapping::WordOrGlyph`) on the toast title and message, the notice title and body, and
every tooltip (RFC-105). **Verbatim** is asserted with tekstide's fixture (a bidi override, a
newline and a control character), found by exact content in every caller-text surface. The
glyphs drawn for those characters are iced's and cosmic-text's, and are not asserted.

**Earlier statuses, newest first:**

- **Status at 0.66.0: met.** Caller text wraps inside a word when it must
  (`Wrapping::WordOrGlyph`) on the toast title and message, the notice title and body, and
  every tooltip (RFC-105). **Verbatim** is asserted with tekstide's fixture (a bidi override, a
  newline and a control character), found by exact content in every caller-text surface. The
  glyphs drawn for those characters are iced's and cosmic-text's, and are not asserted.
- **Status at 0.52.0: met (RFC-105).** Caller text wraps inside a word when it must (`Wrapping::WordOrGlyph`) on the toast title and message, the notice title and body, and every tooltip, which now has a shared 320 px maximum width. That was measured on each surface, and asserted by a rendered-area check, since `visible_bounds()` cannot see the clip. **Verbatim** is asserted with tekstide's fixture (a bidi override, a newline and a control character), which is found by exact content in every caller-text surface. **Not asserted:** the glyphs drawn for those characters, which are iced's and cosmic-text's; the harness exposes frame hashes, not pixel reads. *(Corrected 2026-10-19, RFC-108: pixels are readable. `Snapshot::matches_image` writes the frame as a lossless PNG named after its renderer. The glyphs remain unasserted because they are iced's and cosmic-text's, not because pixels cannot be read.)*
- **Status at 0.51.0 (the first assessment): partly.** No caller string is transformed (no trim, truncate,
  replace, case change or escaping), and no shaping or wrapping override is set,
  so iced's `Shaping::Auto` handles bidi. **But text that cannot be broken at a
  word is silently cut off:** a 400-character unbroken string in a toast
  measured as one line clipped at the 288 px message column, and nothing marks
  the cut. File names, paths, URLs and hashes are the usual cases. *(Dated 2026-11-28: the
  cut-off was fixed by RFC-105 in 0.52.0. Dated 2026-12-27: from 0.77 the column grows with the text, and a message too tall
  for the window scrolls, RFC-160.)*

### REQ-004: Never color alone

**Status at 0.73.0: partly.** By snora's own rule (every state snora draws carries an
asserted non-color cue) it is met; by tekstide's bar (a word or a shape) it is not, in one
place and one register:
- **The chrome's states** (an active tab, the sidebar's active item, an open menu, the
  breadcrumb's leaf and ancestors, a chip's selected and disabled states, a disabled design
  button) are in the state register (`snora-widgets/src/state_register.rs`). A state added
  to its hand-listed enum without a cue fails to compile; a state never added to the enum is
  not caught. **A disabled chip or design button is told by a luminance step**, not a word or a shape.
- **The five form controls' states** (checked, on, selected, open) carry drawn shapes (a
  tick, a thumb position, a dot, a chevron), asserted by their own tests (`form_controls.rs`
  for the tick and the thumb, the drawn sweeps for the radio dot, and
  `lucide_marks_in_the_starting_state.rs` for the tick and chevron shapes), and a disabled
  one carries a slash (0.73, RFC-150; `disabled_look.rs`). They are not in the state register.
- **A selected chip's cue is luminance** (at least 3.0:1), not a word or a shape, and so is
  the sidebar's active item (3.0:1 against the rail). tekstide's bar is met for chips by the
  caller putting a mark in the label, which is documented.
- **Variants:** a toast's intent and a notice's status tone each carry a mark that differs by
  shape, on by default (0.67, RFC-143: `AppLayout::toast_marks`, `Notice::mark`). A progress
  bar's tone stays color, with its value printed as a percentage.

**Earlier statuses, newest first:**

- **Status at 0.66.0: partly.** By snora's own rule (every state snora draws carries an
  asserted non-color cue) it is met; by tekstide's bar (a word or a shape) it is not, in one
  place and one register:
  - **The chrome's states** (an active tab, the sidebar's active item, an open menu, the
    breadcrumb's leaf and ancestors, a chip's selected and disabled states, a disabled design
    button) are in the state register (`snora-widgets/src/state_register.rs`). A state added
    to its hand-listed enum without a cue fails to compile; a state never added to the enum is
    not caught.
  - **The five form controls' states** (checked, on, selected, open) carry drawn shapes (a
    tick, a thumb position, a dot, a chevron), asserted by their own tests (`form_controls.rs`
    for the tick and the thumb, the drawn sweeps for the radio dot, and
    `lucide_marks_in_the_starting_state.rs` for the tick and chevron shapes), but they are not in
    the state register.
  - **A selected chip's cue is luminance** (at least 3.0:1), not a word or a shape. tekstide's
    bar is met for chips by the caller putting a mark in the label, which is documented.
  - **Variants:** at 0.66.0 a toast's intent and a notice's tone are color alone, by RFC-093's
    ruling. **On main, for 0.67** (RFC-143): each intent and status tone carries a mark that
    differs by shape, on by default. A progress bar's tone stays color, with its value printed
    as a percentage.
- **Status at 0.53.0: met by snora's rule, with the same qualification (RFC-109).** Ancestor breadcrumbs now carry a drawn cue, an underline, asserted by rendered bounds. Until now the leaf's `Position` was, by omission, the ancestors' only cue too. The selected chip's luminance cue and its documented label-mark remedy are unchanged.
- **Status at 0.52.0: met by snora's rule, with one qualification (RFC-103, RFC-106).** Every state snora draws carries an asserted cue, held by a state register that fails to compile without one (see the accessibility guide's table), and the disabled unselected chip, which looked enabled, is fixed. **Qualification:** a selected chip's cue is luminance (≥ 3.0:1, measured 6.19–11.75:1), not a word or shape. tekstide's word-or-shape bar is met for chips by the caller putting a mark in the label, which is documented. Variants remain the caller's to put into words, by ruling (RFC-093). *(Dated 2026-11-28: the register is hand-listed, so "every state snora draws" held
  only for the states listed in it. The form controls of 0.65 are not.)*
- **Status at 0.51.0 (the first assessment): partly.** The active tab carries a shape (the underline). The sidebar
  active item is a fill, asserted at 3.0:1 or more against the rail. **A chip's
  selected state differs from unselected in color only.** Its luminance
  difference measures 6.19–11.75:1, but it has no word or shape, and no test
  asserts it. Toast intent, notice tone and progress tone are color alone by
  ruling (RFC-093: the caller supplies the words). That division of labour is
  documented for variants, **not for states**. *(Dated 2026-11-28:
  the chip's luminance cue has been asserted since RFC-103 and RFC-106.)*

### REQ-005: Contrast asserted on both renderers

**Status at 0.73.0: met, for what CI renders.** CI runs the rendered tests on tiny-skia and on
wgpu (through lavapipe, a software Vulkan driver), and a parity job ("The two renderers draw the
same elements") compares the elements both jobs record. Contrast is read from the drawn frame:
the drawn sweeps (`text_sweep.rs`, `nontext_sweep.rs`) measure the words and non-text elements
snora draws on the design path, in every preset (RFC-131, RFC-135), and `form_unstyled_drawn.rs`
the form controls on the engine path. **The limits:** hardware GPU drivers are not in CI; the
drawn tests render at a scale factor of 2; and a parity failure says the renderers differ,
never which one moved.

**Earlier statuses, newest first:**

- **Status at 0.66.0: met, for what CI renders.** CI runs the rendered tests on tiny-skia and on
  wgpu (through lavapipe, a software Vulkan driver), and a parity job ("The two renderers draw the
  same elements") compares the elements both jobs record. Contrast is read from the drawn frame:
  the drawn sweeps (`text_sweep.rs`, `nontext_sweep.rs`) measure the words and non-text elements
  snora draws on the design path, in every preset (RFC-131, RFC-135), and `form_unstyled_drawn.rs`
  the form controls on the engine path. **The limits:** hardware GPU drivers are not in CI; the
  drawn tests render at a scale factor of 2; and a parity failure says the renderers differ,
  never which one moved.
- **Status at 0.53.0: met for what CI renders, with its limits stated (RFC-108).**
  - **Both renderers:** CI runs the rendered suite on wgpu, on lavapipe (a software
    Vulkan driver), and on tiny-skia. Each test asserts which renderer drew its frame,
    from the frame's own file name.
  - **Contrast from pixels:** eight element groups are measured from the drawn frame
    against the floors their style tests use.
  - **A guard against divergent primitives:** a third job compares 92 elements across
    the two renderers (core color and bounds, edge pixels excluded). It was shown to
    fail on a reintroduced RFC-102 defect. **It answers "do the two renderers draw
    this the same?", never "which one changed?".** A parity failure says they
    differ, not which one moved or why. A before-and-after claim needs one renderer
    compared with its own earlier output. Reading a cross-renderer table as
    before-and-after produced two wrong claims about `snap` during 0.53.0, both
    corrected (RFC-108).
  - **Not covered:** hardware GPU drivers, where three stock-dark marks differ by one
    level from lavapipe; scale factors other than 2, since the simulator renders only
    that; and text glyphs, whose floors are asserted on the style color.
    *(Dated 2026-11-28: the counts in this status, "eight element groups" and "92 elements", were 0.53.0's; the drawn
    sweeps of 0.62 and 0.63 measure far more, and no test pins either number. Text is measured as drawn too, since
    RFC-131.)*
- **Status at 0.51.0 (the first assessment): partly.** Contrast is asserted on style functions, which does not
  depend on the renderer, provided no primitive the renderers draw differently
  alters what sits under text. RFC-102 removed the known one, but no general guard
  exists. The rendered suite passes under wgpu (measured locally, serialised), but
  CI renders tiny-skia only, and no test reads contrast from pixels. *(Dated 2026-11-28:
  both halves of the last sentence stopped being true at 0.53.0.)*

### REQ-006: Bounded work on hostile input

**Status at 0.73.0: met.** `bounded_work.rs`'s `laying_out_toasts_is_not_quadratic` runs in
release on every push (tiny-skia; the wgpu job leaves it out on purpose): ten times the toasts
must cost under thirty times the layout time. The measured figures are in
`performance-envelope.md`, as a one-off record from 2026-09-26.

- **tekstide's acceptance criterion:** *"one input far past any plausible use …
  with the number written down, not the word 'fast'."*

**Earlier statuses, newest first:**

- **Status at 0.66.0: met.** `bounded_work.rs`'s `laying_out_toasts_is_not_quadratic` runs in
  release on every push (tiny-skia; the wgpu job leaves it out on purpose): ten times the toasts
  must cost under thirty times the layout time. The measured figures are in
  `performance-envelope.md`, as a one-off record from 2026-09-26.
- **Status at 0.52.0: met (RFC-105).** Asserted by `bounded_work.rs` in release in CI: 10× the toasts must cost under 30× the layout time. It measured 11.63–11.96, and 92.18 against a deliberate quadratic edit. The numbers are recorded in `performance-envelope.md`: 656 ms layout at 100,000 toasts on the reference machine.
- **Status at 0.51.0 (the first assessment): met by inspection, and now measured.** `performance-envelope.md`
  commits to linear rendering and no hidden work. Prefabs render every item the
  caller passes, and capping is the caller's job; virtualised lists are out of
  scope. **Measured 2026-09-26** (toasts, release build, tiny-skia simulator,
  architect's machine): layout **0.6 / 5.9 / 62.9 / 656 ms** for **100 / 1,000 /
  10,000 / 100,000** toasts, which is linear. Nothing asserts it yet. *(Dated
  2026-11-28: "Nothing asserts it yet" stopped being true at 0.52.0, with `bounded_work.rs`.)*
