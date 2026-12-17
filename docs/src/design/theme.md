# Token-derived `iced::Theme`

`snora::design::theme(&Tokens) -> iced::Theme` derives a complete iced
theme from a Snora Design token bundle, so stock iced widgets
(`text_input`, `pick_list`, `scrollable`, …) and the window background
follow the same palette as snora's design primitives — instead of the
preset reaching only the primitives and the application maintaining a
second, separately configured `iced::Theme` by hand.

```rust,ignore
{{#include ../../../examples/book_snippets/src/theme.rs:theme_basic_usage}}
```

Snora never calls this function on the application's behalf — it returns
a value, and the application owns it. Nothing changes for applications
that don't call it.

## Why not `Theme::custom`

iced's default theme constructor, `Theme::custom`, routes every color pair
through `Pair::new(color, text)`, which *corrects* the text color —
lightening or darkening it in steps until it clears a heuristic
`relative_contrast >= 6.0` bar. Passing `snora-design`'s contrast-tested
roles through that would let iced silently replace them with its own
approximation, and the WCAG AA guarantee `snora-design`'s own contrast
tests establish would not carry over to the emitted theme.

`theme()` instead uses `Theme::custom_with_fn` with a generator that
builds every `Pair` as a struct literal — never `Pair::new` — directly
from a verified token role, or from a deterministic transform of one.

## Base tiers vs. derived tiers

Every iced `Extended` palette set (`Background`, and the `{ base, weak,
strong }` shape shared by `primary`/`secondary`/`success`/`warning`/
`danger`) has more tiers than `snora-design` has token variants —
`snora-design` carries exactly one color+text pair per semantic role, with
no separate weak/strong variants. An earlier revision of this function
resolved that by assigning the same pair to every tier. That satisfied
"every emitted color matches its source token role exactly" but broke
iced's own stock widgets: `button::primary` reads `primary.base` at rest
and `primary.strong` on hover
(`iced_widget-0.14.2/src/button.rs:600,605`), so a collapsed theme
silently removed all hover/pressed feedback from every stock button —
worse than iced's own default theme.

The corrected rule, and what `theme()` actually implements:

- **Base** tiers (`Background::base`, and `base` of every semantic set)
  equal their source token role **exactly** — struct literals built
  directly from a token color, never touched by `Pair::new`'s heuristic.
- **Derived** tiers (`weak`, `strong`, and `Background`'s seven non-base
  tiers) are computed from the base color by a deterministic transform,
  `shift_away_from`, and independently verified to meet the same contrast
  thresholds as `base`.

`shift_away_from(color, reference, amount)` lightens or darkens `color` by
`amount`, choosing the direction from a `reference` color's darkness. One
further edge case applies regardless of what `reference` is: a color
already at a luminance extreme (pure black or white) can't move further
in the contrast-increasing direction — `darken`/`lighten` clamp there —
so `shift_away_from` falls back to the opposite direction in that case,
which is safe precisely because a color already at an extreme has the
most contrast headroom to spare.

`reference` is not always `color` itself, because the two derivations
below need different notions of "away from" — and, after a round-2
correction, they deliberately use different ones:

