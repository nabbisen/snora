//! Dialogs and edge-anchored sheets — the modal overlay surfaces.
//!
//! Both overlay types are **pure content carriers**. They do not own close
//! handlers: how each closes is said in the call that shows it
//! ([`crate::AppLayout::dialog`], [`crate::AppLayout::sheet`]), by one of the three names of
//! [`Closes`], so that the choice is always written where the overlay is shown.
//!
//! # Sheets
//!
//! A [`Sheet`] is a panel anchored to one of the four window
//! edges ([`SheetEdge`]) and occupies a configurable size ([`SheetSize`])
//! along the perpendicular axis. The engine resolves the enums to concrete
//! pixels at render time, so this module remains iced-free.
//!
//! [`SheetSize`] is interpreted *along the axis perpendicular to the
//! anchor edge*:
//!
//! * For [`SheetEdge::Top`] / [`SheetEdge::Bottom`] the size is a height
//!   (vertical).
//! * For [`SheetEdge::Start`] / [`SheetEdge::End`] the size is a width
//!   (horizontal).
//!
//! This is intentional: a single `SheetSize::Half` reads naturally as
//! "half of the relevant axis" no matter which edge the sheet attaches to.
//!
//! The size is the sheet's **at 16 px body text**. See [`SheetSize`] for how it grows with larger
//! text, and [`Sheet`] for what scrolls.

use std::marker::PhantomData;

/// A modal dialog.
///
/// The engine centers the content on the screen and paints a dim backdrop around it.
/// How it closes is the [`Closes`] given with it to [`crate::AppLayout::dialog`].
///
/// The `Message` type parameter is preserved for future extension (e.g.
/// per-dialog animations or lifecycle hooks) without breaking API shape.
///
/// On the engine path a dialog has no card of its own: put its content on a container with
/// the theme's background. A control or text placed directly on the dim may not be legible,
/// and its focus ring may fall under 3:1. (A [`Sheet`] is different: the engine draws its
/// surface.)
pub struct Dialog<Node, Message> {
    /// The dialog body content. The engine centers this in the window and
    /// paints the dim backdrop around it.
    pub content: Node,
    _marker: PhantomData<Message>,
}

impl<Node, Message> Dialog<Node, Message> {
    /// Wrap a content node as a dialog.
    pub fn new(content: Node) -> Self {
        Self {
            content,
            _marker: PhantomData,
        }
    }
}

/// **How a dialog or a sheet closes**, written where it is shown: the second argument of
/// [`AppLayout::dialog`](crate::AppLayout::dialog) and [`AppLayout::sheet`](crate::AppLayout::sheet).
///
/// There is no default and no call without it, so the choice is always made on purpose. Without
/// it, a dialog that nothing closes would look the same as a forgotten line.
///
/// **When to choose each:**
///
/// * [`OutsideOrEscape`](Closes::OutsideOrEscape): the ordinary case. A panel of options or
///   details that a reader may leave at once, by a click on the dim or by Escape.
/// * [`EscapeOnly`](Closes::EscapeOnly): a question that a stray click must not answer ("Discard
///   your changes?"), which a reader who means it can still leave with the keyboard.
/// * [`FromInside`](Closes::FromInside): a dialog that must be answered, such as one that is open
///   while something is saved. **Put a control in it that closes it.** Neither Escape nor a click
///   outside does anything, and the reader who uses only the keyboard needs that control to be
///   reachable by Tab.
///
/// **With a dialog and a sheet open, the upper one answers alone**: Escape and a click outside
/// publish the dialog's message, or nothing where the dialog is `FromInside`, and never the
/// sheet's beneath it, which is covered. The next Escape, once the application has closed the
/// dialog, is the sheet's.
///
/// A click on the dim never reaches the page, whichever name is chosen, and neither does the
/// wheel: only what is published differs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Closes<Message> {
    /// A click outside the dialog or sheet, and Escape, publish the message.
    OutsideOrEscape(Message),
    /// Escape publishes the message. A click outside does nothing: for a question that a stray
    /// click must not answer.
    EscapeOnly(Message),
    /// Neither Escape nor a click outside does anything: it closes from inside only. Put a
    /// control in it that closes it.
    FromInside,
}

