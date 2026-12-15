# Unit 1 handoff — RFC-144 step 2 (0.71): size, the build

**Status.** Inherited from [RFC-144](../../done/144-selectable-and-customizable-appearance.md). *Earlier note:* Approved by the owner on 2026-12-08: the 0.71 scope's revised questions were accepted
(`.git-exclude/tasks/architect/scope-0-71.md` §7, "Accepted."). Unit 0's review is
`.git-exclude/reviewed/rfc144-step2-unit0/review-result.md`.
**RFC.** `rfcs/done/144-selectable-and-customizable-appearance.md`, step 2, R-6, as amended on 2026-12-08: there
is **no `TargetSize`**.
**Kind.** A build. It lands on `main` after review.
**Release target.** 0.71. **0.71 is cut only once clips A and B are fixed.**
**Send it as** `.git-exclude/review-request/rfc144-step2-unit1/README.md`, with `evidence/`.
**Who can start: the dev team, now,** after audit request B if that is already under way. Base on `origin/main`, and
use a target directory of its own.

---

## 0. First: can a sheet grow to its content? Stop and report if not

**Do this before anything else in this unit.** Q-3 needs the sheet's content's natural size along one axis. iced 0.14's
`Length` cannot say "a fraction of the window, or the content if larger" on its own.

- **If it can be built cleanly,** say how in the README and go on. Clean means a layout snora owns, with no measurement
  pass outside `layout`, and nothing per frame beyond what `layout` already does.
- **If it cannot,** send a short request with what you found, and **stop the sheet part only.** Go on with the other
  sections. The cut waits for B whatever happens, so I need to know early.

## 1. The text scale (Q-1)

In `snora-design`, re-exported as `snora::design::TextScale`:

- **The type:** `pub enum TextScale { Percent100, Percent125, Percent150, Percent175, Percent200 }`.
  - `Default` is `Percent100`.
  - `TextScale::ALL` holds the five in order, for a settings group.
  - A `factor()` returns 1.0 to 2.0, and a `percent()` returns 100 to 200.
  - Copy, Eq and Hash, like `Appearance`'s enums.
- **The method:** `Tokens::with_text_scale(self, TextScale) -> Tokens`. **It sets the scale and never multiplies it.**
  - Each of the six roles' sizes is divided by the current factor, then multiplied by the new one.
  - **`focus.ring_width` is rescaled the same way.**
  - Line heights are ratios and stay as they are.
  - **Not touched:**
    - `focus.ring_offset`, which stays 2 px;
    - `targets.min`, which is an absolute minimum (the floor already follows text);
    - `spacing`, `radius` and `elevation`.
- **The record and the getter:**
  - The current scale is a **private** field; it is set to `Percent100` by every constructor and preset.
  - `Tokens::text_scale()` reads it.
  - **No public field may set it.** A public field would be a second way, and one that changes no size.
- **The doc's first paragraph says what the scale does not reach**, before anything else:
  - a `text` with no size;
  - iced's own widgets (`text_input` and others), which take the host's default size, fixed at start-up;
  - the engine path, which has no runtime scale (its size is `default_text_size`, read at start-up).

  It then names the remedy: size your own text from the tokens with `snora::design::style::text::*_size(&tokens)`. It
  also says that sizes set by hand are taken as sizes at the current scale.
- **Tests (each shown failing first, by a plant):**
  1. **It does not compound:** for all eight presets and all 25 (from, to) pairs,
     `t.with_text_scale(a).with_text_scale(b) == t.with_text_scale(b)`, with exact equality. The plant: multiply
     without dividing.
  2. **What follows the scale:** at 200 %, the six sizes and `ring_width` are doubled. `ring_offset`, `targets.min`,
     `spacing` and `radius` are unchanged. The plant: also scale `ring_offset`.
  3. **The getter:** it reads what the last call set.

## 2. Large targets (Q-2): docs only

- **`targets.min` stays the one way.** Its doc names 24 as WCAG 2.5.8 (AA) and 44 as 2.5.5 (AAA). It says that any
  value is enforced by each control's own layout. It also says that `with_text_scale` does not change it.
- **`Tokens::light_aaa` and `Tokens::dark_aaa`:** one sentence each. "AAA" here is contrast (1.4.6). Their targets are
  the standard 24 px; for 2.5.5, set `targets.min = 44.0`.
- **No `TargetSize`, no `with_target_size`, no new constants.**
- `TargetTokens::new`'s second way is coverage tranche 4's, not this unit's.

## 3. Clip A: the tab bar wraps

**Both paths:** `snora::widget::app_tab_bar` and `snora::design::widget::app_tab_bar`.

- **When the tabs do not fit, they continue on a further row.** No tab is squeezed, scrolled out of sight or cut to an
  ellipsis.
- **RTL:** each row starts at the start edge, which is the right edge in RTL.
- **The active tab's mark is visible whichever row it is on.**
- **The Tab order is the reading order:** row by row, start to end.
- **Frames for the README:** 480 x 640 at 200 %, four tabs and eight tabs, LTR and RTL, the active tab on the first row
  and on the last.

