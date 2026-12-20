//! Geometry regression and mapping tests for token-derived chrome
//! widgets (RFC-040).
//!
//! - **Unstyled geometry unchanged**: each unstyled builder's
//!   `::unstyled()` constructor still equals the literal inventory
//!   captured before this RFC — the regression test that protects
//!   RFC-037's gating invariant. Written against the geometry struct's
//!   fields, not rendered output, per the Handoff's explicit instruction.
//! - **Styled geometry is token-derived**: each styled variant's private
//!   `*_geometry` constructor equals the mapping table in this module's
//!   own documentation, for every built-in preset.
//! - **Density plumbing**: since no built-in preset currently offers two
//!   distinct `Spacing`/`Radius` values (`Density::Compact` has no
//!   resolved scale — see the module documentation), this uses a pair of
//!   hand-mutated `Tokens` to prove the geometry constructors are a pure
//!   function of `tokens.spacing`/`tokens.radius`, with no widget-level
//!   branch that could silently ignore a future compact scale.

use super::*;
use snora_design::{Radius, Spacing, Tokens};

// RFC-118: every preset, from the one public source — this was a
// hand-kept list of four that missed the two AAA presets.
fn named_presets() -> Vec<(&'static str, Tokens)> {
    Tokens::presets()
}

// ---------------------------------------------------------------------------
// Unstyled geometry unchanged — the literal inventory, verified against
// source before this RFC (Handoff §4).
// ---------------------------------------------------------------------------

#[test]
fn header_unstyled_matches_literal_inventory() {
    let g = HeaderGeometry::unstyled();
    // RFC-104: no literal size — the title inherits the host's
    // `default_text_size`, as do the header's menus.
    assert_eq!(g.title_size, None);
    assert_eq!(g.menu_label_size, None);
    assert_eq!(g.gap, 12.0);
    assert_eq!(g.pad_x, 16.0);
    assert_eq!(g.pad_y, 8.0);
    assert_eq!(g.radius, 0.0);
    assert_eq!(g.menu_gap, 6.0);
}

#[test]
fn footer_unstyled_matches_literal_inventory() {
    let g = FooterGeometry::unstyled();
    assert_eq!(g.pad_x, 16.0);
    assert_eq!(g.pad_y, 6.0);
    assert_eq!(g.radius, 0.0);
}

#[test]
fn sidebar_unstyled_matches_literal_inventory() {
    let g = SideBarGeometry::unstyled();
    assert_eq!(g.gap, 16.0);
    assert_eq!(g.vertical_padding, 16.0);
    assert_eq!(g.button_radius, 6.0);
}

#[test]
fn tab_unstyled_matches_literal_inventory() {
    let g = TabGeometry::unstyled();
    assert_eq!(
        g.label_size, None,
        "RFC-104: the unstyled tab label inherits"
    );
    assert_eq!(g.bar_gap, 2.0);
    assert_eq!(g.bar_pad_x, 12.0);
    assert_eq!(g.content_gap, 6.0);
    assert_eq!(g.tab_pad_x, 12.0);
    assert_eq!(g.tab_pad_y, 8.0);
    // `bar_border_radius` (unstyled `0.0`) was retired by RFC-102 with
    // the container border that was the only thing it rounded.
}

#[test]
fn crumb_unstyled_matches_literal_inventory() {
    let g = CrumbGeometry::unstyled();
    assert_eq!(
        g.label_size, None,
        "RFC-104: the unstyled crumb label inherits"
    );
    assert_eq!(g.gap, 6.0);
    assert_eq!(g.row_pad_x, 12.0);
    assert_eq!(g.row_pad_y, 4.0);
    assert_eq!(g.btn_pad_x, 4.0);
    assert_eq!(g.btn_pad_y, 2.0);
    assert_eq!(g.btn_radius, 3.0);
}

#[test]
fn menu_unstyled_matches_literal_inventory() {
    let g = crate::menu::MenuGeometry::unstyled();
    assert_eq!(
        g.label_size, None,
        "RFC-104: the unstyled menu label inherits"
    );
    assert_eq!(g.gap, 6.0);
}

// ---------------------------------------------------------------------------
// Styled geometry is token-derived — matches this module's mapping table,
// for every built-in preset.
// ---------------------------------------------------------------------------

