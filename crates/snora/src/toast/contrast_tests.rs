//! Engine toast contrast suite (RFC-086) — the engine's first contrast
//! assertion.
//!
//! Deliberately **not** `snora-design`'s or `snora-widgets`'s contrast
//! math reused: the engine (`snora`) has zero token dependency by design
//! (RFC-021/022), and this RFC's whole boundary is that this stays true
//! — so the WCAG formula below is reimplemented standalone, on
//! `iced::Color`, rather than imported. It is the same published
//! formula (sRGB linearize, `0.2126/0.7152/0.0722` luminance
//! coefficients, `(bright + 0.05) / (dark + 0.05)`) as `snora-design`'s
//! own `contrast::contrast_ratio` — verified independently against the
//! same black/white → 21.0 identity in this module's own tests.
//!
//! # What is derived and what is not
//!
//! [`ALL_INTENTS`] is a hand-listed array — Rust has no reflection over
//! enum variants, the same honest limit RFC-085's suite named for
//! `button::Status`. What *is* exhaustive: [`intent_colors`] (in
//! `../toast.rs`) and [`intent_label`] below both match on
//! [`ToastIntent`] with no wildcard arm, so a sixth variant fails to
//! compile in both places until it is given a pairing and a label —
//! `Palette::usages`' pattern (RFC-063), applied to this enum for the
//! first time.
//!
//! # Scope
//!
//! Both stock `iced::Theme` variants only (`Light`, `Dark`) — no
//! `design`-derived presets. The engine's toasts render on the default
//! path with no features active at all; this is not RFC-085's problem
//! restated; see `toast.rs`'s own module doc and RFC-086 §"Why this is
//! separate from RFC-085".

use iced::widget::button;
use iced::{Color, Theme};

use snora_core::ToastIntent;

use super::{close_button_style, toast_bar_style, toast_style};

/// WCAG 2.1 SC 1.4.3 normal-text minimum. Three copies of this name
/// exist — this one, `snora-design/src/tests.rs`, and
/// `snora-widgets/src/contrast_tests.rs` — and cannot be shared (the
/// engine depends on neither crate, by design). **Enforced by
/// `scripts/check-wcag-floors.sh`, not by this comment**: the count and
/// the value across all copies are both checked in CI. This comment
/// used to be the only guard, said "check all three," and was wrong
/// about [`NON_TEXT_MIN`]'s own count below (audit 2026-09-12, C-1) —
/// read that constant's own doc rather than assuming the two share a
/// sibling set just because they share this file.
const AA_TEXT: f32 = 4.5;

/// WCAG 2.1 SC 1.4.11 non-text minimum. **Four** copies of this name
/// exist — this one, `snora-design/src/tests.rs`,
/// `snora-widgets/src/contrast_tests.rs`, and
/// `snora/src/design/render/tests.rs` (that fourth one is easy to miss;
/// it was, once — see its own doc comment for the RFC-071 drift this
/// caused). Not the same sibling set as [`AA_TEXT`] above, which has
/// three — **enforced by `scripts/check-wcag-floors.sh`**, which checks
/// each name's own count and value independently rather than assuming
/// two constants declared near each other share a sibling list.
const NON_TEXT_MIN: f32 = 3.0;