/// Which window edge a sheet attaches to.
///
/// `Start` / `End` are logical, mirroring under
/// [`crate::LayoutDirection::Rtl`] just like every other axis-aligned
/// vocabulary in snora. `Top` / `Bottom` are direction-independent.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum SheetEdge {
    /// Along the bottom of the window. The historical default;
    /// matches the "drawer from below" idiom.
    #[default]
    Bottom,
    /// Along the top of the window.
    Top,
    /// Along the logical start edge (LTR=left, RTL=right).
    Start,
    /// Along the logical end edge (LTR=right, RTL=left).
    End,
}

impl SheetEdge {
    /// Whether this edge anchors along the **vertical** axis.
    /// `true` for `Top` / `Bottom`; `false` for `Start` / `End`.
    ///
    /// # Example
    ///
    /// ```
    /// use snora_core::SheetEdge;
    ///
    /// assert!(SheetEdge::Top.is_vertical());
    /// assert!(SheetEdge::Bottom.is_vertical());
    /// assert!(!SheetEdge::Start.is_vertical());
    /// ```
    #[must_use]
    pub fn is_vertical(self) -> bool {
        matches!(self, SheetEdge::Top | SheetEdge::Bottom)
    }

    /// Whether this edge anchors along the **horizontal** axis.
    /// `true` for `Start` / `End`; `false` for `Top` / `Bottom`.
    ///
    /// Always the inverse of [`Self::is_vertical`].
    #[must_use]
    pub fn is_horizontal(self) -> bool {
        !self.is_vertical()
    }
}

/// The size of a sheet along the axis perpendicular to its anchor edge: **its size at 16 px body
/// text, grown in proportion with larger text, up to the window less one target.**
///
/// * For a top- or bottom-anchored sheet, `SheetSize` is a height. Such a sheet also grows to its
///   content, to the same limit.
/// * For a start- or end-anchored sheet, `SheetSize` is a width. Its content does not widen it.
///
/// The body text is the tokens' `body` size on the design path and the application's
/// `default_text_size` otherwise. At 32 px a `Half` sheet takes the whole window less one target;
/// at 16 px or less it is half. One target is the larger of 24 px, one and a half times the body
/// text and, on the design path, `targets.min`; the strip of that size left beside the sheet is the
/// dim backdrop, where a click still closes the sheet. A size declared larger than the limit is not
/// made smaller.
///
/// **What snora does not promise:** that a row wider than the sheet fits it. Wrap it.
///
/// Nor does a sheet grow to or scroll **content built from the height it is offered** (iced's
/// `responsive`), which is given the sheet's height: give it a scroll area of its own. One form of
/// it is not recognised: a height breakpoint whose two forms hold the same widgets and differ only
/// in their sizes. Where the roomy form is taller than the sheet, it is the one shown, and the
/// sheet grows to it or scrolls it.
///
/// Use the named variants for canonical proportions; use [`SheetSize::Ratio`]
/// for arbitrary fractions (clamped to `0.0..=1.0`); use [`SheetSize::Pixels`]
/// for a size that does not follow the window (discouraged for responsive apps).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SheetSize {
    /// 33 % of the window's relevant axis at 16 px body text: the default "drawer" size.
    OneThird,
    /// 50 % of the window's relevant axis at 16 px body text.
    Half,
    /// 67 % of the window's relevant axis at 16 px body text.
    TwoThirds,
    /// An arbitrary fraction of the window's relevant axis at 16 px body text. Values outside
    /// `0.0..=1.0` are clamped by the engine.
    Ratio(f32),
    /// Logical pixels at 16 px body text, whatever the window's size (a window smaller than this
    /// holds the sheet to its own size). Larger text makes it larger in proportion. Only use it
    /// when the content has a natural size that does not follow the window.
    Pixels(f32),
}

impl SheetSize {
    /// The default size — one-third of the window.
    pub const DEFAULT: SheetSize = SheetSize::OneThird;