## 4. Clip B: a sheet is never smaller than what it holds (Q-3)

- **`SheetSize` becomes the least size,** for every variant, `Pixels` and `Ratio` included.
  - The sheet grows along its axis to its content's natural size.
  - **It stops one target short of the window:** `max(24, 1.5 x body text, targets.min)` on the design path, and
    `max(24, 1.5 x host text)` on the engine path. That strip of dim stays on the sheet's open side, and a click there
    still closes the sheet.
  - Past that size, the content scrolls along the sheet's axis.
  - **A sheet whose content fits today draws the same, to the pixel.** Show that with a before/after on an unchanged
    scene.
- **The docs:** `SheetSize`'s type doc and each variant's say **"at least"**. `Pixels`' "fixed pixel size" is
  corrected.
- **The keyboard:**
  - **Focus moved into the hidden part scrolls it into view.** RFC-147's mechanism should already do this. **Assert
    it in a sheet**, by Tab and by click-then-Tab, at 200 % in 480 x 640.
  - **Text after the last control.** Find out whether snora's sheet can take PageUp, PageDown, Home and End and
    scroll itself, without taking those keys from a focused control inside it.
    - **If it can,** build it and test it.
    - **If it cannot,** say why. I put the gap on the ROADMAP with a trigger.
- **What snora does not promise:** a single row wider than the window is the application's to wrap. Say so in
  `SheetSize`'s doc. The dialog already behaves this way.

## 5. The focus ring follows the scale (width only)

`with_text_scale` covers this (§1). **Show by drawing that the ring is whole at 200 % in the tightest places:**
- the tab bar (one row and wrapped);
- a chip row;
- the side bar, in all three label modes;
- the five form controls;
- a control at a scrollable's edge, where RFC-147 grows the scroll by the ring's reach.

Use both renderers, at window scales 1.0 and 1.5. **Identify each control by clicking it, not by its position in the
tree.**

## 6. The info mark on wgpu at 1.25

- Look at the 4x frame first, and put it in the README.
- **If the "i" is visibly off-centre,** fix it here, and show the before and after on the same renderer at the same
  scale.
- **If it is not,** record the number, and nothing changes.

## 7. The size sweep in CI

- **Its own job,** written fresh. `size_probe.rs` may be a starting point; `removal.rs.patch` must not land.
- **tiny-skia:** all five steps on both paths, with CI's fonts (`scripts/ci-fonts.sh` and `FONTCONFIG_FILE`).
- **wgpu:** 100 % and 200 %, wherever CI's existing wgpu steps run.
- **Unit 0's validation plants become the sweep's own test:** one planted clip of each kind is found, and a clean scene
  reports nothing.
- **Clips A and B are each shown failing the sweep before their fix.** Keep Unit 0's frames as the "before".
- **The scenes:** at least Unit 0's set, plus the wrapped tab bar and the scrolling sheet. The README says which
  surfaces are **not** drawn, as Unit 0's did.
- **CI time:** quote a range over several runs, not one.

## 8. The recipe: `examples/starter`'s Settings tab

- **Text size:** a `design::radio_group` whose options are **"100 % (standard)", "125 %", "150 %", "175 %" and
  "200 %"**. It is one Tab stop, and the arrows move the choice.
- **Target size:** a `design::radio_group` with the options **"Standard (24 px)"** and **"Large (44 px)"**. The code
  sets `targets.min` with a `// WCAG 2.5.5 (AAA)` comment beside the 44.
- **Ctrl+Plus, Ctrl+Minus and Ctrl+0** step the scale up, step it down and reset it, through `snora::keyboard::Shortcuts`.
  - Say which key events you bind. "+" is Shift+"=" on many layouts, so take both.
  - At 200 % Ctrl+Plus does nothing, and at 100 % Ctrl+Minus does nothing. Neither wraps around.
  - The radio group shows the new step.
- **The starter's own text is sized from the tokens,** so that the copied code is right.
- **The tokens are rebuilt in one place:** `appearance.tokens().with_text_scale(scale)`, then `targets.min`.
- **Tests:**
  - each shortcut moves the scale one step, and stops at each end;
  - the radio group and the shortcut agree;
  - the Settings tab at 200 % in 480 x 640 does not clip, which the sweep covers if the starter is one of its scenes.

## 9. What I do, not you

- The book: a size section beside `soft-presets.md`, the accessibility guide's row, the engine path's limit, the
  CHANGELOG and the migration guide (sheets and tab bar under "Changed").
- RFC-144's amendment, and the ROADMAP.
- **List in the README every behaviour that changes for an existing application,** so that I can write these.

## 10. Before you send

- **Every `ci.yaml` command run locally, every job's, including the new one.**
- `cargo-semver-checks` against 0.70.0. A new private field on a `#[non_exhaustive]` struct is not a break; say what it
  reports.
- Every guard shown failing first, with a named backup and `sha256sum -c` (never `git checkout` to restore).
- On this machine, wgpu tests run on one thread.