fn linearize_srgb_channel(c: f32) -> f32 {
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

fn relative_luminance(c: Color) -> f32 {
    0.2126 * linearize_srgb_channel(c.r)
        + 0.7152 * linearize_srgb_channel(c.g)
        + 0.0722 * linearize_srgb_channel(c.b)
}

fn contrast_ratio(a: Color, b: Color) -> f32 {
    let la = relative_luminance(a);
    let lb = relative_luminance(b);
    let bright = la.max(lb);
    let dark = la.min(lb);
    (bright + 0.05) / (dark + 0.05)
}

/// Alpha-composites `fg` over an opaque `bg`.
///
/// **Added 2026-09-02 (R-2, round 2).** `relative_luminance` reads only
/// `r`/`g`/`b` and never `a` — a `fg` with `a < 1.0` measured directly
/// against `bg` was contrast-checked as if it were fully opaque, which
/// is not what actually renders. A reintroduced alpha fade (the one
/// this suite exists to catch, per `close_button_style`'s own doc
/// comment) passed this suite undetected before this function existed,
/// including at `a = 0.0` — a fully invisible mark. Every contrast
/// check in this module composites through this function first,
/// including [`toast_body_text_meets_aa_all_intents_both_themes`],
/// which sets no alpha today but must not silently stop checking it if
/// that ever changes.
fn composite_over(fg: Color, bg: Color) -> Color {
    let a = fg.a;
    Color {
        r: fg.r * a + bg.r * (1.0 - a),
        g: fg.g * a + bg.g * (1.0 - a),
        b: fg.b * a + bg.b * (1.0 - a),
        a: 1.0,
    }
}

/// Contrast of `fg` against `bg`, compositing `fg`'s own alpha first.
/// The one path every check in this module goes through — see
/// [`composite_over`]'s doc comment for why a direct [`contrast_ratio`]
/// call on a possibly-translucent foreground is the defect this exists
/// to prevent.
fn text_contrast(fg: Color, bg: Color) -> f32 {
    contrast_ratio(composite_over(fg, bg), bg)
}

/// All five [`ToastIntent`] variants. Hand-listed — see module doc.
const ALL_INTENTS: [ToastIntent; 5] = [
    ToastIntent::Debug,
    ToastIntent::Info,
    ToastIntent::Success,
    ToastIntent::Warning,
    ToastIntent::Error,
];

/// Exhaustive on `intent` — see module doc.
fn intent_label(intent: ToastIntent) -> &'static str {
    match intent {
        ToastIntent::Debug => "Debug",
        ToastIntent::Info => "Info",
        ToastIntent::Success => "Success",
        ToastIntent::Warning => "Warning",
        ToastIntent::Error => "Error",
    }
}

/// Every theme a toast can be drawn on through the unstyled path.
///
/// **Was `theme_contexts()`, and was stock Light and Dark only.** That
/// is what let RFC-111's defect through: iced ships 22 built-in themes
/// and derives each intent's pair from whichever one the application
/// sets, so two of them say nothing about the other twenty. Measured
/// over all of them, six pairs sat under AA, the worst at 2.42.
///
/// The four `design` presets are here too, rendered on the **unstyled**
/// path — `snora::design::theme(&tokens)` produces an `iced::Theme`,
/// and an application is free to hand that to `snora::render`. That
/// combination is where the dev team first found this (RFC-108's
/// review), and it is the one iced's own 22 do not cover.
fn unstyled_theme_contexts() -> Vec<(String, Theme)> {
    let contexts: Vec<(String, Theme)> = Theme::ALL
        .iter()
        .map(|theme| (theme.to_string(), theme.clone()))
        .collect();

    // RFC-118: every preset, from the one public source, labelled by the
    // preset's own name. (`mut` only where `design` adds to the list.)
    #[cfg(feature = "design")]
    let contexts = {
        let mut contexts = contexts;
        contexts.extend(
            snora_design::Tokens::presets()
                .into_iter()
                .map(|(name, tokens)| {
                    (
                        format!("token theme: {name}"),
                        snora_style::theme::theme(&tokens),
                    )
                }),
        );
        contexts
    };

    contexts
}

fn toast_background(theme: &Theme, intent: ToastIntent) -> Color {
    match toast_style(theme, intent, None).background {
        Some(iced::Background::Color(c)) => c,
        other => panic!("toast_style background changed shape: {other:?}"),
    }
}

/// The Warning fill comes from the theme, not from a literal (RFC-104).
///
/// It used to be `WARNING_COLOR`, a private constant, under a comment
/// saying iced's extended palette had no `warning` pair. iced 0.14's
/// does. A host that themes its warning color now gets it, and the
/// text is the `.text` iced pairs with that fill rather than a
/// hardcoded black.
#[test]
fn warning_fill_and_text_come_from_the_theme() {
    for (theme_name, theme) in unstyled_theme_contexts() {
        let ep = theme.extended_palette();
        let style = toast_style(&theme, ToastIntent::Warning, None);
        assert_eq!(
            toast_background(&theme, ToastIntent::Warning),
            ep.warning.base.color,
            "{theme_name}: the Warning toast's fill is not the theme's warning color",
        );
        assert_eq!(
            style.text_color,
            Some(ep.warning.base.text),
            "{theme_name}: the Warning toast's text is not the theme's paired warning text",
        );
    }
}

