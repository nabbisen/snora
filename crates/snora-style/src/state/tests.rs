//! The rule for a hovered or pressed control's colors (RFC-129), at the function level, with
//! numbers computed independently of `shifted` (a plain re-statement of WCAG and CIE Lab here, so
//! a mistake in one is not hidden by the same mistake in the other).

use super::*;
use snora_design::{Color as DC, TextContrast, Tokens, contrast::contrast_ratio};

fn ic(c: DC) -> Color {
    Color::from_rgba(c.r, c.g, c.b, c.a)
}

fn opaque(c: Color) -> DC {
    DC::rgb(c.r, c.g, c.b)
}

/// The test's own ΔE76, written out again rather than reaching for the module's.
fn de76(a: Color, b: Color) -> f32 {
    fn lab(c: Color) -> [f64; 3] {
        let lin = |v: f32| {
            let v = f64::from(v);
            if v <= 0.04045 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        };
        let (r, g, b) = (lin(c.r), lin(c.g), lin(c.b));
        let (x, y, z) = (
            (0.4124564 * r + 0.3575761 * g + 0.1804375 * b) / 0.95047,
            0.2126729 * r + 0.7151522 * g + 0.0721750 * b,
            (0.0193339 * r + 0.1191920 * g + 0.9503041 * b) / 1.08883,
        );
        let f = |t: f64| {
            if t > 216.0 / 24389.0 {
                t.cbrt()
            } else {
                (24389.0 / 27.0 * t + 16.0) / 116.0
            }
        };
        let (fx, fy, fz) = (f(x), f(y), f(z));
        [116.0 * fy - 16.0, 500.0 * (fx - fy), 200.0 * (fy - fz)]
    }
    let (p, q) = (lab(a), lab(b));
    ((p[0] - q[0]).powi(2) + (p[1] - q[1]).powi(2) + (p[2] - q[2]).powi(2)).sqrt() as f32
}

#[test]
fn shade_adds_to_every_channel_and_clamps_both_ways() {
    // What the chips' private `darken` test used to say: a shift never leaves 0..=1.
    let black = shade(Color::BLACK, -1.0);
    assert_eq!((black.r, black.g, black.b), (0.0, 0.0, 0.0));
    let white = shade(Color::WHITE, 1.0);
    assert_eq!((white.r, white.g, white.b), (1.0, 1.0, 1.0));
    let c = shade(Color::from_rgba(0.2, 0.5, 0.9, 0.3), 0.1);
    assert!((c.r - 0.3).abs() < 1e-6 && (c.g - 0.6).abs() < 1e-6 && (c.b - 1.0).abs() < 1e-6);
    assert_eq!(c.a, 0.3, "the alpha is not shifted");
}

#[test]
fn the_candidates_are_today_the_opposite_then_larger_steps_today_s_direction_first() {
    let c: Vec<f32> = candidates(0.06).collect();
    assert_eq!(&c[..6], &[0.06, -0.06, 0.08, -0.08, 0.10, -0.10]);
    assert_eq!(c.len(), 2 + 2 * 22, "up to 0.50, 0.08 and on");
    let last = c[c.len() - 2];
    assert!(
        (last - 0.50).abs() < 1e-5,
        "the largest is 0.50, got {last}"
    );
    let c: Vec<f32> = candidates(-0.06).collect();
    assert_eq!(&c[..6], &[-0.06, 0.06, -0.08, 0.08, -0.10, 0.10]);
    let c: Vec<f32> = candidates(0.0).collect();
    assert_eq!(
        &c[..5],
        &[0.0, 0.02, -0.02, 0.04, -0.04],
        "no state shift today: 0 first, once"
    );
    assert!(c.iter().all(|a| a.abs() <= 0.5 + 1e-5), "bounded");
}

fn primary_rest(t: &Tokens) -> Pair {
    Pair {
        label: ic(t.palette.accent_text),
        fill: ic(t.palette.accent),
    }
}