#[test]
fn header_geometry_matches_mapping_all_presets() {
    for (name, t) in named_presets() {
        let g = header_geometry(&t);
        assert_eq!(
            g.gap, t.spacing.md,
            "{name}: header gap should map to Spacing::md"
        );
        assert_eq!(
            g.pad_x, t.spacing.lg,
            "{name}: header pad_x should map to Spacing::lg"
        );
        assert_eq!(
            g.pad_y, t.spacing.sm,
            "{name}: header pad_y should map to Spacing::sm"
        );
        assert_eq!(
            g.radius, t.radius.sm,
            "{name}: header radius should map to Radius::sm"
        );
        assert_eq!(
            g.menu_gap, t.spacing.sm,
            "{name}: header menu_gap should map to Spacing::sm"
        );
        assert_eq!(
            g.title_size,
            Some(snora_style::text::title_size(&t).0),
            "{name}: header title_size should map to Typography::title (RFC-104)"
        );
        assert_eq!(
            g.menu_label_size,
            Some(snora_style::text::label_size(&t).0),
            "{name}: the header's menu labels should map to Typography::label (RFC-104)"
        );
    }
}

#[test]
fn footer_geometry_matches_mapping_all_presets() {
    for (name, t) in named_presets() {
        let g = footer_geometry(&t);
        assert_eq!(
            g.pad_x, t.spacing.lg,
            "{name}: footer pad_x should map to Spacing::lg"
        );
        assert_eq!(
            g.pad_y, t.spacing.sm,
            "{name}: footer pad_y should map to Spacing::sm"
        );
        assert_eq!(
            g.radius, t.radius.sm,
            "{name}: footer radius should map to Radius::sm"
        );
    }
}

/// Asserts **token wiring** for the sidebar dimensions that remain
/// token-mapped. It does not — and cannot — assert that the rendered rail
/// fits: this test passed on every release while the buttons rendered 32px
/// wide instead of 48 (RFC-099). Fit is asserted by measuring rendered
/// layout in `crates/snora/tests/side_bar_fit.rs`.
///
/// Horizontal padding has no row here because it is not token-mapped; it
/// is derived from the rail and button sizes in `crate::sidebar`.
#[test]
fn side_bar_geometry_matches_mapping_all_presets() {
    for (name, t) in named_presets() {
        let g = side_bar_geometry(&t);
        assert_eq!(
            g.gap, t.spacing.md,
            "{name}: sidebar gap should map to Spacing::md"
        );
        assert_eq!(
            g.vertical_padding, t.spacing.lg,
            "{name}: sidebar vertical_padding should map to Spacing::lg"
        );
        assert_eq!(
            g.button_radius, t.radius.md,
            "{name}: sidebar button_radius should map to Radius::md"
        );
    }
}

#[test]
fn tab_geometry_matches_mapping_all_presets() {
    for (name, t) in named_presets() {
        let g = tab_geometry(&t);
        assert_eq!(
            g.bar_gap, t.spacing.xs,
            "{name}: tab bar_gap should map to Spacing::xs"
        );
        assert_eq!(
            g.bar_pad_x, t.spacing.md,
            "{name}: tab bar_pad_x should map to Spacing::md"
        );
        assert_eq!(
            g.content_gap, t.spacing.sm,
            "{name}: tab content_gap should map to Spacing::sm"
        );
        assert_eq!(
            g.tab_pad_x, t.spacing.md,
            "{name}: tab tab_pad_x should map to Spacing::md"
        );
        assert_eq!(
            g.tab_pad_y, t.spacing.sm,
            "{name}: tab tab_pad_y should map to Spacing::sm"
        );
        assert_eq!(
            g.label_size,
            Some(snora_style::text::label_size(&t).0),
            "{name}: tab label_size should map to Typography::label (RFC-104)"
        );
        // No `bar_border_radius` row: RFC-102 retired the field. The bar
        // has `background: None`, so its radius was visible only through
        // the container border, and that border is now a rule element
        // with no corners to round.
    }
}

#[test]
fn breadcrumb_geometry_matches_mapping_all_presets() {
    for (name, t) in named_presets() {
        let g = breadcrumb_geometry(&t);
        assert_eq!(
            g.gap, t.spacing.sm,
            "{name}: crumb gap should map to Spacing::sm"
        );
        assert_eq!(
            g.row_pad_x, t.spacing.md,
            "{name}: crumb row_pad_x should map to Spacing::md"
        );
        assert_eq!(
            g.row_pad_y, t.spacing.xs,
            "{name}: crumb row_pad_y should map to Spacing::xs"
        );
        assert_eq!(
            g.btn_pad_x, t.spacing.xs,
            "{name}: crumb btn_pad_x should map to Spacing::xs"
        );
        assert_eq!(
            g.btn_pad_y, t.spacing.xs,
            "{name}: crumb btn_pad_y should map to Spacing::xs"
        );
        assert_eq!(
            g.btn_radius, t.radius.sm,
            "{name}: crumb btn_radius should map to Radius::sm"
        );
        assert_eq!(
            g.label_size,
            Some(snora_style::text::label_size(&t).0),
            "{name}: crumb label_size should map to Typography::label (RFC-104)"
        );
    }
}

