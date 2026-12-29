//! Token-derived `iced::Theme` emission for Snora Design (RFC-038).
//!
//! [`theme`] builds a complete `iced::Theme` from a Snora Design token
//! bundle without letting iced substitute its own colors. Every `Pair` in
//! the emitted `Extended` palette is a struct literal — never `Pair::new`,
//! which "corrects" a foreground color by lightening or darkening it until
//! it clears a heuristic `relative_contrast >= 6.0` bar. Routing
//! `snora-design`'s contrast-tested roles through that would silently
//! discard the WCAG AA guarantee `snora-design`'s own contrast tests already
//! establish.
//!
//! # Base tiers and derived tiers
//!
//! **Base** tiers equal their source token role *exactly*. **Derived** tiers
//! (`weak`, `strong`, and the `Background` sub-tiers) are computed by a
//! deterministic transform, `shift_away_from`, and their *text* stays the
//! token's own paired foreground.
//!
//! The tiers are not all the same color, because iced's stock widgets key
//! interaction state off them: `button::primary` reads `primary.base` at rest
//! and `primary.strong` on hover (`iced_widget-0.14.2/src/button.rs:600,605`).
//! Identical tiers would remove hover and pressed feedback from every stock
//! button.
//!
//! `shift_away_from` uses iced's own public [`iced::theme::palette::lighten`]
//! and [`iced::theme::palette::darken`]. Its direction differs between the two
//! derivations, on purpose:
//!
//! - **Semantic sets** (`weak` and `strong` of `primary`, `secondary`,
//!   `success`, `warning`, `danger`) move away from the **paired text**'s tone,
//!   because their job is the legibility of the text painted on them. That
//!   widens the contrast wherever there is room. At a luminance extreme there is
//!   none and the shift goes the other way: `high_contrast_dark`'s `secondary`
//!   goes 21.00, 20.91 (`weak`), 19.67 (`strong`). What is guaranteed, and
//!   tested, is that every derived tier clears AA against its text. Two simpler
//!   rules do not hold that: mixing toward `background` (iced's own
//!   `Primary::generate`) collapses `weak` to `base` where the two are the same
//!   color, and drops one preset to 2.04:1; iced's
//!   [`iced::theme::palette::deviate`] drops one `success` tier to 4.40:1.
//! - **`Background`** tiers move away from the **seed color's own** tone, as
//!   `deviate` does, because they are compared with each other and not with text:
//!   iced reads `background.strong` as a border color
//!   (`iced_widget-0.14.2/src/checkbox.rs:574,581`). In the `dark` preset the
//!   text-relative rule would darken every tier from an already near-black page,
//!   and the borders would be invisible.
//!
//! # The 18 → 6 mapping
//!
//! Full table and rationale: the book's [Theme](https://nabbisen.github.io/snora/design/theme.html) page. Summary:
//!
//! - The six-slot base [`iced::theme::Palette`] (what `Theme::palette()`
//!   reports) maps directly: `background`, `text` ← `text_primary`,
//!   `primary` ← `accent`, `success`, `warning`, `danger`.
//! - The full `Extended` palette (what widgets actually read via
//!   `extended_palette()`) is constructed exhaustively, field by field, from
//!   **11 of the 18 roles** (the seven below are not read);
//!   `Extended` is not `#[non_exhaustive]`, so a future iced field addition
//!   is a compile error here, not a silent default.
//! - `secondary` has no corresponding token role. iced derives `Secondary` from
//!   `background` and `text` as a **neutral** set, not a semantic accent
//!   (`iced_core-0.14.0/src/theme/palette.rs:403`), so it is derived here from
//!   `surface` and `text_primary`, the neutral family.
//! - **Seven roles are not represented in the emitted theme at all:**
//!   `surface_raised`, `text_secondary`, `text_muted`, `border`, `info`,
//!   `info_text` and `focus`. (`border` cannot be a background tier: in
//!   `high_contrast_light` it is the same black as `text_primary`, so text on
//!   it would be invisible.) Applications needing these seven roles read
//!   `tokens.palette` directly.
//!
//! # `is_dark`
//!
//! `Tokens` carries no preset-identity field (there is no `Tokens::is_dark()`
//! or equivalent), and this function's signature is fixed to `&Tokens` only
//! per RFC-038 — so `is_dark` cannot be threaded through as a separate
//! argument. It is derived from the token data via iced's own public
//! [`iced::theme::palette::is_dark`] on `palette.background`, which is
//! exactly the function `Extended::generate` itself uses internally. This
//! reuses iced's canonical light/dark determination rather than inventing a
//! second one.

