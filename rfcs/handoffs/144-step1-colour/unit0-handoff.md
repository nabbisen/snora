# Unit 0 handoff — RFC-144 step 1 (0.69): color

**Status.** Inherited from [RFC-144](../../done/144-selectable-and-customizable-appearance.md). *Earlier note:* Approved by the owner: RFC-144 accepted 2026-11-28, every question ruled. Its rulings say that handoffs are
written per step before each step's cycle, and this is step 1's. This handoff is late: it was due before the 0.69 cycle
began.
**RFC.** `rfcs/done/144-selectable-and-customizable-appearance.md`, "Step 1", R-1 to R-5, and the rulings Q-1, Q-3,
Q-4 and Q-5. The study is in `.git-exclude/tasks/architect/study-accessible-themes-2026-11-26.md` (sources) and
`…-2026-11-27-q1.md` (the shape).
**Kind.** A measurement. **Nothing is pushed:** use a throwaway worktree off `origin/main` (local `main` is stale), with
its own target directory.
**Release target.** 0.69. Unit 1 (the build) follows this unit's review.
**Send it as** `.git-exclude/review-request/rfc144-step1-unit0/README.md`, with `evidence/`.

---

## What the unit must answer

**What values the two soft palettes take, what step 1 removes under `High`, what eight palettes cost CI, and what
public shape the check and `Appearance` take, so that Unit 1 can be built without a design question left open.**

## 1. The soft palettes' values, measured (R-2)

- **Propose `soft_light` and `soft_dark`:**
  - a page that is neither pure white nor pure black;
  - desaturated accents;
  - every role of `Palette`.
- **Every declared pair must meet its class,** read through the same contrast suite as the six presets: text at least
  4.5:1, non-text at least 3:1, and the focus ring against the surface it stands on.
- **The upper bound on body-text contrast:**
  - propose it from the study's sources and from measurement;
  - say what each source supports;
  - give the bound as a figure the suite can assert.
- **Drawn:** both palettes in the sweeps on tiny-skia, and on wgpu for the cells Q-5's subset will hold. Read every
  drawn pair from frames, not from the token values. A pair the token says passes but the frame does not is a finding.
- **`snora::design::theme(&tokens)` for both:** read iced's own widgets under each (text input, scrollable, pick list,
  checkbox). Name any iced color the derivation leaves outside the soft range.

## 2. Shadows and translucency, by drawing (R-4, Q-4)

- **Inventory every shadow and every translucent surface** snora draws, on both paths, in all six presets, by drawing
  each surface and reading the frame. Do not search the source.
  - The card's hard-coded shadow (B2-024) is one. Find the rest.
  - The inventory's lead says how it was driven. It does not say "every" unless the walk covers it mechanically.
- **For each, say:**
  - what removing it under `High` does to the separation, and whether a border already carries it;
  - **the smallest token** that lets `High` turn it off without a widget learning what an appearance is (the RFC's
    principle).
- Apply the guard rule: a token proposed must not be read by the suite that guards it.

## 3. CI cost of eight palettes (Q-5)

- **Time the sweeps** with six palettes and with eight, on tiny-skia and on wgpu, from several CI runs or interleaved
  local runs. Quote ranges, not single runs.
- **Propose the wgpu subset,** with the reason each palette is in or out. Renderer parity covers the rest: say which
  parity rows carry it.
- Use CI's fonts (`scripts/ci-fonts.sh`) for every drawn figure.

## 4. Nothing animates, by drawing

Draw every example's first page and each overlay, and read frames over at least two seconds with no input.
- Report any pixel that changes.
- Validate the probe first: show that it sees a change you make on purpose.

## 5. The public shapes (R-1, R-3)

- **`Palette::usages()` is `#[cfg(test)]` today** (`palette.rs:149`). Propose its public, stable shape:
  - each role's name;
  - the surfaces it is declared for;
  - its class.

  Say what in the test suite reads it today, so that making it public changes nothing they rely on.
- **`palette.check()` and its report:** the failure type, its fields, its `Display` text, and how an application reads
  it. **It never changes a color** (Q-3).
- **`Appearance`, `Scheme` and `Contrast`:** check the sketch in R-1 against the code, and propose the exact
  signatures.
- **Two ways to reach one palette.** Today `Tokens::light_aaa()` and the others exist, and `Appearance::new(Light,
  Enhanced).tokens()` would be a second way to the same value.
  - List every public way to reach each preset's tokens today.
  - Propose how they relate: one source of truth, and which spelling the book teaches.
  - The ruling is mine; your reasons help.
- **`Tokens::presets()` gains two entries.** List every caller, the book's included, that assumes six.

## 6. The recipe, scoped (R-5)

Not built here. Say where the settings section goes in `examples/starter`, and **its keyboard route** (the owner's
ruling of 2026-11-04: every control states one), using `snora::control` or the design path, never iced's `button`.

## Rules of the unit

- Validate every negative finding: show the probe can see the thing first.
- Inventories by drawing, not by searching.
- Your suggestion is welcome, with reasons. The suggestion to the owner, where one is needed, is the architect's.

## Who can start

**The dev team can start now.** RFC-149 part 1 and RFC-148 both wait for the 0.69 cut, which this step is part of.