#[test]
fn a_shift_that_already_holds_the_rule_is_kept() {
    // Light, primary hovered: lighter, today, and it clears 4.5 with room.
    let t = Tokens::light();
    let rest = primary_rest(&t);
    let got = shifted(&t.palette, Knob::Fill, 0.06, rest, rest);
    assert_eq!(got.fill, shade(rest.fill, 0.06));
    assert_eq!(got.label, rest.label);
}

#[test]
fn a_shift_that_would_fall_under_the_level_takes_another() {
    // light_aaa, primary hovered: today's lightening takes white text to 6.23:1; AAA is 7.
    let t = Tokens::light_aaa();
    let rest = primary_rest(&t);
    let today = shade(rest.fill, 0.06);
    assert!(
        contrast_ratio(opaque(rest.label), opaque(today)) < 7.0,
        "premise: today's shift is under 7"
    );
    let got = shifted(&t.palette, Knob::Fill, 0.06, rest, rest);
    assert_ne!(got.fill, today);
    assert!(contrast_ratio(opaque(got.label), opaque(got.fill)) >= 7.0);
    assert!(
        de76(rest.fill, got.fill) >= 3.0,
        "and still reads as a change"
    );
}

#[test]
fn the_level_is_the_palettes_not_the_functions() {
    // The same colors, held to 7 and to 4.5, take different shifts: the token is read.
    let mut t = Tokens::light_aaa();
    let rest = primary_rest(&t);
    let aaa = shifted(&t.palette, Knob::Fill, 0.06, rest, rest);
    t.palette.text_contrast = TextContrast::Aa;
    let aa = shifted(&t.palette, Knob::Fill, 0.06, rest, rest);
    assert_ne!(aaa.fill, aa.fill);
    assert_eq!(
        aa.fill,
        shade(rest.fill, 0.06),
        "6.23 clears 4.5, so today's shift is kept"
    );
}

/// A palette no candidate can satisfy: a mid-grey label on a mid-grey fill. The best any fill
/// can do against grey 0.5 is black, 5.28:1, under AAA's 7.
fn impossible() -> (Tokens, Pair) {
    let mut t = Tokens::light();
    let grey = snora_design::Color::rgb(0.5, 0.5, 0.5);
    t.palette.accent = grey;
    t.palette.accent_text = grey;
    t.palette.text_contrast = TextContrast::Aaa;
    let rest = primary_rest(&t);
    (t, rest)
}

#[test]
fn when_no_candidate_holds_the_level_the_state_takes_the_best_visible_one_and_does_not_panic() {
    let (t, rest) = impossible();
    for today in [0.06, -0.06, 0.0] {
        let got = shifted(&t.palette, Knob::Fill, today, rest, rest);
        assert_ne!(
            got.fill, rest.fill,
            "never the resting color (today {today})"
        );
        assert!(
            de76(rest.fill, got.fill) >= 3.0,
            "still visibly different (today {today})"
        );
        let best = contrast_ratio(opaque(got.label), opaque(got.fill));
        assert!(best < 7.0, "premise: no candidate reaches 7, got {best:.2}");
        // The highest contrast among the visible candidates: no other visible fill is better.
        for k in -25..=25 {
            let other = shade(rest.fill, k as f32 * 0.02);
            if de76(rest.fill, other) >= 3.0 {
                assert!(
                    contrast_ratio(opaque(rest.label), opaque(other)) <= best + 1e-4,
                    "a visible shift of {} reaches more than the one taken ({best:.3})",
                    k as f32 * 0.02
                );
            }
        }
    }
}

#[test]
fn the_search_is_deterministic() {
    let (t, rest) = impossible();
    let a = shifted(&t.palette, Knob::Fill, 0.06, rest, rest);
    let b = shifted(&t.palette, Knob::Fill, 0.06, rest, rest);
    assert_eq!(a, b);
}