// ---------------------------------------------------------------------------
// Chrome-radius rhythm: header and footer share one radius role
// (Radius::sm), the fix for RFC-040's stated "flat and dated" defect.
//
// **The tab bar was the third member of this rhythm until RFC-102.** The
// assertion below used to read `tab_geometry(&t).bar_border_radius` as a
// third element of the same tuple, checking that all three chrome
// surfaces took their corner radius from one shared role rather than
// each picking its own literal. RFC-102 retired the field: the bar's
// radius was only ever visible through its container border, and that
// border is now a bottom rule element, which has no corners. Header and
// footer keep the rhythm; the tab bar no longer has a radius to share.
// ---------------------------------------------------------------------------

#[test]
fn chrome_radius_is_shared_across_header_and_footer() {
    for (name, t) in named_presets() {
        let header_radius = header_geometry(&t).radius;
        let footer_radius = footer_geometry(&t).radius;
        assert_eq!(
            (header_radius, footer_radius),
            (t.radius.sm, t.radius.sm),
            "{name}: header/footer radius must share one role (Radius::sm)"
        );
        assert_ne!(
            header_radius, 0.0,
            "{name}: chrome radius must no longer be the flat 0.0 literal"
        );
    }
}

// ---------------------------------------------------------------------------
// Density plumbing (RFC-040 Q-1): geometry constructors are a pure
// function of tokens.spacing/tokens.radius, not a tokens.density branch.
// ---------------------------------------------------------------------------

#[test]
fn geometry_follows_hand_mutated_spacing_and_radius() {
    // No built-in preset offers two distinct Spacing/Radius values
    // (Density::Compact has no resolved scale), so this constructs two
    // hand-mutated Tokens differing only in spacing/radius, to prove the
    // geometry constructors track whatever the token bundle says rather
    // than a hardcoded assumption.
    let mut roomy = Tokens::light();
    roomy.spacing = Spacing::comfortable();
    roomy.radius = Radius::default_roles();

    let mut tight = Tokens::light();
    tight.spacing = Spacing {
        xs: 2.0,
        sm: 4.0,
        md: 6.0,
        lg: 8.0,
        xl: 12.0,
        xxl: 16.0,
    };
    tight.radius = Radius {
        sm: 2.0,
        md: 3.0,
        lg: 5.0,
        pill: 999.0,
    };

    let roomy_header = header_geometry(&roomy);
    let tight_header = header_geometry(&tight);
    assert_ne!(
        roomy_header, tight_header,
        "header geometry must differ when the underlying tokens' spacing/radius differ"
    );

    let roomy_tab = tab_geometry(&roomy);
    let tight_tab = tab_geometry(&tight);
    assert_ne!(
        roomy_tab, tight_tab,
        "tab geometry must differ when the underlying tokens' spacing/radius differ"
    );

    // And the exact values still follow the same mapping table as the
    // built-in-preset tests above — no hidden branch on tokens.density.
    assert_eq!(tight_header.gap, tight.spacing.md);
    assert_eq!(tight_header.radius, tight.radius.sm);

    // **And the branch this test is named for (0.63 audit).** Both bundles above keep `Density::Comfortable`, so a
    // `match tokens.density` inside a geometry constructor would never have been taken and this test could not
    // fail on it. Flipping *only* the density, on the same scale, must change nothing, for every constructor.
    for base in [&roomy, &tight] {
        let mut compact = base.clone();
        compact.density = snora_design::Density::Compact;
        assert_ne!(
            compact.density, base.density,
            "premise: the density really differs"
        );
        assert_eq!(
            header_geometry(&compact),
            header_geometry(base),
            "header reads tokens.density"
        );
        assert_eq!(
            footer_geometry(&compact),
            footer_geometry(base),
            "footer reads tokens.density"
        );
        assert_eq!(
            side_bar_geometry(&compact),
            side_bar_geometry(base),
            "side bar reads tokens.density"
        );
        assert_eq!(
            tab_geometry(&compact),
            tab_geometry(base),
            "tab bar reads tokens.density"
        );
        assert_eq!(
            breadcrumb_geometry(&compact),
            breadcrumb_geometry(base),
            "breadcrumb reads tokens.density"
        );
    }
}

