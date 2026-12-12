//! The pure half of `system-appearance`: `resolve`, and what mundy's two values become. The reader against a portal is
//! `tests/system_appearance_portal.rs`.
//!
//! **Expected values are written out**, in tables below, and not computed by the rule they check (a test that derives
//! its expectation from `resolve`'s own `match` would hold the code to itself): the scheme axis and the contrast axis are
//! tables of their own, and the 48 combinations of a system value and a default are the product of the two, asserted one
//! by one, plus six whole results written out by hand.
//!
//! **What this would not catch:** that the subscription is installed, or that mundy reports what it should (the portal
//! test, and the runner probe); a new `ContrastLevel` (it is `#[non_exhaustive]` in another crate, so `LEVELS` below names
//! today's four, and `rank` panics on one it does not know, which nothing here would reach). A new `Scheme` or
//! `SystemContrast` value is caught: this file matches neither with a `_` arm, and `SystemContrast` is `#[non_exhaustive]` only
//! outside this crate.

use super::{SystemAppearance, SystemContrast, contrast_from, scheme_from};
use snora_design::{Appearance, ContrastLevel, Scheme};

/// A system value from its two parts, built the way an application would: from `Default`, with the setters. `None` leaves the
/// scheme as `Default` has it.
fn system(scheme: Option<Scheme>, contrast: SystemContrast) -> SystemAppearance {
    let value = SystemAppearance::default().with_contrast(contrast);
    match scheme {
        Some(scheme) => value.with_scheme(scheme),
        None => value,
    }
}

const SCHEMES: [Scheme; 2] = [Scheme::Light, Scheme::Dark];
const LEVELS: [ContrastLevel; 4] = [
    ContrastLevel::Soft,
    ContrastLevel::Standard,
    ContrastLevel::Enhanced,
    ContrastLevel::High,
];

/// (what the system says, the default's scheme) -> the scheme drawn. `None` is "no preference": the default's.
const SCHEME_TABLE: [(Option<Scheme>, Scheme, Scheme); 6] = [
    (None, Scheme::Light, Scheme::Light),
    (None, Scheme::Dark, Scheme::Dark),
    (Some(Scheme::Light), Scheme::Light, Scheme::Light),
    (Some(Scheme::Light), Scheme::Dark, Scheme::Light),
    (Some(Scheme::Dark), Scheme::Light, Scheme::Dark),
    (Some(Scheme::Dark), Scheme::Dark, Scheme::Dark),
];

/// (what the system says, the default's level) -> the level drawn. `More` is `High` whatever the default; no preference keeps
/// the default's level, so no default is ever lowered.
const CONTRAST_TABLE: [(SystemContrast, ContrastLevel, ContrastLevel); 8] = [
    (
        SystemContrast::NoPreference,
        ContrastLevel::Soft,
        ContrastLevel::Soft,
    ),
    (
        SystemContrast::NoPreference,
        ContrastLevel::Standard,
        ContrastLevel::Standard,
    ),
    (
        SystemContrast::NoPreference,
        ContrastLevel::Enhanced,
        ContrastLevel::Enhanced,
    ),
    (
        SystemContrast::NoPreference,
        ContrastLevel::High,
        ContrastLevel::High,
    ),
    (
        SystemContrast::More,
        ContrastLevel::Soft,
        ContrastLevel::High,
    ),
    (
        SystemContrast::More,
        ContrastLevel::Standard,
        ContrastLevel::High,
    ),
    (
        SystemContrast::More,
        ContrastLevel::Enhanced,
        ContrastLevel::High,
    ),
    (
        SystemContrast::More,
        ContrastLevel::High,
        ContrastLevel::High,
    ),
];

fn expected_scheme(system: Option<Scheme>, default: Scheme) -> Scheme {
    SCHEME_TABLE
        .iter()
        .find(|(s, d, _)| *s == system && *d == default)
        .map(|(_, _, want)| *want)
        .expect("every (system, default) scheme pair has a row")
}

