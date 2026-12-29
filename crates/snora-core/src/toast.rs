//! Toast notifications.
//!
//! A toast is a small, auto-stackable notification that appears anchored to
//! one corner of the window, or to the middle of its top or bottom edge. snora's toast contract carries **both** the
//! visible payload (title, body, intent) and the **lifetime policy**,
//! moving TTL management from user code into the framework.
//!
//! # Lifetime policy
//!
//! Each [`Toast`] declares a [`ToastLifetime`]:
//!
//! * [`ToastLifetime::Transient`] — the toast auto-dismisses after the
//!   given `Duration`: the engine keeps its time and publishes its
//!   `on_dismiss`, on which the application removes it (0.70, RFC-148).
//! * [`ToastLifetime::Persistent`] — the toast remains until the user
//!   clicks the close button.

use std::time::{Duration, Instant};

/// Semantic intent of a notification.
///
/// Engines map intents to colors using the current theme. `Debug` is kept
/// intentionally separate from `Info` so that diagnostic noise can be styled
/// distinctly (or suppressed) without changing intent at every call site.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ToastIntent {
    /// Diagnostic information for developers. Lower priority than `Info`,
    /// styled distinctly so that diagnostic noise can be visually separated
    /// (or filtered out) without changing intent at every call site.
    Debug,
    /// Neutral information.
    Info,
    /// A positive outcome — completed action, saved file, sent message.
    Success,
    /// Something the user should notice but is not an error.
    Warning,
    /// A failure. [`Toast::new`] makes this [`ToastLifetime::Persistent`]
    /// by default, so the user must acknowledge it rather than risk
    /// missing it (RFC-113).
    Error,
}

impl std::fmt::Display for ToastIntent {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            ToastIntent::Debug => "Debug",
            ToastIntent::Info => "Info",
            ToastIntent::Success => "Success",
            ToastIntent::Warning => "Warning",
            ToastIntent::Error => "Error",
        };
        f.write_str(s)
    }
}

/// Where the toast stack anchors within the window.
///
/// Positions are expressed in **logical** terms (`Start` / `End`) along the
/// horizontal axis, so they automatically mirror under
/// [`crate::LayoutDirection::Rtl`] without per-application changes — the
/// same ABDD principle that governs sidebars and header end-controls.
///
/// # Choosing a position
///
/// * [`TopEnd`] (default) — top-right under LTR, top-left under RTL.
///   Recommended for application-internal notifications because the bottom
///   half of the window is typically reserved for primary content
///   (previews, editors, lists).
/// * [`BottomEnd`] — bottom-right under LTR. Matches the OS-level
///   notification center convention on macOS / GNOME / Windows.
/// * [`TopStart`] / [`BottomStart`] — opposite horizontal edges from the
///   `End` variants.
/// * [`TopCenter`] / [`BottomCenter`] — centered horizontally. Useful for
///   modal-feeling messages.
///
/// # Stack growth direction
///
/// New toasts are inserted so that the **most recent toast is closest to
/// the anchor edge**:
///
/// * `Top*`: the newest sits closest to the top edge, so a new toast
///   appears *above* the older ones and pushes them down.
/// * `Bottom*`: the newest sits closest to the bottom edge, so a new toast
///   appears *below* the older ones and pushes them up.
///
/// The engine is responsible for honoring this invariant; applications
/// only push to the back of their `Vec<Toast<_>>` in chronological order.
///
/// [`TopEnd`]: ToastPosition::TopEnd
/// [`BottomEnd`]: ToastPosition::BottomEnd
/// [`TopStart`]: ToastPosition::TopStart
/// [`BottomStart`]: ToastPosition::BottomStart
/// [`TopCenter`]: ToastPosition::TopCenter
/// [`BottomCenter`]: ToastPosition::BottomCenter
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ToastPosition {
    /// LTR=top-right, RTL=top-left. The default.
    #[default]
    TopEnd,
    /// LTR=top-left, RTL=top-right.
    TopStart,
    /// Horizontally centered, anchored to the top edge.
    TopCenter,
    /// LTR=bottom-right, RTL=bottom-left.
    BottomEnd,
    /// LTR=bottom-left, RTL=bottom-right.
    BottomStart,
    /// Horizontally centered, anchored to the bottom edge.
    BottomCenter,
}

