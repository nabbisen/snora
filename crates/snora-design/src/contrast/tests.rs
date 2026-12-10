use super::*;

#[test]
fn black_on_white_is_max_ratio() {
    let r = contrast_ratio(Color::rgb(0.0, 0.0, 0.0), Color::rgb(1.0, 1.0, 1.0));
    assert!((r - 21.0).abs() < 0.01, "got {r}");
}

#[test]
fn ratio_is_symmetric() {
    let a = Color::rgb(0.1, 0.3, 0.85);
    let b = Color::rgb(1.0, 1.0, 1.0);
    assert!((contrast_ratio(a, b) - contrast_ratio(b, a)).abs() < 1e-6);
}

#[test]
fn identical_colors_have_ratio_one() {
    let c = Color::rgb(0.4, 0.4, 0.4);
    assert!((contrast_ratio(c, c) - 1.0).abs() < 1e-6);
}

#[test]
fn composite_of_opaque_is_unchanged() {
    let fg = Color::rgb(0.2, 0.4, 0.6);
    assert_eq!(composite_over(fg, Color::rgb(1.0, 1.0, 1.0)), fg);
}

#[test]
fn composite_half_alpha_is_midpoint() {
    let out = composite_over(Color::rgba(0.0, 0.0, 0.0, 0.5), Color::rgb(1.0, 1.0, 1.0));
    assert!((out.r - 0.5).abs() < 1e-6 && out.is_opaque());
}

/// **Known ratios that are not black on white (0.63 audit, V1-073).** Black on white is 21 whatever the
/// luminance coefficients are, so a swapped `0.2126 / 0.7152 / 0.0722` (or a wrong gamma) passed the
/// whole palette suite. The pure primaries pin each coefficient on its own: against black the ratio is
/// `(L + 0.05) / 0.05`, and `L` of a pure primary is its coefficient. A mid-grey pins the transfer
/// curve (sRGB 0.5 linearises to 0.21404).
#[test]
fn the_luminance_coefficients_and_the_curve_are_pinned_by_known_ratios() {
    let black = Color::rgb(0.0, 0.0, 0.0);
    for (name, c, l) in [
        ("red", Color::rgb(1.0, 0.0, 0.0), 0.2126),
        ("green", Color::rgb(0.0, 1.0, 0.0), 0.7152),
        ("blue", Color::rgb(0.0, 0.0, 1.0), 0.0722),
    ] {
        let want = (l + 0.05) / 0.05;
        let got = contrast_ratio(c, black);
        assert!(
            (got - want).abs() < 0.001,
            "{name} on black: {got}, expected {want}"
        );
    }
    let grey = Color::rgb(0.5, 0.5, 0.5);
    let on_black = contrast_ratio(grey, black);
    let on_white = contrast_ratio(grey, Color::rgb(1.0, 1.0, 1.0));
    assert!(
        (on_black - 5.2808).abs() < 0.001,
        "mid-grey on black: {on_black}"
    );
    assert!(
        (on_white - 3.9773).abs() < 0.001,
        "mid-grey on white: {on_white}"
    );
}

// ---- 0.68 tranche 1 (the 0.63 audit's V1-073, V1-075, V1-076, V1-077): the transfer curve's toe, alpha, and the blend ----------------

/// **C1. The transfer curve has a linear toe, and a knee at 0.04045** (V1-073). The test above pins the curve at 0.5, where only the
/// power segment is in play. Here a grey against black, whose ratio is `(L + 0.05) / 0.05` with `L` the linearised channel, at
/// values written out (computed with double precision, outside the crate): two in the toe (`c / 12.92`), the knee itself, and
/// three above it, one of them only 0.004 over, where moving the threshold to 0.05 puts a power-curve value on the toe's formula
/// (a 0.001 difference in the ratio, which 2e-4 sees).
#[test]
fn the_curve_has_a_linear_toe_and_its_knee_at_0_04045() {
    let black = Color::rgb(0.0, 0.0, 0.0);
    // (the grey's channel value, the ratio against black, by the sRGB transfer function in double precision)
    #[rustfmt::skip]
    let want: [(f32, f32); 8] = [
        (0.0,     1.000000),
        (0.01,    1.01548),
        (0.02,    1.03096),
        (0.04045, 1.062616),
        (0.045,   1.07002),
        (0.049,   1.076931),
        (0.1,     1.200457),
        (1.0,    21.000000),
    ];
    for (c, ratio) in want {
        let got = contrast_ratio(Color::rgb(c, c, c), black);
        assert!(
            (got - ratio).abs() < 2e-4,
            "a grey of {c}: {got:.6} against black, hand-computed {ratio:.6}"
        );
    }
}