/// Every intent's text clears AA against its own fill, on the `design`
/// path — where the pairs come from the token palette rather than the
/// theme (RFC-104).
///
/// The default path's equivalent is
/// [`toast_body_text_meets_aa_all_intents_both_themes`] above; between
/// them, every intent is asserted on both paths.
#[cfg(feature = "design")]
#[test]
fn design_path_toast_text_meets_aa_all_intents_all_presets() {
    use snora_design::Tokens;

    let mut failures = Vec::new();
    for (preset, tokens) in Tokens::presets() {
        let overrides = crate::design::render::toast_intent_colors(&tokens);
        let theme = snora_style::theme::theme(&tokens);
        for intent in ALL_INTENTS {
            let style = toast_style(&theme, intent, Some(overrides));
            let bg = match style.background {
                Some(iced::Background::Color(c)) => c,
                other => panic!("toast_style background changed shape: {other:?}"),
            };
            let fg = style
                .text_color
                .expect("toast_style always sets text_color");
            let r = text_contrast(fg, bg);
            if r < AA_TEXT {
                failures.push(format!(
                    "{preset} / {}: body text {r:.3}:1 < {AA_TEXT} (fg {fg:?} bg {bg:?})",
                    intent_label(intent),
                ));
            }
        }
    }
    assert!(
        failures.is_empty(),
        "{} failing combination(s):\n{}",
        failures.len(),
        failures.join("\n"),
    );
}

/// The `design` path's fills are the token palette's own status
/// colors, not the theme's (RFC-104).
///
/// Without this, the path could carry sizes and silently keep deriving
/// its colors from the `iced::Theme`, which is the defect.
#[cfg(feature = "design")]
#[test]
fn design_path_intents_use_the_token_palette() {
    use snora_design::Tokens;
    use snora_style::color::to_iced_color;

    // Every preset, not the two this once named: the property is that the
    // fill is the palette's own, which holds or fails for each preset on
    // its own terms.
    for (preset, tokens) in Tokens::presets() {
        let overrides = crate::design::render::toast_intent_colors(&tokens);
        let theme = snora_style::theme::theme(&tokens);
        let p = &tokens.palette;
        for (intent, fill, text) in [
            (ToastIntent::Info, p.info, p.info_text),
            (ToastIntent::Success, p.success, p.success_text),
            (ToastIntent::Warning, p.warning, p.warning_text),
            (ToastIntent::Error, p.danger, p.danger_text),
        ] {
            let style = toast_style(&theme, intent, Some(overrides));
            assert_eq!(
                style.background,
                Some(iced::Background::Color(to_iced_color(fill))),
                "{preset} / {}: the design path's fill is not the token palette's",
                intent_label(intent),
            );
            assert_eq!(
                style.text_color,
                Some(to_iced_color(text)),
                "{preset} / {}: the design path's text is not the token palette's pair",
                intent_label(intent),
            );
        }
    }
}

#[test]
fn contrast_ratio_matches_wcag_reference_identity() {
    let r = contrast_ratio(Color::BLACK, Color::WHITE);
    assert!(
        (r - 21.0).abs() < 0.01,
        "black/white should measure 21.0:1, got {r:.3}"
    );
}

/// Regression for R-2 (round 2, 2026-09-02): a fully transparent
/// foreground must measure as indistinguishable from the background
/// (ratio 1.0), not as if it were fully opaque. Before `composite_over`
/// existed, `contrast_ratio(black, white)` reported 21.0:1 even at
/// `black.a = 0.0` — a fully invisible mark passed every check in this
/// module. This is the exact probe the reviewer ran by hand; kept here
/// so nobody has to re-derive it.
#[test]
fn text_contrast_sees_alpha() {
    let invisible_black = Color {
        a: 0.0,
        ..Color::BLACK
    };
    let r = text_contrast(invisible_black, Color::WHITE);
    assert!(
        (r - 1.0).abs() < 0.01,
        "a fully transparent foreground over white should measure 1.0:1 \
         (indistinguishable from the background), got {r:.3}"
    );
}