    /// Resolve to a fraction of the relevant axis, if this variant
    /// expresses one. Returns `None` for [`SheetSize::Pixels`].
    ///
    /// # Example
    ///
    /// ```
    /// use snora_core::SheetSize;
    ///
    /// assert_eq!(SheetSize::Half.as_ratio(), Some(0.5));
    /// assert_eq!(SheetSize::Ratio(1.5).as_ratio(), Some(1.0)); // clamped
    /// assert_eq!(SheetSize::Pixels(240.0).as_ratio(), None);
    /// ```
    #[must_use]
    pub fn as_ratio(self) -> Option<f32> {
        match self {
            SheetSize::OneThird => Some(1.0 / 3.0),
            SheetSize::Half => Some(0.5),
            SheetSize::TwoThirds => Some(2.0 / 3.0),
            SheetSize::Ratio(r) => Some(r.clamp(0.0, 1.0)),
            SheetSize::Pixels(_) => None,
        }
    }

    /// Resolve to a pixel value, if this variant expresses one.
    /// Returns `None` for the ratio-based variants.
    ///
    /// # Example
    ///
    /// ```
    /// use snora_core::SheetSize;
    ///
    /// assert_eq!(SheetSize::Pixels(280.0).as_pixels(), Some(280.0));
    /// assert_eq!(SheetSize::Half.as_pixels(), None);
    /// ```
    #[must_use]
    pub fn as_pixels(self) -> Option<f32> {
        match self {
            SheetSize::Pixels(p) => Some(p),
            _ => None,
        }
    }
}

/// A panel anchored to one of the window edges.
///
/// No transition or animation is applied — the engine renders the sheet
/// at its final position immediately.
///
/// Like [`Dialog`], a sheet is content only. The dim backdrop and its
/// outside-click-to-close behavior are owned by the parent [`crate::AppLayout`].
///
/// # Builder usage
///
/// ```
/// use snora_core::{Sheet, SheetEdge, SheetSize};
///
/// // Use `()` for the content/message parameters when illustrating the
/// // shape only. In application code these are `iced::Element<'_, M>` and
/// // your `Message` type.
/// let sheet: Sheet<(), ()> = Sheet::new(())
///     .at(SheetEdge::Start)
///     .with_size(SheetSize::Half);
///
/// assert_eq!(sheet.edge, SheetEdge::Start);
/// assert_eq!(sheet.size, SheetSize::Half);
/// ```
///
/// **On the engine path a sheet has a surface of its own**: the engine wraps `content` in a
/// panel filled with the theme's background and edged with its weak border color, so content
/// placed directly in a sheet sits on the theme's background. (A [`Dialog`] has none: see its
/// documentation.) On the design path the surface is the tokens' card.
///
/// # Content that does not fit
///
/// **Content taller than the sheet scrolls, in every sheet.** A top or bottom sheet first grows to
/// its content, as far as [`SheetSize`] says. Content that arranges itself within the sheet's
/// height (a footer pushed to the foot, a scroll area of its own set to fill what is left) does so,
/// and nothing scrolls around it. The sheet scrolls when some part would get less height than it
/// asks for and no scroll area of the content's own takes up the shortfall (one with less than a
/// target of room does not count). **While the sheet scrolls, its content is laid out at its full height:** a part
/// set to fill the height has none to fill, and a scroll area of the content's own opens to its
/// whole length. There is no sideways scrolling.
///
/// **One exception: content built from the height it is offered**, such as iced's `responsive`, is
/// given the sheet's height and the sheet does not grow to it or scroll it. Give it a scroll area
/// of its own.
///
/// Page Up, Page Down, Home and End scroll the sheet, unless a widget in it takes the key (a text
/// field's Home and End, every one of the four in a text editor) or a slider has focus. Focus
/// that moves to a control out of sight brings it into view.
pub struct Sheet<Node, Message> {
    /// The sheet's body content. The engine wraps this in a styled surface
    /// sized according to `size` and anchored to `edge`.
    pub content: Node,
    /// Where the sheet attaches. Defaults to [`SheetEdge::Bottom`].
    pub edge: SheetEdge,
    /// Size of the sheet along the axis perpendicular to `edge`.
    /// Defaults to [`SheetSize::DEFAULT`].
    pub size: SheetSize,
    _marker: PhantomData<Message>,
}