impl ToastPosition {
    /// Whether this position anchors to the *top* edge of the window.
    /// Engines use this to decide stack growth direction (top anchors grow
    /// downward; bottom anchors grow upward).
    ///
    /// # Example
    ///
    /// ```
    /// use snora_core::ToastPosition;
    ///
    /// assert!(ToastPosition::TopEnd.is_top());
    /// assert!(ToastPosition::TopCenter.is_top());
    /// assert!(!ToastPosition::BottomEnd.is_top());
    /// ```
    #[must_use]
    pub fn is_top(self) -> bool {
        matches!(
            self,
            ToastPosition::TopEnd | ToastPosition::TopStart | ToastPosition::TopCenter
        )
    }

    /// Whether this position anchors to the *bottom* edge of the window.
    ///
    /// Always the inverse of [`Self::is_top`].
    #[must_use]
    pub fn is_bottom(self) -> bool {
        !self.is_top()
    }
}

/// The floor under [`ToastLifetime::reading_time`], in seconds.
///
/// Below this a toast is a flicker rather than a message, however
/// little it says: the reader has to notice it, move their eyes to it
/// and read it, and the first two of those do not get shorter when the
/// text does (RFC-113).
const MINIMUM_READING_SECONDS: usize = 6;

/// Auto-dismiss policy for a toast.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToastLifetime {
    /// The toast is removed once it has been shown for this long **with nobody on it**:
    /// the stack counts from when it first shows the toast, pauses while keyboard focus
    /// or the pointer is on it, and starts the count again when the reader leaves.
    /// `created_at` is not read.
    Transient(Duration),
    /// Toast stays until the user clicks the close button.
    /// Use sparingly: for what the reader must acknowledge. An error is persistent by default.
    Persistent,
}

impl ToastLifetime {
    /// How long a toast of this length should stay, by RFC-113's rule:
    ///
    /// > Two seconds to notice it, plus one second for every six
    /// > characters of title and message, rounded up, and never less
    /// > than six seconds.
    ///
    /// `n` counts `char`s, not bytes, so the figure is about how much
    /// there is to read rather than how it is encoded — which matters
    /// most for the scripts that say the most per character.
    ///
    /// The arithmetic is integral, so the rounding is exact rather than
    /// a float that happens to land right.
    ///
    /// # Examples
    ///
    /// RFC-113's four worked cases:
    ///
    /// ```
    /// use snora_core::ToastLifetime;
    /// use std::time::Duration;
    ///
    /// // 29 characters -> 2 + ceil(29 / 6) = 7s
    /// assert_eq!(
    ///     ToastLifetime::reading_time("Saved", "Your changes are stored."),
    ///     ToastLifetime::Transient(Duration::from_secs(7)),
    /// );
    ///
    /// // 16 characters -> 2 + ceil(16 / 6) = 5s, raised to the 6s floor
    /// assert_eq!(
    ///     ToastLifetime::reading_time("保存しました", "変更を保存しました。"),
    ///     ToastLifetime::Transient(Duration::from_secs(6)),
    /// );
    ///
    /// // 26 characters -> 2 + ceil(26 / 6) = 7s
    /// assert_eq!(
    ///     ToastLifetime::reading_time("接続できませんでした", "ネットワークを確認してください。"),
    ///     ToastLifetime::Transient(Duration::from_secs(7)),
    /// );
    ///
    /// // 120 characters -> 2 + ceil(120 / 6) = 22s
    /// assert_eq!(
    ///     ToastLifetime::reading_time(&"x".repeat(20), &"y".repeat(100)),
    ///     ToastLifetime::Transient(Duration::from_secs(22)),
    /// );
    /// ```
    #[must_use]
    pub fn reading_time(title: &str, message: &str) -> Self {
        let n = title.chars().count() + message.chars().count();
        // `div_ceil` rather than a float: the rule says "rounded up",
        // and this is that, not an approximation of it.
        let seconds = (2 + n.div_ceil(6)).max(MINIMUM_READING_SECONDS);
        ToastLifetime::Transient(Duration::from_secs(seconds as u64))
    }

    /// Convenience constructor for a transient lifetime in whole seconds.
    #[must_use]
    pub const fn seconds(secs: u64) -> Self {
        ToastLifetime::Transient(Duration::from_secs(secs))
    }