/// **W1-071. A changed radius scale flows to every chrome widget's corner, not only the header's.** The sentences it holds
/// (`docs/src/design/chrome-geometry.md`, the mapping table: the footer and the header's corner are `Radius::sm`, the side bar's
/// button `Radius::md`, the breadcrumb's button `Radius::sm`): with a hand-mutated radius scale (`sm` 2, `md` 3, `lg` 5), each
/// geometry builder's radius is that scale's token. Every preset has the same radius scale, so a literal `4.0` or `6.0` passes
/// every other test here; `geometry_follows_hand_mutated_spacing_and_radius` mutates the header's radius and no other. The corners
/// as drawn are `design_chrome_drawn.rs`'s `the_chrome_corner_follows_its_radius_token_as_drawn` (the header and the rail).
///
/// **What it would not catch:** the drawn corner of the footer and of the breadcrumb's button (this reads the geometry the builder
/// passes to the widget, as the tests around it do); a change to `Radius`'s own roles.
#[test]
fn a_mutated_radius_scale_reaches_every_chrome_widgets_corner() {
    let mut tight = Tokens::light();
    tight.radius = Radius {
        sm: 2.0,
        md: 3.0,
        lg: 5.0,
        pill: 999.0,
    };
    // The premise: the mutated scale is not the default one, so a literal cannot equal it.
    let default = Tokens::light();
    assert_ne!(
        (tight.radius.sm, tight.radius.md),
        (default.radius.sm, default.radius.md)
    );
    assert_eq!(header_geometry(&tight).radius, tight.radius.sm);
    assert_eq!(footer_geometry(&tight).radius, tight.radius.sm);
    assert_eq!(side_bar_geometry(&tight).button_radius, tight.radius.md);
    assert_eq!(breadcrumb_geometry(&tight).btn_radius, tight.radius.sm);
}

// ---------------------------------------------------------------------------
// The breadcrumb separator's share of the text color (RFC-144 step 1)
// ---------------------------------------------------------------------------

/// The mix the separator is drawn with, written out here: `share` of the text, the rest the page. WCAG's ratio is the crate's own.
fn separator_mix(p: &snora_design::Palette, share: f32) -> snora_design::Color {
    snora_design::Color::rgb(
        p.text_primary.r * share + p.background.r * (1.0 - share),
        p.text_primary.g * share + p.background.g * (1.0 - share),
        p.text_primary.b * share + p.background.b * (1.0 - share),
    )
}

/// The lowest contrast of the mix against the three neutral surfaces.
fn lowest_separator_ratio(p: &snora_design::Palette, share: f32) -> f32 {
    [p.background, p.surface, p.surface_raised]
        .into_iter()
        .map(|s| snora_design::contrast::contrast_ratio(separator_mix(p, share), s))
        .fold(f32::INFINITY, f32::min)
}

/// **The separator holds 3:1 on every surface in every preset, with the smallest share that does, from 0.5 up.** The six presets
/// that held it at half text keep 0.5 (written here as the literal, so that "no preset's look changes unless it chooses" is a
/// number); `soft_light` is the one that needs more. The AAA presets are in the table (the Unit 0 request left them out).
#[test]
fn the_separator_takes_the_smallest_share_that_holds_three_to_one() {
    // (preset, the share its separator takes).
    const SHARES: [(&str, f32); 8] = [
        ("light", 0.5),
        ("dark", 0.5),
        ("light_aaa", 0.5),
        ("dark_aaa", 0.5),
        ("high_contrast_light", 0.5),
        ("high_contrast_dark", 0.5),
        ("soft_light", SOFT_LIGHT_SHARE),
        ("soft_dark", 0.5),
    ];
    let presets = named_presets();
    assert_eq!(
        presets.len(),
        SHARES.len(),
        "a new preset: state its share here"
    );
    for (name, t) in presets {
        let (_, want) = SHARES
            .iter()
            .find(|(n, _)| *n == name)
            .unwrap_or_else(|| panic!("`{name}` is a new preset: state its share here"));
        let got = separator_share(&t.palette);
        assert_eq!(got, *want, "{name}: the separator's share");
        let at = lowest_separator_ratio(&t.palette, got);
        assert!(at >= 3.0, "{name}: {at:.2}:1 at share {got}, under 3:1");
        if got > 0.5 {
            let before = lowest_separator_ratio(&t.palette, got - 0.01);
            assert!(
                before < 3.0,
                "{name}: {before:.2}:1 one step lower still holds 3:1, so {got} is not the smallest"
            );
        } else {
            assert_eq!(
                got.to_bits(),
                0.5f32.to_bits(),
                "{name}: the same arithmetic as the fixed 0.5 mix"
            );
        }
    }
}

/// The share `soft_light` needs: the smallest that holds 3:1 on its three surfaces (0.56 is 2.93:1, 0.57 is 3.01:1), computed
/// independently of the code in the Unit 0 request tooling and by this test.
const SOFT_LIGHT_SHARE: f32 = 0.57;

/// **The separator is as drawn as it was for every preset that kept 0.5**: the styled breadcrumb's geometry carries the share, and
/// the unstyled one (iced's stock themes, each swept) keeps today's.
#[test]
fn the_breadcrumb_geometry_carries_the_share() {
    assert_eq!(CrumbGeometry::unstyled().separator_share, 0.5);
    for (name, t) in named_presets() {
        assert_eq!(
            breadcrumb_geometry(&t).separator_share,
            separator_share(&t.palette),
            "{name}: the geometry carries the palette's share"
        );
    }
}