use iced::Theme;
use iced::theme::palette::{
    Background, Danger, Extended, Pair, Palette as IcedPalette, Primary, Secondary, Success,
    Warning, darken, is_dark, lighten,
};
use snora_design::Tokens;
use snora_design::contrast::contrast_ratio;

use super::color::to_iced_color;

/// Shift amount for a semantic set's `weak` tier.
const WEAK_SHIFT_AMOUNT: f32 = 0.06;

/// Shift amount for a semantic set's `strong` tier. Larger than
/// [`WEAK_SHIFT_AMOUNT`] so the two tiers, and `base`, stay pairwise
/// distinct.
const STRONG_SHIFT_AMOUNT: f32 = 0.15;

/// Fixed shift amounts for `Background`'s six non-`base`, non-`strong`
/// tiers, in tier order (`weakest, weaker, weak, neutral, stronger,
/// strongest` — `strong` is excluded; see [`background_strong_color`]).
/// Same magnitudes `iced::theme::palette::Background::new` uses
/// internally for those slots.
const BACKGROUND_FIXED_SHIFT_AMOUNTS: [f32; 6] = [0.03, 0.07, 0.10, 0.125, 0.175, 0.20];

/// Minimum WCAG contrast [`background_strong_color`] must reach against
/// its own seed. iced's stock widgets read `Background.strong` as a
/// border/separator color compared against the adjacent surface, not as
/// a text background (`iced_widget-0.14.2/src/button.rs:700,721`,
/// `checkbox.rs:574,581`, `rule.rs:308`, `slider.rs:687`, and others), so
/// checking each tier against its own paired text does not cover it.
///
/// `1.5` is a modest, clearly-nonzero visibility bar — deliberately below
/// WCAG SC 1.4.11's full `3.0` non-text-contrast threshold for arbitrary
/// UI component boundaries. Reaching `3.0` uniformly would mean a larger
/// shift for presets that already clear a reasonable bar (`light`, `dark`
/// and `high_contrast_light` sit at `1.5`–`1.6` at the starting amount).
const BORDER_CONTRAST_FLOOR: f32 = 1.5;

/// Step size for [`background_strong_color`]'s search.
const BORDER_SEARCH_STEP: f32 = 0.01;

/// Starting shift amount for `Background.strong`. The same magnitude as
/// [`STRONG_SHIFT_AMOUNT`] with an unrelated purpose, so a constant of its
/// own: a change to one must not silently change the other.
const BACKGROUND_STRONG_START_AMOUNT: f32 = 0.15;

/// Shifts `color` by `amount`, choosing lighten-vs-darken from
/// `reference`'s darkness.
///
/// `reference` is a separate parameter, not always `color` itself, because
/// the two call sites need different notions of "away from": [`derive_tiers`]
/// passes the tier's *fixed paired text* as `reference` (this is the property that widens a derived tier's contrast against that
/// text from `base`'s wherever there is room, since moving `color` further
/// from `reference`'s tone widens the luminance gap; at a luminance extreme the
/// fallback below moves the other way, and the gap narrows a little).
/// [`derive_background`] instead passes `color` as its own `reference`, matching [`iced::theme::palette::deviate`]'s
/// direction exactly — see that function's call site for why a
/// text-relative direction was wrong there.
///
/// A color already at a luminance extreme (pure black or white) cannot
/// move further in the `reference`-relative direction — `darken`/`lighten`
/// clamp, so the shift would be a no-op and the tier would collapse back
/// onto `base` (found in `high_contrast_dark`, where `secondary`'s base
/// color is pure black). When that happens, shift the *other* way instead:
/// a color already at that extreme has the most contrast headroom to
/// spare, so a small step in the "wrong" direction is safe.
fn shift_away_from(color: iced::Color, reference: iced::Color, amount: f32) -> iced::Color {
    let toward_contrast = if is_dark(reference) { lighten } else { darken };
    let shifted = toward_contrast(color, amount);
    if shifted != color {
        shifted
    } else {
        let fallback = if is_dark(reference) { darken } else { lighten };
        fallback(color, amount)
    }
}