    /// Convenience constructor for a transient lifetime in milliseconds.
    #[must_use]
    pub const fn millis(ms: u64) -> Self {
        ToastLifetime::Transient(Duration::from_millis(ms))
    }
}

/// A toast notification.
///
/// **Where focus goes when a toast goes (RFC-120).** A toast's × is its only
/// focus target. If it had focus and the toast is closed, focus moves to the
/// **next toast's ×**, or else the **previous toast's ×**; with no toast left,
/// nothing is focused, and never a control on the page beneath. Toasts are known
/// by their `id`, so **a toast that expires or is closed elsewhere leaves focus on
/// the toast it was on.** (Which toast is "next" is Tab order: the stack's
/// layout order.)
///
/// If your container is left with no control in it, snora cannot tell that it is still
/// there, and treats it as gone: focus moves to the nearest control in the container
/// around it.
///
/// `Message` is your application's top-level message type. The `on_dismiss`
/// message means **this toast is over**: it is published when the user presses
/// the toast's close button, and when a transient toast's time is up (0.70,
/// RFC-148). Remove the toast on it.
#[derive(Debug, Clone)]
pub struct Toast<Message: Clone> {
    /// Application-assigned id. snora does not interpret or generate ids;
    /// the application is the source of truth. Typically a monotonically
    /// increasing `u64`.
    pub id: u64,
    /// Heading line — typically a few words. (Drawn at the `title` role on the design path and with no weight of its
    /// own; only the header's title is bold.)
    pub title: String,
    /// Body text — one or two short sentences, explaining the situation.
    pub message: String,
    /// Semantic category (`Info`, `Success`, `Warning`, …). Resolved to a
    /// theme color by the engine.
    pub intent: ToastIntent,
    /// Auto-dismiss policy.
    ///
    /// [`Toast::new`] sets this by intent (RFC-113): an
    /// [`ToastIntent::Error`] is [`ToastLifetime::Persistent`], and
    /// every other intent gets
    /// [`ToastLifetime::reading_time`] for its own title and message.
    pub lifetime: ToastLifetime,
    /// When this toast was made: [`Toast::new`] sets it. **snora does not read it** (RFC-148): the
    /// toast stack keeps its own time, from when the toast is first shown. It is yours to read, for
    /// example to show how old a toast is.
    pub created_at: Instant,
    /// Published when the user presses the close button, and when a transient
    /// toast's time is up.
    pub on_dismiss: Message,
}

impl<Message: Clone> Toast<Message> {
    /// Build a new toast with `created_at` set to [`Instant::now()`].
    ///
    /// This constructor takes the mandatory fields positionally and
    /// chooses the lifetime by intent (RFC-113):
    ///
    /// - an [`ToastIntent::Error`] is [`ToastLifetime::Persistent`],
    ///   because an error that vanishes unread is an error the user
    ///   never had;
    /// - every other intent gets [`ToastLifetime::reading_time`] for
    ///   its own title and message, so a longer message stays longer.
    ///
    /// Use [`Self::with_lifetime`] or [`Self::persistent`] to override.
    ///
    /// # Example
    ///
    /// ```
    /// use snora_core::{Toast, ToastIntent};
    ///
    /// #[derive(Clone, Debug)]
    /// enum Msg { DismissToast(u64) }
    ///
    /// let toast = Toast::new(
    ///     /* id */       1,
    ///     /* intent */   ToastIntent::Success,
    ///     /* title */    "Saved",
    ///     /* message */  "Your changes are stored.",
    ///     /* on_dismiss */ Msg::DismissToast(1),
    /// );
    /// assert_eq!(toast.id, 1);
    /// assert_eq!(toast.title, "Saved");
    /// assert_eq!(toast.intent, ToastIntent::Success);
    /// ```
    pub fn new(
        id: u64,
        intent: ToastIntent,
        title: impl Into<String>,
        message: impl Into<String>,
        on_dismiss: Message,
    ) -> Self {
        let title = title.into();
        let message = message.into();
        // Computed after the conversions, so the count is of the text
        // that will actually be shown.
        let lifetime = match intent {
            // An error that vanishes unread is an error the user never
            // had (RFC-113).
            ToastIntent::Error => ToastLifetime::Persistent,
            _ => ToastLifetime::reading_time(&title, &message),
        };
        Self {
            id,
            title,
            message,
            intent,
            lifetime,
            created_at: Instant::now(),
            on_dismiss,
        }
    }