fn expected_level(system: SystemContrast, default: ContrastLevel) -> ContrastLevel {
    CONTRAST_TABLE
        .iter()
        .find(|(s, d, _)| *s == system && *d == default)
        .map(|(_, _, want)| *want)
        .expect("every (system, default) level pair has a row")
}

#[test]
fn the_tables_have_a_row_for_every_pair() {
    // The premise of the two tables: they are the whole product, each pair once. A row dropped or doubled would let the sweep
    // below pass on fewer cases than it names.
    assert_eq!(SCHEME_TABLE.len(), 3 * SCHEMES.len());
    assert_eq!(CONTRAST_TABLE.len(), 2 * LEVELS.len());
    for system in [None, Some(Scheme::Light), Some(Scheme::Dark)] {
        for default in SCHEMES {
            let n = SCHEME_TABLE
                .iter()
                .filter(|(s, d, _)| *s == system && *d == default)
                .count();
            assert_eq!(n, 1, "scheme pair {system:?} / {default:?}");
        }
    }
    for system in [SystemContrast::NoPreference, SystemContrast::More] {
        for default in LEVELS {
            let n = CONTRAST_TABLE
                .iter()
                .filter(|(s, d, _)| *s == system && *d == default)
                .count();
            assert_eq!(n, 1, "level pair {system:?} / {default:?}");
        }
    }
}

#[test]
fn resolve_gives_the_table_for_every_combination_of_system_value_and_default() {
    let mut cases = 0;
    for scheme in [None, Some(Scheme::Light), Some(Scheme::Dark)] {
        for contrast in [SystemContrast::NoPreference, SystemContrast::More] {
            for default_scheme in SCHEMES {
                for default_level in LEVELS {
                    let system = system(scheme, contrast);
                    let default = Appearance::new(default_scheme, default_level);
                    let got = system.resolve(default);
                    assert_eq!(
                        got.scheme,
                        expected_scheme(scheme, default_scheme),
                        "{system:?} over {default:?}"
                    );
                    assert_eq!(
                        got.contrast,
                        expected_level(contrast, default_level),
                        "{system:?} over {default:?}"
                    );
                    cases += 1;
                }
            }
        }
    }
    assert_eq!(
        cases, 48,
        "3 schemes x 2 contrasts x 2 default schemes x 4 default levels"
    );
}

#[test]
fn resolve_gives_these_whole_appearances() {
    // Six written out by hand, as whole values: the corners a reader of the book would try.
    let light_standard = Appearance::new(Scheme::Light, ContrastLevel::Standard);
    let dark_enhanced = Appearance::new(Scheme::Dark, ContrastLevel::Enhanced);
    let cases = [
        // the system has no preference: the default, unchanged
        (
            system(None, SystemContrast::NoPreference),
            light_standard,
            light_standard,
        ),
        (
            system(None, SystemContrast::NoPreference),
            dark_enhanced,
            dark_enhanced,
        ),
        // dark, no contrast preference: the scheme changes, the default's level stays
        (
            system(Some(Scheme::Dark), SystemContrast::NoPreference),
            light_standard,
            Appearance::new(Scheme::Dark, ContrastLevel::Standard),
        ),
        // more contrast, no scheme: the default's scheme, High
        (
            system(None, SystemContrast::More),
            dark_enhanced,
            Appearance::new(Scheme::Dark, ContrastLevel::High),
        ),
        // both: the system's scheme, High
        (
            system(Some(Scheme::Light), SystemContrast::More),
            dark_enhanced,
            Appearance::new(Scheme::Light, ContrastLevel::High),
        ),
        // already High: stays High
        (
            system(Some(Scheme::Dark), SystemContrast::More),
            Appearance::new(Scheme::Dark, ContrastLevel::High),
            Appearance::new(Scheme::Dark, ContrastLevel::High),
        ),
    ];
    for (system, default, want) in cases {
        assert_eq!(system.resolve(default), want, "{system:?} over {default:?}");
    }
}