/// Every intent's body text against its own actual background, both
/// stock themes. Failures are collected across the full sweep rather
/// than stopping at the first, so a regression states every affected
/// combination at once.
#[test]
fn toast_body_text_meets_aa_every_intent_every_unstyled_theme() {
    let mut failures = Vec::new();
    for (theme_name, theme) in unstyled_theme_contexts() {
        for intent in ALL_INTENTS {
            let style = toast_style(&theme, intent, None);
            let bg = toast_background(&theme, intent);
            let fg = style
                .text_color
                .expect("toast_style always sets text_color");
            let r = text_contrast(fg, bg);
            if r < AA_TEXT {
                failures.push(format!(
                    "{theme_name} / {}: body text {r:.3}:1 < {AA_TEXT} (fg {fg:?} bg {bg:?})",
                    intent_label(intent),
                ));
            }
        }
    }
    assert!(
        failures.is_empty(),
        "{} failing combination(s):\n{}",
        failures.len(),
        failures.join("\n"),
    );
}

/// The dismiss `×`'s own text color against the toast's actual
/// background — the assertion F-06 exists for. Checked against
/// [`NON_TEXT_MIN`] rather than [`AA_TEXT`] per the Handoff's own
/// acceptance criterion ("`Debug`'s `×` clears the non-text floor").
/// [`close_button_style`] shares [`super::intent_colors`] with the
/// body, so in practice this floor is always cleared with the body
/// text's own margin — kept as its own assertion, not folded into the
/// body-text one, so a future change to the mark's own color is still
/// checked independently against the floor named for it.
///
/// **Reviewer-required (R-1, 2026-09-02): sweeps all four
/// [`button::Status`] variants, not just [`button::Status::Active`].**
/// The mark's own color no longer varies by status (the hover/rest
/// alpha fade was removed for the reason `close_button_style`'s own doc
/// comment gives), and today that makes every status equivalent — but
/// that equivalence is exactly the property a future change could
/// silently break, the same defect class RFC-090 exists to close for
/// the release process. Checking only `Active` would not have caught a
/// reintroduced hover-only fade; checking all four does.
#[test]
fn toast_dismiss_mark_meets_non_text_floor_every_intent_every_unstyled_theme() {
    const ALL_STATUSES: [button::Status; 4] = [
        button::Status::Active,
        button::Status::Hovered,
        button::Status::Pressed,
        button::Status::Disabled,
    ];

    let mut failures = Vec::new();
    for (theme_name, theme) in unstyled_theme_contexts() {
        for intent in ALL_INTENTS {
            let bg = toast_background(&theme, intent);
            for status in ALL_STATUSES {
                let btn = close_button_style(&theme, intent, status, None);
                let r = text_contrast(btn.text_color, bg);
                if r < NON_TEXT_MIN {
                    failures.push(format!(
                        "{theme_name} / {} / {status:?}: dismiss mark {r:.3}:1 < {NON_TEXT_MIN} \
                         (fg {:?} bg {bg:?})",
                        intent_label(intent),
                        btn.text_color,
                    ));
                }
            }
        }
    }
    assert!(
        failures.is_empty(),
        "{} failing combination(s):\n{}",
        failures.len(),
        failures.join("\n"),
    );
}