    /// Override the lifetime.
    #[must_use]
    pub fn with_lifetime(mut self, lifetime: ToastLifetime) -> Self {
        self.lifetime = lifetime;
        self
    }

    /// Make this toast persistent (never auto-dismiss).
    ///
    /// Use for what the reader must explicitly acknowledge, such as "Disk
    /// almost full". An error is persistent already; news that can be missed
    /// ("Export complete") is better left to [`ToastLifetime::reading_time`].
    ///
    /// # Example
    ///
    /// ```
    /// use snora_core::{Toast, ToastIntent, ToastLifetime};
    ///
    /// #[derive(Clone, Debug)]
    /// enum Msg { DismissToast(u64) }
    ///
    /// let toast = Toast::new(
    ///     1, ToastIntent::Info, "Exported", "Done.", Msg::DismissToast(1),
    /// )
    /// .persistent();
    /// assert_eq!(toast.lifetime, ToastLifetime::Persistent);
    /// ```
    #[must_use]
    pub fn persistent(mut self) -> Self {
        self.lifetime = ToastLifetime::Persistent;
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// RFC-113 R-1: an error must not vanish on its own.
    ///
    /// **What it would not catch:** a stack that dismisses a persistent toast anyway
    /// (`snora`'s `a_persistent_toast_never_expires_and_asks_for_nothing` draws one).
    #[test]
    fn a_default_error_is_persistent() {
        let t = Toast::new(1, ToastIntent::Error, "Failed", "Could not save.", ());
        assert_eq!(t.lifetime, ToastLifetime::Persistent);
    }

    /// RFC-113 R-1: the countdown follows how much there is to read.
    ///
    /// 120 characters, so the rule gives 2 s + 120 / 6 = 22 s.
    ///
    /// **What it would not catch:** a stack that keeps a time other than the toast's lifetime
    /// (`snora`'s `toast_countdown.rs` holds that).
    #[test]
    fn a_default_toast_lasts_as_long_as_it_takes_to_read() {
        let title = "x".repeat(20);
        let message = "y".repeat(100);
        let t = Toast::new(1, ToastIntent::Info, title, message, ());
        assert_eq!(
            t.lifetime,
            ToastLifetime::Transient(Duration::from_secs(22)),
            "a 120-character toast"
        );
    }

    /// Every non-Error intent takes the reading time, not a constant.
    #[test]
    fn every_other_intent_takes_its_reading_time() {
        for intent in [
            ToastIntent::Debug,
            ToastIntent::Info,
            ToastIntent::Success,
            ToastIntent::Warning,
        ] {
            let t = Toast::new(1, intent, "Saved", "Your changes are stored.", ());
            assert_eq!(
                t.lifetime,
                ToastLifetime::reading_time("Saved", "Your changes are stored."),
                "{intent:?} did not take its reading time",
            );
        }
    }

    /// The floor, and that it is a floor rather than the whole rule.
    #[test]
    fn reading_time_has_a_floor_of_six_seconds() {
        assert_eq!(
            ToastLifetime::reading_time("", ""),
            ToastLifetime::Transient(Duration::from_secs(6)),
        );
        // 16 characters would give 5s without the floor.
        assert_eq!(
            ToastLifetime::reading_time("保存しました", "変更を保存しました。"),
            ToastLifetime::Transient(Duration::from_secs(6)),
        );
        // 25 characters clears it: 2 + ceil(25/6) = 7.
        assert_eq!(
            ToastLifetime::reading_time(&"x".repeat(25), ""),
            ToastLifetime::Transient(Duration::from_secs(7)),
        );
    }

    /// `n` counts characters, not bytes: the same number of characters
    /// gets the same time whatever the script costs to encode.
    #[test]
    fn reading_time_counts_characters_not_bytes() {
        let ascii = "x".repeat(30);
        let japanese = "あ".repeat(30);
        assert_eq!(
            japanese.len(),
            ascii.len() * 3,
            "the fixture is not what it claims"
        );
        assert_eq!(
            ToastLifetime::reading_time(&japanese, ""),
            ToastLifetime::reading_time(&ascii, ""),
        );
    }

    #[test]
    fn default_toast_position_is_top_end() {
        assert_eq!(ToastPosition::default(), ToastPosition::TopEnd);
    }

    #[test]
    fn top_positions_classify_as_top() {
        assert!(ToastPosition::TopEnd.is_top());
        assert!(ToastPosition::TopStart.is_top());
        assert!(ToastPosition::TopCenter.is_top());
        assert!(!ToastPosition::BottomEnd.is_top());
        assert!(!ToastPosition::BottomStart.is_top());
        assert!(!ToastPosition::BottomCenter.is_top());
    }

    #[test]
    fn is_top_and_is_bottom_partition() {
        for pos in [
            ToastPosition::TopEnd,
            ToastPosition::TopStart,
            ToastPosition::TopCenter,
            ToastPosition::BottomEnd,
            ToastPosition::BottomStart,
            ToastPosition::BottomCenter,
        ] {
            assert_ne!(pos.is_top(), pos.is_bottom());
        }
    }

    /// **A1-071: reading time "counts characters, not words, so Japanese and Chinese text, which has no spaces, gets the same
    /// margin"** (`04-toasts.md`, "How long \"as long as it takes to read\" is"; RFC-113). The unit is the Unicode scalar (`char`), so
    /// the same 60 characters give 2 + 60 / 6 = 12 s however they are written: Chinese with no space in it, ASCII as one word, ASCII
    /// as twelve words, a title and a message of 30 each, a combining sequence ("e" and U+0301 is two characters) and an emoji
    /// sequence (three people joined by two zero-width joiners is five). The premise for each fixture is asserted: it is 60 `char`s,
    /// and counted by the rule a word count (or a grapheme count) would use, it is not 60. `reading_time_counts_characters_not_bytes`
    /// holds bytes against characters with one Japanese fixture; this holds the sentence's two other rivals, words and graphemes,
    /// and Chinese.
    ///
    /// **What it would not catch:** a change of the 2 s, the 6 characters or the 6 s floor (the other tests here hold them); a rule that
    /// counts `char`s of the title and message but also something else (a constant added to both sides of every comparison cancels).
    #[test]
    fn reading_time_counts_characters_not_words_and_scalars_not_graphemes() {
        let secs = |title: &str, message: &str| match ToastLifetime::reading_time(title, message) {
            ToastLifetime::Transient(d) => d.as_secs(),
            other => panic!("reading_time gave {other:?}, not a transient lifetime"),
        };
        let chinese = "你好世界".repeat(15);
        let one_word = "x".repeat(60);
        let twelve_words = "word ".repeat(12);
        let combining = "e\u{301}".repeat(30);
        let family = "\u{1F468}\u{200D}\u{1F469}\u{200D}\u{1F467}".repeat(12);
        for (what, text) in [
            ("Chinese", &chinese),
            ("one ASCII word", &one_word),
            ("twelve ASCII words", &twelve_words),
            ("30 combining sequences", &combining),
            ("12 emoji family sequences", &family),
        ] {
            assert_eq!(
                text.chars().count(),
                60,
                "the premise: the {what} fixture is 60 chars"
            );
        }
        // The premises that make each rival a different rule on these fixtures.
        assert_eq!(
            chinese.split_whitespace().count(),
            1,
            "the premise: a word count reads Chinese as one word"
        );
        assert_eq!(twelve_words.split_whitespace().count(), 12);
        assert_eq!(
            combining.chars().filter(|c| c.is_alphabetic()).count(),
            30,
            "the premise: 30 graphemes, 60 chars"
        );
        assert_eq!(
            family.chars().filter(|c| *c == '\u{200D}').count(),
            24,
            "the premise: 12 graphemes, 60 chars"
        );

        for (what, text) in [
            ("Chinese", &chinese),
            ("one ASCII word", &one_word),
            ("twelve ASCII words", &twelve_words),
            ("30 combining sequences", &combining),
            ("12 emoji family sequences", &family),
        ] {
            assert_eq!(
                secs(text, ""),
                12,
                "{what}: 60 characters are 2 + 60 / 6 = 12 s"
            );
            assert_eq!(secs("", text), 12, "{what}: as a message, the same");
        }
        assert_eq!(
            secs(&"\u{4F60}".repeat(30), &"\u{597D}".repeat(30)),
            12,
            "a title and a message of 30 characters each are counted together"
        );
    }
}