/// A rank written out in the test: not `resolve`'s own `match`.
fn rank(level: ContrastLevel) -> u8 {
    match level {
        ContrastLevel::Soft => 0,
        ContrastLevel::Standard => 1,
        ContrastLevel::Enhanced => 2,
        ContrastLevel::High => 3,
        other => panic!(
            "a new contrast level {other:?}: rank it here, and decide what `More` resolves to"
        ),
    }
}

#[test]
fn resolve_never_lowers_contrast_and_more_never_lowers_any_default() {
    for scheme in [None, Some(Scheme::Light), Some(Scheme::Dark)] {
        for contrast in [SystemContrast::NoPreference, SystemContrast::More] {
            for default_scheme in SCHEMES {
                for default_level in LEVELS {
                    let got = system(scheme, contrast)
                        .resolve(Appearance::new(default_scheme, default_level));
                    assert!(
                        rank(got.contrast) >= rank(default_level),
                        "{scheme:?} {contrast:?} over {default_level:?} gave {:?}",
                        got.contrast
                    );
                    if contrast == SystemContrast::More {
                        assert_eq!(
                            rank(got.contrast),
                            rank(ContrastLevel::High),
                            "More is the top level"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn the_default_system_value_is_no_preference_on_both() {
    let d = SystemAppearance::default();
    assert_eq!(d.scheme, None);
    assert_eq!(d.contrast, SystemContrast::NoPreference);
    assert_eq!(d, system(None, SystemContrast::NoPreference));
    assert_eq!(SystemContrast::default(), SystemContrast::NoPreference);
}

#[test]
fn each_setter_sets_its_own_field_and_leaves_the_other() {
    // Each field is read back from the public fields, so a setter that wrote the other field, or both, or none, fails here.
    let dark = SystemAppearance::default().with_scheme(Scheme::Dark);
    assert_eq!(dark.scheme, Some(Scheme::Dark));
    assert_eq!(dark.contrast, SystemContrast::NoPreference);
    let more = SystemAppearance::default().with_contrast(SystemContrast::More);
    assert_eq!(more.scheme, None);
    assert_eq!(more.contrast, SystemContrast::More);
    // Both, in either order, and a later setter replaces an earlier one.
    let both = SystemAppearance::default()
        .with_contrast(SystemContrast::More)
        .with_scheme(Scheme::Light);
    assert_eq!(both.scheme, Some(Scheme::Light));
    assert_eq!(both.contrast, SystemContrast::More);
    let replaced = both
        .with_scheme(Scheme::Dark)
        .with_contrast(SystemContrast::NoPreference);
    assert_eq!(replaced.scheme, Some(Scheme::Dark));
    assert_eq!(replaced.contrast, SystemContrast::NoPreference);
}

#[test]
fn mundys_colour_scheme_becomes_a_scheme_or_no_preference() {
    assert_eq!(scheme_from(mundy::ColorScheme::Light), Some(Scheme::Light));
    assert_eq!(scheme_from(mundy::ColorScheme::Dark), Some(Scheme::Dark));
    assert_eq!(scheme_from(mundy::ColorScheme::NoPreference), None);
}

#[test]
fn mundys_contrast_becomes_more_or_no_preference() {
    assert_eq!(contrast_from(mundy::Contrast::More), SystemContrast::More);
    assert_eq!(
        contrast_from(mundy::Contrast::NoPreference),
        SystemContrast::NoPreference
    );
    // mundy builds `Less` only in its web backend and `Custom` in none; snora reports neither (RFC-144 step 3, Q-3). They are
    // "no preference", never `More`: a person who asked for less contrast is not served the highest.
    assert_eq!(
        contrast_from(mundy::Contrast::Less),
        SystemContrast::NoPreference
    );
    assert_eq!(
        contrast_from(mundy::Contrast::Custom),
        SystemContrast::NoPreference
    );
}