/// Derives a semantic tier set (`Primary`, `Secondary`, `Success`, `Warning`,
/// or `Danger` all share this `{ base, weak, strong }` shape) from a single
/// base color and a fixed foreground.
///
/// `text` is held constant across all three tiers and is never passed
/// through [`Pair::new`] — this is the property that keeps the emitted
/// foreground exactly the token's verified paired role.
///
/// **On purpose unlike [`derive_background`]:** this keys
/// `shift_away_from`'s direction off `text`, not off `base_color` itself,
/// so it does *not* match [`iced::theme::palette::deviate`]'s direction.
/// Every semantic tier's job *is* the legibility of `text` painted on it,
/// while `Background`'s tiers are border and fill colors compared with each
/// other. `deviate`'s direction here gives a real AA failure (`light`'s
/// `success.weak` at 4.40:1, see `theme/tests.rs`).
///
/// **No tier is stronger against the page than the body text** (RFC-144 step 1): `ceiling` is the page and the contrast
/// `text_primary` has against it, and a shifted tier that would be further from the page than that is mixed back toward `base_color`
/// until it is not ([`held_to`]). iced draws `primary.strong` as the radio's dot and border, and under `soft_dark` the shift
/// made it 13.17:1 against the page, over the body text's 11.73. **In the six earlier presets no tier reaches the ceiling, so none
/// moves** (the test `no_earlier_preset_has_a_tier_held_back`).
fn derive_tiers(
    base_color: iced::Color,
    text: iced::Color,
    ceiling: Ceiling,
) -> (Pair, Pair, Pair) {
    let base = Pair {
        color: base_color,
        text,
    };
    let weak = Pair {
        color: held_to(
            shift_away_from(base_color, text, WEAK_SHIFT_AMOUNT),
            base_color,
            ceiling,
        ),
        text,
    };
    let strong = Pair {
        color: held_to(
            shift_away_from(base_color, text, STRONG_SHIFT_AMOUNT),
            base_color,
            ceiling,
        ),
        text,
    };
    (base, weak, strong)
}

/// The page, and the contrast the body text has against it: what no derived tier may exceed.
#[derive(Clone, Copy)]
struct Ceiling {
    page: iced::Color,
    ratio: f32,
}

impl Ceiling {
    fn new(page: iced::Color, text_primary: iced::Color) -> Self {
        Self {
            page,
            ratio: contrast_ratio(to_sn_color(text_primary), to_sn_color(page)),
        }
    }
}

