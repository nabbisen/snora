//! Icon vocabulary.
//!
//! snora supports icons from multiple sources. Each source is gated behind
//! a Cargo feature so that unused icon backends are eliminated at compile
//! time (DCE) — no bundled asset blob you aren't using.
//!
//! | Source | Feature flag | Variant |
//! |--------|--------------|---------|
//! | Plain text (glyph / emoji) | always available | [`Icon::Text`] |
//! | Lucide icon set | `lucide-icons` | [`Icon::Lucide`] |
//! | Custom SVG file | `svg-icons` | [`Icon::Svg`] |
//!
//! When a feature is disabled, its variant does not exist in the enum at
//! all — the compiler will refuse code that references it, so there are no
//! runtime "unimplemented!" paths.
//!
//! # Matching on an `Icon`
//!
//! **`Icon` is `#[non_exhaustive]` (RFC-142): match it with a `_` arm.** A feature
//! turned on by *another crate* in your dependency graph adds a variant (Cargo
//! unifies features), and a match without a `_` arm then stops compiling although
//! you changed nothing. With the arm it is correct whichever features the graph turns on.
//!
//! # Fallback ergonomics
//!
//! `Icon` accepts `&str` / `String` conversions directly so that icon fields
//! in user code can degrade gracefully even with all features disabled:
//!
//! ```rust
//! # use snora_core::Icon;
//! let icon: Icon = "★".into();        // always works
//! let icon: Icon = String::from("★").into();
//! ```

/// An icon, with feature-gated source variants.
///
/// **`#[non_exhaustive]`: match it with a `_` arm** (RFC-142). A feature turned on by another crate in the
/// graph adds a variant, so a match that names only the variants your build has stops compiling when that
/// happens, though you changed nothing:
///
/// ```rust
/// # use snora_core::Icon;
/// fn is_text(icon: &Icon) -> bool {
///     match icon {
///         Icon::Text(_) => true,
///         _ => false, // Lucide, Svg, and whatever a feature adds
///     }
/// }
/// # assert!(is_text(&Icon::Text("★".into())));
/// ```
///
/// And without the arm it does not compile, **whichever features are on** (this is what keeps the attribute
/// from being removed: a build with no icon features has only `Text`, and would accept the match if `Icon` were
/// exhaustive):
///
/// ```rust,compile_fail,E0004
/// # use snora_core::Icon;
/// fn is_text(icon: &Icon) -> bool {
///     match icon {
///         Icon::Text(_) => true,
///     }
/// }
/// ```
///
/// See the crate-level documentation and the
/// [Icons guide](https://nabbisen.github.io/snora/guides/icons.html)
/// for the full discussion of when to use each variant.
///
/// Implements [`PartialEq`] when all active features support it.
/// `Icon::Text` and `Icon::Svg` are always comparable; `Icon::Lucide`
/// requires `lucide-icons` to expose `PartialEq` on the inner type.
/// If `lucide-icons` is enabled, a manual impl is used that compares the
/// enum discriminant only for the `Lucide` variant.
#[derive(Debug, Clone)]
#[cfg_attr(not(feature = "lucide-icons"), derive(PartialEq))]
#[non_exhaustive]
pub enum Icon {
    /// Renders the given string as text. The engine may choose its font
    /// and size; a single-glyph string acts as a tiny glyph icon.
    Text(String),

    /// A built-in Lucide icon. Requires the `lucide-icons` feature.
    ///
    /// **It is drawn as a glyph of the Lucide font, which the application
    /// must load** once, at start-up (`.font(snora::lucide::LUCIDE_FONT_BYTES)`
    /// on `iced::application`). Without it the icon draws as a stray glyph or
    /// a missing-glyph box.
    #[cfg(feature = "lucide-icons")]
    Lucide(lucide_icons::Icon),

    /// A custom SVG file loaded from disk. Requires the `svg-icons`
    /// feature. The engine is responsible for reading and rasterizing
    /// the file.
    ///
    /// **snora does not validate the path or the file.** It is read from
    /// disk at render time and parsed as SVG. If the path or the file can
    /// come from somewhere you do not control (a plugin, a user-installed
    /// theme, a download), validate it before constructing the `Icon`.
    ///
    /// **It keeps the file's own colours.** No theme or token recolours it,
    /// so its contrast is yours to check, in every theme you ship.
    #[cfg(feature = "svg-icons")]
    Svg(std::path::PathBuf),
}

/// Manual `PartialEq` when `lucide-icons` is active, since
/// `lucide_icons::Icon` does not derive `PartialEq` itself.
/// Two `Lucide` variants are considered equal only when they hold the
/// same discriminant value (compared via `as usize`).
#[cfg(feature = "lucide-icons")]
impl PartialEq for Icon {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Icon::Text(a), Icon::Text(b)) => a == b,
            (Icon::Lucide(a), Icon::Lucide(b)) => (*a as usize) == (*b as usize),
            #[cfg(feature = "svg-icons")]
            (Icon::Svg(a), Icon::Svg(b)) => a == b,
            _ => false,
        }
    }
}

impl From<&str> for Icon {
    fn from(s: &str) -> Self {
        Icon::Text(s.to_string())
    }
}

