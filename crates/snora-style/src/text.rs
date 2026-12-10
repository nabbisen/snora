//! Text style helpers for Snora Design tokens.
//!
//! These helpers derive `iced::Pixels` sizes and `iced::widget::text::LineHeight`
//! values from a `Tokens` typography scale, avoiding magic numbers — and
//! hand-built `LineHeight`s — in application view code.
//!
//! Applying line-height (or not) is still the application's own call for its
//! own view code. For snora's **own** prefab widgets, RFC-068 Q-2 ruled on
//! this per widget, by whether the text can wrap: short single-line labels
//! (tab bar, sidebar, buttons, chips) will **not** adopt line-height — `label`
//! at 1.2 is already tighter than iced's own 1.3 default, and line-height does
//! nothing for the readability of a single line, so applying it would only
//! shrink the label for no legibility gain. Widgets that can render wrapping
//! prose (notice bodies, dialog bodies, card content) remain an open,
//! separate decision — there `body` at 1.4 is looser than the default, so the
//! calculus reverses. What this module adds is the helper for the
//! application-side call: no longer reaching through two struct fields and
//! constructing the iced enum by hand — `body_line_height(&tokens)` sits
//! beside `body_size(&tokens)`, mirrored in name, order, and shape, for all
//! six roles.
//!
//! **A size or a line height that is not a finite number above 0 is drawn at the default** (16 px, and 1.3 times the
//! size), and one past 1000 px (or 100 times) is held there, so that a bad number in `Tokens` never panics or hangs a draw.
//! This holds at any text scale: a scale applies to the sizes you set, not to the fallback.
//!
//! # Usage
//!
//! ```rust,no_run
//! use snora_design::Tokens;
//! use snora_style::text;
//! use iced::widget::text as iced_text;
//!
//! let tokens = Tokens::light();
//! let heading = iced_text("Settings")
//!     .size(text::heading_size(&tokens))
//!     .line_height(text::heading_line_height(&tokens));
//! # let _: iced::widget::Text<'_, iced::Theme, iced::Renderer> = heading;
//! ```

use iced::Pixels;
use iced::widget::text::LineHeight;
use snora_design::Tokens;

/// Returns the `body` text size as [`Pixels`].
#[must_use]
pub fn body_size(tokens: &Tokens) -> Pixels {
    sound_size(tokens.typography.body.size)
}

/// Returns the `body` line-height as a relative [`LineHeight`].
#[must_use]
pub fn body_line_height(tokens: &Tokens) -> LineHeight {
    sound_line_height(tokens.typography.body.line_height)
}

/// Returns the `body_small` text size as [`Pixels`].
#[must_use]
pub fn body_small_size(tokens: &Tokens) -> Pixels {
    sound_size(tokens.typography.body_small.size)
}

/// Returns the `body_small` line-height as a relative [`LineHeight`].
#[must_use]
pub fn body_small_line_height(tokens: &Tokens) -> LineHeight {
    sound_line_height(tokens.typography.body_small.line_height)
}

/// Returns the `label` text size as [`Pixels`].
#[must_use]
pub fn label_size(tokens: &Tokens) -> Pixels {
    sound_size(tokens.typography.label.size)
}

/// Returns the `label` line-height as a relative [`LineHeight`].
#[must_use]
pub fn label_line_height(tokens: &Tokens) -> LineHeight {
    sound_line_height(tokens.typography.label.line_height)
}

/// Returns the `title` text size as [`Pixels`].
#[must_use]
pub fn title_size(tokens: &Tokens) -> Pixels {
    sound_size(tokens.typography.title.size)
}

/// Returns the `title` line-height as a relative [`LineHeight`].
///
/// **`title`'s value (`1.3`) is iced 0.14's own default line-height**
/// (`impl Default for LineHeight` returns `Relative(1.3)`,
/// `iced_core-0.14.0/src/text.rs:215-219`; every `iced::widget::text`
/// that never calls `.line_height()` already renders at this value).
/// Calling this helper is therefore harmless but has **no observable
/// effect on any surface** — it restates what the renderer already
/// does (RFC-070). Kept for symmetry with the other five roles' helpers
/// (the two-axis contract below requires one per role), not because
/// omitting it would change anything.
#[must_use]
pub fn title_line_height(tokens: &Tokens) -> LineHeight {
    sound_line_height(tokens.typography.title.line_height)
}

/// Returns the `heading` text size as [`Pixels`].
#[must_use]
pub fn heading_size(tokens: &Tokens) -> Pixels {
    sound_size(tokens.typography.heading.size)
}

