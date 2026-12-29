//! Base-tier fidelity, derived-tier determinism/contrast, and tier
//! distinctness for token-derived theme emission (RFC-038, round-1/round-2
//! fixes).
//!
//! - **Fidelity** (base tiers): every emitted `base` color must equal its
//!   source token role *exactly* — proves iced's `Pair::new` heuristic
//!   never ran.
//! - **Determinism** (derived tiers): `weak`, `strong`, and the
//!   `Background` sub-tiers must equal the same transform production
//!   uses, computed independently here — `shift_away_from` for everything
//!   except `Background.strong`, which is `background_strong_color`'s
//!   search (R-3, round-2 review).
//! - **Contrast**: every emitted `Pair`, base or derived, must clear WCAG
//!   AA (AAA where the underlying tokens already do for HC presets)
//!   against its own paired text.
//! - **Adjacent-surface distinctness** (R-3): `background.strong` must
//!   also clear a contrast floor against `background.base` — the
//!   comparison that matters for its actual role as a border/separator
//!   color in iced's stock widgets, which the text-contrast checks above
//!   cannot catch.
//! - **Distinctness**: `base`, `weak`, and `strong` must be pairwise
//!   distinct for every semantic set — the property whose absence broke
//!   stock-widget hover/pressed feedback in round 1.

use super::*;
use iced::theme::palette::Pair;
use snora_design::{Color as SnColor, Tokens, contrast::contrast_ratio};

const AA: f32 = 4.5;
const AAA: f32 = 7.0;

// RFC-118: every preset, from the one public source — see
// `Tokens::presets()`. This was a hand-kept list of four that missed the
// two AAA presets when they landed.
fn named_presets() -> Vec<(&'static str, Tokens)> {
    Tokens::presets()
}

fn to_sn(c: iced::Color) -> SnColor {
    SnColor::rgba(c.r, c.g, c.b, c.a)
}

fn assert_color_eq(preset: &str, label: &str, emitted: iced::Color, expected: SnColor) {
    assert_eq!(
        emitted,
        to_iced_color(expected),
        "{preset}: {label} — emitted color does not exactly match its source token role \
         (iced's Pair::new heuristic may have run)"
    );
}

fn assert_pair_aa(preset: &str, label: &str, pair: Pair) {
    let r = contrast_ratio(to_sn(pair.text), to_sn(pair.color));
    assert!(
        r >= AA,
        "{preset}: {label} contrast {r:.2} < {AA} (WCAG AA)"
    );
}

// ---------------------------------------------------------------------------
// Fidelity: base tiers equal their source token role exactly.
// ---------------------------------------------------------------------------

#[test]
fn base_palette_matches_token_roles_exactly() {
    for (name, t) in named_presets() {
        let th = theme(&t);
        let base = th.palette();
        let p = &t.palette;
        assert_color_eq(name, "background", base.background, p.background);
        assert_color_eq(name, "text", base.text, p.text_primary);
        assert_color_eq(name, "primary", base.primary, p.accent);
        assert_color_eq(name, "success", base.success, p.success);
        assert_color_eq(name, "warning", base.warning, p.warning);
        assert_color_eq(name, "danger", base.danger, p.danger);
    }
}

#[test]
fn base_tiers_match_token_roles_exactly() {
    for (name, t) in named_presets() {
        let th = theme(&t);
        let ext = th.extended_palette();
        let p = &t.palette;

        assert_color_eq(
            name,
            "background.base",
            ext.background.base.color,
            p.background,
        );
        assert_color_eq(name, "primary.base", ext.primary.base.color, p.accent);
        assert_color_eq(
            name,
            "primary.base.text",
            ext.primary.base.text,
            p.accent_text,
        );
        assert_color_eq(name, "secondary.base", ext.secondary.base.color, p.surface);
        assert_color_eq(
            name,
            "secondary.base.text",
            ext.secondary.base.text,
            p.text_primary,
        );
        assert_color_eq(name, "success.base", ext.success.base.color, p.success);
        assert_color_eq(
            name,
            "success.base.text",
            ext.success.base.text,
            p.success_text,
        );
        assert_color_eq(name, "warning.base", ext.warning.base.color, p.warning);
        assert_color_eq(
            name,
            "warning.base.text",
            ext.warning.base.text,
            p.warning_text,
        );
        assert_color_eq(name, "danger.base", ext.danger.base.color, p.danger);
        assert_color_eq(
            name,
            "danger.base.text",
            ext.danger.base.text,
            p.danger_text,
        );
    }
}

// ---------------------------------------------------------------------------
// Determinism: derived tiers equal the documented mix/deviate transform.
// ---------------------------------------------------------------------------

#[test]
fn derived_semantic_tiers_match_expected_transform() {
    const WEAK_SHIFT: f32 = 0.06;
    const STRONG_SHIFT: f32 = 0.15;

    for (name, t) in named_presets() {
        let th = theme(&t);
        let ext = th.extended_palette();
        let p = &t.palette;

        let cases: [(&str, iced::Color, iced::Color, Pair, Pair); 5] = [
            (
                "primary",
                to_iced_color(p.accent),
                to_iced_color(p.accent_text),
                ext.primary.weak,
                ext.primary.strong,
            ),
            (
                "secondary",
                to_iced_color(p.surface),
                to_iced_color(p.text_primary),
                ext.secondary.weak,
                ext.secondary.strong,
            ),
            (
                "success",
                to_iced_color(p.success),
                to_iced_color(p.success_text),
                ext.success.weak,
                ext.success.strong,
            ),
            (
                "warning",
                to_iced_color(p.warning),
                to_iced_color(p.warning_text),
                ext.warning.weak,
                ext.warning.strong,
            ),
            (
                "danger",
                to_iced_color(p.danger),
                to_iced_color(p.danger_text),
                ext.danger.weak,
                ext.danger.strong,
            ),
        ];

        for (label, base_color, text, weak, strong) in cases {
            let expected_weak = shift_away_from(base_color, text, WEAK_SHIFT);
            let expected_strong = shift_away_from(base_color, text, STRONG_SHIFT);
            let page = to_iced_color(p.background);
            let body = to_iced_color(p.text_primary);
            assert_eq!(
                tier_against_the_ceiling(weak.color, expected_weak, base_color, page, body),
                None,
                "{name}: {label}.weak does not match shift_away_from(base, text, {WEAK_SHIFT}) (held at the body text's contrast)"
            );
            assert_eq!(
                weak.text, text,
                "{name}: {label}.weak.text must stay fixed at the token's paired text"
            );
            assert_eq!(
                tier_against_the_ceiling(strong.color, expected_strong, base_color, page, body),
                None,
                "{name}: {label}.strong does not match shift_away_from(base, text, {STRONG_SHIFT}) (held at the body text's contrast)"
            );
            assert_eq!(
                strong.text, text,
                "{name}: {label}.strong.text must stay fixed at the token's paired text"
            );
        }
    }
}

#[test]
fn background_derived_tiers_match_expected_transform() {
    // strong is excluded — computed by `background_strong_color`'s search,
    // not a fixed amount; see `background_strong_tier_clears_border_floor`
    // and `background_strong_is_the_stated_color_in_every_preset`.
    const FIXED_AMOUNTS: [f32; 6] = [0.03, 0.07, 0.10, 0.125, 0.175, 0.20];

    for (name, t) in named_presets() {
        let th = theme(&t);
        let ext = th.extended_palette();
        let seed = to_iced_color(t.palette.background);
        let text = to_iced_color(t.palette.text_primary);

        let tiers = [
            ("weakest", ext.background.weakest),
            ("weaker", ext.background.weaker),
            ("weak", ext.background.weak),
            ("neutral", ext.background.neutral),
            ("stronger", ext.background.stronger),
            ("strongest", ext.background.strongest),
        ];

        for ((label, pair), amount) in tiers.into_iter().zip(FIXED_AMOUNTS) {
            // R-3 (round-2 review): direction keys off the seed color
            // itself, not off text — background tiers are compared
            // against each other (borders vs. adjacent surfaces), not
            // against text. `reference == seed` here, matching
            // `derive_background`'s call site exactly.
            let expected = shift_away_from(seed, seed, amount);
            assert_eq!(
                pair.color, expected,
                "{name}: background.{label} does not match shift_away_from(background, background, {amount})"
            );
            assert_eq!(
                pair.text, text,
                "{name}: background.{label}.text must stay fixed at text_primary"
            );
        }
    }
}