/// **A toast's scroll bar can be seen** (RFC-160): the thumb holds 3:1 against the toast's own fill, for each of the five intents and in each
/// state of the bar, on both paths (every stock theme and token theme through the unstyled path, and the design path's own fills). The bar
/// is the only sign that a toast has more to read; `scrollbar_style` holds the thumb against the theme's *page*, which a toast's fill is not.
#[test]
fn toast_scroll_bar_thumb_meets_non_text_floor_on_every_fill_in_every_state_on_both_paths() {
    use iced::widget::scrollable::Status;
    let statuses = [
        Status::Active {
            is_horizontal_scrollbar_disabled: true,
            is_vertical_scrollbar_disabled: false,
        },
        Status::Hovered {
            is_horizontal_scrollbar_hovered: false,
            is_vertical_scrollbar_hovered: false,
            is_horizontal_scrollbar_disabled: true,
            is_vertical_scrollbar_disabled: false,
        },
        Status::Hovered {
            is_horizontal_scrollbar_hovered: false,
            is_vertical_scrollbar_hovered: true,
            is_horizontal_scrollbar_disabled: true,
            is_vertical_scrollbar_disabled: false,
        },
        Status::Dragged {
            is_horizontal_scrollbar_dragged: false,
            is_vertical_scrollbar_dragged: true,
            is_horizontal_scrollbar_disabled: true,
            is_vertical_scrollbar_disabled: false,
        },
    ];
    let mut failures = Vec::new();
    let mut read = 0usize;
    let mut check = |path: &str,
                     name: &str,
                     theme: &Theme,
                     overrides: Option<super::ToastIntentColors>| {
        for intent in ALL_INTENTS {
            let (fill, _) = super::intent_colors(theme, intent, overrides);
            for status in statuses {
                let style = toast_bar_style(theme, intent, overrides, status);
                let iced::Background::Color(thumb) = style.vertical_rail.scroller.background else {
                    failures.push(format!(
                        "{path} / {name} / {}: the thumb is not a color",
                        intent_label(intent)
                    ));
                    continue;
                };
                read += 1;
                let r = text_contrast(thumb, fill);
                if r < NON_TEXT_MIN {
                    failures.push(format!(
                        "{path} / {name} / {} / {status:?}: thumb {r:.3}:1 < {NON_TEXT_MIN} (thumb {thumb:?} fill {fill:?})",
                        intent_label(intent),
                    ));
                }
                if style.vertical_rail.background.is_some() {
                    failures.push(format!(
                        "{path} / {name} / {}: a track is drawn, which the toast's fill is",
                        intent_label(intent)
                    ));
                }
            }
        }
    };
    for (name, theme) in unstyled_theme_contexts() {
        check("unstyled", &name, &theme, None);
    }
    #[cfg(feature = "design")]
    for (name, tokens) in snora_design::Tokens::presets() {
        let theme = snora_style::theme::theme(&tokens);
        check(
            "design",
            name,
            &theme,
            Some(crate::design::render::toast_intent_colors(&tokens)),
        );
    }
    assert!(read > 400, "premise: {read} thumbs read");
    assert!(
        failures.is_empty(),
        "{} failing combination(s):\n{}",
        failures.len(),
        failures.join("\n"),
    );
}

/// The two stock themes' ten ratios, pinned (RFC-111 acceptance 2).
///
/// RFC-111 changes what the unstyled path does on **twenty** of iced's
/// themes and must change nothing on the two most applications start
/// on. A sweep that only asserts a floor cannot say that: every one of
/// these already cleared 4.5, so they would pass before and after
/// whatever the fallback did to them. These are the measured values
/// from before the change, to two decimals, and the test fails if any
/// of them moves.
///
/// Two decimals rather than exact equality because the figures are the
/// ones quoted in the CHANGELOG and the RFC; a change too small to show
/// there is not what this is guarding against.
#[test]
fn stock_theme_ratios_are_unchanged_by_the_fallback() {
    const PINNED: [(&str, ToastIntent, f32); 10] = [
        ("stock Light", ToastIntent::Debug, 13.28),
        ("stock Light", ToastIntent::Info, 5.63),
        ("stock Light", ToastIntent::Success, 6.61),
        ("stock Light", ToastIntent::Warning, 6.05),
        ("stock Light", ToastIntent::Error, 4.83),
        ("stock Dark", ToastIntent::Debug, 6.02),
        ("stock Dark", ToastIntent::Info, 5.63),
        ("stock Dark", ToastIntent::Success, 6.91),
        ("stock Dark", ToastIntent::Warning, 8.12),
        ("stock Dark", ToastIntent::Error, 4.83),
    ];

    let mut failures = Vec::new();
    for (theme_name, intent, expected) in PINNED {
        let theme = match theme_name {
            "stock Light" => Theme::Light,
            _ => Theme::Dark,
        };
        let style = toast_style(&theme, intent, None);
        let bg = toast_background(&theme, intent);
        let fg = style
            .text_color
            .expect("toast_style always sets text_color");
        let actual = text_contrast(fg, bg);
        if (actual - expected).abs() > 0.005 {
            failures.push(format!(
                "{theme_name} / {}: {actual:.3} where {expected:.2} was pinned",
                intent_label(intent),
            ));
        }
    }
    assert!(
        failures.is_empty(),
        "the fallback moved a stock-theme ratio, which it must not:\n{}",
        failures.join("\n"),
    );
}