/// Returns the `heading` line-height as a relative [`LineHeight`].
#[must_use]
pub fn heading_line_height(tokens: &Tokens) -> LineHeight {
    sound_line_height(tokens.typography.heading.line_height)
}

/// Returns the `display` text size as [`Pixels`].
#[must_use]
pub fn display_size(tokens: &Tokens) -> Pixels {
    sound_size(tokens.typography.display.size)
}

/// Returns the `display` line-height as a relative [`LineHeight`].
#[must_use]
pub fn display_line_height(tokens: &Tokens) -> LineHeight {
    sound_line_height(tokens.typography.display.line_height)
}

/// The default size a bad one is drawn at, at any text scale: iced's own default text size.
const FALLBACK_SIZE: f32 = 16.0;
/// The largest size drawn; a larger one is held here.
const MAX_SIZE: f32 = 1000.0;
/// The default line height a bad one is drawn at: iced's own default ratio.
const FALLBACK_LINE_HEIGHT: f32 = 1.3;
/// The largest line height drawn, as a multiple of the size.
const MAX_LINE_HEIGHT: f32 = 100.0;

/// A text size from `Tokens` that iced can lay out: cosmic-text panics on a size of 0 or NaN and spins on a negative one.
fn sound_size(v: f32) -> Pixels {
    Pixels(if v.is_finite() && v > 0.0 {
        v.min(MAX_SIZE)
    } else {
        FALLBACK_SIZE
    })
}