/// **`background.strong`, stated (0.63 audit).** This used to compare `theme()`'s value with
/// `background_strong_color(seed)`, the function that produced it: it could not fail. The expected colors are
/// written here, six decimals as printed, one per preset (recorded from the code at the 0.63 audit, so they are
/// goldens and not an independent derivation: a change to the search, its start amount or its floor fails here
/// and points at `theme.md`). `.text` stays `text_primary`.
#[test]
fn background_strong_is_the_stated_color_in_every_preset() {
    let want: [(&str, [f32; 3]); 8] = [
        ("light", [0.806045, 0.806046, 0.806045]),
        ("dark", [0.176565, 0.213017, 0.261495]),
        ("light_aaa", [0.806045, 0.806046, 0.806045]),
        ("dark_aaa", [0.176565, 0.213017, 0.261495]),
        ("high_contrast_light", [0.806045, 0.806046, 0.806045]),
        ("high_contrast_dark", [0.179236, 0.179236, 0.179236]),
        ("soft_light", [0.790933, 0.748008, 0.634777]),
        ("soft_dark", [0.226965, 0.248252, 0.280173]),
    ];
    for (name, t) in named_presets() {
        let (_, rgb) = want.iter().find(|(n, _)| *n == name).unwrap_or_else(|| {
            panic!("`{name}` is a new preset: state its background.strong here")
        });
        let th = theme(&t);
        let ext = th.extended_palette();
        let got = ext.background.strong.color;
        for (c, w) in [got.r, got.g, got.b].into_iter().zip(rgb) {
            assert!(
                (c - w).abs() < 2e-6,
                "{name}: background.strong {got:?}, stated {rgb:?}"
            );
        }
        assert_eq!(
            ext.background.strong.text,
            iced::Color::from_rgba(
                t.palette.text_primary.r,
                t.palette.text_primary.g,
                t.palette.text_primary.b,
                t.palette.text_primary.a
            ),
            "{name}: background.strong.text must stay fixed at text_primary"
        );
    }
}

/// **The derived semantic tiers, stated (0.63 audit).** The derivation tests above compute their expectation with
/// the production `shift_away_from`; these state it. One preset per family (an AA preset, an AAA preset, and
/// `high_contrast_dark`, whose pure-black `secondary` is the clamp case the fallback exists for): `weak` and
/// `strong` of the five sets, as recorded at the audit, to 2e-6. A change to an amount, the direction rule or the
/// fallback fails here, and `theme.md` is where it must be said.
#[test]
fn derived_semantic_tiers_are_the_stated_colors() {
    // (preset, set, weak, strong)
    #[rustfmt::skip]
    let want: [(&str, &str, [f32; 3], [f32; 3]); 15] = [
        ("light", "primary",   [0.036467, 0.208922, 0.790470], [0.016230, 0.000000, 0.704639]),
        ("light", "secondary", [0.992540, 1.000000, 1.000000], [0.991306, 1.000000, 1.000000]),
        ("light", "success",   [0.000000, 0.437000, 0.149448], [0.000000, 0.340529, 0.000000]),
        ("light", "warning",   [0.545381, 0.278047, 0.000000], [0.456202, 0.153869, 0.000000]),
        ("light", "danger",    [0.636445, 0.000000, 0.000000], [0.534904, 0.000000, 0.000000]),
        ("dark_aaa", "primary",   [0.467072, 0.772207, 1.000000], [0.504255, 0.887261, 1.000000]),
        ("dark_aaa", "secondary", [0.026949, 0.053209, 0.094829], [0.000000, 0.001765, 0.040562]),
        ("dark_aaa", "success",   [0.244467, 0.966329, 0.532819], [0.052958, 1.000000, 0.578191]),
        ("dark_aaa", "warning",   [1.000000, 0.816714, 0.254435], [1.000000, 0.919885, 0.147675]),
        ("dark_aaa", "danger",    [1.000000, 0.478975, 0.482108], [1.000000, 0.518012, 0.532945]),
        ("high_contrast_dark", "primary",   [0.661879, 0.845189, 1.000000], [0.738087, 0.962330, 1.000000]),
        ("high_contrast_dark", "secondary", [0.002791, 0.002791, 0.002791], [0.043484, 0.043484, 0.043484]),
        ("high_contrast_dark", "success",   [0.499090, 0.986672, 0.648553], [0.519454, 1.000000, 0.716036]),
        ("high_contrast_dark", "warning",   [1.000000, 0.900057, 0.491002], [1.000000, 0.961956, 0.454469]),
        ("high_contrast_dark", "danger",    [1.000000, 0.654920, 0.656817], [1.000000, 0.732076, 0.737491]),
    ];
    let close = |a: iced::Color, b: [f32; 3]| {
        [a.r, a.g, a.b]
            .into_iter()
            .zip(b)
            .all(|(x, y)| (x - y).abs() < 2e-6)
    };
    for (preset, set, weak, strong) in want {
        let (_, t) = named_presets()
            .into_iter()
            .find(|(n, _)| *n == preset)
            .unwrap();
        let th = theme(&t);
        let e = th.extended_palette();
        let (w, st) = match set {
            "primary" => (e.primary.weak.color, e.primary.strong.color),
            "secondary" => (e.secondary.weak.color, e.secondary.strong.color),
            "success" => (e.success.weak.color, e.success.strong.color),
            "warning" => (e.warning.weak.color, e.warning.strong.color),
            _ => (e.danger.weak.color, e.danger.strong.color),
        };
        assert!(
            close(w, weak),
            "{preset} {set}.weak is {w:?}, stated {weak:?}"
        );
        assert!(
            close(st, strong),
            "{preset} {set}.strong is {st:?}, stated {strong:?}"
        );
    }
}

// ---------------------------------------------------------------------------
// Adjacent-surface distinctness: background.strong must be visible as a
// border against background.base, not just legible-against-text (R-3).
// ---------------------------------------------------------------------------

#[test]
fn background_strong_clears_border_floor_all_presets() {
    for (name, t) in named_presets() {
        let th = theme(&t);
        let ext = th.extended_palette();
        let r = contrast_ratio(
            to_sn(ext.background.strong.color),
            to_sn(ext.background.base.color),
        );
        // The floor is this test's own 1.5, not `BORDER_CONTRAST_FLOOR`: a guard must not read the constant it
        // guards (0.63 audit), or lowering the constant lowers the bar with it.
        assert!(
            r >= 1.5,
            "{name}: background.strong vs background.base contrast {r:.2} < 1.5 \
             — a border this close to its surface is effectively invisible"
        );
    }
}

/// Direct unit test for [`background_strong_color`]'s search, isolated
/// from any specific preset. Pure black is the degenerate case that
/// motivated the search in the first place (`high_contrast_dark`'s
/// background) — a fixed amount starting point cannot clear the floor
/// there, so the search must grow past it.
#[test]
fn background_strong_color_grows_past_start_for_pure_black() {
    let black = iced::Color::BLACK;
    let strong = background_strong_color(black);
    let r = contrast_ratio(to_sn(strong), to_sn(black));
    assert!(
        r >= BORDER_CONTRAST_FLOOR,
        "background_strong_color(black) contrast {r:.2} < {BORDER_CONTRAST_FLOOR}"
    );
    let at_start_amount = shift_away_from(black, black, BACKGROUND_STRONG_START_AMOUNT);
    assert_ne!(
        strong, at_start_amount,
        "pure black needs the search to grow past the starting amount to clear the floor"
    );
}

// ---------------------------------------------------------------------------
// Contrast: every emitted pair, base and derived, meets WCAG AA.
// ---------------------------------------------------------------------------

#[test]
fn every_emitted_pair_meets_aa_all_presets() {
    for (name, t) in named_presets() {
        let th = theme(&t);
        let ext = th.extended_palette();

        let pairs = [
            ("background.base", ext.background.base),
            ("background.weakest", ext.background.weakest),
            ("background.weaker", ext.background.weaker),
            ("background.weak", ext.background.weak),
            ("background.neutral", ext.background.neutral),
            ("background.strong", ext.background.strong),
            ("background.stronger", ext.background.stronger),
            ("background.strongest", ext.background.strongest),
            ("primary.base", ext.primary.base),
            ("primary.weak", ext.primary.weak),
            ("primary.strong", ext.primary.strong),
            ("secondary.base", ext.secondary.base),
            ("secondary.weak", ext.secondary.weak),
            ("secondary.strong", ext.secondary.strong),
            ("success.base", ext.success.base),
            ("success.weak", ext.success.weak),
            ("success.strong", ext.success.strong),
            ("warning.base", ext.warning.base),
            ("warning.weak", ext.warning.weak),
            ("warning.strong", ext.warning.strong),
            ("danger.base", ext.danger.base),
            ("danger.weak", ext.danger.weak),
            ("danger.strong", ext.danger.strong),
        ];

        for (label, pair) in pairs {
            assert_pair_aa(name, label, pair);
        }
    }
}