/// The runtime fallback and this suite compute the same number.
///
/// `toast.rs` carries its own `contrast_ratio`, because this module is
/// `#[cfg(test)]` and the fallback has to run in a release build. Two
/// copies of a formula drift; this asserts they have not.
#[test]
fn toast_fallback_matches_the_tests_contrast() {
    let samples = [
        (Color::BLACK, Color::WHITE),
        (Color::WHITE, Color::BLACK),
        (
            Color::from_rgb(0.188, 0.298, 0.457),
            Color::from_rgb(0.0, 0.0, 0.0),
        ),
        (
            Color::from_rgb(0.86, 0.196, 0.184),
            Color::from_rgb(0.99, 0.98, 0.98),
        ),
    ];
    for (a, b) in samples {
        let ours = contrast_ratio(a, b);
        let theirs = super::contrast_ratio(a, b);
        assert!(
            (ours - theirs).abs() < 1e-6,
            "the toast's runtime contrast ({theirs}) disagrees with this suite's ({ours}) \
             for {a:?} on {b:?}",
        );
    }
}

/// `stronger_pole` picks the better pole, and the better pole always
/// clears AA.
///
/// **The handoff's breakage for this could not fail, so this replaces
/// it.** It asked for `stronger_pole` to be forced to black and
/// Kanagawa Dragon to fail; forced to black, the whole suite still
/// passes. The reason is that no theme needing the fallback today has
/// a fill light enough to require white — Info prefers its own pair
/// where that is better, and every other intent that misses AA happens
/// to miss it on a dark-enough fill. So the sweep cannot distinguish
/// "picks the better pole" from "always returns black", and the
/// helper's actual contract was unasserted.
///
/// This asserts the contract directly, over every fill the built-in
/// themes produce **and** a grey ramp that reaches the light end the
/// themes do not. Forced to either pole, it fails on the other half of
/// the ramp.
#[test]
fn stronger_pole_is_the_better_pole_and_always_clears_aa() {
    /// The algebraic worst case: black and white contrast a fill
    /// equally at `sqrt(1.05 / 0.05)`, and every other luminance makes
    /// one of them larger.
    const WORST_CASE: f32 = 4.582_576;

    let mut fills: Vec<(String, Color)> = Vec::new();
    for theme in Theme::ALL {
        for intent in ALL_INTENTS {
            fills.push((
                format!("{theme} / {}", intent_label(intent)),
                toast_background(theme, intent),
            ));
        }
    }
    // 0.00 to 1.00 in 1/32 steps, so both sides of the crossover are
    // covered whatever the themes happen to contain.
    for i in 0..=32u8 {
        let v = f32::from(i) / 32.0;
        fills.push((format!("grey {v:.3}"), Color::from_rgb(v, v, v)));
    }

    let mut failures = Vec::new();
    for (name, fill) in fills {
        let chosen = super::stronger_pole(fill);
        let black = contrast_ratio(Color::BLACK, fill);
        let white = contrast_ratio(Color::WHITE, fill);
        let got = contrast_ratio(chosen, fill);

        if got < black.max(white) - 1e-4 {
            failures.push(format!(
                "{name}: chose the weaker pole, {got:.3} against the better {:.3}",
                black.max(white),
            ));
        }
        if got < WORST_CASE - 1e-3 {
            failures.push(format!(
                "{name}: the better pole is only {got:.3}, under the {WORST_CASE:.3} \
                 that the algebra guarantees",
            ));
        }
    }
    assert!(
        failures.is_empty(),
        "{} pole failure(s):\n{}",
        failures.len(),
        failures.join("\n"),
    );
}

/// The shared rule (`snora_interaction::contrast`), under the name the table
/// below uses in both crates.
mod rule {
    pub(super) use super::super::{contrast_ratio, readable_text, stronger_pole};
}

// ---------------------------------------------------------------------
// The readable-text rule: one case table, two crates (RFC-114 Unit 3b)
// ---------------------------------------------------------------------