impl From<String> for Icon {
    fn from(s: String) -> Self {
        Icon::Text(s)
    }
}

#[cfg(feature = "lucide-icons")]
impl From<lucide_icons::Icon> for Icon {
    fn from(i: lucide_icons::Icon) -> Self {
        Icon::Lucide(i)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_icons_equal_when_same_string() {
        let a: Icon = "★".into();
        let b: Icon = "★".into();
        assert_eq!(a, b);
    }

    #[test]
    fn text_icons_not_equal_when_different_string() {
        let a: Icon = "★".into();
        let b: Icon = "☆".into();
        assert_ne!(a, b);
    }

    #[test]
    fn text_icon_from_string_vs_str() {
        let a: Icon = "hello".into();
        let b: Icon = String::from("hello").into();
        assert_eq!(a, b);
    }

    #[cfg(feature = "svg-icons")]
    #[test]
    fn svg_icons_equal_when_same_path() {
        let a = Icon::Svg(std::path::PathBuf::from("icons/foo.svg"));
        let b = Icon::Svg(std::path::PathBuf::from("icons/foo.svg"));
        assert_eq!(a, b);
    }

    #[cfg(feature = "svg-icons")]
    #[test]
    fn svg_icons_not_equal_when_different_path() {
        let a = Icon::Svg(std::path::PathBuf::from("icons/foo.svg"));
        let b = Icon::Svg(std::path::PathBuf::from("icons/bar.svg"));
        assert_ne!(a, b);
    }

    /// **A1-031: "when a feature is disabled, its variant does not exist in the enum at all"** (this file's own header; and
    /// `01-install.md`: "When a feature is disabled the corresponding `Icon` variant does not exist in the enum at all"). The enum is
    /// read from this file as text, and each variant that is not `Text` is
    /// **directly preceded** by the `#[cfg(feature = "..")]` of its own feature, written out here:
    ///
    /// | variant | the line above it |
    /// |---|---|
    /// | `Text` | none: it is always there |
    /// | `Lucide` | `#[cfg(feature = "lucide-icons")]` |
    /// | `Svg` | `#[cfg(feature = "svg-icons")]` |
    ///
    /// **The premise** is that these three are the variants read: a fourth, or a lost one, fails the first assertion, so a variant
    /// added without its row here is noticed, and so is a reader that read nothing.
    ///
    /// **What it would not catch:** a `cfg` that names the wrong feature but sits in the right place when the table is updated to
    /// agree (the table is the claim), and what `snora-widgets` does with a variant it has no arm for: its `_` arm draws nothing and
    /// does not panic, which `01-install.md` now says, and which `tests/icon_variants.rs` holds.
    #[test]
    fn each_non_text_variant_is_preceded_by_its_features_cfg() {
        let src = include_str!("icon.rs");
        let start = src.find("pub enum Icon {").expect("the enum");
        let body: Vec<&str> = src[start..].lines().take_while(|l| *l != "}").collect();
        // (variant, the cfg line directly above it, or None).
        let mut found: Vec<(String, Option<String>)> = Vec::new();
        for (i, line) in body.iter().enumerate() {
            let is_variant = line.starts_with("    ")
                && !line.starts_with("     ")
                && line
                    .trim_start()
                    .chars()
                    .next()
                    .is_some_and(char::is_uppercase);
            if !is_variant {
                continue;
            }
            let name: String = line
                .trim_start()
                .chars()
                .take_while(|c| c.is_alphanumeric())
                .collect();
            let above = body[i - 1].trim();
            found.push((name, above.starts_with("#[cfg(").then(|| above.to_owned())));
        }
        let want = [
            ("Text", None),
            ("Lucide", Some("#[cfg(feature = \"lucide-icons\")]")),
            ("Svg", Some("#[cfg(feature = \"svg-icons\")]")),
        ];
        let found: Vec<(&str, Option<&str>)> = found
            .iter()
            .map(|(n, c)| (n.as_str(), c.as_deref()))
            .collect();
        assert_eq!(
            found, want,
            "the enum's variants, each with the cfg directly above it, are not the table's"
        );
    }

    /// **A1-031, the other half: with no icon feature `Icon` has exactly one variant.** An exhaustive `match` is allowed inside
    /// the crate that defines a `#[non_exhaustive]` enum, and it compiles only if `Text` is the only variant. It does not compile,
    /// so this test is not built, under any build that has `lucide-icons` or `svg-icons`; and **it is run only in a build with neither**
    /// (`cargo test -p snora-core`, default features). In every other build the text-reading test above is the one that holds the claim.
    ///
    /// **What it would not catch:** a variant added with no `cfg` is a variant in this build too, and so *is* caught here. A variant
    /// with a `cfg` for a feature that does not exist (never on) would pass in this build; the text-reading test's table is what names
    /// the two features.
    #[cfg(not(any(feature = "lucide-icons", feature = "svg-icons")))]
    #[test]
    fn with_no_icon_feature_icon_has_exactly_one_variant() {
        fn only_text(icon: Icon) -> String {
            match icon {
                Icon::Text(s) => s,
            }
        }
        assert_eq!(only_text(Icon::Text("\u{2605}".into())), "\u{2605}");
    }
}