#[test]
fn high_contrast_presets_meet_aaa_where_tokens_already_do() {
    // Mirrors snora-design's own
    // `high_contrast_presets_exceed_aa_for_primary_text`: text_primary on
    // background already clears AAA for both HC presets at the token
    // level, so the corresponding emitted *base* pair (background.base,
    // which is exactly text_primary/background — an exact-fidelity tier,
    // not derived) must too.
    let family: Vec<_> = Tokens::presets()
        .into_iter()
        .filter(|(name, _)| name.starts_with("high_contrast"))
        .collect();
    assert_eq!(family.len(), 2, "expected the two high-contrast presets");
    for (name, t) in family {
        let th = theme(&t);
        let ext = th.extended_palette();
        let pair = ext.background.base;
        let r = contrast_ratio(to_sn(pair.text), to_sn(pair.color));
        assert!(
            r >= AAA,
            "{name}: background.base (text_primary/background) contrast {r:.2} < {AAA} (WCAG AAA)"
        );
    }
}

// ---------------------------------------------------------------------------
// Distinctness: base/weak/strong must not collapse to one value.
// ---------------------------------------------------------------------------

#[test]
fn semantic_tiers_are_pairwise_distinct_all_presets() {
    for (name, t) in named_presets() {
        let th = theme(&t);
        let ext = th.extended_palette();

        let sets = [
            (
                "primary",
                ext.primary.base,
                ext.primary.weak,
                ext.primary.strong,
            ),
            (
                "secondary",
                ext.secondary.base,
                ext.secondary.weak,
                ext.secondary.strong,
            ),
            (
                "success",
                ext.success.base,
                ext.success.weak,
                ext.success.strong,
            ),
            (
                "warning",
                ext.warning.base,
                ext.warning.weak,
                ext.warning.strong,
            ),
            (
                "danger",
                ext.danger.base,
                ext.danger.weak,
                ext.danger.strong,
            ),
        ];

        for (label, base, weak, strong) in sets {
            assert_ne!(
                base.color, weak.color,
                "{name}: {label}.base == {label}.weak — collapsed tier removes interaction feedback"
            );
            assert_ne!(
                base.color, strong.color,
                "{name}: {label}.base == {label}.strong — collapsed tier removes interaction feedback"
            );
            assert_ne!(
                weak.color, strong.color,
                "{name}: {label}.weak == {label}.strong — collapsed tier removes interaction feedback"
            );
        }
    }
}

/// Direct unit test for the extreme-value fallback in `shift_away_from`,
/// isolated from any specific preset. `high_contrast_dark`'s `secondary`
/// (pure-black `surface` against white `text_primary`) is what surfaced
/// this during development — this test pins the underlying behavior so a
/// future refactor of `shift_away_from` can't silently reintroduce the
/// collapse without a preset happening to exercise it.
#[test]
fn shift_away_from_does_not_collapse_at_a_clamped_extreme() {
    let black = iced::Color::BLACK;
    let white = iced::Color::WHITE;

    // text is light -> primary direction is darken; black can't darken
    // further, so the fallback (lighten) must still produce a change.
    assert_ne!(shift_away_from(black, white, 0.06), black);

    // text is dark -> primary direction is lighten; white can't lighten
    // further, so the fallback (darken) must still produce a change.
    assert_ne!(shift_away_from(white, black, 0.06), white);
}

// ---------------------------------------------------------------------------
// is_dark
// ---------------------------------------------------------------------------

/// Whether a preset is meant to be dark, from its name.
///
/// The convention the names already carry — `dark`, `dark_aaa`,
/// `high_contrast_dark` are dark; `light`, `light_aaa`,
/// `high_contrast_light` are not. Stated once here, so a new preset has
/// to follow it or say why it does not.
fn intended_dark(name: &str) -> bool {
    name.contains("dark")
}

#[test]
fn is_dark_matches_preset_intent() {
    // RFC-118: every preset, from the one public source. This was four
    // hand-written assertions that missed `light_aaa` and `dark_aaa`.
    let presets = Tokens::presets();

    // Control: both polarities are present, or the loop below could pass
    // by only ever checking one of them.
    assert!(presets.iter().any(|(n, _)| intended_dark(n)));
    assert!(presets.iter().any(|(n, _)| !intended_dark(n)));

    for (name, tokens) in presets {
        let is_dark = theme(&tokens).extended_palette().is_dark;
        assert_eq!(
            is_dark,
            intended_dark(name),
            "{name} preset should {}be dark",
            if intended_dark(name) { "" } else { "not " }
        );
    }
}

/// RFC-065 review R-1: `snora_design::surfaces::modal_dim` reimplements
/// `iced::theme::palette::is_dark`'s OKLCH-lightness classification
/// iced-free, so `snora-design` can classify a background without
/// depending on iced to do it. Nothing previously asserted the two
/// classifications agree beyond the four built-in presets — an
/// unasserted equivalence claim, the exact shape RFC-058/061/064 each
/// closed elsewhere. `snora-style` is the only crate with both `iced`
/// and `snora-design` in scope, so the check belongs here.
///
/// `modal_dim`'s pole choice is driven entirely by that classification
/// (white pole iff the background classifies dark) — a change of pole
/// as `background` sweeps a color grid is a direct, cheap probe of
/// agreement with `iced::theme::palette::is_dark`, without needing
/// `snora-design` to expose the classifier itself as public API.
#[test]
fn modal_dim_pole_choice_agrees_with_iced_is_dark_across_a_color_grid() {
    let mut tokens = Tokens::light();
    let steps = [0.0, 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9, 1.0];

    for &r in &steps {
        for &g in &steps {
            for &b in &steps {
                let background = SnColor::rgb(r, g, b);
                tokens.palette.background = background;

                let dim = snora_design::surfaces::modal_dim(&tokens);
                let snora_design_dark = dim.r > 0.5; // white pole chosen iff classified dark
                let iced_dark = is_dark(to_iced_color(background));

                assert_eq!(
                    snora_design_dark,
                    iced_dark,
                    "background rgb({r:.1}, {g:.1}, {b:.1}): snora_design::surfaces \
                     classified {}, iced::theme::palette::is_dark classified {} — the two \
                     implementations disagree",
                    if snora_design_dark { "dark" } else { "light" },
                    if iced_dark { "dark" } else { "light" }
                );
            }
        }
    }
}

/// **`engine-surfaces.md`, "The sheet panel": the table, asserted (0.63 audit).** The sheet's border is
/// `background.weak` and its fill `background.base`, under `theme(&tokens)`. The page prints, per preset, the
/// minimum of `border | dim` and of `dim | fill` over every grey the content could be, and the border against its
/// own fill (1.02-1.35:1, well under 3). These are the page's numbers, stated here to two decimals, so a change to
/// the theme derivation (or to the dim) that moves them fails and points at the page.
#[test]
fn engine_surfaces_md_sheet_table() {
    #[rustfmt::skip]
    let rows: [(&str, f32, f32, f32); 4] = [
        // preset, border|dim min, dim|fill min, own border|own fill
        ("light",               2.41, 3.24, 1.35),
        ("dark",                2.95, 3.80, 1.29),
        ("high_contrast_light", 2.41, 3.24, 1.35),
        ("high_contrast_dark",  4.17, 4.25, 1.02),
    ];
    for (name, bd_min, df_min, own) in rows {
        let (_, t) = named_presets()
            .into_iter()
            .find(|(n, _)| *n == name)
            .unwrap();
        let th = theme(&t);
        let ext = th.extended_palette();
        let border = to_sn(ext.background.weak.color);
        let fill = to_sn(ext.background.base.color);
        let dim = snora_design::surfaces::modal_dim(&t);
        let (mut bd, mut df) = (f32::INFINITY, f32::INFINITY);
        for step in 0..=1000 {
            let c = step as f32 / 1000.0;
            let over = snora_design::contrast::composite_over(dim, SnColor::rgb(c, c, c));
            bd = bd.min(contrast_ratio(border, over));
            df = df.min(contrast_ratio(fill, over));
        }
        let near = |what: &str, got: f32, want: f32| {
            assert!(
                (got - want).abs() <= 0.01,
                "{name}: {what} is {got:.3}, the page prints {want}"
            );
        };
        near("border | dim, minimum", bd, bd_min);
        near("dim | fill, minimum", df, df_min);
        near("own border | own fill", contrast_ratio(border, fill), own);
    }
    // The AAA children keep their parents' background and so these rows hold for them.
    for (aaa, parent) in [("light_aaa", "light"), ("dark_aaa", "dark")] {
        let get = |n: &str| {
            named_presets()
                .into_iter()
                .find(|(x, _)| *x == n)
                .unwrap()
                .1
        };
        let (a, b) = (theme(&get(aaa)), theme(&get(parent)));
        assert_eq!(
            a.extended_palette().background.weak.color,
            b.extended_palette().background.weak.color,
            "{aaa} against {parent}"
        );
    }
}

// ---------------------------------------------------------------------------
// 0.68 tranche 1 (the 0.63 audit's V1-011, V1-046, V1-050, V1-029, V1-021): what the emitted theme guarantees, stated
// with color arithmetic written out here and not read from the code it guards.
// ---------------------------------------------------------------------------