#[test]
fn a_state_with_no_visible_candidate_still_moves() {
    // A fill that clamps: white, with every candidate that lightens it a no-op and every one that
    // darkens it a change. Even so the result differs from rest.
    let mut t = Tokens::light();
    let white = snora_design::Color::rgb(1.0, 1.0, 1.0);
    t.palette.accent = white;
    t.palette.accent_text = white;
    let rest = primary_rest(&t);
    let got = shifted(&t.palette, Knob::Fill, 0.06, rest, rest);
    assert_ne!(got.fill, rest.fill);
}

#[test]
fn the_label_knob_is_held_on_the_worst_of_the_three_surfaces() {
    // dark, ghost pressed: accent at 14% behind the label, darker label today. The tint sits over
    // `surface_raised` lightest, and the rule is the lowest of the three.
    let t = Tokens::dark();
    let accent = ic(t.palette.accent);
    let rest = Pair {
        label: accent,
        fill: Color::TRANSPARENT,
    };
    let state = Pair {
        label: accent,
        fill: Color { a: 0.14, ..accent },
    };
    let got = shifted(&t.palette, Knob::Label, -0.06, rest, state);
    for surface in [
        t.palette.background,
        t.palette.surface,
        t.palette.surface_raised,
    ] {
        let s = surface;
        let fill = Color {
            r: 0.14 * accent.r + 0.86 * s.r,
            g: 0.14 * accent.g + 0.86 * s.g,
            b: 0.14 * accent.b + 0.86 * s.b,
            a: 1.0,
        };
        let r = contrast_ratio(opaque(got.label), opaque(fill));
        assert!(r >= 4.5, "label on {fill:?}: {r:.2}");
    }
    assert_eq!(
        got.fill, state.fill,
        "the label is the knob, the fill is as given"
    );
}

// ---------------------------------------------------------------------
// The four button styles, every preset, every state, every neutral surface
// ---------------------------------------------------------------------

use iced::widget::button::{self, Status};

/// This suite's own level for each preset, from the book's table; the token is never read to
/// choose the floor here (RFC-129 Q-4, point 2). A new preset has to be added by hand, and the
/// sweep says so.
fn level_of(preset: &str) -> f32 {
    match preset {
        "light" | "dark" | "soft_light" | "soft_dark" => 4.5,
        "light_aaa" | "dark_aaa" | "high_contrast_light" | "high_contrast_dark" => 7.0,
        other => panic!("`{other}` is a new preset: say its text level in `level_of`"),
    }
}

type StyleFn = fn(&Tokens, Status) -> button::Style;
/// Every variant whose hovered and pressed look this rule shapes: the four buttons and, since
/// RFC-129 Q-5 moved them here, both chips. The chips are in every sweep below that reads this
/// table, so the exact level, the exact ΔE and Q-2 each have one table.
const BUTTONS: [(&str, StyleFn); 6] = [
    ("primary", crate::button::primary),
    ("secondary", crate::button::secondary),
    ("ghost", crate::button::ghost),
    ("danger", crate::button::danger),
    ("chip selected", crate::chip::selected),
    ("chip unselected", crate::chip::unselected),
];

fn drawn(style: &button::Style, surface: Color) -> (Color, Color) {
    let fill = match style.background {
        Some(iced::Background::Color(c)) => over(c, surface),
        _ => surface,
    };
    (style.text_color, fill)
}

fn surfaces_of(t: &Tokens) -> [Color; 3] {
    [
        t.palette.background,
        t.palette.surface,
        t.palette.surface_raised,
    ]
    .map(ic)
}