/// A line height from `Tokens` that iced can lay out, for the same reasons as [`sound_size`].
fn sound_line_height(v: f32) -> LineHeight {
    LineHeight::Relative(if v.is_finite() && v > 0.0 {
        v.min(MAX_LINE_HEIGHT)
    } else {
        FALLBACK_LINE_HEIGHT
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use snora_design::{TextRole, Tokens, Typography};

    /// The size/line-height helper contract (RFC-068), exhaustive on two
    /// independent axes at once. Neither destructuring pattern below may
    /// gain a `..` — that would silently readmit the exact defect this
    /// test exists to close on the axis it covers.
    ///
    /// **Role axis**: `Typography { body, body_small, label, title,
    /// heading, display }` is exhaustive. A seventh role added to
    /// `Typography` fails to compile here (`E0027`) until it is listed
    /// with both its helpers — a snora developer cannot add a role and
    /// forget to tool it.
    ///
    /// **Field axis**: `TextRole { size, line_height }` is exhaustive
    /// *inside the loop*, re-destructured for every role. A third field
    /// added to `TextRole` fails to compile here until it is either
    /// tooled or explicitly declined — this is the axis that would have
    /// caught RFC-068's own defect class (a token field growing while the
    /// bridge silently does not follow), on the *next* occurrence; it
    /// could not catch the present one, since both fields have existed
    /// since v0.20 and this test is written after the fact.
    ///
    /// Both `assert_eq!`s are load-bearing, not ceremony: six
    /// near-identical one-line helpers is exactly the shape a copy-paste
    /// mistake survives silently — `title_line_height` returning `body`'s
    /// multiplier would pass any "the helper exists and returns *a*
    /// value" check, and is not visible by reading six similar lines.
    /// Naming the role in the failure message is what makes a future
    /// failure locate itself.
    ///
    /// This also replaces the previous `sizes_are_positive_and_monotonic`,
    /// which built its own hand-written six-element array — the RFC-063
    /// hand-maintained-list shape, sitting in the exact file this RFC
    /// edits. A seventh role would not have broken it. Monotonicity is
    /// still asserted (a real ordering property, not coverage), now
    /// driven from the same exhaustive bindings — **not** a second
    /// hand-written array (review R-1): each loop row below carries its
    /// own **visual rank**, which is not `Typography`'s field-declaration
    /// order (`body` is 16.0, `body_small` is 14.0 — declaration order
    /// and visual order disagree on those two), so a seventh role is
    /// forced into both the equality/sanity checks *and* the
    /// monotonicity check by the same loop row, with no second list to
    /// forget to update.
    #[test]
    fn size_and_line_height_helpers_match_their_own_role_exhaustively() {
        let t = Tokens::light();
        let Typography {
            body,
            body_small,
            label,
            title,
            heading,
            display,
        } = t.typography;

        // `rank` is the role's position in ascending visual size order:
        // body_small(0) <= label(1) <= body(2) <= title(3) <= heading(4)
        // <= display(5).
        let mut sizes_by_rank: [Option<f32>; 6] = [None; 6];

        for (name, rank, role, size, line_height) in [
            ("body", 2, body, body_size(&t), body_line_height(&t)),
            (
                "body_small",
                0,
                body_small,
                body_small_size(&t),
                body_small_line_height(&t),
            ),
            ("label", 1, label, label_size(&t), label_line_height(&t)),
            ("title", 3, title, title_size(&t), title_line_height(&t)),
            (
                "heading",
                4,
                heading,
                heading_size(&t),
                heading_line_height(&t),
            ),
            (
                "display",
                5,
                display,
                display_size(&t),
                display_line_height(&t),
            ),
        ] {
            let TextRole {
                size: want_size,
                line_height: want_line_height,
            } = role;

            assert_eq!(size.0, want_size, "{name}_size returns the wrong role");
            assert_eq!(
                line_height,
                LineHeight::Relative(want_line_height),
                "{name}_line_height returns the wrong role"
            );
            assert!(
                size.0.is_finite() && size.0 > 0.0,
                "{name}: non-positive or non-finite size {size:?}"
            );
            // Sanity bound, not an accessibility threshold: below 1.0 the
            // lines of a wrapped paragraph overlap. WCAG 2.1 SC 1.4.12
            // requires content survive a *user* setting line-height to
            // 1.5, not that a design system ship 1.5 — no leading floor
            // is asserted here or anywhere in this crate (RFC-068 §5).
            assert!(
                want_line_height > 1.0,
                "{name}: line_height {want_line_height} <= 1.0 — lines would overlap"
            );

            assert!(
                sizes_by_rank[rank].is_none(),
                "{name}: rank {rank} already used by another role — ranks must be a \
                 permutation of 0..6, one per role, not a coincidence"
            );
            sizes_by_rank[rank] = Some(size.0);
        }

        let sizes_in_visual_order: [f32; 6] = sizes_by_rank
            .map(|s| s.expect("every rank 0..6 must be claimed by exactly one role above"));
        assert!(
            sizes_in_visual_order.windows(2).all(|w| w[0] <= w[1]),
            "sizes are not monotonically non-decreasing in visual order: {sizes_in_visual_order:?}"
        );
    }

    /// **Each helper returns its own role's size and line height, whatever an application sets** (the register's W1-013 and
    /// W1-037). `size_and_line_height_helpers_match_their_own_role_exhaustively` reads `Tokens::light()`, where roles share
    /// values (two line heights of 1.3 and 1.2 among six), so a helper that read another role with the same value passed it.
    /// Here each of the six roles is given **a size and a line height no other role has**, on a preset clone, and each helper
    /// must return exactly its own; and **`body_small.size = 12.0`** (the book's example of an application redefining a role)
    /// is what `body_small_size` returns. Read at 100 % and at 200 % (RFC-144 step 2): at 200 % the sizes are doubled, the
    /// figures written here, and the line heights, which a scale does not touch, are the same. The drawn half of W1-037 is
    /// `caller_text.rs` `typography::a_redefined_body_small_draws_at_its_own_size`.
    #[test]
    fn each_helper_returns_its_own_role_when_every_role_differs() {
        use snora_design::TextScale;
        let mut t = Tokens::light();
        // Sizes and line heights no two roles share, and none equal to a preset's own.
        let set: [(&str, f32, f32); 6] = [
            ("body", 17.0, 1.41),
            ("body_small", 12.0, 1.53),
            ("label", 13.0, 1.17),
            ("title", 19.0, 1.33),
            ("heading", 23.0, 1.21),
            ("display", 31.0, 1.09),
        ];
        for (role, size, lh) in set {
            let r = match role {
                "body" => &mut t.typography.body,
                "body_small" => &mut t.typography.body_small,
                "label" => &mut t.typography.label,
                "title" => &mut t.typography.title,
                "heading" => &mut t.typography.heading,
                "display" => &mut t.typography.display,
                _ => unreachable!(),
            };
            r.size = size;
            r.line_height = lh;
        }
        for (scale, factor) in [(TextScale::Percent100, 1.0), (TextScale::Percent200, 2.0)] {
            let t = t.clone().with_text_scale(scale);
            let got: [(&str, Pixels, LineHeight); 6] = [
                ("body", body_size(&t), body_line_height(&t)),
                (
                    "body_small",
                    body_small_size(&t),
                    body_small_line_height(&t),
                ),
                ("label", label_size(&t), label_line_height(&t)),
                ("title", title_size(&t), title_line_height(&t)),
                ("heading", heading_size(&t), heading_line_height(&t)),
                ("display", display_size(&t), display_line_height(&t)),
            ];
            for ((role, size, lh), (name, got_size, got_lh)) in set.into_iter().zip(got) {
                assert_eq!(role, name);
                assert_eq!(
                    got_size,
                    Pixels(size * factor),
                    "{role}_size at {scale:?} is not the role's own size"
                );
                assert_eq!(
                    got_lh,
                    LineHeight::Relative(lh),
                    "{role}_line_height at {scale:?} is not the role's own line height"
                );
            }
            assert_eq!(
                body_small_size(&t),
                Pixels(12.0 * factor),
                "body_small redefined to 12, at {scale:?}"
            );
        }
    }

    /// **The line-height table's "against iced's 1.3", read from iced** (the register's W1-007, W1-010 and W1-031). The
    /// table's deltas are against iced's own default, which no test read: if iced moved it, the table would be false and
    /// nothing would fail. **`LineHeight::default()` is read here at run time**, and in every preset, at 100 % and 200 %:
    /// `title`'s line height equals it, `body` and `body_small` are above it (they add air), and `label`, `heading` and
    /// `display` are below it (they remove it). The drawn half of W1-010, that `title_line_height` changes nothing on screen,
    /// is `caller_text.rs` `typography::the_title_line_height_draws_the_same_as_none`.
    #[test]
    fn the_roles_stand_against_iceds_default_line_height_as_the_table_says() {
        use snora_design::TextScale;
        let LineHeight::Relative(default) = LineHeight::default() else {
            panic!(
                "iced's default line height is not relative: {:?}",
                LineHeight::default()
            );
        };
        let rel = |lh: LineHeight| match lh {
            LineHeight::Relative(v) => v,
            other => panic!("a helper returned an absolute line height: {other:?}"),
        };
        let mut checked = 0;
        for (name, preset) in Tokens::presets() {
            for scale in [TextScale::Percent100, TextScale::Percent200] {
                let t = preset.clone().with_text_scale(scale);
                assert_eq!(
                    rel(title_line_height(&t)),
                    default,
                    "{name} {scale:?}: title's line height is not iced's default"
                );
                for (role, lh) in [
                    ("body", body_line_height(&t)),
                    ("body_small", body_small_line_height(&t)),
                ] {
                    assert!(
                        rel(lh) > default,
                        "{name} {scale:?}: {role} does not add air over iced's {default}"
                    );
                }
                for (role, lh) in [
                    ("label", label_line_height(&t)),
                    ("heading", heading_line_height(&t)),
                    ("display", display_line_height(&t)),
                ] {
                    assert!(
                        rel(lh) < default,
                        "{name} {scale:?}: {role} does not remove air from iced's {default}"
                    );
                }
                checked += 1;
            }
        }
        assert!(checked >= 16, "only {checked} readings");
    }

    /// **A bad size is drawn at 16 px at any text scale, and a bad line height at 1.3** (the module's doc, and `Tokens`' page): a
    /// scale applies to the sizes an application sets, not to the fallback. A size past 1000 px, and a line height past 100, are
    /// held there. The figures are written here, not read from the module's constants.
    #[test]
    fn a_bad_size_is_16_px_and_a_bad_line_height_1_3_at_any_text_scale() {
        use snora_design::TextScale;
        for scale in TextScale::ALL {
            for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, -1.0, 0.0] {
                let mut t = Tokens::light();
                t.typography.body.size = bad;
                t.typography.body.line_height = bad;
                let t = t.with_text_scale(scale);
                assert_eq!(body_size(&t), Pixels(16.0), "size {bad} at {scale:?}");
                assert_eq!(
                    body_line_height(&t),
                    LineHeight::Relative(1.3),
                    "line height {bad} at {scale:?}"
                );
            }
        }
        let mut t = Tokens::light();
        t.typography.display.size = f32::MAX;
        t.typography.display.line_height = f32::MAX;
        assert_eq!(display_size(&t), Pixels(1000.0));
        assert_eq!(display_line_height(&t), LineHeight::Relative(100.0));
        // A good size passes through unchanged, at every scale.
        for scale in TextScale::ALL {
            let t = Tokens::light().with_text_scale(scale);
            assert_eq!(body_size(&t), Pixels(t.typography.body.size));
        }
    }
}
