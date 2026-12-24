//! Dialog — centers content and captures pointer input over it so clicks
//! and scrolls do not fall through to the dim backdrop beneath (RFC-084);
//! the dim itself is owned by [`crate::render::render_with_style`], not
//! this module. The default path draws no card; a token-styled card is
//! available via [`crate::design::render::render`] (RFC-039).

use iced::widget::{container, opaque};
use iced::{Element, widget::center};
use snora_core::Dialog;
use snora_interaction::{ScrollKeys, SheetMeasure, scrolling_layer};

/// Style for the dialog's card wrapper (RFC-039). `None` (the default,
/// unstyled path) centers `dialog.content` with no card at all — this is
/// [`crate::render::render`]'s exact pre-RFC-039 behavior, preserved
/// unchanged. `Some` (the `design`-gated path, see
/// [`crate::design::render::render`]) wraps the content in a token-styled
/// container before centering it.
pub(crate) struct DialogCardStyle {
    /// Uniform padding between the card's edge and `dialog.content`.
    pub(crate) padding: f32,
    /// The card's fill, border, and radius. Deliberately no shadow — see
    /// [`crate::design::render`]'s module documentation for why the card
    /// is border-defined, not shadow-defined.
    pub(crate) style: container::Style,
}

/// Center the dialog content in the window, optionally wrapped in a
/// styled card. The surrounding dim layer is owned by
/// [`crate::render::render_with_style`].
///
/// **What does not fit scrolls** (RFC-159 R-1), as a sheet's does: the card is never taller than the window,
/// and the content scrolls inside it. Content that fits is laid out as it was.
pub(crate) fn render_dialog<'a, Message>(
    dialog: Dialog<Element<'a, Message>, Message>,
    card: Option<&DialogCardStyle>,
    measure: SheetMeasure,
) -> Element<'a, Message>
where
    Message: Clone + 'a,
{
    match card {
        None => center(opaque(scrolling_layer(
            dialog.content,
            |scroller| scroller,
            measure,
            ScrollKeys::Always,
            None,
        )))
        .id(crate::identifiers::DIALOG)
        .into(),
        Some(card) => {
            let padding = card.padding;
            let style = card.style;
            center(opaque(scrolling_layer(
                dialog.content,
                move |scroller| {
                    container(scroller)
                        .padding(padding)
                        .style(move |_theme| style)
                        .id(crate::identifiers::DIALOG_CARD)
                        .into()
                },
                measure,
                ScrollKeys::Always,
                None,
            )))
            .id(crate::identifiers::DIALOG)
            .into()
        }
    }
}