impl<Node, Message> Sheet<Node, Message> {
    /// Build a sheet with default edge ([`SheetEdge::Bottom`]) and size
    /// ([`SheetSize::DEFAULT`]).
    pub fn new(content: Node) -> Self {
        Self {
            content,
            edge: SheetEdge::default(),
            size: SheetSize::DEFAULT,
            _marker: PhantomData,
        }
    }

    /// Override the anchor edge.
    #[must_use]
    pub fn at(mut self, edge: SheetEdge) -> Self {
        self.edge = edge;
        self
    }

    /// Override the size.
    #[must_use]
    pub fn with_size(mut self, size: SheetSize) -> Self {
        self.size = size;
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ratio_resolves_correctly() {
        assert_eq!(SheetSize::OneThird.as_ratio(), Some(1.0 / 3.0));
        assert_eq!(SheetSize::Half.as_ratio(), Some(0.5));
        assert_eq!(SheetSize::TwoThirds.as_ratio(), Some(2.0 / 3.0));
        assert_eq!(SheetSize::Ratio(0.25).as_ratio(), Some(0.25));
        assert_eq!(SheetSize::Pixels(240.0).as_ratio(), None);
    }

    #[test]
    fn ratio_is_clamped() {
        assert_eq!(SheetSize::Ratio(1.5).as_ratio(), Some(1.0));
        assert_eq!(SheetSize::Ratio(-0.1).as_ratio(), Some(0.0));
    }

    #[test]
    fn default_sheet_edge_is_bottom() {
        assert_eq!(SheetEdge::default(), SheetEdge::Bottom);
    }

    #[test]
    fn vertical_horizontal_partition() {
        for edge in [
            SheetEdge::Top,
            SheetEdge::Bottom,
            SheetEdge::Start,
            SheetEdge::End,
        ] {
            assert_ne!(edge.is_vertical(), edge.is_horizontal());
        }
        assert!(SheetEdge::Top.is_vertical());
        assert!(SheetEdge::Bottom.is_vertical());
        assert!(SheetEdge::Start.is_horizontal());
        assert!(SheetEdge::End.is_horizontal());
    }

    #[test]
    fn sheet_builder_overrides() {
        let s: Sheet<(), ()> = Sheet::new(())
            .at(SheetEdge::Start)
            .with_size(SheetSize::Half);
        assert_eq!(s.edge, SheetEdge::Start);
        assert_eq!(s.size, SheetSize::Half);
    }

    /// **P20. A sheet is a third of the window unless told otherwise, and only a pixel size has pixels** (C1-V16, audit C's T-6):
    /// `SheetSize::DEFAULT` is `OneThird`, and a new sheet takes it; `as_pixels` is `Some(p)` for `Pixels(p)` and `None` for the four
    /// ratio variants. Before this, the default was held only by a drawn height in `snora`'s suite (audit C's plant moving it to
    /// `Half` passed this crate's own tests).
    #[test]
    fn p20_the_default_sheet_is_one_third_and_only_pixels_have_pixels() {
        assert_eq!(SheetSize::DEFAULT, SheetSize::OneThird);
        let s: Sheet<(), ()> = Sheet::new(());
        assert_eq!(s.size, SheetSize::OneThird, "a new sheet's size");
        assert_eq!(s.size, SheetSize::DEFAULT, "a new sheet takes the default");
        assert_eq!(SheetSize::Pixels(280.0).as_pixels(), Some(280.0));
        for ratio in [
            SheetSize::OneThird,
            SheetSize::Half,
            SheetSize::TwoThirds,
            SheetSize::Ratio(0.25),
        ] {
            assert_eq!(ratio.as_pixels(), None, "{ratio:?} has no pixel size");
        }
    }
}
