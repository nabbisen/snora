# Accessibility checklist

This checklist is required for any Snora Design primitive — button, card,
chip, notice, progress, or similar widget helper. Complete every section
before requesting a review. Leave an explicit `N/A + reason` where a section
genuinely does not apply.

The checklist covers what Snora Design can influence. It does not guarantee
that arbitrary application content built on top of these primitives is
accessible; see [§ What applications still own](#what-applications-still-own).

---

## What Snora Design can help with

- **Contrast-tested color palettes.** All built-in token palettes pass the
  mandatory WCAG AA contrast pairs (automated, see
  [§ Contrast](#contrast)).
- **ABDD layout discipline.** Logical edges (`Edge::Start`, `Edge::End`,
  `LayoutDirection`) ensure consistent directional behavior under LTR and RTL.
- **Semantic control use.** Policy requires native iced interactive widgets
  wherever available (see
  [`semantic-accessibility.md`](semantic-accessibility.md)).
- **High-contrast preset.** Two high-contrast token presets are provided for
  users who need stronger visual separation.
- **Focus-ring vocabulary.** `FocusTokens` exist for applications that already
  own focus as their own state today — not only for future iced versions and
  custom widgets. The constraint is narrower than "focus rings are
  unavailable in iced 0.14": iced cannot tell a *standard* button/container
  style closure that it is focused; an application's own closure that
  already knows its focus state is unaffected. See
  [`semantic-accessibility.md`](semantic-accessibility.md).

The allowed claim is:

> Snora Design provides accessibility-oriented defaults and ABDD layout
> discipline.

---

## What applications still own

Snora Design does not and cannot guarantee:

- that arbitrary application content is accessible;
- full screen-reader semantics (beyond what iced exposes);
- OS reduced-motion synchronization — not implemented. (The system's color
  scheme and "more contrast" are followed on request, by the opt-in
  `system-appearance` feature, from 0.72.)
- complete keyboard navigation of custom application flows;
- translation, locale formatting, and bidirectional text shaping.

---

## Checklist sections

### Contrast

```text
[ ] Foreground / background pairs for this primitive are drawn from palette
    roles that have verified mandatory contrast (>= 4.5:1 for body text).
[ ] Any non-text boundary this primitive relies on to identify a component —
    a border, a focus ring, or any other visual boundary that is not purely
    decorative (WCAG 2.1 SC 1.4.11) — meets >= 3.0:1 against every adjacent
    surface it can appear on. This is a rule about the class of non-text
    boundaries, not one role: RFC-058 found `border` untested and failing
    (1.19-1.43:1 in light/dark) precisely because this rule had only ever
    been written against `focus`.
[ ] Any contrast figure published outside this repository — CHANGELOG,
    migration guide, release notes, correspondence — is the **worst case
    across the surfaces the role renders on**, and *says so*. Quoting the
    worst case is correct for a conformance claim; quoting it under a label
    naming one surface is not. A downstream team (orbok, 2026-08-18) read a
    disagreement into our 0.34.0 figures because a table header said "vs
    `surface`" while the `dark` row quoted `surface_raised` — both numbers
    right, the label wrong. They asked for the note explicitly: it tells a
    reader which pairing to reproduce before concluding anything.
[ ] If this primitive introduces a **new** `Palette` role, its intended
    surfaces and threshold class are declared in `Palette::usages`
    (`crates/snora-design/src/palette.rs`, RFC-063) — the compiler
    enforces this: a role added without a declaration fails to compile
    there (`E0027`), not silently ships untested. `mandatory_pairs` is
    derived from the declaration; there is no separate pair list to
    edit. If this primitive reuses an **existing** role on a surface it
    is not yet declared to render on, add that surface to the role's
    declaration and confirm `cargo test -p snora-design` passes.
[ ] If this primitive introduces a **new composited or derived surface** —
    a color computed at render time rather than read directly from a
    `Palette` role (an overlay scrim, a hover/pressed tint, anything
    `Palette::usages` cannot see because it is not a `Palette` field) —
    it is measured the same way a role would be: a pure function over
    `Tokens` in `snora-design`, asserted in that crate's own test suite,
    not left for `Palette::usages` to catch by coincidence. RFC-065 found
    the modal dim this way: derived at render time in the `snora` crate,
    invisible to the contrast suite, and failing in `light` (2.85:1
    against SC 1.4.11's 3:1) for the entire time nothing measured it. The
    role axis (previous item) and the surface axis are declared
    separately in `api-governance.md`; a primitive can violate either one
    independently of the other.
[ ] If the surface composites over **whatever the application actually
    rendered**, rather than over a fixed, enumerable set of `Palette`
    colors, checking a handful of named surfaces is not sufficient —
    those are discrete points on a continuum, and the worst case can be
    an **interior** minimum between them that no named point sees
    (RFC-066). Sweep the achievable content range instead (a greyscale
    sweep suffices — see `crates/snora-design/src/tests.rs`'s
    `worst_case_over_content_sweep` for why RGB coverage adds no more
    than luminance already bounds). RFC-065's own three-named-surface
    check for the modal dim overstated `high_contrast_light` by 61%
    (7.37 recorded vs. 4.58 true) and `high_contrast_dark` by 18% (5.25
    vs. 4.45) this way — everything still passed, but the margins it
    reported were wrong, in the optimistic direction, which is worse
    than reporting nothing.
[ ] If the primitive uses an alpha/translucent color, it is composited over
    the tested background before the contrast ratio is computed.
    **This rule is correct and stays armed, but untested by anything
    snora ships (RFC-061, tekstide Q3): every color across all eight
    built-in presets is `Color::rgb(...)`, not one `rgba` — verified by
    `grep -rn "rgba" crates/snora-design/src/presets/` returning
    nothing. The compositing path applies to applications introducing
    their own translucent tokens, not to any preset role today.** If
    this primitive is the first to introduce one, `composite_over` is
    correct but has no prior in-repo exercise to point to as proof — it
    is your primitive that first tests it for real.
[ ] The disabled state is drawn legibly and without a fade: its label holds
    the preset's muted level (4.5:1 or more), its mark or edge 3:1, and it
    carries the slash (form controls from 0.73; snora's own text input and, in
    0.74, buttons and chips; RFC-150, RFC-151).
```

### High contrast

```text
[ ] The primitive renders acceptably with the high_contrast_light and
    high_contrast_dark token presets. Visually verified (manual or workbench).
[ ] Borders and separators are visible at high contrast (the high-contrast
    palette uses full-black / full-white borders).
[ ] No element is invisible or illegible under high-contrast tokens.
```

### Focus visibility

```text
[ ] A snora control is built on `control` (snora-interaction, RFC-116), which
    draws its own focus ring: Tokens::focus on the design path; on the
    unstyled path a 2 px ring with its outer edge 4 px out, in the theme's
    text color.
[ ] The ring clears 3:1 against what it sits on, in every stock theme and
    every preset (crates/snora/tests/every_control.rs adds the control as
    a subject).
[ ] If the primitive is NOT built on `control` (an iced button or
    container), the absence of a ring is documented as a known limitation
    (iced 0.14: button::Status has no Focused variant; container has no
    interaction status). See semantic-accessibility.md.
```

### Keyboard reachability

```text
[ ] Every pressable part is a `control`: Tab reaches it once the
    application routes Tab with snora::keyboard::traverse, and Enter and
    Space publish exactly what a click publishes.
[ ] A part with no handler is disabled and is NOT a focus target.
[ ] A press that changes the control's state keeps its focus: the tree
    around the control has the same shape before and after (a `stack`,
    `row` or `column` that appears with the state drops it; a `container`
    does not). Test it as every_control.rs does for tabs and chips.
[ ] NOT on `control` (an iced button): in iced 0.14 it is pointer and
    touch only, takes no keyboard input, and is not focusable. Say so in
    the primitive's docs and justify it.
[ ] If the primitive is built from a non-interactive container plus a mouse
    handler, the limitation is documented and justified.
```

### Semantic construction

```text
[ ] See semantic-accessibility.md for the full rule table.
[ ] The primitive RFC/PR answers the five semantic construction questions:
    (1) What native iced primitive is used?
    (2) Is it keyboard reachable?
    (3) How is focus visible?
    (4) What semantic limitation remains?
    (5) What example demonstrates usage?
```

### Pointer target size

**The two axes are enforced differently, and a reader should not assume
otherwise (RFC-061).** A control's target height is `line_box +
2 × vertical_padding`, and both terms are token values — the same
property that makes the contrast suite possible without a renderer, so
the **height axis is mechanically asserted**:
`pointer_target_height_meets_24px_for_every_role_and_padding_step` in
`crates/snora-design/src/tests.rs` checks every `TextRole` × `Spacing`
step combination (36 combinations in each of the eight presets), not only the ones
a prefab control actually uses — enumerating "the ones a control uses"
would re-derive a hand-maintained list of call sites, the same failure
mode RFC-058/059/060 each hit once this cycle.

**That assertion covers token-derived controls, and only those (RFC-101).**
A control whose size comes from literals rather than from a `TextRole`
and a `Spacing` step falls outside it, whatever it measures. The engine's
toast close button did: `text("×").size(18)` with zero vertical padding
rendered **25.00 × 23.40**, 0.6 px under the floor, for as long as the
toast has existed, while this section truthfully said height was
asserted. **A snora-owned control with literal sizing must carry its own
rendered target test.** The toast close button now has one
(`crates/snora/tests/toast_close_button.rs`), which asserts its target
**equals** a named 24 px floor, so padding cannot creep back unnoticed.

A control's target **width** is `content_advance +
2 × horizontal_padding`, and `content_advance` depends on the rendered
string, the font, and the shaping engine, so it cannot be derived from
token values the way height can. **Width is not asserted suite-wide**, and
that remains a limitation to work around at review time rather than a
solved problem — but it is narrower than this section used to claim, in
two ways RFC-099 established:

- **Fixed-size controls have computable width, and must be asserted.**
  A control sized by constants rather than by its content — `app_side_bar`'s
  icon buttons are the case that shipped wrong — has a width that is pure
  arithmetic, with no text involved. This section once put *"an icon-only
  button, in particular"* in the review-only bucket; that is exactly the
  kind of control that did not belong there. `app_side_bar` rendered its
  48 px buttons 32 px wide for at least forty minors because its width was
  treated as unmeasurable when it was not (RFC-099).
- **Content-sized width can be measured with a rendered probe, and the
  harness exists.** `iced_test`'s `Simulator` lays out real text:
  `find(..).visible_bounds()` returns a glyph's actual box, and a
  coordinate click (`point_at` + `click()`) tests where a control really
  answers. `crates/snora/tests/side_bar_fit.rs` does both. What such a probe
  measures is width **against the fallback font the harness renders with**,
  not against an application's own font. Treat it as evidence for the
  shipped defaults, not as a bound on every consumer.

A primitive with a short, narrow label still needs its width checked, by a
rendered probe where one is practical and by hand where it is not — see
the checklist item below.

```text
[ ] Height clears 24 logical pixels (mandatory) — verified by
    `cargo test -p snora-design`, not by inspection; if the assertion is
    green, this item is satisfied.
[ ] Width clears 24 logical pixels (mandatory, but NOT mechanically
    checked) — measure by hand or with a rendered/font-metrics probe for
    any primitive whose visible label is short (a single glyph or icon
    is the case most likely to fail; RFC-061 found `chip`'s dismiss "×"
    button at 15.0px wide against the shipped fallback font before it
    was fixed). Do not assume padding alone clears the floor — it does
    not always: `spacing.sm` padding around that same "×" glyph reaches
    only 23.0px, still short.
[ ] 44×44 is the *preferred*, not mandatory, minimum — not every
    role/padding combination meets it. See
    `docs/src/contributing/accessibility-checklist.md`'s companion
    reference for which combinations do (25 of 36 in the current token
    set); do not assume 44 is met just because 24 is.
[ ] Spacing tokens (tokens.spacing.sm or larger) are used for padding
    rather than zero or near-zero values that would collapse the target.
```

**The thinnest height margin in the current token set: `label` role at
`xs` padding clears 24 by 0.8 logical pixels** (24.8px) — the tightest
combination in the 36-entry matrix. A future reduction to either
`Typography::default_roles().label` or `Spacing::comfortable().xs`
could push this below the mandatory floor; the height assertion would
catch it, but the margin is recorded here too, the same way RFC-058
recorded `dark`'s 4.526:1 contrast margin — a fact the next token edit
should meet knowingly, not discover by a red CI run.

**44×44 preferred-bar status, per role/padding combination** (36 total;
✓ = meets 44px, current token set):

| Role \ Step | xs | sm | md | lg | xl | xxl |
|---|:--:|:--:|:--:|:--:|:--:|:--:|
| `body` | | | ✓ | ✓ | ✓ | ✓ |
| `body_small` | | | | ✓ | ✓ | ✓ |
| `label` | | | | ✓ | ✓ | ✓ |
| `title` | | | ✓ | ✓ | ✓ | ✓ |
| `heading` | | ✓ | ✓ | ✓ | ✓ | ✓ |
| `display` | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |

25 of 36 combinations meet 44px; all 36 meet the mandatory 24px floor.

### Typography and line-height

```text
[ ] The primitive uses text roles from the token typography scale rather
    than magic pixel values.
[ ] Line-height multipliers (stored in TextRole.line_height) have
    `*_line_height()` style helpers, one per role, shipped in 0.38.0
    (RFC-068) — see docs/src/design/typography.md. Snora's own prefab
    widgets still do not apply line-height to the text they render
    internally, but this is not deferred: RFC-068 Q-2 ruled that
    short-label widgets (button, chip, tab labels, and similar) will
    NOT adopt it — label's line-height (1.2) is tighter than iced's own
    Relative(1.3) default and does nothing for text that never wraps to
    a second line. Widgets rendering wrapping prose (notice bodies, and
    similar) remain open for adoption, not ruled out.
[ ] Text in notices, labels, and help content uses at least body or
    body_small roles, not a custom size smaller than 12 logical pixels.
```

### Directionality (RTL/LTR)

```text
[ ] Any new direction-sensitive placement uses Edge::Start / Edge::End /
    LayoutDirection rather than hardcoded Left / Right.
[ ] The ABDD checklist (abdd-checklist.md) is completed for all
    direction-sensitive aspects of this primitive.
```

### Reduced motion

```text
[ ] Snora draws no animation or transition today. If this primitive
    introduces one, it is noted as not gated on an OS reduced-motion
    preference.
[ ] The limitation is recorded in this checklist if relevant.
    (OS reduced-motion synchronization is not implemented.)
```

### Disabled state readability

```text
[ ] The disabled visual state is distinct from the active state: no fill (or
    the fill that means "on"), the boundary the control had, a muted label, and
    the slash (form controls from 0.73; snora's own text input from 0.74, buttons and chips with it).
[ ] The disabled label meets the preset's muted level, 4.5:1 or more, read
    from the drawn pixels: a disabled control is not exempt from contrast.
```

### Loading, empty, and error states

```text
[ ] If the primitive has a loading, empty, or error variant, the text or
    icon in that state is informative ("Loading…", "No items", "Error: …"),
    not invisible or icon-only.
[ ] Error messages use plain language (see below).
```

### Plain-language wording

```text
[ ] Labels, tooltip text, and status messages avoid jargon where possible.
[ ] Destructive actions (delete, revoke, reset) use plain wording in the
    danger button label and, where present, in a confirmation dialog.
[ ] All UI strings in examples are in plain English (or clearly marked as
    placeholders for localization).
```

### Known limitations

```text
[ ] Any limitation not covered by the above sections is recorded here
    with a severity label:
    - INFO: noted but does not block the primitive.
    - DEFERRED: tracked for a future RFC.
    - BLOCKED: cannot be addressed until an external dependency (iced API,
      OS API) changes.
```

---

## Relationship to other checklists

- **ABDD checklist** (`abdd-checklist.md`) — required for all
  direction-sensitive changes; this checklist defers to it for RTL details.
- **Semantic accessibility** (`semantic-accessibility.md`) — defines the
  primitive construction rules that back the Semantic construction section
  above.
- **Visual-QA checklist** — run the design workbench
  (`cargo run -p snora-example-design-workbench`) and inspect against the
  visual-fit items listed in the progress page's "Visual fit checklist" (`docs/src/design/progress.md`) and each
  primitive's RFC.
