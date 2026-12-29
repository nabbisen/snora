//! **`system-appearance`: adds [`appearance_changes`], a subscription that reads the system's color scheme and its contrast
//! preference, and on Linux the same D-Bus crates (zbus, through mundy) that iced's own `linux-theme-detection` brings, with
//! the three unmaintained-crate advisories (`RUSTSEC-2026-0370` to `-0372`) that this project accepts for them.** Leave this
//! feature and `linux-theme-detection` both off and neither is in your graph.
//!
//! Your application keeps an [`Appearance`] (a [`Scheme`] and a [`ContrastLevel`]); this feature tells it what the person has
//! chosen in their system, once at the start and again whenever they change it, so that the person sets their preference once,
//! in the system, and every application that follows it agrees:
//!
//! ```
//! use snora::design::{Appearance, ContrastLevel, Scheme};
//! use snora::system::{SystemAppearance, SystemContrast};
//!
//! // What your application draws with until the system answers, and whenever it has no preference:
//! const DEFAULT: Appearance = Appearance::new(Scheme::Light, ContrastLevel::Standard);
//!
//! // The system says: dark, and "more contrast" (an item of `appearance_changes()`):
//! let system = SystemAppearance::default()
//!     .with_scheme(Scheme::Dark)
//!     .with_contrast(SystemContrast::More);
//!
//! // `resolve` fills in what the system left open, from your default:
//! assert_eq!(system.resolve(DEFAULT), Appearance::new(Scheme::Dark, ContrastLevel::High));
//! // The system has no preference about either: the default stands.
//! assert_eq!(SystemAppearance::default().resolve(DEFAULT), DEFAULT);
//! ```
//!
//! In an application, the subscription and the one line that uses its items (not compiled here: `Message` and `self` are your
//! application's; the book's [System appearance](https://nabbisen.github.io/snora/guides/system-appearance.html) has the whole of it):
//!
//! ```ignore
//! fn subscription(&self) -> Subscription<Message> {
//!     snora::system::appearance_changes().map(Message::System)
//! }
//! // in `update`:  Message::System(system) => self.appearance = system.resolve(DEFAULT),
//! ```
//!
//! # What you can rely on
//!
//! - **Until the system answers, your default stands.** Give your application a default from the start: it is drawn with it until
//!   the first item arrives. When the system has answered before the first frame, that frame already shows its answer. A system that says nothing (no session bus, no desktop portal on Linux) is
//!   answered at once with "no preference" on both, and the default stands. A system that never replies gives **no item**, and
//!   nothing waits for one: the subscription has no timeout and holds nothing up.
//! - **Read the system once.** Do not also read `iced::system::theme` (or [`iced::theme::Mode`]) for the same purpose: two
//!   readers of one setting can disagree for a moment, and your window would be drawn by whichever spoke last.
//! - **A preference is "no preference" when the system has none, cannot say, or says something this feature does not report.**
//!   Never a guess: [`SystemAppearance::scheme`] is `None` and [`SystemAppearance::contrast`] is [`SystemContrast::NoPreference`].
//! - **Only a person's own setting is followed.** Nothing here sets anything in the system.
//!
//! What each platform reports, and which of those cells have been run on a real system, is the book's
//! [per-platform table](https://nabbisen.github.io/snora/guides/system-appearance.html).
//!
//! snora installs no subscription of its own: [`appearance_changes`] is a function **your** `subscription` calls.

use iced::futures::{Stream, StreamExt as _};
use snora_design::{Appearance, ContrastLevel, Scheme};

/// What the system's contrast preference asks of an application: nothing, or **more** contrast.
///
/// Two values, because that is what the platforms report in common: a request for more (macOS "Increase contrast", Windows High
/// Contrast, the desktop portal's `contrast`), and its absence. `#[non_exhaustive]`: a value may follow if a platform later
/// reports one that is not one of these two.
///
/// [`More`](Self::More) is **a request, not a level**: [`SystemAppearance::resolve`] makes it [`ContrastLevel::High`], the
/// top level, and never lowers anything.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SystemContrast {
    /// The system asks for nothing (it has no such setting, it is off, or the system did not say).
    #[default]
    NoPreference,
    /// The person asked the system for more contrast.
    More,
}

/// What the system said about the color scheme and the contrast: one value, both preferences, each with "no preference".
///
/// It is **not an [`Appearance`]**: an `Appearance` is what your application draws with and has no "no preference". A
/// `SystemAppearance` is what the person asked for, and [`resolve`](Self::resolve) fills in the rest from your default.
///
/// `#[non_exhaustive]`: a preference may be added. Build one in a test from [`Default`] (no preference on both) with
/// [`with_scheme`](Self::with_scheme) and [`with_contrast`](Self::with_contrast): a preference added later is a new `with_`
/// setter, and no signature here changes.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct SystemAppearance {
    /// `Some` when the system says light or dark; `None` when it has no preference, cannot say, or has not answered.
    pub scheme: Option<Scheme>,
    /// Whether the person asked the system for more contrast.
    pub contrast: SystemContrast,
}

impl SystemAppearance {
    /// This value with the system's scheme set to `scheme` (light or dark). For a test, or for an application that holds a system
    /// value before the system has answered; start from [`Default`], which is no preference on both.
    #[must_use]
    pub const fn with_scheme(mut self, scheme: Scheme) -> Self {
        self.scheme = Some(scheme);
        self
    }