/// `color` itself when it is no further from the page than the ceiling, and otherwise the color on the straight line from `base`
/// to `color` that is exactly at the ceiling (found by bisection, 30 steps: deterministic). `base` is within the ceiling in every
/// preset (it is a role the contrast suite holds); if it were not, the result is `base` itself.
fn held_to(color: iced::Color, base: iced::Color, ceiling: Ceiling) -> iced::Color {
    let against = |c: iced::Color| contrast_ratio(to_sn_color(c), to_sn_color(ceiling.page));
    if against(color) <= ceiling.ratio {
        return color;
    }
    let at = |t: f32| iced::Color {
        r: base.r + (color.r - base.r) * t,
        g: base.g + (color.g - base.g) * t,
        b: base.b + (color.b - base.b) * t,
        a: color.a,
    };
    let (mut lo, mut hi) = (0.0_f32, 1.0_f32);
    for _ in 0..30 {
        let mid = (lo + hi) / 2.0;
        if against(at(mid)) <= ceiling.ratio {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    at(lo)
}

/// Derives the eight-tier `Background` gradient from a single seed color,
/// built as `Pair` struct literals (never [`Pair::new`]) so `text` stays
/// fixed rather than being corrected per tier.
///
/// The shift direction is keyed off `seed` itself (`reference == color` in
/// [`shift_away_from`]), matching [`iced::theme::palette::deviate`] exactly
/// — **not** off `text`, unlike [`derive_tiers`]. Keying off `text` picks
/// the wrong direction where the background is dark but not extreme, with
/// light text: in `dark` every tier would *darken from an already
/// near-black background*, while the preset's own `border` token is
/// *lighter* than its `background`. Background tiers pair with `text_primary` for
/// legibility, but their *primary* visual job (per
/// `iced_widget-0.14.2/src/button.rs:700,721` and
/// `checkbox.rs:574,581`, which read `background.strong` as a border
/// color) is contrast against the *adjacent surface*, which is what
/// keying off the color's own darkness — not the paired text's — actually
/// serves.
///
/// `strong` — the one tier iced actually reads as a border/separator
/// color — is computed separately, by [`background_strong_color`], rather
/// than from [`BACKGROUND_FIXED_SHIFT_AMOUNTS`] like the other six tiers:
/// a *fixed* shift amount cannot guarantee a real border is visible
/// against every possible seed, because the same OKLCH-lightness delta
/// produces wildly different WCAG contrast depending on how close the
/// seed already is to a luminance extreme (`high_contrast_dark`'s pure
/// black needs roughly double the shift `dark`'s near-black background
/// does, to clear the same contrast floor). [`background_strong_color`]
/// grows the amount until the floor is met instead of assuming one fixed
/// amount works everywhere.
fn derive_background(seed: iced::Color, text: iced::Color) -> Background {
    let pair_at = |amount: f32| Pair {
        color: shift_away_from(seed, seed, amount),
        text,
    };
    let [weakest, weaker, weak, neutral, stronger, strongest] =
        BACKGROUND_FIXED_SHIFT_AMOUNTS.map(pair_at);
    let strong = Pair {
        color: background_strong_color(seed),
        text,
    };
    Background {
        base: Pair { color: seed, text },
        weakest,
        weaker,
        weak,
        neutral,
        strong,
        stronger,
        strongest,
    }
}

/// The `weak` tier of the background that [`theme`] builds for `tokens`: the fill an inactive tab
/// takes when hovered. A function of the tokens alone, so a style function that is handed a
/// [`Tokens`] and not a [`Theme`] draws exactly what the theme would give.
pub(crate) fn background_weak(tokens: &Tokens) -> iced::Color {
    let p = &tokens.palette;
    derive_background(to_iced_color(p.background), to_iced_color(p.text_primary))
        .weak
        .color
}

/// Computes `Background.strong`'s fill color, in three steps. **The result
/// clears [`BORDER_CONTRAST_FLOOR`] against `seed` for every seed**, by
/// construction (step 3), not by a grid of seeds that happened to pass.
///
/// 1. **Away from the seed's own tone.** [`shift_away_from`] the seed (see
///    [`derive_background`]'s doc comment for why `strong` keys off the
///    seed rather than text), growing the shift amount from
///    [`BACKGROUND_STRONG_START_AMOUNT`] in fixed [`BORDER_SEARCH_STEP`]
///    increments up to `1.0` (iced's own valid lightness-delta ceiling).
///    The first candidate that clears the floor is returned.
/// 2. **The other way.** If step 1 reaches the cap with the floor unmet,
///    the same search runs in the opposite direction, from the same start
///    by the same step, and returns the first candidate that clears. This
///    is what a saturated red or magenta seed needs: lightening it clips
///    a channel and *changes* the color (so [`shift_away_from`]'s
///    no-op fallback never fires), and the contrast then falls instead of
///    rising (`#cc5252` reached `#ff0000`, 1.07:1).
/// 3. **The stronger pole.** If neither direction clears, the result is
///    black or white, whichever contrasts more with the seed
///    ([`stronger_pole_of`]). That is at least 4.58:1 against any opaque
///    color, so the floor holds whatever the seed is.
///
/// Deterministic and preset-agnostic: the same function runs for every
/// preset, with no per-preset constant. Wherever step 1 clears the floor
/// (every preset, and every grey), steps 2 and 3 are not reached. For `light`, `dark` and
/// `high_contrast_light` the starting amount already clears it and this
/// returns on the first iteration; a background at or very near a
/// luminance extreme (`high_contrast_dark`'s pure black) needs the amount
/// grown further.
fn background_strong_color(seed: iced::Color) -> iced::Color {
    let away = |color: iced::Color, amount: f32| shift_away_from(color, color, amount);
    let other_way = |color: iced::Color, amount: f32| {
        if is_dark(color) {
            darken(color, amount)
        } else {
            lighten(color, amount)
        }
    };
    strong_by(seed, away, other_way)
}

/// [`background_strong_color`]'s three steps, with the two directions passed in so a
/// test can make both fail and reach step 3 (no real seed does: 34,632 sampled ones
/// all clear in step 1 or step 2).
fn strong_by(
    seed: iced::Color,
    away: impl Fn(iced::Color, f32) -> iced::Color,
    other_way: impl Fn(iced::Color, f32) -> iced::Color,
) -> iced::Color {
    first_clearing_the_floor(seed, away)
        .or_else(|| first_clearing_the_floor(seed, other_way))
        .unwrap_or_else(|| stronger_pole_of(seed))
}

/// Steps 1 and 2 of [`background_strong_color`]: the first `shift(seed,
/// amount)` that clears [`BORDER_CONTRAST_FLOOR`] against `seed`, with the
/// amount growing from [`BACKGROUND_STRONG_START_AMOUNT`] by
/// [`BORDER_SEARCH_STEP`] until it reaches `1.0`; `None` if none does.
fn first_clearing_the_floor(
    seed: iced::Color,
    shift: impl Fn(iced::Color, f32) -> iced::Color,
) -> Option<iced::Color> {
    let mut amount = BACKGROUND_STRONG_START_AMOUNT;
    loop {
        let candidate = shift(seed, amount);
        if contrast_ratio(to_sn_color(candidate), to_sn_color(seed)) >= BORDER_CONTRAST_FLOOR {
            return Some(candidate);
        }
        if amount >= 1.0 {
            return None;
        }
        amount += BORDER_SEARCH_STEP;
    }
}

/// Step 3 of [`background_strong_color`]: black or white, whichever
/// contrasts more with `seed`.
///
/// A local copy of `snora_interaction::contrast::stronger_pole`, which the
/// ring uses: this crate depends on `snora-design` and `iced` only (see
/// `Cargo.toml`), and `snora-interaction` is outside that. Against any
/// opaque color the better pole is at least `√(1.05 / 0.05)`, 4.583:1,
/// the derivation in that function's documentation.
fn stronger_pole_of(seed: iced::Color) -> iced::Color {
    let against = |pole: iced::Color| contrast_ratio(to_sn_color(pole), to_sn_color(seed));
    if against(iced::Color::BLACK) >= against(iced::Color::WHITE) {
        iced::Color::BLACK
    } else {
        iced::Color::WHITE
    }
}

/// Converts an iced color to `snora-design`'s iced-free [`snora_design::Color`]
/// so [`contrast_ratio`] — which only operates on that type — can check
/// [`background_strong_color`]'s result against its own seed.
///
/// Local and intentionally not exported: this crate's one public converter,
/// [`to_iced_color`], goes the other direction only. This is an internal
/// derivation detail, not a second public bridge.
fn to_sn_color(color: iced::Color) -> snora_design::Color {
    snora_design::Color::rgba(color.r, color.g, color.b, color.a)
}

/// Derives a complete `iced::Theme` from a Snora Design token bundle.
///
/// The returned theme's `extended_palette()` carries 11 of
/// `snora-design`'s 18 color roles as its `base` tiers (the module
/// documentation names the seven it does not), with `weak` and `strong`
/// tiers computed deterministically — see the module
/// documentation for the full mapping and the base/derived distinction.
/// `Theme::palette()` (the six-slot base) is a lossy view; widgets read
/// `extended_palette()`, which this function constructs in full.
///
/// Snora does not call this function on the application's behalf. The
/// application stores the returned value and passes it to iced's
/// `.theme()` hook:
///
// Not compiled (RFC-064): it calls `.run()`, a real event loop with no
// headless mode, and uses an `App` type standing for the reader's own.
/// ```rust,ignore
/// use snora::design::{Tokens, theme};
///
/// let tokens = Tokens::high_contrast_dark();
/// let iced_theme = theme(&tokens);
///
/// iced::application(App::default, App::update, App::view)
///     .theme(move |_state| iced_theme.clone())
///     .run()
/// ```
#[must_use]
pub fn theme(tokens: &Tokens) -> Theme {
    let p = &tokens.palette;

    let base = IcedPalette {
        background: to_iced_color(p.background),
        text: to_iced_color(p.text_primary),
        primary: to_iced_color(p.accent),
        success: to_iced_color(p.success),
        warning: to_iced_color(p.warning),
        danger: to_iced_color(p.danger),
    };

    let name = preset_name(tokens);
    let dark = is_dark(base.background);

    Theme::custom_with_fn(name, base, move |_generated_base| {
        let text = to_iced_color(p.text_primary);
        let bg_ref = to_iced_color(p.background);

        let background = derive_background(bg_ref, text);
        let ceiling = Ceiling::new(bg_ref, text);

        let (primary_base, primary_weak, primary_strong) = derive_tiers(
            to_iced_color(p.accent),
            to_iced_color(p.accent_text),
            ceiling,
        );
        let primary = Primary {
            base: primary_base,
            weak: primary_weak,
            strong: primary_strong,
        };

        // Secondary has no corresponding token role. Derived from the
        // neutral surface/text_primary family — matching iced's own
        // Secondary::generate(background, text) shape, which treats
        // secondary as neutral chrome, not a semantic accent.
        let (secondary_base, secondary_weak, secondary_strong) =
            derive_tiers(to_iced_color(p.surface), text, ceiling);
        let secondary = Secondary {
            base: secondary_base,
            weak: secondary_weak,
            strong: secondary_strong,
        };

        let (success_base, success_weak, success_strong) = derive_tiers(
            to_iced_color(p.success),
            to_iced_color(p.success_text),
            ceiling,
        );
        let success = Success {
            base: success_base,
            weak: success_weak,
            strong: success_strong,
        };

        let (warning_base, warning_weak, warning_strong) = derive_tiers(
            to_iced_color(p.warning),
            to_iced_color(p.warning_text),
            ceiling,
        );
        let warning = Warning {
            base: warning_base,
            weak: warning_weak,
            strong: warning_strong,
        };

        let (danger_base, danger_weak, danger_strong) = derive_tiers(
            to_iced_color(p.danger),
            to_iced_color(p.danger_text),
            ceiling,
        );
        let danger = Danger {
            base: danger_base,
            weak: danger_weak,
            strong: danger_strong,
        };

        Extended {
            background,
            primary,
            secondary,
            success,
            warning,
            danger,
            is_dark: dark,
        }
    })
}

/// Names the theme so `Theme::to_string()` is meaningful. Not a public API;
/// purely cosmetic.
///
/// `Tokens` carries no preset-identity field, so this can only reflect
/// what is derivable from the data: light vs. dark. It cannot distinguish
/// a high-contrast preset from its standard counterpart without guessing —
/// deliberately not attempted, rather than inventing a second fragile
/// heuristic alongside `is_dark`'s.
fn preset_name(tokens: &Tokens) -> String {
    if is_dark(to_iced_color(tokens.palette.background)) {
        "Snora Design (dark)".to_string()
    } else {
        "Snora Design (light)".to_string()
    }
}

#[cfg(test)]
mod tests;
