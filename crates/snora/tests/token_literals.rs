//! **The plain token groups are built by struct literal, from outside the crate that defines them** (V1-054; coverage 0.71,
//! tranche 4, commit 3). `tokens.md` says `Spacing`, `Radius`, `Typography` and `FocusTokens` are plain data an application builds
//! with a struct literal, and `book_figures.rs` holds that none of the four is `#[non_exhaustive]` by reading the source. This file
//! holds it the way an application meets it: by building each through `snora::design`. `FocusTokens` was the one no test built from
//! another crate.
#![cfg(feature = "design")]

use snora::design::{Color, FocusTokens, Radius, Spacing, TextRole, Typography};

/// **P22.** Each of the four built by literal, field by field, and read back. Marking any of them `#[non_exhaustive]`, or adding a
/// field, stops this file compiling: that is the change an application would meet first.
#[test]
// `ring_color` is deprecated since 0.75 (RFC-153) and removed in 0.78; the literal still names it until then, and this test is the
// one that holds that a literal builds `FocusTokens` from outside the crate.
#[allow(deprecated)]
fn p22_the_plain_token_groups_are_built_by_literal_through_the_facade() {
    let focus = FocusTokens {
        ring_width: 2.0,
        ring_offset: 2.0,
        ring_color: Color::rgb(0.1, 0.3, 0.9),
    };
    assert_eq!((focus.ring_width, focus.ring_offset), (2.0, 2.0));
    assert_eq!(focus.ring_color, Color::rgb(0.1, 0.3, 0.9));

    let spacing = Spacing {
        xs: 4.0,
        sm: 8.0,
        md: 12.0,
        lg: 16.0,
        xl: 24.0,
        xxl: 32.0,
    };
    assert_eq!(spacing, Spacing::comfortable());

    let radius = Radius {
        sm: 4.0,
        md: 6.0,
        lg: 10.0,
        pill: 999.0,
    };
    assert_eq!(radius.pill, 999.0);

    let role = |size, line_height| TextRole { size, line_height };
    let typography = Typography {
        body: role(16.0, 1.4),
        body_small: role(14.0, 1.35),
        label: role(14.0, 1.2),
        title: role(18.0, 1.3),
        heading: role(24.0, 1.25),
        display: role(32.0, 1.2),
    };
    assert_eq!(typography, Typography::default_roles());
}