/// WCAG 2.x contrast of two opaque colors, **written out here** (relative luminance with the sRGB transfer, in `f64`), not
/// `snora_design::contrast`: these tests guard `snora-style`'s transforms and must not trust the arithmetic beside them.
fn wcag(a: iced::Color, b: iced::Color) -> f64 {
    let lin = |v: f32| {
        let v = f64::from(v);
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    let lum = |c: iced::Color| 0.2126 * lin(c.r) + 0.7152 * lin(c.g) + 0.0722 * lin(c.b);
    let (la, lb) = (lum(a), lum(b));
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

/// Every pair of an emitted palette, by name: the eight background tiers and the three tiers of each of the five sets.
fn every_pair(ext: &iced::theme::palette::Extended) -> Vec<(&'static str, Pair)> {
    vec![
        ("background.base", ext.background.base),
        ("background.weakest", ext.background.weakest),
        ("background.weaker", ext.background.weaker),
        ("background.weak", ext.background.weak),
        ("background.neutral", ext.background.neutral),
        ("background.strong", ext.background.strong),
        ("background.stronger", ext.background.stronger),
        ("background.strongest", ext.background.strongest),
        ("primary.base", ext.primary.base),
        ("primary.weak", ext.primary.weak),
        ("primary.strong", ext.primary.strong),
        ("secondary.base", ext.secondary.base),
        ("secondary.weak", ext.secondary.weak),
        ("secondary.strong", ext.secondary.strong),
        ("success.base", ext.success.base),
        ("success.weak", ext.success.weak),
        ("success.strong", ext.success.strong),
        ("warning.base", ext.warning.base),
        ("warning.weak", ext.warning.weak),
        ("warning.strong", ext.warning.strong),
        ("danger.base", ext.danger.base),
        ("danger.weak", ext.danger.weak),
        ("danger.strong", ext.danger.strong),
    ]
}

/// **B1. Every emitted pair of an AAA preset holds 7:1 wherever its set's base pair does** (V1-011, V1-046, V1-050). The four
/// presets with `TextContrast::Aaa` are the two AAA ones and the two high-contrast ones. A set whose base is under 7 (a token
/// pair the preset itself does not hold to AAA) is not asked for more than its base; the test prints how many bases it
/// found at 7 or more, and requires most of the 23 pairs per preset to be among them, so it cannot pass by finding none.
#[test]
fn every_emitted_pair_of_an_aaa_preset_holds_seven_where_its_base_does() {
    let aaa: Vec<_> = named_presets()
        .into_iter()
        .filter(|(_, t)| t.palette.text_contrast == snora_design::TextContrast::Aaa)
        .collect();
    assert_eq!(
        aaa.iter().map(|(n, _)| *n).collect::<Vec<_>>(),
        [
            "light_aaa",
            "dark_aaa",
            "high_contrast_light",
            "high_contrast_dark"
        ],
        "the presets with an AAA level changed: state the new set here"
    );
    let mut failures = Vec::new();
    for (name, t) in aaa {
        let th = theme(&t);
        let pairs = every_pair(th.extended_palette());
        let mut held = 0;
        for (label, pair) in &pairs {
            let set = label.split('.').next().unwrap();
            let base = pairs
                .iter()
                .find(|(l, _)| *l == format!("{set}.base"))
                .unwrap()
                .1;
            if wcag(base.text, base.color) < 7.0 {
                continue;
            }
            held += 1;
            let r = wcag(pair.text, pair.color);
            if r < 7.0 {
                failures.push(format!(
                    "{name}: {label} is {r:.2}:1 against its text, its base is {:.2}",
                    wcag(base.text, base.color)
                ));
            }
        }
        assert!(
            held >= 15,
            "{name}: only {held} of {} pairs sit under a base at 7:1: the test is not reading much",
            pairs.len()
        );
    }
    assert!(
        failures.is_empty(),
        "{} pairs under 7:1:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

/// **No derived tier is stronger against the page than the body text** (RFC-144 step 1), stated here and not read from the code:
/// a tier whose shift stays within the ceiling is the shift **exactly**; one that would pass it is the color on the line from the
/// base to the shift that sits at the ceiling (within a hundredth of a ratio point), further from the shift than the base is.
/// Returns what is wrong, if anything.
fn tier_against_the_ceiling(
    got: iced::Color,
    shifted: iced::Color,
    base: iced::Color,
    page: iced::Color,
    text_primary: iced::Color,
) -> Option<String> {
    let ceiling = wcag(text_primary, page);
    if wcag(shifted, page) <= ceiling {
        return (got != shifted)
            .then(|| format!("{got:?}, the shift is within the ceiling and gives {shifted:?}"));
    }
    let r = wcag(got, page);
    let on_the_line = {
        let t = if (shifted.r - base.r).abs() > 1e-4 {
            (got.r - base.r) / (shifted.r - base.r)
        } else {
            (got.g - base.g) / (shifted.g - base.g)
        };
        (0.0..1.0).contains(&t)
    };
    (!(r <= ceiling + 1e-6 && r >= ceiling - 0.01 && on_the_line)).then(|| {
        format!("{got:?} at {r:.3}:1; the shift {shifted:?} passes the ceiling {ceiling:.3}:1, so the tier sits at it")
    })
}

/// **B3. The transforms, recomputed independently of the crate** (V1-021). The derivation tests above compute their
/// expectation with the production `shift_away_from` and its constants (`derived_semantic_tiers_match_expected_transform`,
/// `background_derived_tiers_match_expected_transform`), so a changed amount moves the expectation with the result and both
/// still pass. Here the rule is **written out**: iced's own `lighten`, `darken` and `is_dark` are the primitives (a different
/// crate), and everything snora decides is stated in the test: a semantic set's `weak` and `strong` are the base moved by
/// 0.06 and 0.15 away from its **text's** tone (the other way if that is a no-op); the six fixed background tiers are the seed
/// moved by 0.03, 0.07, 0.10, 0.125, 0.175 and 0.20 away from **its own** tone; `strong` starts at 0.15 and grows by 0.01 until
/// it clears 1.5:1 against the seed (stopping at 1.0). Compared with the emitted colors, **exactly**, in all six presets.
/// The base tiers are the tokens (checked by `base_tiers_match_token_roles_exactly`).
#[test]
fn the_derived_tiers_are_the_rule_written_out_in_every_preset() {
    use iced::theme::palette::{darken, is_dark, lighten};
    type Shift = fn(iced::Color, f32) -> iced::Color;
    // Shifted away from `reference`'s tone; where that is a no-op (a color at an extreme), the other way.
    let away = |color: iced::Color, reference: iced::Color, amount: f32| {
        let (first, second): (Shift, Shift) = if is_dark(reference) {
            (lighten, darken)
        } else {
            (darken, lighten)
        };
        let moved = first(color, amount);
        if moved != color {
            moved
        } else {
            second(color, amount)
        }
    };
    let mut failures = Vec::new();
    for (name, t) in named_presets() {
        let th = theme(&t);
        let ext = th.extended_palette();
        let p = &t.palette;
        let c = |c: snora_design::Color| to_iced_color(c);
        let sets = [
            (
                "primary",
                c(p.accent),
                c(p.accent_text),
                ext.primary.weak,
                ext.primary.strong,
            ),
            (
                "secondary",
                c(p.surface),
                c(p.text_primary),
                ext.secondary.weak,
                ext.secondary.strong,
            ),
            (
                "success",
                c(p.success),
                c(p.success_text),
                ext.success.weak,
                ext.success.strong,
            ),
            (
                "warning",
                c(p.warning),
                c(p.warning_text),
                ext.warning.weak,
                ext.warning.strong,
            ),
            (
                "danger",
                c(p.danger),
                c(p.danger_text),
                ext.danger.weak,
                ext.danger.strong,
            ),
        ];
        for (set, base, text, weak, strong) in sets {
            for (tier, got, amount) in [("weak", weak, 0.06_f32), ("strong", strong, 0.15)] {
                let want = away(base, text, amount);
                let wrong = tier_against_the_ceiling(
                    got.color,
                    want,
                    base,
                    c(p.background),
                    c(p.text_primary),
                );
                if wrong.is_some() || got.text != text {
                    failures.push(format!(
                        "{name}: {set}.{tier} is {:?} on {:?}: {}",
                        got.color,
                        got.text,
                        wrong.unwrap_or_else(|| "its text moved".into())
                    ));
                }
            }
        }
        let seed = c(p.background);
        let text = c(p.text_primary);
        let fixed = [
            ("weakest", ext.background.weakest, 0.03_f32),
            ("weaker", ext.background.weaker, 0.07),
            ("weak", ext.background.weak, 0.10),
            ("neutral", ext.background.neutral, 0.125),
            ("stronger", ext.background.stronger, 0.175),
            ("strongest", ext.background.strongest, 0.20),
        ];
        for (tier, got, amount) in fixed {
            let want = away(seed, seed, amount);
            if got.color != want || got.text != text {
                failures.push(format!(
                    "{name}: background.{tier} is {:?}, the rule gives {want:?}",
                    got.color
                ));
            }
        }
        // `strong`: the search, written out.
        let mut amount = 0.15_f32;
        let want = loop {
            let candidate = away(seed, seed, amount);
            if wcag(candidate, seed) >= 1.5 || amount >= 1.0 {
                break candidate;
            }
            amount += 0.01;
        };
        if ext.background.strong.color != want {
            failures.push(format!(
                "{name}: background.strong is {:?}, the search gives {want:?}",
                ext.background.strong.color
            ));
        }
    }
    assert!(
        failures.is_empty(),
        "{} tiers differ from the rule:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

/// Every seed these tests read: the 256 greys, the six presets' backgrounds, a coarse hue/saturation/value grid, and a fine one
/// (hue every 5 degrees, saturation and value 0.05 to 1.0: 28,800 seeds, the grid that found the defect).
fn border_seeds() -> Vec<(String, iced::Color)> {
    fn hsv(h: u32, s: f32, v: f32) -> iced::Color {
        let (c, hp) = (v * s, h as f32 / 60.0);
        let x = c * (1.0 - (hp % 2.0 - 1.0).abs());
        let (r, g, b) = match hp as u32 {
            0 => (c, x, 0.0),
            1 => (x, c, 0.0),
            2 => (0.0, c, x),
            3 => (0.0, x, c),
            4 => (x, 0.0, c),
            _ => (c, 0.0, x),
        };
        let m = v - c;
        iced::Color::from_rgb(r + m, g + m, b + m)
    }
    let mut seeds: Vec<(String, iced::Color)> = (0..=255u32)
        .map(|g| {
            (
                format!("grey {g}"),
                iced::Color::from_rgb8(g as u8, g as u8, g as u8),
            )
        })
        .collect();
    for (name, t) in named_presets() {
        seeds.push((
            format!("{name} background"),
            to_iced_color(t.palette.background),
        ));
    }
    for h in (0..360).step_by(30) {
        for s in [0.25_f32, 0.5, 0.75, 1.0] {
            for v in [0.05_f32, 0.1, 0.25, 0.5, 0.75, 0.9, 1.0] {
                seeds.push((format!("hsv {h} {s} {v}"), hsv(h, s, v)));
            }
        }
    }
    for h in (0..360).step_by(5) {
        for si in 1..=20 {
            for vi in 1..=20 {
                let (s, v) = (si as f32 / 20.0, vi as f32 / 20.0);
                seeds.push((format!("fine hsv {h} {s:.2} {v:.2}"), hsv(h, s, v)));
            }
        }
    }
    seeds
}

/// **B2. `background.strong` clears 1.5:1 against its seed, for any seed** (V1-029). `background_strong_color` once gave up at
/// the cap with the floor unmet: for a saturated red or magenta, lightening clips a channel and the contrast *falls* (`#cc5252`
/// reached `#ff0000`, 1.07:1), so 198 of the 28,800 fine-grid seeds had a border you could not see. This reads what it returns
/// over every seed in `border_seeds`; the floor is this test's own 1.5, and the contrast is its own `wcag`, not the constant and
/// the function beside the search.
#[test]
fn background_strong_clears_its_floor_for_any_seed() {
    let seeds = border_seeds();
    assert!(
        seeds.len() > 29_000,
        "the seed set shrank to {}",
        seeds.len()
    );
    let mut failures = Vec::new();
    for (label, seed) in &seeds {
        let strong = background_strong_color(*seed);
        let r = wcag(strong, *seed);
        if r < 1.5 {
            failures.push(format!("{label}: strong is {r:.2}:1 against its seed"));
        }
    }
    assert!(
        failures.is_empty(),
        "{} of {} seeds under 1.5:1:\n{}",
        failures.len(),
        seeds.len(),
        failures.join("\n")
    );
}

/// **B2, step 2: the other direction is searched, and it is what clears `#cc5252`.** A dark red: lightening it (away from its
/// own tone) fails to 1.07:1, darkening it clears. The result is a darker red, not a pole: the pin that step 2 is in the
/// function, since step 3 alone would also clear the floor (with black).
#[test]
fn a_saturated_red_gets_its_border_from_the_other_direction() {
    let seed = iced::Color::from_rgb8(0xcc, 0x52, 0x52);
    assert!(
        is_dark(seed),
        "premise: the search first lightens this seed"
    );
    let lightened = (0..=85)
        .map(|n| lighten(seed, 0.15 + 0.01 * n as f32))
        .map(|c| wcag(c, seed))
        .fold(0.0_f64, f64::max);
    assert!(
        lightened < 1.5,
        "premise: no lightening of #cc5252 clears the floor (best {lightened:.2}:1)"
    );
    let strong = background_strong_color(seed);
    assert_ne!(strong, iced::Color::BLACK);
    assert_ne!(strong, iced::Color::WHITE);
    assert!(
        strong.r < seed.r,
        "the border is darker than the seed, as step 2 darkens it: {strong:?}"
    );
    assert!(wcag(strong, seed) >= 1.5);
}

/// **B2, step 3: when neither direction clears, the result is the stronger pole.** No real seed reaches step 3 (34,632 sampled
/// ones all clear in step 1 or 2), so the steps are driven with two directions that do nothing: the result must then be black or
/// white, whichever contrasts more with the seed, and at least 4.58:1 against it, for every seed in `border_seeds`.
#[test]
fn a_border_no_shift_can_find_is_the_stronger_pole() {
    let nothing = |c: iced::Color, _: f32| c;
    let mut worst = f64::MAX;
    for (label, seed) in border_seeds() {
        let strong = strong_by(seed, nothing, nothing);
        let (black, white) = (
            wcag(iced::Color::BLACK, seed),
            wcag(iced::Color::WHITE, seed),
        );
        let want = if black >= white {
            iced::Color::BLACK
        } else {
            iced::Color::WHITE
        };
        assert_eq!(strong, want, "{label}: not the stronger pole");
        worst = worst.min(wcag(strong, seed));
    }
    assert!(
        worst >= 4.58,
        "the stronger pole is {worst:.3}:1 at worst; the derivation says at least 4.583"
    );
}

/// **B2, the order of the steps:** step 1's result is kept when it clears (step 2 is not asked), and step 2's is used before the
/// pole when only it clears.
#[test]
fn the_steps_are_tried_in_order() {
    let seed = iced::Color::from_rgb8(0x80, 0x80, 0x80);
    let first = iced::Color::from_rgb8(0x20, 0x20, 0x20);
    let second = iced::Color::from_rgb8(0xe0, 0xe0, 0xe0);
    let nothing = |c: iced::Color, _: f32| c;
    assert_eq!(strong_by(seed, |_, _| first, |_, _| second), first);
    assert_eq!(strong_by(seed, nothing, |_, _| second), second);
}

/// **B2, nothing moves where the floor was met:** a seed whose step-1 search clears the floor, at whatever amount (up to the cap),
/// keeps step 1's color exactly. The search is written out here (amounts 0.15, 0.16, ... added as the code adds them, the cap
/// at 1.0, this test's own 1.5 and its own `wcag`), and the premise is that a good many seeds clear *late*, above 0.9: a cap
/// moved down to 0.9 sends them to step 2 and changes their border.
#[test]
fn a_seed_that_clears_in_step_one_keeps_its_step_one_color_even_late_in_the_search() {
    let (mut cleared, mut late) = (0, 0);
    for (label, seed) in border_seeds() {
        let mut amount = 0.15_f32;
        let found = loop {
            let candidate = shift_away_from(seed, seed, amount);
            if wcag(candidate, seed) >= 1.5 {
                break Some((candidate, amount));
            }
            if amount >= 1.0 {
                break None;
            }
            amount += 0.01;
        };
        if let Some((candidate, amount)) = found {
            cleared += 1;
            late += usize::from(amount > 0.9);
            assert_eq!(
                background_strong_color(seed),
                candidate,
                "{label}: step 1 clears at {amount:.2} and the border is not its color"
            );
        }
    }
    assert!(cleared > 28_000, "only {cleared} seeds clear in step 1");
    assert!(
        late >= 8,
        "premise: seeds that clear above 0.9 ({late}) are what a lowered cap would move"
    );
}

/// **No earlier preset has a tier held back, and soft_dark's three strong tiers are** (RFC-144 step 1): the ceiling is a no-op in
/// the six presets that existed (nothing that passes moves: their derived tiers are exactly the shift), and applies to the
/// three `strong` tiers (`primary`, `success`, `warning`) of `soft_dark`, whose accents are light. `soft_light` is within it.
#[test]
fn no_earlier_preset_has_a_tier_held_back() {
    use iced::theme::palette::{darken, is_dark, lighten};
    let mut held = Vec::new();
    for (name, t) in named_presets() {
        let p = &t.palette;
        let ext = *theme(&t).extended_palette();
        let c = |c: snora_design::Color| to_iced_color(c);
        let sets = [
            (
                "primary",
                c(p.accent),
                c(p.accent_text),
                ext.primary.weak,
                ext.primary.strong,
            ),
            (
                "secondary",
                c(p.surface),
                c(p.text_primary),
                ext.secondary.weak,
                ext.secondary.strong,
            ),
            (
                "success",
                c(p.success),
                c(p.success_text),
                ext.success.weak,
                ext.success.strong,
            ),
            (
                "warning",
                c(p.warning),
                c(p.warning_text),
                ext.warning.weak,
                ext.warning.strong,
            ),
            (
                "danger",
                c(p.danger),
                c(p.danger_text),
                ext.danger.weak,
                ext.danger.strong,
            ),
        ];
        for (set, base, text, weak, strong) in sets {
            for (tier, got, amount) in [("weak", weak, 0.06_f32), ("strong", strong, 0.15)] {
                // The shift, written out (iced's own primitives), away from the text's tone.
                let shifted = if is_dark(text) {
                    lighten(base, amount)
                } else {
                    darken(base, amount)
                };
                if got.color != shifted && shifted != base {
                    held.push(format!("{name}: {set}.{tier}"));
                }
            }
        }
    }
    assert_eq!(
        held,
        [
            "soft_dark: primary.strong",
            "soft_dark: success.strong",
            "soft_dark: warning.strong"
        ],
        "the tiers held at the body text's contrast"
    );
}

/// **P12 (the other half). `theme()` takes `&Tokens` and nothing else** (V1-042): a coercion to the function-pointer type. A second
/// parameter (a preset's name, say) stops this from compiling: the theme is a function of the tokens' values alone, so two `Tokens`
/// that are equal give the same theme, whichever preset they came from.
#[test]
fn p12_theme_takes_tokens_only() {
    let theme_of: fn(&Tokens) -> iced::Theme = theme;
    let a = Tokens::light();
    let b = Tokens::light();
    assert_eq!(theme_of(&a).palette(), theme_of(&b).palette());
}

/// **V2-108. The six fixed background tiers move away from the seed's own tone: lighter than the seed on a dark one, darker on a light
/// one, and more so tier after tier** (`derive_background` keys the direction off the seed itself, "matching
/// `iced::theme::palette::deviate`'s direction", `derive_background`'s own doc). `background_derived_tiers_match_expected_transform` compares each tier
/// with the production `shift_away_from`, so a direction flipped inside that function flips the test's expectation with it; the stated
/// literals cover `background.strong` only. This reads **the direction itself**, not a function: for every preset and for five grey seeds
/// (0.05, 0.3, 0.5, 0.7, 0.95 on each channel, in `Tokens::light()`'s other roles; iced's `is_dark` calls 0.5 dark) it takes the emitted `background` tiers in the order
/// weakest, weaker, weak, neutral, stronger, strongest and asserts each is strictly lighter than the one before it (the first than `base`)
/// when iced calls the seed dark, strictly darker when it does not (luma, `0.2126 r + 0.7152 g + 0.0722 b`). The control inside it: the two
/// directions both occur (the 0.05 seed is dark and the 0.95 one light, and the presets include both), so an always-lighter or an
/// always-darker rule fails one side. **Would not catch** `strong` (`background_strong_*` tests: it is a search, not a fixed amount), or
/// a tier that moves the right way by too little to matter (the amounts are `background_derived_tiers_match_expected_transform`'s).
#[test]
fn background_tiers_move_away_from_the_seeds_own_tone_in_every_preset_and_on_both_sides_of_mid_grey()
 {
    fn luma(c: iced::Color) -> f32 {
        0.2126 * c.r + 0.7152 * c.g + 0.0722 * c.b
    }
    let mut seeds: Vec<(String, Tokens)> = named_presets()
        .into_iter()
        .map(|(n, t)| (n.to_owned(), t))
        .collect();
    for g in [0.05_f32, 0.3, 0.5, 0.7, 0.95] {
        let mut t = Tokens::light();
        t.palette.background = SnColor::rgb(g, g, g);
        seeds.push((format!("grey {g}"), t));
    }
    let (mut dark_seen, mut light_seen) = (0, 0);
    for (name, t) in &seeds {
        let th = theme(t);
        let ext = th.extended_palette();
        let b = &ext.background;
        let seed = to_iced_color(t.palette.background);
        // The seed's own tone, as **iced** calls it (`iced::theme::palette::is_dark`, on the seed: by relative luminance, so a mid-grey of
        // 0.5 per channel is dark): snora's own function is not the oracle.
        let dark = iced::theme::palette::is_dark(seed);
        assert_eq!(
            ext.is_dark, dark,
            "{name}: the premise: the palette is dark exactly when iced says the seed is"
        );
        let tiers = [
            ("weakest", b.weakest.color),
            ("weaker", b.weaker.color),
            ("weak", b.weak.color),
            ("neutral", b.neutral.color),
            ("stronger", b.stronger.color),
            ("strongest", b.strongest.color),
        ];
        let mut previous = ("base", b.base.color);
        for (label, color) in tiers {
            let (was, now) = (luma(previous.1), luma(color));
            let right = if dark { now > was } else { now < was };
            assert!(
                right,
                "{name}: background.{label} (luma {now:.4}) is not {} than background.{} (luma {was:.4}) on a {} seed",
                if dark { "lighter" } else { "darker" },
                previous.0,
                if dark { "dark" } else { "light" },
            );
            previous = (label, color);
        }
        if dark {
            dark_seen += 1;
        } else {
            light_seen += 1;
        }
    }
    assert!(
        dark_seen >= 3 && light_seen >= 3,
        "the control: both directions are read ({dark_seen} dark seeds, {light_seen} light)"
    );
}

// ---------------------------------------------------------------------------
// RFC-155 B4: the theme, held against iced's own functions and against its own sentences.
// ---------------------------------------------------------------------------

/// Every preset, then a grid of seeds (six steps per channel, 216 colors, both ends included) on `Tokens::light()`.
fn presets_and_a_color_grid() -> Vec<(String, Tokens)> {
    let mut cases: Vec<(String, Tokens)> = named_presets()
        .into_iter()
        .map(|(n, t)| (n.to_owned(), t))
        .collect();
    let steps = [0.0_f32, 0.2, 0.4, 0.6, 0.8, 1.0];
    for &r in &steps {
        for &g in &steps {
            for &b in &steps {
                let mut t = Tokens::light();
                t.palette.background = SnColor::rgb(r, g, b);
                cases.push((format!("background rgb({r:.1}, {g:.1}, {b:.1})"), t));
            }
        }
    }
    cases
}

/// **V1-019, V1-027: "the same magnitudes iced's own `Background::new` uses", direction "matching `deviate` exactly"**
/// (`theme.rs` module doc, "Base tiers vs. derived tiers", and `BACKGROUND_FIXED_SHIFT_AMOUNTS`). For every preset and a grid of 216
/// seeds, each of the six fixed tiers (`weakest`, `weaker`, `weak`, `neutral`, `stronger`, `strongest`) is the color of the same tier of
/// `iced::theme::palette::Background::new(seed, text)`: the amounts 0.03, 0.07, 0.10, 0.125, 0.175, 0.20 and the direction are iced's,
/// read from iced, not written here a second time. Where iced's own shift is a no-op (a seed it cannot move), snora is held to the
/// clamp fallback the module documents: a color that differs from the seed. `strong` is not a fixed tier (it is a search); for the
/// presets and the greys, where the search's first step clears the floor, its direction is iced's `strong` direction.
///
/// **What it would not catch:** an amount shared by two tiers that iced also shares (iced has none); `strong`'s size (the goldens of
/// `background_strong_is_the_stated_color_in_every_preset` hold it); a seed for which the search flips direction (saturated reds,
/// documented in `background_strong_color`), where `strong` is deliberately not iced's direction.
#[test]
fn the_six_fixed_background_tiers_are_icds_and_strong_goes_icds_way_where_the_search_does_not_flip()
{
    fn luma(c: iced::Color) -> f32 {
        0.2126 * c.r + 0.7152 * c.g + 0.0722 * c.b
    }
    let (mut compared, mut clamped) = (0_usize, 0_usize);
    for (name, t) in presets_and_a_color_grid() {
        let th = theme(&t);
        let ours = th.extended_palette().background;
        let seed = to_iced_color(t.palette.background);
        let text = to_iced_color(t.palette.text_primary);
        let iced_bg = iced::theme::palette::Background::new(seed, text);
        let tiers = [
            ("weakest", ours.weakest, iced_bg.weakest),
            ("weaker", ours.weaker, iced_bg.weaker),
            ("weak", ours.weak, iced_bg.weak),
            ("neutral", ours.neutral, iced_bg.neutral),
            ("stronger", ours.stronger, iced_bg.stronger),
            ("strongest", ours.strongest, iced_bg.strongest),
        ];
        for (label, ours, theirs) in tiers {
            if theirs.color == seed {
                // iced could not move the seed: snora takes the documented fallback, the other way.
                clamped += 1;
                assert_ne!(
                    ours.color, seed,
                    "{name}: background.{label}: iced's shift is a no-op here and snora's must fall back to the other direction, not collapse onto the seed"
                );
            } else {
                compared += 1;
                assert_eq!(
                    ours.color, theirs.color,
                    "{name}: background.{label} is not iced's Background::new tier (same direction from the seed, same amount)"
                );
            }
        }
        let is_preset_or_grey = !name.starts_with("background rgb")
            || (t.palette.background.r == t.palette.background.g
                && t.palette.background.g == t.palette.background.b);
        if is_preset_or_grey && iced_bg.strong.color != seed {
            let iced_up = luma(iced_bg.strong.color) > luma(seed);
            let our_up = luma(ours.strong.color) > luma(seed);
            assert_eq!(
                our_up,
                iced_up,
                "{name}: background.strong goes {} from the seed and iced's goes {}",
                if our_up { "lighter" } else { "darker" },
                if iced_up { "lighter" } else { "darker" },
            );
        }
    }
    // The control: the comparison ran on many tiers, so a loop that skipped them all cannot pass.
    assert!(compared >= 6 * 200, "only {compared} tiers were compared");
    // `clamped` is reported, not asserted: on this grid iced's shift never fails to move a seed (it is dark -> lighten, light -> darken,
    // and neither is at its own end), which is why the fallback branch is held by `background_derived_tiers_match_expected_transform`'s
    // extremes and not here.
    println!(
        "v1-019: {compared} tiers equal iced's, {clamped} seeds where iced's shift is a no-op"
    );
}

/// **V1-043, V1-044: `is_dark` is "iced's `is_dark` on `palette.background`, like `Extended::generate`"** (`theme.rs` module doc, "`is_dark`"),
/// for any custom tokens, not only the presets. (1) For 1,331 backgrounds (eleven steps per channel) on `Tokens::light()`,
/// `theme(&tokens).extended_palette().is_dark` is `iced::theme::palette::is_dark(background)` (iced's function, the oracle). (2) For five
/// backgrounds across the range, setting every *other* color role the theme reads (`text_primary`, `surface`, `accent`, `success`,
/// `warning`, `danger` and their texts) to pure black and then to pure white changes nothing: the answer is the background's alone.
///
/// **What it would not catch:** a theme that reads `is_dark` from a color that happens to agree with the background on this grid
/// (part 2 sets the others to both extremes, which breaks that for any single other role); the book's sentence that `Theme::palette()`
/// agrees (it reports the same six colors, held by `base_palette_matches_token_roles_exactly`).
#[test]
fn is_dark_is_icds_is_dark_of_the_background_for_custom_tokens_and_of_nothing_else() {
    let steps = [0.0_f32, 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9, 1.0];
    let (mut dark_seen, mut light_seen) = (0_usize, 0_usize);
    for &r in &steps {
        for &g in &steps {
            for &b in &steps {
                let mut tokens = Tokens::light();
                tokens.palette.background = SnColor::rgb(r, g, b);
                let want = iced::theme::palette::is_dark(to_iced_color(tokens.palette.background));
                let got = theme(&tokens).extended_palette().is_dark;
                assert_eq!(
                    got, want,
                    "background rgb({r:.1}, {g:.1}, {b:.1}): theme().extended_palette().is_dark is {got}, iced's is_dark of the background is {want}"
                );
                if want {
                    dark_seen += 1;
                } else {
                    light_seen += 1;
                }
            }
        }
    }
    assert!(
        dark_seen > 100 && light_seen > 100,
        "the control: both answers are read ({dark_seen} dark, {light_seen} light)"
    );

    for background in [
        SnColor::rgb(0.0, 0.0, 0.0),
        SnColor::rgb(0.2, 0.2, 0.2),
        SnColor::rgb(0.5, 0.5, 0.5),
        SnColor::rgb(0.8, 0.8, 0.8),
        SnColor::rgb(1.0, 1.0, 1.0),
    ] {
        let want = iced::theme::palette::is_dark(to_iced_color(background));
        for extreme in [SnColor::rgb(0.0, 0.0, 0.0), SnColor::rgb(1.0, 1.0, 1.0)] {
            let mut tokens = Tokens::light();
            tokens.palette.background = background;
            let p = &mut tokens.palette;
            for role in [
                &mut p.text_primary,
                &mut p.surface,
                &mut p.accent,
                &mut p.accent_text,
                &mut p.success,
                &mut p.success_text,
                &mut p.warning,
                &mut p.warning_text,
                &mut p.danger,
                &mut p.danger_text,
            ] {
                *role = extreme;
            }
            assert_eq!(
                theme(&tokens).extended_palette().is_dark,
                want,
                "background {background:?} with every other role {extreme:?}: is_dark must follow the background alone"
            );
        }
    }
}

/// **V1-006, V1-037: `theme()` "builds every `Pair` as a literal, never `Pair::new`"; a derived tier's text is "fixed" at the token's own.**
/// `Pair::new(color, text)` replaces `text` with one iced finds readable (relative contrast 6.0) whenever the pair is under that bar, so the
/// only way to show it never ran is a theme whose every pair is under it. The tokens here have every text/fill pair under 6.0 (premise,
/// asserted for each *emitted* pair, base and derived: the pair's own `Pair::new` would change its text). Then every emitted `base` color is
/// the token's, bitwise, and every tier's `.text` (base, `weak`, `strong`, and the eight background tiers) is the token's paired text,
/// bitwise. `snora-design`'s presets are all at least 6.3 on the derived pairs, so a `Pair::new` anywhere would change nothing in them: that
/// is why the existing `.text` assertions could not fail.
///
/// **What it would not catch:** a `Pair::new` whose result happens to equal the token's text (the premise rules that out for every pair
/// emitted today); a `Pair::new` on a tier that the theme does not emit today.
#[test]
fn a_theme_of_pairs_under_iceds_bar_keeps_every_text_as_the_token_has_it() {
    fn c(v: f32) -> SnColor {
        SnColor::rgb(v, v, v)
    }
    let mut tokens = Tokens::light();
    {
        let p = &mut tokens.palette;
        p.background = c(0.50);
        p.text_primary = c(0.58);
        p.surface = c(0.46);
        p.accent = SnColor::rgb(0.30, 0.50, 0.70);
        p.accent_text = SnColor::rgb(0.45, 0.65, 0.85);
        p.success = SnColor::rgb(0.30, 0.60, 0.30);
        p.success_text = SnColor::rgb(0.50, 0.80, 0.50);
        p.warning = SnColor::rgb(0.80, 0.60, 0.20);
        p.warning_text = SnColor::rgb(0.95, 0.75, 0.35);
        p.danger = SnColor::rgb(0.70, 0.30, 0.30);
        p.danger_text = SnColor::rgb(0.90, 0.50, 0.50);
    }
    let p = tokens.palette;
    let th = theme(&tokens);
    let ext = th.extended_palette();

    type TierSet<'a> = (&'a str, Vec<(&'a str, Pair)>, SnColor, SnColor);
    let sets: [TierSet<'_>; 6] = [
        (
            "background",
            vec![
                ("base", ext.background.base),
                ("weakest", ext.background.weakest),
                ("weaker", ext.background.weaker),
                ("weak", ext.background.weak),
                ("neutral", ext.background.neutral),
                ("strong", ext.background.strong),
                ("stronger", ext.background.stronger),
                ("strongest", ext.background.strongest),
            ],
            p.background,
            p.text_primary,
        ),
        (
            "primary",
            vec![
                ("base", ext.primary.base),
                ("weak", ext.primary.weak),
                ("strong", ext.primary.strong),
            ],
            p.accent,
            p.accent_text,
        ),
        (
            "secondary",
            vec![
                ("base", ext.secondary.base),
                ("weak", ext.secondary.weak),
                ("strong", ext.secondary.strong),
            ],
            p.surface,
            p.text_primary,
        ),
        (
            "success",
            vec![
                ("base", ext.success.base),
                ("weak", ext.success.weak),
                ("strong", ext.success.strong),
            ],
            p.success,
            p.success_text,
        ),
        (
            "warning",
            vec![
                ("base", ext.warning.base),
                ("weak", ext.warning.weak),
                ("strong", ext.warning.strong),
            ],
            p.warning,
            p.warning_text,
        ),
        (
            "danger",
            vec![
                ("base", ext.danger.base),
                ("weak", ext.danger.weak),
                ("strong", ext.danger.strong),
            ],
            p.danger,
            p.danger_text,
        ),
    ];

    let mut pairs = 0;
    for (set, tiers, base_color, text) in sets {
        let text = to_iced_color(text);
        for (label, pair) in tiers {
            // The premise: iced's own Pair::new would have changed this pair's text, so a theme that used it cannot pass.
            assert_ne!(
                Pair::new(pair.color, text).text,
                text,
                "the premise: {set}.{label} ({:?} on {:?}) must be under iced's readable bar, or it cannot show Pair::new",
                text,
                pair.color
            );
            assert_eq!(
                pair.text, text,
                "{set}.{label}.text is not the token's paired text, bitwise (Pair::new may have run)"
            );
            if label == "base" {
                assert_eq!(
                    pair.color,
                    to_iced_color(base_color),
                    "{set}.base.color is not the token's, bitwise"
                );
            }
            pairs += 1;
        }
    }
    assert_eq!(pairs, 8 + 5 * 3, "every emitted pair was read");
}

/// The words that would make `theme()` per-preset: a preset's constructor, a preset's name, a hex color. (A color *literal* is a
/// `rgb(`/`rgba(` constructor whose first argument is a number: `Color::rgba(color.r, ..)` in `to_sn_color` converts a color and is not
/// one; `Color::BLACK` and `Color::WHITE` are named poles, not a tuned value.)
const PER_PRESET_MARKS: [&str; 6] = [
    "Tokens::",
    "high_contrast",
    "soft_light",
    "soft_dark",
    "_aaa",
    "0x",
];

/// `source` without its comments: a line's text from the first `//` on is dropped (nothing in `theme.rs` has `//` inside a string).
fn code_without_comments(source: &str) -> String {
    source
        .lines()
        .map(|l| l.split("//").next().unwrap_or(""))
        .collect::<Vec<_>>()
        .join("\n")
}

fn has_color_literal(code: &str) -> bool {
    ["rgb(", "rgba("].iter().any(|ctor| {
        code.match_indices(ctor).any(|(i, _)| {
            code[i + ctor.len()..]
                .trim_start()
                .starts_with(|c: char| c.is_ascii_digit())
        })
    })
}

fn per_preset_marks_in(code: &str) -> Vec<&'static str> {
    let mut found: Vec<&'static str> = PER_PRESET_MARKS
        .into_iter()
        .filter(|m| code.contains(m))
        .collect();
    if has_color_literal(code) {
        found.push("a color literal");
    }
    found
}

/// **V1-018: "text-relative direction removed failures without per-preset tuning"** (`theme.rs` module doc). Two reads. (1) The theme is a
/// function of the palette: for every preset, the same palette with its spacing, radius and type scales moved far from any preset's
/// gives the same `Extended` and the same six-color `palette()`. `Tokens` has no
/// preset identity (`preset_name`'s own doc), so a branch per preset could only key off a palette value. (2) The code of `theme.rs` (comments
/// removed) names no preset constructor or preset, holds no hex color and no color literal: none of `PER_PRESET_MARKS`, and no `rgb(`/`rgba(` with a number first. The control: the raw source
/// does mention them (in its documentation), so the comment stripping is what the second read depends on, and the mark scan finds each
/// mark in a text that has it.
///
/// **What it would not catch:** a branch keyed off a palette value written as something other than a literal (a constant in another module,
/// a computed threshold); that is a method, and the sentence is about presets.
#[test]
fn the_theme_is_a_function_of_the_palette_alone_and_its_code_names_no_preset() {
    // (1) palette alone. The presets share one spacing, radius and type scale, so swapping between them would change nothing and
    // prove nothing: every non-palette group is moved instead, far from any preset's value (the premise asserts each moved).
    let presets = named_presets();
    for (name, t) in presets.iter() {
        let mut moved = t.clone();
        moved.spacing.xs += 9.0;
        moved.spacing.md *= 3.0;
        moved.spacing.xxl *= 2.0;
        moved.radius.sm += 11.0;
        moved.radius.md *= 3.0;
        moved.radius.pill = 3.0;
        moved.typography.body.size *= 2.0;
        moved.typography.label.size *= 2.0;
        moved.typography.title.size *= 2.0;
        assert_ne!(
            moved.spacing, t.spacing,
            "{name}: the premise: spacing moved"
        );
        assert_ne!(moved.radius, t.radius, "{name}: the premise: radius moved");
        assert_ne!(
            moved.typography, t.typography,
            "{name}: the premise: typography moved"
        );
        assert_eq!(
            moved.palette, t.palette,
            "{name}: the premise: the palette did not"
        );
        let (a, b) = (theme(t), theme(&moved));
        assert_eq!(
            a.extended_palette(),
            b.extended_palette(),
            "{name}: the Extended palette changed when spacing, radius and typography moved"
        );
        assert_eq!(
            a.palette(),
            b.palette(),
            "{name}: the base palette changed when spacing, radius and typography moved"
        );
    }
    // (2) the code names no preset and holds no color literal.
    let source = include_str!("../theme.rs");
    let raw = per_preset_marks_in(source);
    assert!(
        raw.contains(&"high_contrast") && raw.contains(&"Tokens::"),
        "the control: the raw source mentions presets in its documentation ({raw:?}), so stripping comments is what this read depends on"
    );
    let planted = "let t = Tokens::dark(); let a = Color::from_rgb(0.1, 0.2, 0.3); if x == 0xff0000 {} // high_contrast";
    assert!(
        !has_color_literal("Color::rgba(color.r, color.g, color.b, color.a)"),
        "the control: a conversion that passes a color's channels on is not a literal"
    );
    assert_eq!(
        per_preset_marks_in(&code_without_comments(planted)),
        vec!["Tokens::", "0x", "a color literal"],
        "the control: the scan sees a constructor, a hex color and a color literal in code, and not the `high_contrast` in a comment"
    );
    let found = per_preset_marks_in(&code_without_comments(source));
    assert!(
        found.is_empty(),
        "theme.rs's code names a preset or holds a color literal: {found:?}; the derivation must be the same function for every palette"
    );
}

/// **V1-035: seven roles are "not represented in the emitted theme at all"** (`theme.rs` module doc: `surface_raised`, `text_secondary`,
/// `text_muted`, `border`, `info`, `info_text`, `focus`; applications read them from `tokens.palette`). For every preset, each of the
/// seven set to a different color leaves `extended_palette()` and `palette()` exactly as they were. The control: the same change to a role the theme
/// *does* read (`accent`) changes the theme, so the comparison can see a change. And the sentence's own fact: in `high_contrast_light`,
/// `border` is bitwise `text_primary` (both pure black), which is why it could not be a background tier.
///
/// **What it would not catch:** a role that is read only in some state the theme function does not have (the theme is built once, from the
/// tokens alone); an eighth role added to `Palette` and read by the theme (the control would not know to try it: `Palette` has no field list
/// to iterate, so a new role needs a line here).
#[test]
fn the_seven_unrepresented_roles_do_not_change_the_theme() {
    let different = SnColor::rgb(0.123, 0.456, 0.789);
    for (name, t) in named_presets() {
        let base = theme(&t);
        let (ext, pal) = (*base.extended_palette(), base.palette());
        type RoleSlot = fn(&mut snora_design::Palette) -> &mut SnColor;
        let roles: [(&str, RoleSlot); 7] = [
            ("surface_raised", |p| &mut p.surface_raised),
            ("text_secondary", |p| &mut p.text_secondary),
            ("text_muted", |p| &mut p.text_muted),
            ("border", |p| &mut p.border),
            ("info", |p| &mut p.info),
            ("info_text", |p| &mut p.info_text),
            ("focus", |p| &mut p.focus),
        ];
        for (role, pick) in roles {
            let mut changed = t.clone();
            let slot = pick(&mut changed.palette);
            assert_ne!(
                *slot, different,
                "{name}: the premise: {role} is not already the replacement color"
            );
            *slot = different;
            let th = theme(&changed);
            assert_eq!(
                *th.extended_palette(),
                ext,
                "{name}: changing {role} changed the Extended palette: it is not an unrepresented role"
            );
            assert_eq!(
                th.palette(),
                pal,
                "{name}: changing {role} changed the base palette"
            );
        }
        // The control: a role the theme reads does change it.
        let mut read = t.clone();
        read.palette.accent = different;
        assert_ne!(
            *theme(&read).extended_palette(),
            ext,
            "{name}: the control: changing `accent` must change the theme, or this comparison cannot see a change"
        );
    }
    let hc = Tokens::high_contrast_light().palette;
    let bits = |c: SnColor| [c.r.to_bits(), c.g.to_bits(), c.b.to_bits(), c.a.to_bits()];
    assert_eq!(
        bits(hc.border),
        bits(hc.text_primary),
        "high_contrast_light: `border` is bitwise `text_primary`, as theme.rs says"
    );
}
