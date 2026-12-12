# RFC-144 — Selectable and customizable appearance, for older and visually impaired people and for everyone

**Status.** **Step 1 shipped v0.69.0 and step 2 v0.71.0;** step 3 (following the system) is for 0.72. Accepted 2026-11-28 (owner), every open question ruled as suggested (see Rulings).
**Raised.** The owner, 2026-11-26: "Is it possible to introduce color palettes and themes, which are selectable and
customizable, for elder people and the visually impaired as well as others?" Studied in
`.git-exclude/tasks/architect/study-accessible-themes-2026-11-26.md` (outside research, every claim sourced) and
`study-accessible-themes-2026-11-27-q1.md` (the shape).
**Ruled.** The owner, 2026-11-27, on the shape and the schedule ("Authorized"): standard in snora, opt-in for each
application, outside the core components, inert until called; three layers. Recorded in `ROADMAP.md`, "After 0.67".
**Release target.** Built in three steps: **0.69** (colour, shipped), **0.71** (size), **0.72** (following the system).
Written in 0.67. *(Moved 2026-12-07 by the owner's 0.70 scope, `.git-exclude/tasks/architect/scope-0-70.md`: 0.70 ships RFC-148 and RFC-149 part 1
alone, so the book and crates.io agree within days. Step 2's date is not later, only its number.)*

---

## The need, in short (the study has the sources)

- **No single appearance suits everyone.**
  - Most people read dark text on light best.
  - People with glare conditions often need light text on dark.
  - Some people need *less* contrast (migraine, some dyslexia).
  - Older eyes lose contrast sensitivity, most for small text and thin strokes.
- **EN 301 549 §11.7** (and US Section 508 §503.2) requires software to follow the platform's colour, contrast and
  text-size settings, in at least one mode. snora follows only the light or dark scheme today, through iced.
- **Mature platforms** follow the system by default and let the user override it. They keep the colour scheme and the
  contrast as separate settings, treat high contrast as geometry as well as colour, and check a user's colours by
  pairing rather than by policing.

## What snora has

- Six tested presets: `light`, `dark`, `light_aaa`, `dark_aaa`, `high_contrast_light`, `high_contrast_dark`.
- `Palette`'s roles declare their surfaces and contrast class (`usages()`, RFC-063). **But only snora's tests can read
  that** (`#[cfg(test)]`).
- `TextContrast::{Aa, Aaa}` on the palette, a target floor (`Tokens::targets.min`), and six typography roles, every
  field of them public.
- `snora::design::theme(&Tokens)`, which derives an iced `Theme` from the tokens. snora never calls it on the
  application's behalf.
- Since 0.67: a shape mark on every toast intent and status notice (RFC-143). It follows whatever palette is active,
  because it takes the intent's own colour pair.

## Proposal

### The principle

**An appearance resolves into the `Tokens` (and the iced `Theme` derived from them) before `view` runs. No widget
learns what an appearance is.** Every snora widget already draws from that one value. Nothing changes for an
application that does not call any of this, and **no Cargo feature changes behaviour** (RFC-139): a feature may only
make an API available.

### Step 1 (0.69): colour

**R-1. `Appearance`, a value with independent axes,** in `snora-design`:

```rust
let appearance = Appearance::new(Scheme::Dark, ContrastLevel::Enhanced);
let tokens = appearance.tokens();          // the matching palette, with every other token default
let theme = snora::design::theme(&tokens); // for iced's own widgets
```

- `Scheme::{Light, Dark}`.
- `ContrastLevel::{Soft, Standard, Enhanced, High}` (names: Q-1; the type was `Contrast` until step 1's Unit 0, renamed
  beside the module `contrast` and the type `TextContrast`):
  - `Standard` is today's `light` and `dark` (AA);
  - `Enhanced` is `light_aaa` and `dark_aaa` (WCAG's own word for 1.4.6, AAA);
  - `High` is the high-contrast presets, colour *and* geometry (R-4);
  - `Soft` is new (R-2).
- **The six presets are six of these eight points, unchanged.** `Tokens::presets()` gains the two new ones. No
  application's look changes unless it chooses.

**R-2. Two low-glare palettes, `soft_light` and `soft_dark`,** for readers whom brightness or high contrast hurts:
- the page is not pure white or pure black: off-white, and dark grey;
- the accents are desaturated;
- **text still at least 4.5:1** (AA), so "soft" never means "fails";
- an upper bound on body-text contrast: **`text_primary` at most 13:1 against each surface** (Unit 0). No standard
  sets a ceiling; it is snora's convention, so that Soft is clearly softer than Standard (16.9 to 17.8:1). It is
  asserted for the soft palettes only, not in `palette.check()`.
- The breadcrumb's separator takes the smallest share of the text colour, from 0.5 up, that clears 3:1 on every
  surface. Every existing preset keeps today's 0.5, so no preset's look changes.

They are held by the same contrast suite and drawn sweeps as every preset.

**R-3. A public check for a custom palette:**

```rust
let report = palette.check();   // against palette.text_contrast
for failure in report.failures() {
    // e.g. "text_muted on surface_raised: 3.9:1, needs 4.5:1"
}
```

- It is built on `Palette::usages()`, made public in a stable shape: each role's name, the surfaces it is declared for,
  and its class.
- It names every failing declared pair, with its ratio and what it needs. It never changes a colour.
- **A user's explicit choice still wins.** snora reports, and the application decides whether to warn or refuse.

**R-4. High contrast is geometry as well as colour.**
- The high-contrast presets draw **no shadows**: a raised card's shadow is hard-coded today, and `Tokens` has no
  elevation (audit request B, row B2-024). Step 1 adds a token group, `Elevation { shadow_alpha }`, 0.12 in the six
  presets and 0.0 in both high-contrast ones (Unit 0).
- Separation comes from borders, which those presets already have.
- Unit 0 lists every shadow and translucent surface snora draws, **by drawing them, not by searching** (the audit's
  rule), and the step removes them under `High`.

**R-5. The recipe:** a settings section in the book and in `examples/starter`, choosing a scheme and a contrast, that
an application copies and owns. Its labels are the application's, in its own language. It is not API (layer 3 of the
ruling).

### Step 2 (0.71): size

**R-6. A text scale and a target size, applied to any `Tokens`:**

```rust
let tokens = appearance.tokens()
    .with_text_scale(TextScale::Percent150)
    .with_targets(TargetSize::Large);
```

- `TextScale` is discrete: 100, 125, 150, 175 and 200 % (Q-2). It scales all six typography roles, and the target
  floors follow text, as they do (`1.5 × text`).
- `TargetSize::{Standard, Large}`: `targets.min` 24 or 44 (WCAG 2.5.8, 2.5.5).
  **Amended 2026-12-08 (the owner, on the 0.71 scope's Q-2): there is no `TargetSize`.** `targets.min` stays the one
  way to set the floor. Every value of it is already enforced by each control's own layout, and 44 and 60 were measured
  in 0.6x, so an enum of two would only take working values away. `with_text_scale` sets the scale and never multiplies
  it; it records the scale privately (`Tokens::text_scale()`) and rescales the focus ring's width with the text, not its
  offset. A sheet becomes at least its `SheetSize`, growing to its content up to one target short of the window (Q-3).
  The handoff is `rfcs/handoffs/144-step2-size/unit1-handoff.md`.
- **It works on an application's own palette too.** Size never replaces colours.
- **Layouts measured at 150 % and 200 %** for clipping, on both paths, both renderers and both directions. A clip found
  there is a defect today for any host with large text, and is fixed in this step.
- **Carried in:**
  - the fractional-scale stroke found in RFC-143 (a ring's side 1.33 px at 1.5× on tiny-skia), measured across every
    mark snora draws;
  - the deferred engine-path floor, whose trigger is re-examined here, because large targets on the engine path need
    exactly that value.

### Step 3 (0.72): following the system

**R-7. An opt-in feature, `system-appearance`, that only adds an API:**

```rust
fn subscription(&self) -> Subscription<Message> {
    snora::system::appearance_changes().map(Message::SystemAppearance)
}
```

- It reports the system's scheme, its contrast setting ("more" or "less", where the platform has one) and its accent,
  as a value the application stores and resolves with R-1.
- **Narrowed at Unit 0's review (architect, 2026-12-12;
  `.git-exclude/reviewed/rfc144-step3-unit0/review-result.md`):**
  - **No accent:** nothing in snora uses it. Triggers: a `Tokens` constructor that takes one, or an adopter asks.
  - **No "less":** no desktop reports it (mundy builds it only for the web). The type is `#[non_exhaustive]`.
  - **"More" resolves to `High`,** and never lowers contrast.
  - **No text size:** mundy has none. Triggers: mundy reports it, or an adopter asks.
  - **On Linux it brings the D-Bus crates** that iced's `linux-theme-detection` brings, with the three accepted
    advisories. Its doc says so first.
  - **Promised per platform only where it ran on a CI runner** (Unit 1).
- **On any failure it reports "no preference"**, so the application's own default applies. It never guesses.
- It reads `mundy`, already in the dependency graph under iced's `linux-theme-detection`. **Coverage is measured per
  OS before it is promised** (Linux portal, macOS, Windows).
- **The book recommends it from the getting-started pages** as the cheapest help for these readers. A person sets
  contrast ~~and text size~~ once, in the system, and every snora application follows.
- *(Corrected 2026-12-12, before step 3's Unit 0: `mundy` 0.2.3 does not report a text size, and iced 0.14 already
  reports the scheme by itself. Unit 0 measures what can be followed:
  `rfcs/handoffs/144-step3-following-the-system/unit0-handoff.md`.)*

## What this RFC does not do

- **No settings widget.** One may follow once two adopters ask.
- **No motion axis.** A search finds no animation in snora. **Unit 0 confirms it by drawing,** and if snora ever
  animates, it follows the system's setting from the start.
- **No APCA gate.** WCAG 3's contrast method is undecided, and standards cite WCAG 2.
- **No silent correction** of a colour a user chose.
- **No hue pre-correction** for the ageing lens: the study found colour appearance is largely compensated.

## Open questions, with suggested rulings

**Q-1. The contrast names.** **Suggest `Soft`, `Standard`, `Enhanced`, `High`.**
- `Enhanced` is WCAG's own name for 1.4.6.
- `High` matches what platforms call high contrast.
- `Soft` says what low glare is without implying "fails". (CSS's `less` would read as "less than enough".)
- Applications choose their own user-facing words.

**Q-2. A continuous text scale, or steps?** **Suggest steps (100, 125, 150, 175, 200 %).** Each step is a state the
tests can draw and measure. A continuous factor has infinitely many states, and the ones between steps would never be
tested.

**Q-3. "Adjust to pass"** (move a failing colour's lightness until it passes, keeping its hue)? **Suggest: not in step
1.** The report (R-3) is what makes customization honest. An adjuster is a second algorithm with its own failure modes
(a hue that cannot reach 7:1 at any lightness, for one). It follows only if an adopter building a colour editor asks.

**Q-4. Shadows removed under `High` in step 1?** **Suggest yes** (R-4). It is part of what "high contrast" must mean,
and a name that promises more than it delivers misleads exactly these users (KDE deleted its high-contrast theme for
that).

**Q-5. CI cost.** Eight palettes in the sweeps grow the wgpu job, which is the critical path (RFC-138 round 4: about
260 s of sweeps). **Suggest: Unit 0 of step 1 measures it, and the sweeps run every palette on tiny-skia and a ruled
subset on wgpu,** with renderer parity covering the rest. Ruled at Unit 0's review. *(Corrected at that review:
parity covers a preset only where both renderers draw it. On wgpu the soft pair runs in `drawn_contrast`,
`focus_ring` and the three sweeps, from one explicit list that a test asserts.)*

## Rulings, 2026-11-28 (owner)

"Accepted." Every question as suggested:
- **Q-1:** the contrast levels are `Soft`, `Standard`, `Enhanced`, `High`.
- **Q-2:** the text scale is in steps: 100, 125, 150, 175 and 200 %.
- **Q-3:** no "adjust to pass" in step 1. The report (R-3) only.
- **Q-4:** the high-contrast presets draw no shadows, in step 1.
- **Q-5:** step 1's Unit 0 measures the CI cost of eight palettes, and its review rules the wgpu subset.

Handoffs are written per step, before each step's release cycle begins (step 1 for 0.69).

## Review against snora's principles

- **Clean.** One value resolves to the tokens every widget already reads, so the core components do not change.
- **Safe and secure.** A custom palette is checked and reported, never silently trusted or corrected. The system
  integration fails to "no preference".
- **Robust.** Every point of the grid is in the contrast suite and the sweeps. Text scales are tested in steps, and
  high contrast includes its geometry.
- **Nobody is confused.** The axes are independent and named for what they do, and the six presets keep their names.
- **ABDD and keyboard.** Unchanged. Every axis is measured in both directions.
- **Correspondence.** Letters to every team at 0.69 and at 0.72 only (the owner's schedule; the second moved from 0.71
  with step 3, 2026-12-07, and named as a version, not an event).

## Units, per step

Each step has a Unit 0 (measured, nothing committed) and a Unit 1:
- **Step 1, Unit 0:** the soft palettes' proposed values, measured; the inventory of shadows and translucency, by
  drawing; the CI cost of eight palettes; confirmation, by drawing, that nothing animates.
- **Step 2, Unit 0:** layouts at 150 % and 200 %; fractional scales; the engine-path floor's trigger.
- **Step 3, Unit 0:** what `mundy` reports on each OS, and its failure modes.

Every guard in each Unit 1 is shown failing, and every `ci.yaml` command is run locally.