/// The cases the readable-text rule must decide identically in
/// `snora::toast` and in `snora_widgets::style`.
///
/// # One rule, a table in each crate
///
/// The rule is `snora_interaction::contrast::readable_text`, which both crates
/// call (RFC-122 Unit 1; until then each carried a twin, and this table was what
/// kept the two honest). The table stays in both suites because each reads the
/// themes through its own caller: it fails if either crate stops calling the shared
/// rule, or wraps it in something that decides differently.
///
/// Each row is `(label, fill, paired, keep_the_theme's_pair)`. The
/// theme rows read their colors out of `iced::Theme` rather than
/// hardcoding them, so a change in iced moves both crates together
/// instead of stranding a literal.
fn readable_text_cases() -> Vec<(String, Color, Color, bool)> {
    /// A theme's active-sidebar pairing: the fill `sidebar_active_color`
    /// uses and the text iced pairs with it.
    fn pairing(name: &str) -> (Color, Color) {
        let theme = Theme::ALL
            .iter()
            .find(|t| t.to_string() == name)
            .unwrap_or_else(|| panic!("iced ships a theme named {name:?}"));
        let ep = theme.extended_palette();
        (ep.primary.strong.color, ep.primary.strong.text)
    }

    let mut cases = vec![
        // Above the floor by a mile: the pair is kept.
        (
            "synthetic: white on black (21:1)".to_owned(),
            Color::BLACK,
            Color::WHITE,
            true,
        ),
        // Far below it: the pair is replaced. Two mid greys, which no
        // theme would ship and which therefore cannot pass by accident.
        (
            "synthetic: grey 0.55 on grey 0.50 (~1.2:1)".to_owned(),
            Color::from_rgb(0.50, 0.50, 0.50),
            Color::from_rgb(0.55, 0.55, 0.55),
            false,
        ),
    ];

    // The two stock themes: 4.55:1, so their pair is kept — the same
    // decision RFC-111 made for the toast.
    for name in ["Light", "Dark"] {
        let (fill, paired) = pairing(name);
        cases.push((format!("stock {name}"), fill, paired, true));
    }

    // The four themes RFC-114 found short on the rail: 3.93, 3.93,
    // 4.23 and 4.27 before the fallback.
    for name in [
        "Solarized Light",
        "Solarized Dark",
        "Tokyo Night Light",
        "Catppuccin Latte",
    ] {
        let (fill, paired) = pairing(name);
        cases.push((name.to_owned(), fill, paired, false));
    }

    cases
}

/// Every row of [`readable_text_cases`], against this crate's own copy
/// of the rule.
#[test]
fn readable_text_table() {
    let mut failures = Vec::new();

    for (label, fill, paired, keep) in readable_text_cases() {
        let chosen = rule::readable_text(fill, paired);
        let before = rule::contrast_ratio(paired, fill);
        let after = rule::contrast_ratio(chosen, fill);

        // Whatever it decides, the result must clear the floor. This is
        // the property; the two below say it reached it the right way.
        if after < AA_TEXT {
            failures.push(format!(
                "{label}: the chosen text is {after:.2} against its fill, under {AA_TEXT}",
            ));
        }

        if keep {
            if chosen != paired {
                failures.push(format!(
                    "{label}: the theme's pair clears the floor at {before:.2}, and was replaced \
                     anyway — a theme's deliberate choice must survive",
                ));
            }
        } else {
            if chosen != rule::stronger_pole(fill) {
                failures.push(format!(
                    "{label}: the theme's pair is {before:.2}, under the floor, and was kept",
                ));
            }
            if chosen == paired {
                failures.push(format!(
                    "{label}: the pair was kept at {before:.2} — this is the case the fallback \
                     exists for",
                ));
            }
        }

        println!(
            "readable-text | {label:<42} | {before:6.2} -> {after:6.2} | kept: {}",
            chosen == paired
        );
    }

    assert!(
        failures.is_empty(),
        "{} readable-text disagreement(s). This table is asserted in both `snora` and \
         `snora-widgets`; if only one run fails, one crate no longer uses the shared rule:\n  {}",
        failures.len(),
        failures.join("\n  "),
    );
}