/// **R-1 and R-2, at the function level and exactly (no rounding)**: a hovered or pressed label
/// is at its preset's level on every neutral surface. Fails on the fixed shifts the styles had
/// before RFC-129 (17 groups).
#[test]
fn a_hovered_or_pressed_button_label_holds_its_presets_level_on_every_surface() {
    let mut failures = Vec::new();
    for (preset, t) in Tokens::presets() {
        let floor = level_of(preset);
        for (name, style) in BUTTONS {
            for status in [Status::Hovered, Status::Pressed] {
                for surface in surfaces_of(&t) {
                    let (label, fill) = drawn(&style(&t, status), surface);
                    let r = contrast_ratio(opaque(label), opaque(fill));
                    if r < floor {
                        failures.push(format!(
                            "{preset} {name} {status:?} on {surface:?}: {r:.2}, level {floor}"
                        ));
                    }
                }
            }
        }
    }
    assert!(
        failures.is_empty(),
        "{} cells:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

/// **Q-3: a state still reads as a state.** Each hovered and pressed look differs from rest by a
/// ΔE76 of at least 3, in its fill or its label, on every neutral surface. (Computed here, not by
/// `shifted`.)
#[test]
fn a_hovered_or_pressed_button_differs_from_rest_by_a_visible_step() {
    let mut failures = Vec::new();
    for (preset, t) in Tokens::presets() {
        for (name, style) in BUTTONS {
            for status in [Status::Hovered, Status::Pressed] {
                for surface in surfaces_of(&t) {
                    let (rl, rf) = drawn(&style(&t, Status::Active), surface);
                    let (sl, sf) = drawn(&style(&t, status), surface);
                    let step = de76(rf, sf).max(de76(rl, sl));
                    if step < 3.0 {
                        failures.push(format!("{preset} {name} {status:?}: ΔE {step:.2}"));
                    }
                }
            }
        }
    }
    assert!(
        failures.is_empty(),
        "{} cells:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

/// `secondary` draws its border in the label's color, so the rule moves the border too. A border
/// is non-text: 3:1 against each neutral surface, in every state.
#[test]
fn secondarys_border_stays_at_three_to_one_in_every_state() {
    let mut failures = Vec::new();
    for (preset, t) in Tokens::presets() {
        for status in [Status::Active, Status::Hovered, Status::Pressed] {
            let style = crate::button::secondary(&t, status);
            assert_eq!(
                style.border.color, style.text_color,
                "{preset} {status:?}: the border is drawn in the label's color"
            );
            for surface in surfaces_of(&t) {
                let r = contrast_ratio(opaque(style.border.color), opaque(surface));
                if r < 3.0 {
                    failures.push(format!("{preset} {status:?} on {surface:?}: {r:.2}"));
                }
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// **Q-2: nothing that passes today is moved.** The shifts the styles made before RFC-129, kept as
/// a table here, are the answer wherever they held the rule. The cells that did not hold it are
/// the ones in the migration list (RFC-129 Unit 1): 17 groups.
#[test]
fn a_state_that_held_the_rule_before_rfc_129_has_its_old_colors() {
    // (variant, state, label shift, fill shift): what each style did before.
    let old = |name: &str, status: Status, t: &Tokens| -> (Color, Color) {
        let accent = ic(t.palette.accent);
        let tint = |a: f32| Color { a, ..accent };
        match (name, status) {
            ("primary", Status::Hovered) => (ic(t.palette.accent_text), shade(accent, 0.06)),
            ("primary", Status::Pressed) => (ic(t.palette.accent_text), shade(accent, -0.06)),
            ("danger", Status::Hovered) => {
                (ic(t.palette.danger_text), shade(ic(t.palette.danger), 0.06))
            }
            ("danger", Status::Pressed) => (
                ic(t.palette.danger_text),
                shade(ic(t.palette.danger), -0.06),
            ),
            ("secondary", Status::Hovered) => (shade(accent, 0.06), tint(0.08)),
            ("secondary", Status::Pressed) => (shade(accent, -0.06), tint(0.14)),
            ("ghost", Status::Hovered) => (accent, tint(0.08)),
            ("ghost", Status::Pressed) => (shade(accent, -0.06), tint(0.14)),
            ("chip selected", Status::Hovered) => (ic(t.palette.accent_text), shade(accent, -0.06)),
            ("chip selected", Status::Pressed) => (ic(t.palette.accent_text), shade(accent, -0.12)),
            ("chip unselected", Status::Hovered) => (
                ic(t.palette.text_secondary),
                shade(ic(t.palette.surface), -0.04),
            ),
            ("chip unselected", Status::Pressed) => (
                ic(t.palette.text_secondary),
                shade(ic(t.palette.surface), -0.08),
            ),
            _ => unreachable!(),
        }
    };
    let (mut kept, mut moved_that_held) = (0, Vec::new());
    for (preset, t) in Tokens::presets() {
        let floor = level_of(preset);
        for (name, style) in BUTTONS {
            for status in [Status::Hovered, Status::Pressed] {
                let (old_label, old_fill) = old(name, status, &t);
                // "Held the rule" is both halves of it: the level, and a visible step from rest
                // (the unselected chip on `high_contrast_dark` held the level and drew exactly
                // like rest, which is a defect and so in the migration list).
                let held = surfaces_of(&t).into_iter().all(|s| {
                    let f = over(old_fill, s);
                    let (rest_label, rest_fill) = drawn(&style(&t, Status::Active), s);
                    contrast_ratio(opaque(old_label), opaque(f)) >= floor
                        && de76(rest_fill, f).max(de76(rest_label, old_label)) >= 3.0
                });
                let now = style(&t, status);
                let same = now.text_color == old_label
                    && match now.background {
                        Some(iced::Background::Color(c)) => c == old_fill,
                        _ => false,
                    };
                if held {
                    kept += 1;
                    if !same {
                        moved_that_held.push(format!("{preset} {name} {status:?}"));
                    }
                }
            }
        }
    }
    assert!(kept > 0, "premise: some groups held the rule before");
    assert!(
        moved_that_held.is_empty(),
        "groups that held the rule before RFC-129 were moved:\n{}",
        moved_that_held.join("\n")
    );
}

/// **The level travels with the palette** (RFC-129 Q-4, point 1), end to end: Light's tokens with
/// `light_aaa`'s palette swapped in are held to 7 by the styles, not to Light's 4.5. (This suite
/// states 7 itself; it does not read the token to choose it.)
#[test]
fn a_palette_swapped_from_light_aaa_is_held_to_seven_by_the_styles() {
    let mut t = Tokens::light();
    t.palette = Tokens::light_aaa().palette;
    let mut checked = 0;
    for (name, style) in BUTTONS {
        for status in [Status::Hovered, Status::Pressed] {
            for surface in surfaces_of(&t) {
                let (label, fill) = drawn(&style(&t, status), surface);
                let r = contrast_ratio(opaque(label), opaque(fill));
                checked += 1;
                assert!(r >= 7.0, "{name} {status:?} on {surface:?}: {r:.2} < 7");
            }
        }
    }
    assert_eq!(checked, 36);
}

/// **An accent swapped on `light_aaa` is held to 7:1, hovered and pressed** (the 0.63 audit's V1-120; 0.68 tranche 1). The
/// test above swaps a whole palette; an application more often swaps one pair. Here `light_aaa` keeps its level (7) and takes
/// an `accent` of `#2a49b8` under a white `accent_text`: 7.65:1 at rest, so there is room at rest, and **a plain lightening
/// of 0.06 (hovered's step before the rule) lands under 7**, which is what makes the rule do work. The hovered and pressed
/// `primary` label must hold 7 on each of the three neutral surfaces, and the shifted fill must differ from rest by a visible
/// step (ΔE76 of at least 3, the book's figure). A state that read `Aa` (4.5) instead of the palette's level would keep the
/// naive shift and fail the 7.
#[test]
fn an_accent_swapped_on_light_aaa_is_held_to_seven_hovered_and_pressed() {
    let mut t = Tokens::light_aaa();
    t.palette.accent = DC::rgb(
        0x2a as f32 / 255.0,
        0x49 as f32 / 255.0,
        0xb8 as f32 / 255.0,
    );
    t.palette.accent_text = DC::rgb(1.0, 1.0, 1.0);
    let rest = primary_rest(&t);
    // The premises, so the test can fail: 7 or more at rest, and the naive lightening of 0.06 is under 7.
    let at_rest = contrast_ratio(opaque(rest.label), opaque(rest.fill));
    assert!(
        at_rest >= 7.0,
        "premise: the swapped accent is {at_rest:.2} at rest"
    );
    let naive = contrast_ratio(opaque(rest.label), opaque(shade(rest.fill, 0.06)));
    assert!(
        naive < 7.0,
        "premise: a lightening of 0.06 is {naive:.2}, the rule has nothing to do"
    );
    let mut failures = Vec::new();
    for status in [Status::Hovered, Status::Pressed] {
        for surface in surfaces_of(&t) {
            let (label, fill) = drawn(&crate::button::primary(&t, status), surface);
            let r = contrast_ratio(opaque(label), opaque(fill));
            if r < 7.0 {
                failures.push(format!("{status:?} on {surface:?}: {r:.2} < 7"));
            }
            let (rl, rf) = drawn(&crate::button::primary(&t, Status::Active), surface);
            let step = de76(rf, fill).max(de76(rl, label));
            if step < 3.0 {
                failures.push(format!(
                    "{status:?} on {surface:?}: differs from rest by only ΔE {step:.2}"
                ));
            }
        }
    }
    assert!(
        failures.is_empty(),
        "{} cells:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

// ---- the muted label (RFC-131) ------------------------------------------------------------------------------------------------

fn mix_of(text: Color, page: Color, share: f32) -> Color {
    Color::from_rgb(
        text.r * (1.0 - share) + page.r * share,
        text.g * (1.0 - share) + page.g * share,
        text.b * (1.0 - share) + page.b * share,
    )
}

fn lowest(label: Color, t: &Tokens) -> f32 {
    surfaces_of(t)
        .iter()
        .map(|s| contrast_ratio(opaque(label), opaque(*s)))
        .fold(f32::MAX, f32::min)
}

/// A mix that already holds the level does not move: `light` holds its 4.5 at 30%.
#[test]
fn a_muted_label_that_held_the_level_does_not_move() {
    let t = Tokens::light();
    let (text, page) = (ic(t.palette.text_primary), ic(t.palette.background));
    assert_eq!(
        muted(&t.palette, text, page, MUTED_TODAY),
        mix_of(text, page, 0.3)
    );
}

/// Where 30% is under the level the next share that holds is taken, in whole steps of 2% toward the
/// text. On `light_aaa` (text `#15181c` on a white page, `surface` `#f4f6f8`) 30% reads 6.08:1 on
/// `surface` and 28% 6.52 there; 26% reads 7.01. Those figures are computed here from WCAG, not
/// read from the function.
#[test]
fn a_muted_label_under_the_level_takes_the_first_share_that_holds_it() {
    let t = Tokens::light_aaa();
    let (text, page) = (ic(t.palette.text_primary), ic(t.palette.background));
    for share in [0.30, 0.28] {
        assert!(
            lowest(mix_of(text, page, share), &t) < 7.0,
            "premise: {share} is under"
        );
    }
    assert!(
        lowest(mix_of(text, page, 0.26), &t) >= 7.0,
        "premise: 26% holds"
    );
    let got = muted(&t.palette, text, page, MUTED_TODAY);
    let want = mix_of(text, page, 0.26);
    assert!(
        (got.r - want.r).abs() < 1e-5
            && (got.g - want.g).abs() < 1e-5
            && (got.b - want.b).abs() < 1e-5,
        "{got:?} against the 26% mix {want:?}"
    );
    assert!(lowest(got, &t) >= 7.0);
}

/// Total and deterministic: text the color of the page cannot hold anything, and the answer is the
/// text itself, every time.
#[test]
fn a_muted_label_search_is_total_and_deterministic() {
    let t = Tokens::light_aaa();
    let page = ic(t.palette.background);
    let first = muted(&t.palette, page, page, MUTED_TODAY);
    assert_eq!(first, page);
    assert_eq!(first, muted(&t.palette, page, page, MUTED_TODAY));
}

/// **A hovered `primary` on `light_aaa` darkens** (the register's V2-085; the module doc and `button`'s name it as the example of
/// a shift that is not kept). Through the real `button::primary`, not `shifted` alone: the hovered fill has **a lower relative
/// luminance than the resting one** (WCAG's formula, written out here) and holds **7:1** with its label.
/// `a_shift_that_would_fall_under_the_level_takes_another` asks only that the fill is not today's and holds 7:1, which a larger
/// lightening that happened to clear 7:1 would pass.
#[test]
fn a_hovered_primary_on_light_aaa_darkens_and_holds_7_to_1() {
    fn luminance(c: Color) -> f64 {
        let lin = |v: f32| {
            let v = f64::from(v);
            if v <= 0.04045 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * lin(c.r) + 0.7152 * lin(c.g) + 0.0722 * lin(c.b)
    }
    let fill = |s: iced::widget::button::Style| match s.background {
        Some(iced::Background::Color(c)) => c,
        other => panic!("primary's background is {other:?}, not a color"),
    };
    let t = Tokens::light_aaa();
    let rest = crate::button::primary(&t, iced::widget::button::Status::Active);
    let hovered = crate::button::primary(&t, iced::widget::button::Status::Hovered);
    let (rest_fill, hovered_fill) = (fill(rest), fill(hovered));
    assert!(
        luminance(hovered_fill) < luminance(rest_fill),
        "a hovered primary on light_aaa does not darken: {:.4} at rest, {:.4} hovered",
        luminance(rest_fill),
        luminance(hovered_fill)
    );
    let (l, f) = (luminance(hovered.text_color), luminance(hovered_fill));
    let ratio = (l.max(f) + 0.05) / (l.min(f) + 0.05);
    assert!(
        ratio >= 7.0,
        "a hovered primary on light_aaa is {ratio:.2}:1, under 7:1"
    );
}

// ---------------------------------------------------------------------
// V2-115 (RFC-155 H1): "every variant's state moves one color, its knob"
// ---------------------------------------------------------------------

/// **The filled variants move their fill and keep their label** (the sentence in this module's header, "the fill of `primary`,
/// `danger` and the chips"; the register's V2-115, the last open check of RFC-155): `primary`, `danger` and both chips, hovered and
/// pressed, on every preset, draw **the label the palette names for them, exactly as at rest** (`accent_text`, `danger_text`,
/// `accent_text`, `text_secondary`: written here from the palette roles, not read from the style's helpers), and **the fill
/// moves** (it is not the rest fill). The knob is the fill: it is the only one of the two colors that changes.
///
/// **What it would not catch:** which way the fill moves, or how far (`a_hovered_or_pressed_button_differs_from_rest_by_a_visible_step`
/// holds that it is a visible step); a second color of the same variant moving is held the other way (the border is equal to rest's in each state); and a variant that is not in `BUTTONS`.
///
/// With the pressed ring (RFC-151 Unit 2) a press also draws a ring **in the label's color** (`Control::draw`), so this is the test that says which color that
/// is for a filled variant: the one it has at rest.
#[test]
fn a_filled_variants_hovered_and_pressed_states_move_the_fill_and_keep_the_label() {
    type Roles = fn(&Tokens) -> (DC, DC);
    let filled: [(&str, StyleFn, Roles); 4] = [
        ("primary", crate::button::primary, |t| {
            (t.palette.accent_text, t.palette.accent)
        }),
        ("danger", crate::button::danger, |t| {
            (t.palette.danger_text, t.palette.danger)
        }),
        ("chip selected", crate::chip::selected, |t| {
            (t.palette.accent_text, t.palette.accent)
        }),
        ("chip unselected", crate::chip::unselected, |t| {
            (t.palette.text_secondary, t.palette.surface)
        }),
    ];
    let fill_of = |what: &str, s: &button::Style| match s.background {
        Some(iced::Background::Color(c)) => c,
        other => panic!("{what}: the background is {other:?}, not a color"),
    };
    let presets = Tokens::presets();
    let mut checked = 0;
    for (preset, t) in &presets {
        for (name, style, roles) in filled {
            let (label, rest_fill) = roles(t);
            let rest = style(t, Status::Active);
            assert_eq!(
                (rest.text_color, fill_of("rest", &rest)),
                (ic(label), ic(rest_fill)),
                "{preset} {name}: the premise, the rest look is the palette's roles"
            );
            for status in [Status::Hovered, Status::Pressed] {
                let state = style(t, status);
                assert_eq!(
                    state.text_color,
                    ic(label),
                    "{preset} {name} {status:?}: the label is not the palette's, as at rest"
                );
                assert_eq!(
                    state.border, rest.border,
                    "{preset} {name} {status:?}: the border moved: a second color moved"
                );
                assert_ne!(
                    fill_of("state", &state),
                    ic(rest_fill),
                    "{preset} {name} {status:?}: the fill did not move: nothing moved"
                );
                checked += 1;
            }
        }
    }
    assert_eq!(
        checked,
        presets.len() * 4 * 2,
        "every preset, variant and state was read"
    );
}

/// **The tinted variants' fill is the tint, and the label is their knob** (the same sentence: "the label, and the border drawn in
/// it, of `secondary` and `ghost`"): hovered and pressed, on every preset, `secondary` and `ghost` draw **`accent` at alpha 0.08
/// and 0.14** behind the label (the alpha is written here: "a subtle tint", `button.rs`'s documentation), **whatever the label
/// does**; `secondary`'s **border is drawn in the label's color** in each state, and `ghost` has no border.
///
/// **What it would not catch:** how far the label moves (it may keep its rest color where that holds the rule: a hovered `ghost`
/// does), which `the_label_knob_is_held_on_the_worst_of_the_three_surfaces` and the level tests hold.
///
/// With the pressed ring (RFC-151 Unit 2) a press draws a ring in the label's color: for a tinted variant that is the label **as the knob left it**, which is
/// the color this test ties the border to.
#[test]
fn a_tinted_variants_hovered_and_pressed_states_draw_the_tint_and_the_label_is_the_knob() {
    let presets = Tokens::presets();
    let mut checked = 0;
    for (preset, t) in &presets {
        let accent = ic(t.palette.accent);
        for (name, style) in [
            ("secondary", crate::button::secondary as StyleFn),
            ("ghost", crate::button::ghost),
        ] {
            for (status, alpha) in [(Status::Hovered, 0.08_f32), (Status::Pressed, 0.14_f32)] {
                let state = style(t, status);
                assert_eq!(
                    state.background,
                    Some(iced::Background::Color(Color { a: alpha, ..accent })),
                    "{preset} {name} {status:?}: the fill is not accent at {alpha}"
                );
                if name == "secondary" {
                    assert_eq!(
                        (state.border.color, state.border.width),
                        (state.text_color, 1.0),
                        "{preset} {name} {status:?}: the border is not drawn in the label's color"
                    );
                } else {
                    assert_eq!(
                        state.border.width, 0.0,
                        "{preset} {name} {status:?}: a ghost has no border"
                    );
                }
                checked += 1;
            }
        }
    }
    assert_eq!(
        checked,
        presets.len() * 2 * 2,
        "every preset, variant and state was read"
    );
}