- **Semantic sets** (`weak`/`strong` of `primary`, `secondary`, `success`,
  `warning`, `danger`) pass the tier's *fixed paired text* as `reference`
  — chosen because their contrast against that text is the property that
  matters. Moving `color` further from the text's own tone widens the
  luminance gap **wherever there is room to move** (unlike iced's own
  `iced::theme::palette::deviate`, which picks a direction from `color`'s
  own darkness, independent of what it's paired with). **At a luminance
  extreme there is none:** the clamp fallback then moves toward the text,
  so on `high_contrast_dark` the `secondary` set reads 21.00:1 at `base`,
  20.91:1 at `weak` and 19.67:1 at `strong`. Every derived tier still
  clears AA against its text (see the guarantees below). *(Corrected 2026-11-15, from the 0.63 audit: this
  said a derived tier was "provably no worse than `base`", and one set in
  six presets is.)* Two
  simpler alternatives were tried first and rejected on measured contrast,
  not by inspection: mixing `weak` toward `background` (iced's own
  `Primary::generate` shape) degenerates to `base` unmodified whenever
  `background` happens to equal the seed color — both high-contrast
  presets deliberately have `surface == background` — and dropped one
  preset's contrast as low as 2.04:1 even where it didn't collapse;
  `deviate` alone held for most cases but still dropped one preset's
  `success.weak` to 4.40:1, just under the 4.5 AA floor. Text-relative
  direction removed both failures without per-preset tuning.
- **`Background`'s tiers** instead pass `color` as its own `reference` —
  matching `deviate`'s direction exactly. An earlier revision (round 2)
  used the text-relative rule here too, which was wrong: `Background`
  tiers are compared against *each other* (a border against its adjacent
  surface), not against text, so the text-relative guarantee that helps
  semantic sets doesn't apply — and in the `dark` preset it picked the
  wrong direction outright, darkening every tier from an already
  near-black background instead of lightening. Full story in the next
  section.

These two derivations are a **deliberately flagged inconsistency**, not
an oversight: a semantic tier's job is legibility of the text painted on
it, while a background tier's job is visibility against its own
neighbors, and the correct reference color differs accordingly.

The full derivation lives in `crates/snora-style/src/theme.rs`.
`crates/snora-style/src/theme/tests.rs` checks every derived tier: two
goldens state the expected colors outright, one preset per family
(`background_strong_is_the_stated_color_in_every_preset` and
`derived_semantic_tiers_are_the_stated_colors`), and the other tier
tests compare each tier with the production transform `shift_away_from`,
so they catch a change to the mapping but not to the transform itself.
A fidelity/contrast/distinctness suite, described below, comes on top.
*(Corrected 2026-11-30, from the 0.68 coverage triage: this said the tests re-compute each transform independently.)*

## The 18 → 6 mapping

iced's `Theme::palette()` reports a six-slot base `Palette`
(`background`, `text`, `primary`, `success`, `warning`, `danger`). This is
a **lossy view** — widgets don't read it directly. What widgets actually
read is `Theme::extended_palette()`, which `theme()` constructs in full
from 11 of the `snora-design` roles (the seven it does not read are
listed under *What is not represented*). *(Corrected 2026-11-15, from the 0.63 audit: this said all 18.)*

### Base `Palette` (six slots)

| iced slot | Token role |
|---|---|
| `background` | `background` |
| `text` | `text_primary` |
| `primary` | `accent` |
| `success` | `success` |
| `warning` | `warning` |
| `danger` | `danger` |

### `Extended.background` (eight tiers)

`background.base` is `background` exactly. The other seven tiers are all
paired with `text_primary` — matching iced's own `Background::new(base,
text)` convention of one text color per gradient — but are derived two
different ways:

- **Six tiers** (`weakest`, `weaker`, `weak`, `neutral`, `stronger`,
  `strongest`) are `shift_away_from(background, background, amount)` at
  fixed, increasing amounts — the same magnitudes iced's own
  `Background::new` uses for its equivalent slots.
- **`strong`** — the tier iced's stock widgets read as a border or
  separator (`iced_widget-0.14.2/src/checkbox.rs:574,581`, `rule.rs:308`,
  `slider.rs:687`, and others), **and also as the pressed fill of
  `button::background` and `button::subtle`, with text on top**
  (`button.rs:700,721`) — is instead computed by
  growing the shift amount, starting from the same fixed amount the other
  tiers would use, until the result clears a `1.5:1` WCAG contrast floor
  against `background` itself, or the amount reaches `1.0`. For five of
  the six earlier built-in presets the starting amount already clears the floor
  and this returns immediately — identical output to the fixed-amount
  approach. Only a preset whose background sits at a luminance extreme
  (`high_contrast_dark`'s pure black) needs the amount grown further: the
  same fixed delta that clears the floor, narrowly, for a near-black
  background (`dark`) produces an almost invisible border against a
  *literal* black one, because WCAG's contrast formula is highly
  nonlinear near the extremes — the same OKLCH-lightness step yields a
  far smaller contrast gain there than anywhere else on the scale. `1.5`
  is a deliberately modest floor, well below WCAG SC 1.4.11's full `3.0`
  non-text-contrast threshold for arbitrary UI component boundaries;
  reaching `3.0` uniformly would require growing the amount for every
  preset, not just the one that actually fails.

`surface` and `surface_raised` are **not** used for `Background` — an
earlier, round-1 mapping doubled/tripled those two roles across the eight
tiers, which meant no tier was actually derived, just relabeled. Deriving
every non-base tier from `background` itself keeps the gradient
consistent and lets it clear contrast independently of what `surface`
happens to be in a given preset.

### Why `strong`'s direction mattered (round-2 correction)

A round-2 revision derived all seven non-base tiers — including
`strong` — the same way the semantic sets are derived: direction from
`text_primary`'s darkness, not `background`'s own. That produced a real
defect in the `dark` preset: its background is dark-but-not-extreme with
light text, so the text-relative rule picked "darken" as the
contrast-increasing direction — every background tier darkened from an
already near-black background, and every stock button/checkbox/rule
border rendered as darker-than-its-surface, effectively invisible. The
existing contrast tests didn't catch it because they only check a tier's
color against its own paired *text*, not against the adjacent surface a
border is actually seen next to — a real coverage gap, closed by the
adjacent-surface test described in "Contrast and distinctness guarantees"
below.

Two independent signals confirmed the seed-relative direction (what
`theme()` now implements) is the correct one: `dark`'s own `border` token
(`rgb(0.412, 0.443, 0.490)`) is *lighter* than its `background` — the
token set's own design intent is "borders lighten in dark mode," the
opposite of what the text-relative rule produced — and `high_contrast_dark`
(pure-black background) only ever looked correct by accident, because its
extremity forced the shift's own clamp-fallback to fire regardless of
which reference color was driving the direction.

`border` was tried as an eighth, more-emphasized fill tier and reverted:
in the `high_contrast_light` preset it is bitwise identical to
`text_primary` (both pure black — `border` is a *stroke* color, not a
fill), so pairing it as a background emitted invisible black-on-black
text. The fidelity/contrast test suite caught this during development,
exactly as it is meant to; `border` is not represented in the emitted
theme at all.

### `Extended` semantic sets (`primary`, `success`, `warning`, `danger` — three tiers each)

`base` is the token pair exactly. `weak` and `strong` are
`shift_away_from(base_color, paired_text, amount)` at two increasing
amounts, with the text held fixed at the token's own paired foreground —
never re-derived, never passed through `Pair::new`.

| iced set | Token pair (`base`) |
|---|---|
| `primary` | `accent` / `accent_text` |
| `success` | `success` / `success_text` |
| `warning` | `warning` / `warning_text` |
| `danger` | `danger` / `danger_text` |

### `secondary` — the neutral family, not an accent

**`secondary` has no corresponding token role at all**, and unlike the
sets above it is not treated as an accent. iced's own theme derives it
that way: `Secondary::generate(palette.background, palette.text)`
(`iced_core-0.14.0/src/theme/palette.rs:403`) builds `Secondary` from
background and text as a **neutral, muted** set, deliberately not a
semantic color.

An earlier revision mapped `secondary` to `info`/`info_text` as "the
closest existing non-primary accent" — semantically reasonable by the
iced *name*, but wrong against iced's *derivation*: it would have
rendered every stock `button::secondary` in the info hue (typically blue)
instead of as neutral chrome. `theme()` instead derives `secondary` from
`surface`/`text_primary` — the same three-tier `shift_away_from`
treatment as the sets above, seeded from the neutral surface role rather
than an accent.

### What is not represented

`text_secondary`, `text_muted`, `border`, `focus`, `surface_raised`,
`info` and `info_text` have no slot in the emitted theme. Applications needing these read
`tokens.palette` directly — trivial, since they already hold the
`Tokens` value used to build the theme.

### `is_dark`

`Tokens` carries no preset-identity field, and `theme()`'s signature is
fixed to `&Tokens` only, so `is_dark` is derived from the token data
itself via iced's own public `iced::theme::palette::is_dark` function on
`palette.background` — the same function `Extended::generate` uses
internally. This is correct for every built-in preset but means an
application supplying a custom, mutated `Tokens` gets `is_dark` computed
from its background luminance rather than a hand-declared intent.

## Contrast and distinctness guarantees

Every `Pair` in the emitted `Extended` — base and derived — meets WCAG AA
(≥ 4.5:1) against its own paired text, for all eight presets, and the two
high-contrast presets meet AAA (≥ 7.0:1) wherever the underlying tokens
already do. Within every semantic set, `base`, `weak`, and `strong` are
pairwise distinct for all eight presets — the property whose absence broke
stock-widget hover/pressed feedback in the collapsed-tier design.

`background.strong` additionally meets a `1.5:1` contrast floor against
`background.base` itself, for all eight presets — the adjacent-surface
comparison that matters for its role as a border color, which the
text-contrast checks above can't catch (see "Why `strong`'s direction
mattered" above).

## What iced's own styles draw

The guarantee above is about **pairs**: a tier and the text paired with it. What a stock widget draws is whatever
its own style function reads, and `theme()` cannot change which tier that is. They were drawn, in every preset
(`crates/snora/tests/theme_stock_contrast.rs`), and this is what they read:

- **Held, at the preset's level (4.5:1, or 7:1 for the AAA and high-contrast presets):** `text::base`,
  `text::primary`, `text::success`, `text::warning` and `text::danger`, and the text of every stock button, `pick_list`
  and `text_input` value (the pairs above).
- **Not held, and named:**
  - **`text::secondary`: 1.00 to 1.10:1** (1.00:1, so invisible, in the two high-contrast presets, where `surface` is the page). It reads `secondary.base.color`, which is also the fill of every
    `secondary` control (`button::secondary`, a progress track). `theme()` keeps that the neutral chrome fill
    (`surface`), so the text drawn in it is nearly the page. For secondary text, color it from the
    token: `text(..).color(to_iced_color(tokens.palette.text_secondary))` (`snora::design::style::color::to_iced_color`).
  - **A `text_input`'s placeholder: 1.00 to 1.10:1,** the same color as `text::secondary` (iced draws it in
    `secondary.base.color`), and so invisible in the two high-contrast presets. **A placeholder is not a label:** put what
    the reader must know in a label beside the input. **For a readable placeholder,** give the input a style whose
    `placeholder` is `text_muted`, a color the palette declares against the page (the input's fill) and holds at the
    preset's level:

    ```text
    text_input("Search", &value).style(move |theme, status| text_input::Style {
        placeholder: to_iced_color(tokens.palette.text_muted),
        ..text_input::default(theme, status)
    })
    ```
  - **A `text_input`'s edge: 1.54 to 1.65:1,** in every preset, the high-contrast ones included. That is under the 3:1
    a control's boundary needs (WCAG 1.4.11). iced draws the edge in `strong` (above: built to clear 1.5:1), not in the
    palette's `border`, which is checked at 3:1 and holds 3.38 to 21:1. The input's fill is the page, so the edge is all
    that shows where the input is. **For iced's `text_input` used directly,** draw the resting edge in `border`, and the
    placeholder as above:

    ```text
    text_input("Search", &value).style(move |theme, status| {
        let mut style = text_input::default(theme, status);
        if matches!(status, text_input::Status::Active) {
            style.border.color = to_iced_color(tokens.palette.border);
        }
        style.placeholder = to_iced_color(tokens.palette.text_muted);
        style
    })
    ```

    Hover and focus already draw the edge stronger (`background.base.text`, `primary.strong`), and are left as they are.
  - **A disabled input's value: 1.02 to 1.35:1.** It is exempt from contrast (WCAG 1.4.3 exempts inactive components) and
    is not measured, until 0.74 (RFC-150 Q-3), and **iced's `text_input` used directly stays so after 0.74.**
  - **iced's other inputs fall short in the same ways:** a `combo_box` holds an iced `text_input` (the hint, the edge and
    the disabled value, as above), a `text_editor` draws its hint and edge the same way, and **iced 0.14.2 never draws a
    `text_editor` as disabled** (it looks the same whether it can be edited or not). A `pick_list`'s hint reads 1.02 to
    1.35:1 against its fill.
  - **From 0.74, snora's own text input** draws a 3:1 edge, a readable hint and a legible disabled value with no styling
    (RFC-151). snora's theme cannot do this for iced's widgets: it hands iced colors, not styles, and the colors that
    would fix them break other widgets (RFC-151, Unit 0). **iced's inputs used directly stay as named here.** **A disabled form control is not exempt** (0.73), **and from 0.74 neither is a disabled button or chip:** a disabled checkbox, toggle, radio group, select and slider
    are drawn legibly, their labels hold the preset's muted level (at least 4.5:1) and their marks and fills hold 3:1, read from the
    drawn pixels like an enabled one's. A disabled button or chip has no fill (a selected chip keeps a muted one), the palette's `border` as its edge (a ghost keeps none), a `text_muted`
    label and a slash beside the label, with no fade (from 0.74): see [Buttons](buttons.md#disabled-state) and [Chips](chips.md). See [Form controls](../guides/keyboard.md#form-controls).
- **Nothing is stronger than the body text, under Soft.** `Soft` keeps `text_primary` at most 13:1 against the page, and
  a mark iced draws in a derived tier must not be stronger than that: a derived tier that the shift would take further
  from the page than `text_primary` is mixed back toward its base until it is not. In the six earlier presets no tier
  reaches that line, so none moves; in `soft_dark` three `strong` tiers (`primary`, `success`, `warning`) are held, and iced's
  radio dot, which reads `primary.strong`, draws at the body text's contrast instead of 13.17:1.

All of this is verified by `crates/snora-style/src/theme/tests.rs`;
if a future token change or transform edit ever breaks one of these, the
tests fail loudly rather than shipping a regressed theme.