    /// This value with the system's contrast preference set to `contrast`. Start from [`Default`], which is no preference on
    /// both.
    #[must_use]
    pub const fn with_contrast(mut self, contrast: SystemContrast) -> Self {
        self.contrast = contrast;
        self
    }

    /// The appearance to draw with: what the system asked for, and where it asked for nothing, `default`.
    ///
    /// | the system says | the result |
    /// |---|---|
    /// | a scheme (light or dark) | that scheme |
    /// | no scheme | `default`'s scheme |
    /// | [`SystemContrast::More`] | [`ContrastLevel::High`] |
    /// | [`SystemContrast::NoPreference`] | `default`'s contrast level |
    ///
    /// **`resolve` never lowers contrast:** `More` gives [`ContrastLevel::High`], the top level, so it is never below `default`'s
    /// (a `default` that is already `High` stays `High`); and `NoPreference` gives `default`'s own level, so an application whose
    /// default is `Enhanced` stays `Enhanced` when the system has no preference.
    ///
    /// ```
    /// use snora::design::{Appearance, ContrastLevel, Scheme};
    /// use snora::system::{SystemAppearance, SystemContrast};
    ///
    /// let default = Appearance::new(Scheme::Light, ContrastLevel::Enhanced);
    /// // No contrast preference: the default's level stays, whatever the scheme.
    /// let dark = SystemAppearance::default().with_scheme(Scheme::Dark);
    /// assert_eq!(dark.resolve(default), Appearance::new(Scheme::Dark, ContrastLevel::Enhanced));
    /// ```
    #[must_use]
    pub fn resolve(self, default: Appearance) -> Appearance {
        let scheme = self.scheme.unwrap_or(default.scheme);
        let contrast = match self.contrast {
            // `High` is the top level, so this can only raise or keep. If a level above it is ever added, this line is the one
            // that must change with it (and a test fails: `more_never_lowers_any_default`).
            SystemContrast::More => ContrastLevel::High,
            SystemContrast::NoPreference => default.contrast,
        };
        Appearance::new(scheme, contrast)
    }
}

/// What the system says about the color scheme and the contrast: the current value first, then one item for each change the
/// person makes.
///
/// **Install it in your `subscription` and map it to a message** (the module's page shows the two lines); keep the
/// [`SystemAppearance`] it gives, or resolve it at once with [`resolve`](SystemAppearance::resolve). It is read with mundy's
/// `stream`, so one item is given only when a value differs from the one before it: the same value twice is one item.
///
/// - **Until the system answers, your default stands.** If it does not answer, there is no item (see the module's page).
/// - **It reads the system's preferences and sets nothing.**
/// - **Read the system once:** do not also read `iced::system::theme`.
// The one subscription in the snora crates, and the application installs it: snora installs none (`keyboard.md`).
// `scripts/clippy-claims/clippy.toml` disallows `iced::Subscription` and `iced::Subscription::run`, and CI's "snora draws no iced
// button and installs no subscription" step reads it with `--cfg clippy_claims`. Under that cfg this is an `expect`, so that a
// config the step failed to read leaves the expectation unfulfilled and fails the step; in every other build there is no config
// and no attribute.
#[cfg_attr(
    clippy_claims,
    expect(
        clippy::disallowed_types,
        clippy::disallowed_methods,
        reason = "the function the application calls to install the system-appearance reader; the only one"
    )
)]
pub fn appearance_changes() -> iced::Subscription<SystemAppearance> {
    iced::Subscription::run(reader)
}

/// The reader: mundy's `stream` of the two preferences, as [`SystemAppearance`]. A plain function so that `Subscription::run`
/// can identify it, and so that the tests drive the very stream the subscription runs.
///
/// Creating the stream does nothing: connecting to the system and the first read happen when it is first polled, on iced's
/// executor and not on the thread that draws, so a system that never answers stalls nothing.
fn reader() -> impl Stream<Item = SystemAppearance> {
    mundy::Preferences::stream(mundy::Interest::ColorScheme | mundy::Interest::Contrast).map(
        |preferences| {
            // A literal, not the setters: a preference added to the struct is a compile error here until this reads it.
            SystemAppearance {
                scheme: scheme_from(preferences.color_scheme),
                contrast: contrast_from(preferences.contrast),
            }
        },
    )
}

/// mundy's color scheme, as the preference this feature reports: light and dark are themselves, "no preference" is `None`.
fn scheme_from(scheme: mundy::ColorScheme) -> Option<Scheme> {
    match scheme {
        mundy::ColorScheme::Light => Some(Scheme::Light),
        mundy::ColorScheme::Dark => Some(Scheme::Dark),
        // `NoPreference`, and anything mundy may add: no guess.
        _ => None,
    }
}

/// mundy's contrast, as the request this feature reports: `More` is `More`; every other value is "no preference". mundy builds
/// `Less` only in its web backend and `Custom` in none, and snora reports no `Less` (RFC-144 step 3, Q-3).
fn contrast_from(contrast: mundy::Contrast) -> SystemContrast {
    match contrast {
        mundy::Contrast::More => SystemContrast::More,
        _ => SystemContrast::NoPreference,
    }
}

#[cfg(test)]
mod tests;