/// **C2. Alpha plays no part in luminance or in the ratio** (V1-075, V1-076): the function is for opaque colours, and a caller that
/// forgot to composite first would otherwise get a different answer for a translucent twin. `relative_luminance` of a colour at
/// alpha 0, 0.3 and 1 equals its opaque twin's, and over a grid of colours every ratio is symmetric and within 1 to 21.
#[test]
fn alpha_is_ignored_and_every_ratio_is_between_1_and_21() {
    let twin = Color::rgb(0.2, 0.55, 0.9);
    let want = relative_luminance(twin);
    for a in [0.0_f32, 0.3, 1.0] {
        let got = relative_luminance(Color::rgba(0.2, 0.55, 0.9, a));
        assert_eq!(
            got, want,
            "relative_luminance at alpha {a} differs from its opaque twin's"
        );
        assert_eq!(
            contrast_ratio(Color::rgba(0.2, 0.55, 0.9, a), Color::rgb(1.0, 1.0, 1.0)),
            contrast_ratio(twin, Color::rgb(1.0, 1.0, 1.0)),
            "contrast_ratio at alpha {a} differs from its opaque twin's"
        );
    }
    let grid: Vec<Color> = [0.0_f32, 0.2, 0.5, 0.8, 1.0]
        .into_iter()
        .flat_map(|r| {
            [0.0_f32, 0.35, 1.0].into_iter().flat_map(move |g| {
                [0.0_f32, 0.6, 1.0]
                    .into_iter()
                    .map(move |b| Color::rgb(r, g, b))
            })
        })
        .collect();
    assert_eq!(grid.len(), 45);
    for a in &grid {
        for b in &grid {
            let r = contrast_ratio(*a, *b);
            assert!((1.0..=21.0 + 1e-3).contains(&r), "{a:?} against {b:?}: {r}");
            assert!(
                (r - contrast_ratio(*b, *a)).abs() < 1e-6,
                "{a:?} and {b:?} are not symmetric"
            );
        }
    }
}

/// **C3. `composite_over` blends every channel** (V1-077): a translucent colour that is not grey over a background that is not grey,
/// each channel against `fg * a + bg * (1 - a)` written out, an opaque result, alpha 0 giving the background and alpha 1 the
/// foreground. The two tests above use a grey foreground over white and an opaque one, so a blend of the red channel alone passed.
#[test]
fn composite_over_blends_all_three_channels_and_returns_an_opaque_colour() {
    let (fg, bg) = (Color::rgba(0.8, 0.2, 0.4, 0.3), Color::rgb(0.1, 0.5, 0.9));
    let out = composite_over(fg, bg);
    let want = [
        0.8 * 0.3 + 0.1 * 0.7,
        0.2 * 0.3 + 0.5 * 0.7,
        0.4 * 0.3 + 0.9 * 0.7,
    ];
    for (name, got, want) in [
        ("r", out.r, want[0]),
        ("g", out.g, want[1]),
        ("b", out.b, want[2]),
    ] {
        assert!((got - want).abs() < 1e-6, "{name}: {got}, expected {want}");
    }
    assert!(
        out.is_opaque(),
        "the result of a composite is opaque, got alpha {}",
        out.a
    );
    assert_eq!(
        composite_over(Color::rgba(0.8, 0.2, 0.4, 0.0), bg),
        bg,
        "alpha 0 is the background"
    );
    assert_eq!(
        composite_over(Color::rgba(0.8, 0.2, 0.4, 1.0), bg),
        Color::rgb(0.8, 0.2, 0.4),
        "alpha 1 is the foreground"
    );
}

/// **P14. `composite_over` panics in a debug build when the background is not opaque** (V1-078, audit D's T-2): its "# Panics (debug
/// only)" section, held. Compositing over a translucent background needs the layer beneath it, which the function does not have, so
/// it refuses rather than return a colour that looks right and is not. The message is the one the section's reader will see.
///
/// **What it would not catch:** a release build, where the assertion is compiled out (the doc says "debug only"); this test runs
/// only with debug assertions on, which `cargo test` has by default.
#[cfg(debug_assertions)]
#[test]
#[should_panic(expected = "bg must be opaque")]
fn p14_composite_over_a_translucent_background_panics_in_debug() {
    let _ = composite_over(
        Color::rgba(0.2, 0.4, 0.6, 0.5),
        Color::rgba(1.0, 1.0, 1.0, 0.5),
    );
}

/// **P14 (the other half): a translucent foreground over an opaque background does not panic**, and gives an opaque colour, so the
/// assertion above is about the background only.
#[test]
fn p14_a_translucent_foreground_over_an_opaque_background_does_not_panic() {
    let out = composite_over(Color::rgba(0.2, 0.4, 0.6, 0.5), Color::rgb(1.0, 1.0, 1.0));
    assert!(out.is_opaque());
}
