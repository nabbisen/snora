//! Toast rendering and lifecycle.
//!
//! **A toast needs no wiring beyond its `on_dismiss`** (0.70, RFC-148). The stack
//! [`crate::render::render`] draws keeps each toast's time and, when it runs out,
//! publishes the message the toast's × publishes. The application removes the toast
//! on that message, as it already must for the ×.
//!
//! A toast's time runs only while it is shown and nobody is on it, by pointer or by
//! keyboard; when that ends, the whole time starts again. A persistent toast never
//! expires.
//!
//! **A toast shows its whole message** (RFC-160). Its width grows with the body text, as a
//! sheet's does, up to the window less its margins; what still does not fit scrolls, title
//! and message together, with the mark and the × in place. The wheel scrolls it, and with focus
//! on the toast so do Page Up, Page Down, Home and End.

use iced::widget::text::Wrapping;
use iced::{
    Alignment::Center,
    Background, Border, Color, Element, Length, Shadow,
    alignment::{Horizontal, Vertical},
    widget::{button, column, container, opaque, row, text},
};

use snora_core::{LayoutDirection, Toast, ToastIntent, ToastLifetime, ToastPosition};

/// How a toast is sized and colored (RFC-104).
///
/// The engine renders toasts on both paths, and before this the sizes
/// were literals and the colors came from the `iced::Theme` alone — so
/// a `design` application's toasts ignored its `Tokens` entirely, and no
/// application's toast text followed its `default_text_size`.
///
/// `None` everywhere is the default path: inherit the host's text size,
/// and derive colors from the theme.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct ToastStyle {
    /// Title size, or `None` to inherit `default_text_size`.
    pub(crate) title_size: Option<f32>,
    /// Message size, or `None` to inherit `default_text_size`.
    pub(crate) message_size: Option<f32>,
    /// Intent colors, or `None` to derive them from the theme.
    pub(crate) intents: Option<ToastIntentColors>,
    /// `Tokens::targets.min` on the design path; `0.0` (none) otherwise.
    pub(crate) min_target: f32,
    /// The close control's focus ring, as `(width, offset)`, from
    /// `Tokens::focus` on the design path; `None` takes the unstyled
    /// literals (2, 2).
    pub(crate) ring: Option<(f32, f32)>,
}

/// The `(fill, text)` pair each intent paints with, supplied by the
/// `design` path from the token palette's status colors.
///
/// Exhaustive on [`ToastIntent`] in [`ToastIntentColors::pair`], so a
/// sixth intent fails to compile here until it is given a pair
/// (RFC-063's pattern).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct ToastIntentColors {
    pub(crate) debug: (Color, Color),
    /// The `Debug` toast's outline (RFC-135). `Debug` is the one intent with no status color: its
    /// fill is a neutral surface, which is next to the page's color, so the outline is what a
    /// reader sees. The four status fills are colors of their own and need none.
    pub(crate) debug_border: Color,
    pub(crate) info: (Color, Color),
    pub(crate) success: (Color, Color),
    pub(crate) warning: (Color, Color),
    pub(crate) error: (Color, Color),
}

impl ToastIntentColors {
    pub(crate) fn pair(&self, intent: ToastIntent) -> (Color, Color) {
        match intent {
            ToastIntent::Debug => self.debug,
            ToastIntent::Info => self.info,
            ToastIntent::Success => self.success,
            ToastIntent::Warning => self.warning,
            ToastIntent::Error => self.error,
        }
    }
}

/// A toast's width at 16 px body text, so that stacked toast edges align cleanly regardless of content length. The value is
/// chosen to comfortably hold two lines of 14pt text at default font sizes. **It grows in proportion to larger body text**
/// (RFC-160 R-1), up to the window less its margins, as a sheet's width does: at 100 % text a toast is this wide and no more.
const TOAST_WIDTH: f32 = 340.0;

/// What the toast layer leaves round the stack, on every side.
const LAYER_MARGIN: f32 = 24.0;

/// The space between two toasts.
const TOAST_SPACING: f32 = 8.0;

/// The padding round a toast's content, and the space between its title and its message.
const TOAST_PADDING: f32 = 12.0;
const TEXT_GAP: f32 = 4.0;

/// **How tall a toast must be to be read in** (RFC-160 R-3, 2): its padding, the title's line, and two lines of the message, at the sizes it
/// is drawn with (`host` is the host's text size, for a toast that takes it). A space beside a control that is less than this is not room
/// for the toasts; the stack asks, and stands at its own place instead.
fn readable_height(style: ToastStyle, host: f32) -> f32 {
    let line = |size: f32| {
        iced::widget::text::LineHeight::default()
            .to_absolute(iced::Pixels(size))
            .0
    };
    2.0 * TOAST_PADDING
        + line(style.title_size.unwrap_or(host))
        + TEXT_GAP
        + 2.0 * line(style.message_size.unwrap_or(host))
}

/// What a toast's mark adds to its width (RFC-143): the mark's slot, 1 em, which is 16 px at the
/// default text size, and the 4 px the row puts between it and the text. **Added**, so a toast
/// with a mark keeps the message column it had without one (288 px at the default size, against
/// 0.50.0's 287, which `message_column_keeps_its_width` holds). At a larger text size the slot
/// grows with the text and the column gives up the difference, as the text it holds grows too.
/// A toast with the mark off is [`TOAST_WIDTH`] exactly: the toast of 0.66.
const TOAST_MARK_ROOM: f32 = 20.0;

/// The close mark's size, in ems of the text the toast sits with (RFC-115's
/// amendment): 1.125, because an × fills less of its em than a pictogram
/// does. On the unstyled path that text is the host's, so at the default
/// 16 px the mark is the 18 px it has always been and follows the text
/// instead of staying 18. On the design path it is the message's
/// `Typography::body`.
///
/// The pointer target is not set here: it is `control`'s, which makes
/// every control at least `max(24, 1.5 x text, the minimum-target token)`
/// (RFC-116). That replaces the 24 px centring box this file used to build
/// (RFC-101 Q-2 (a)) with the same 24 x 24 at the default and a target
/// that grows with the text.
const CLOSE_GLYPH_EM: f32 = 1.125;

/// The focus ring's literals when the toast has no tokens: the same
/// ring the rest of the unstyled chrome uses: 2 px wide, its outer edge 4 px out (the width plus the 2 px band every ring leaves).
const CLOSE_RING_UNSTYLED: (f32, f32) = (2.0, 4.0);

// =========================================================================
// Render-order policy
// =========================================================================

/// The iteration order used when pushing individual toasts into the column.
///
/// This type exists so that the ordering decision can be unit-tested
/// independently of the iced widget tree.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ToastRenderOrder {
    /// Push oldest first, newest last. Used for bottom anchors so the newest
    /// toast ends up at the bottom of the column (closest to the anchor edge).
    Chronological,
    /// Push newest first, oldest last. Used for top anchors so the newest
    /// toast ends up at the top of the column (closest to the anchor edge).
    ReverseChronological,
}

/// Returns the push order required to place the newest toast closest to the
/// anchor edge, given `position`.
///
/// The rule: in a top-down iced `column!`, the first child pushed is
/// visually highest and the last child pushed is visually lowest. Therefore:
///
/// * Top anchors (column is top-aligned): push newest **first** →
///   newest appears at the top.
/// * Bottom anchors (column is bottom-aligned): push newest **last** →
///   newest appears at the bottom.
fn render_order_for(position: ToastPosition) -> ToastRenderOrder {
    if position.is_top() {
        ToastRenderOrder::ReverseChronological
    } else {
        ToastRenderOrder::Chronological
    }
}

// =========================================================================
// Rendering
// =========================================================================

/// Build the toast layer, or `None` if the queue is empty.
///
/// The layer is positioned at the requested [`ToastPosition`], with
/// horizontal anchoring resolved against `direction` for `Start` / `End`
/// variants. Stack growth direction is derived from the position:
///
/// * Top anchors grow *downward* — newest toast is closest to the top edge.
/// * Bottom anchors grow *upward* — newest toast is closest to the bottom edge.
///
/// Applications push new toasts to the *back* of their queue in chronological
/// order (oldest at index 0, newest at the back). This function is responsible
/// for honoring the anchor-edge invariant regardless of that convention.
pub(crate) fn render_toasts<'a, Message>(
    toasts: Vec<Toast<Message>>,
    position: ToastPosition,
    direction: LayoutDirection,
    style: ToastStyle,
    marks: bool,
    focus: snora_interaction::ControlSeen,
) -> Element<'a, Message>
where
    Message: Clone + 'a,
{
    // **Built with no toasts too,** so that the stack's state (which toast has focus,
    // each toast's time) starts afresh only when the tree around it is rebuilt.
    let empty = toasts.is_empty();

    // In the order they are drawn, top to bottom, which is Tab order; each with
    // its id, so that state and focus follow a toast and not a place (RFC-120
    // D-2).
    let keyed = |toast: Toast<Message>| {
        let id = toast.id;
        (id, render_single_toast(toast, style, direction, marks))
    };
    // Top anchors: newest must be at the top, so the back of the queue first. Bottom anchors:
    // newest must be at the bottom, so queue order.
    let mut toasts = toasts;
    if render_order_for(position) == ToastRenderOrder::ReverseChronological {
        toasts.reverse();
    }
    // The stack keeps each toast's time and publishes its own `on_dismiss` when it runs out
    // (RFC-148), so there is nothing for an application to wire.
    let expiries = toasts.iter().map(expiry).collect();
    let ordered: Vec<(u64, Element<'a, Message>)> = toasts.into_iter().map(keyed).collect();

    // The stack shows the newest that fit and keeps what the reader is on.
    let stack = snora_interaction::ToastStack::new(ordered, position.is_top(), TOAST_SPACING)
        .expiries(expiries)
        // **A toast grows with the text** (RFC-160 R-1), as a sheet does: its width at 16 px body text, in proportion.
        .width_with_text(toast_width(marks), style.message_size.map(iced::Pixels));

    let horizontal_anchor = horizontal_align(position, direction);
    // **The stack stands aside from the control the keyboard is on** (RFC-160 R-3), and from its ring, which reaches the ring offset from
    // the control: the same offset the toast's own ring has, on both paths.
    let stack = stack.stands_aside_from(
        focus,
        style
            .ring
            .map_or(CLOSE_RING_UNSTYLED.1, |(_, offset)| offset),
        LAYER_MARGIN,
        horizontal_anchor,
        position.is_top(),
        move |host| readable_height(style, host),
    );
    let vertical_anchor = if position.is_top() {
        Vertical::Top
    } else {
        Vertical::Bottom
    };

    let layer = container(stack)
        .width(Length::Fill)
        .height(Length::Fill)
        .padding(LAYER_MARGIN)
        .align_x(horizontal_anchor)
        .align_y(vertical_anchor);
    // The identifier says there is a stack of toasts to find.
    if empty {
        layer.into()
    } else {
        layer.id(crate::identifiers::TOAST_STACK).into()
    }
}

/// What ends a toast that does not stay. Which toast it is, apart from its id, is what it says and
/// how long it is given: an application that replaces a toast under the same id starts its time again.
fn expiry<Message: Clone>(toast: &Toast<Message>) -> Option<snora_interaction::Expiry<Message>> {
    use std::hash::{Hash, Hasher};
    let ToastLifetime::Transient(after) = toast.lifetime else {
        return None;
    };
    let mut of = std::collections::hash_map::DefaultHasher::new();
    (&toast.title, &toast.message, after).hash(&mut of);
    Some(snora_interaction::Expiry {
        after,
        of: of.finish(),
        publish: toast.on_dismiss.clone(),
    })
}

/// Resolve the horizontal anchor of a toast position under a given
/// direction. `Start` / `End` mirror under RTL; `Center` is unaffected.
fn horizontal_align(position: ToastPosition, direction: LayoutDirection) -> Horizontal {
    use ToastPosition::*;
    match position {
        TopCenter | BottomCenter => Horizontal::Center,
        TopStart | BottomStart => match direction {
            LayoutDirection::Ltr => Horizontal::Left,
            LayoutDirection::Rtl => Horizontal::Right,
        },
        TopEnd | BottomEnd => match direction {
            LayoutDirection::Ltr => Horizontal::Right,
            LayoutDirection::Rtl => Horizontal::Left,
        },
    }
}

fn render_single_toast<'a, Message>(
    toast: Toast<Message>,
    style: ToastStyle,
    direction: LayoutDirection,
    marks: bool,
) -> Element<'a, Message>
where
    Message: Clone + 'a,
{
    let intent = toast.intent;
    let intents = style.intents;

    // No literal sizes (RFC-104): each inherits the host's
    // `default_text_size` unless the caller's style maps it to a role.
    //
    // `WordOrGlyph` (RFC-105): a toast is 340px at the default text size (and wider with larger text, RFC-160), so caller text
    // with no spaces in it — a file name, a path, a URL, a hash — used to
    // be cut off at the column with no sign that anything was missing.
    // Measured: 400 unbroken characters rendered 288.0 x 20.8 against a
    // natural 3481.6 x 20.8, one line, about 48 characters visible.
    // iced's default is `Word`, which breaks at spaces only and so does
    // nothing for a string that has none; `WordOrGlyph` breaks between
    // glyphs when a word cannot fit, and leaves ordinary prose alone.
    //
    // **The text is as wide as its cell and aligned to the start edge** (RFC-133 R-4): the left
    // under LTR, the right under RTL. A shrink-wide text sat at the left of the cell whichever
    // way the window read, so under RTL the cell was mirrored and its text was not.
    let start = match direction {
        LayoutDirection::Ltr => Horizontal::Left,
        LayoutDirection::Rtl => Horizontal::Right,
    };
    let mut title = text(toast.title)
        .width(Length::Fill)
        .align_x(start)
        .wrapping(Wrapping::WordOrGlyph);
    if let Some(size) = style.title_size {
        title = title.size(size);
    }
    let mut message = text(toast.message)
        .width(Length::Fill)
        .align_x(start)
        .wrapping(Wrapping::WordOrGlyph);
    if let Some(size) = style.message_size {
        message = message.size(size);
    }
    // **What does not fit scrolls** (RFC-160 R-2): the title and the message together, in the room the stack gives the toast. The
    // mark and the close control are outside the scroll area, so they stay in sight. The stack answers Page Up, Page Down, Home and
    // End for the toast that has focus, because focus is on the close control and never inside the area (`WhenFocusInside` therefore
    // answers nothing here, which is what keeps one key from being answered twice).
    // **Its bar is drawn for the toast's own fill** (RFC-160): the theme's page color, which `scrollbar_style` holds the thumb against,
    // is not what a toast sits on, and the bar is the only sign that there is more.
    let text_col = snora_interaction::scrolling_layer_on(
        column![title, message].spacing(TEXT_GAP).into(),
        |content| content,
        snora_interaction::SheetMeasure {
            body: style.message_size.map(iced::Pixels),
            min_target: style.min_target,
            // No control inside the text, so no ring to keep from being clipped.
            ring_reach: 0.0,
        },
        snora_interaction::ScrollKeys::WhenFocusInside,
        None,
        move |theme, status| toast_bar_style(theme, intent, intents, status),
    );

    // The close mark is the × of snora's own font (RFC-145), announced as "×": the same in every build and on every
    // machine. A Cargo feature never changes how a mark snora draws itself is drawn (RFC-139), because another crate in
    // the graph can turn the feature on. `lucide-icons` adds Lucide for the application's own icons, and nothing else.
    //
    // **Sized with the text it sits with** (RFC-115's amendment: × is 1.125 em). Which text that is depends on the path:
    //
    // - **unstyled:** the host's `default_text_size`, which view code never sees, so the glyph reads it when the layout
    //   runs;
    // - **design:** the toast's own message, `Typography::body` (`style.message_size`), so raising the body text grows
    //   the × with it, and raising the host's size with default tokens does not: the two move together or the × would
    //   follow a size the toast's text does not use. A pixel size is exact here, so it is given as one.
    let close_glyph: Element<'a, Message> = snora_interaction::MarkGlyph::Cross.element(
        CLOSE_GLYPH_EM,
        style.message_size.map(|message| CLOSE_GLYPH_EM * message),
        None,
    );

    // `control` in place of `button` (RFC-116): the close mark is a focus
    // target, Enter and Space dismiss, and the target is `control`'s own
    // `max(24, 1.5 x text, token)` with the mark centred in it.
    //
    // No padding: the control's floor *is* the target. The `[0, 8]` an
    // earlier version used existed to widen a glyph-sized button, and
    // keeping it would have made the button 40 x 24 — 15px of it stolen
    // from the message column, which is what a fixed-width toast has to
    // spare. At zero the control is 24 x 24 at the default text size, and
    // the message column is 288px against 0.50.0's 287.
    //
    // No explicit color: the glyph inherits the control's `text_color`
    // from `close_button_style`, which is where a toast's intent color is
    // resolved. The ring is that same color, which is the pair iced or
    // the token palette guarantees against the toast's fill.
    let (ring_width, ring_offset) = style.ring.unwrap_or(CLOSE_RING_UNSTYLED);
    let mut close_btn = snora_interaction::Control::new(
        close_glyph,
        Box::new(move |theme, status| close_button_style(theme, intent, status, intents)),
        snora_interaction::Ring {
            color: Box::new(move |theme| intent_colors(theme, intent, intents).1),
            width: ring_width,
            offset: ring_offset,
        },
    )
    .min_target(style.min_target);
    // The `1.5 x text` term is measured against the text the control sits
    // with: the message, on the design path.
    if let Some(message) = style.message_size {
        close_btn = close_btn.text_size(message);
    }
    // **The mark is named by its toast** (RFC-149 round 3): its id is made from `Toast::id`, which is the toast's own and
    // stays the same, so a reader on a toast's × stays on that toast's ×, whatever arrives above it. An application cannot
    // name a mark snora draws, and a × that quietly became another toast's × would dismiss the wrong message. The prefix
    // keeps it apart from any id an application gives its own controls.
    let close_btn = close_btn
        .id(iced::widget::Id::from(crate::identifiers::toast_close_id(
            toast.id,
        )))
        .on_press(toast.on_dismiss)
        .padding(0);

    // A logical row (RFC-132): the text at the start edge and the close mark at
    // the end, whichever way the window reads.
    //
    // **The intent's mark, first** (RFC-143): at the start edge, in the same logical row, so it is on the right
    // under RTL with the text and the close mark. It takes the intent's own `(fill, text)` pair, the one the
    // toast's text and close mark take, with the fill as the ground its cut-outs are painted in, so it cannot be
    // given a pairing of its own.
    //
    // **Beside the title, not the middle of the block** (round 3): the mark and the text column are their own
    // row, aligned to the top, so the mark is level with the title's first line whatever the message's length;
    // that row is a logical row too (a mirrored row moves only its direct children), then set against the close
    // mark, centred as it has always been. With the mark off this is the row of 0.66.
    let rtl = direction == LayoutDirection::Rtl;
    let text_cell = container(text_col).width(Length::Fill);
    let lead: Element<'a, Message> = if marks {
        snora_interaction::MirroredRow::new(
            row![
                intent_mark(intent, intents, style.message_size, style.title_size),
                text_cell
            ]
            .align_y(iced::Alignment::Start)
            .spacing(4),
            rtl,
        )
        .into()
    } else {
        text_cell.into()
    };
    let line = row![lead, close_btn].align_y(Center).spacing(4);
    let body = snora_interaction::MirroredRow::new(line, rtl);

    // Wrapped in `opaque` (RFC-084 F-04): only the `×` button captured
    // clicks before this, because it is a button — a click anywhere else on
    // the toast's own surface (its title, message, or padding) fell through
    // to whatever rendered beneath it.
    opaque(
        container(body)
            // The stack gives each toast its width, which grows with the text (RFC-160 R-1).
            .width(Length::Fill)
            .padding(TOAST_PADDING)
            .style(move |theme| toast_style(theme, intent, intents))
            .id(crate::identifiers::toast_id(toast.id)),
    )
}

/// A toast's width: [`TOAST_WIDTH`], and [`TOAST_MARK_ROOM`] more with a mark.
///
/// The room is a **flat** 20 px, the mark at the default text size and its gap. At a larger host text size the mark
/// is larger, and the message column gives up the difference, as it already does for the text it holds.
fn toast_width(marks: bool) -> f32 {
    if marks {
        TOAST_WIDTH + TOAST_MARK_ROOM
    } else {
        TOAST_WIDTH
    }
}

/// Which mark an intent takes (RFC-143). Exhaustive on `intent` (RFC-063's pattern): a sixth intent fails to compile
/// until it has a mark. The channel register asserts that the five differ.
fn mark_kind(intent: ToastIntent) -> snora_interaction::StatusKind {
    use snora_interaction::StatusKind;
    match intent {
        ToastIntent::Info => StatusKind::Info,
        ToastIntent::Success => StatusKind::Success,
        ToastIntent::Warning => StatusKind::Warning,
        ToastIntent::Error => StatusKind::Error,
        ToastIntent::Debug => StatusKind::Debug,
    }
}

/// The mark for `intent` (RFC-143), in the intent's pair: the text color for the shape, the fill for what is cut
/// out of it. Sized with the text it sits with: 1 em of the host's text on the unstyled path (resolved when the
/// layout runs), the message's own size on the design path, as the close mark is (RFC-115). Level with the
/// **title's** first line, whose size is `title_size` (the host's default when `None`).
fn intent_mark<'a, Message: 'a>(
    intent: ToastIntent,
    intents: Option<ToastIntentColors>,
    message_size: Option<f32>,
    title_size: Option<f32>,
) -> Element<'a, Message> {
    use snora_interaction::StatusMark;
    let mark = StatusMark::new(mark_kind(intent), move |theme| {
        let (fill, text) = intent_colors(theme, intent, intents);
        (text, fill)
    })
    .beside_line(title_size);
    match message_size {
        Some(size) => mark.pixels(size).into(),
        None => mark.into(),
    }
}

// The readable-text rule is `snora_interaction::contrast`'s (RFC-122 Unit 1). It was a
// twin of `snora_widgets::style`'s copy until a third caller, `snora::control`, made
// two copies of one rule untenable; both crates are above `snora-interaction`.
use snora_interaction::contrast::{contrast_ratio, readable_text, stronger_pole};

/// Returns `(background, text_color)` for a toast intent — the single
/// derivation both [`toast_style`] (the body) and [`close_button_style`]
/// (the dismiss `×`) share, so a pairing fix only needs to happen once
/// (RFC-086 Q-2: "the same category error as RFC-085's F-13 — a tier's
/// `.color` used where its `.text` belongs").
///
/// Exhaustive on `intent` on purpose (RFC-063's pattern, applied to this
/// enum for the first time): a sixth [`ToastIntent`] variant fails to
/// compile here until it is given a pairing, rather than silently
/// falling through a wildcard arm untested.
///
/// **Corrected 2026-09-02 (RFC-086), all figures re-measured, not
/// inherited from the audit:**
///
/// - `Warning` — F-05. The private amber constant this used to carry vs
///   `Color::WHITE` measured **3.18:1**, matching the audit. Two repairs
///   were measured, not assumed: darkening the fill ~20-25% while keeping
///   white text reaches AA (4.73-5.26:1) but changes the amber's own
///   identity; switching the text to `Color::BLACK` against the
///   **unchanged** fill measures **6.60:1** — real margin, and preserved
///   the amber exactly. **RFC-104 then retired the constant**: iced
///   0.14's extended palette does carry a `warning` pair, so the fill and
///   its text now come from the theme like every other intent, and a host
///   that themes its warning color finally gets it.
///   Chose the text swap: the identity property traded is "how Warning
///   reads at a glance" (white-on-color to black-on-color), not the
///   color itself. `Success` and `Error` both keep white text, so
///   `Warning`'s black text reads as *more* distinct from them, not a
///   collision — Q-1 named that as a risk to check, not a certainty.
/// - `Debug` — unchanged; already the correct pairing (`13.28:1` /
///   `6.02:1`, light/dark). F-06 was in [`close_button_style`], not here.
/// - `Info` — **not named by the audit, found by measuring all five
///   (Q-3).** `primary.base.color`/`.text` measured **4.43:1 on the two
///   stock themes** — under AA, and iced's own derivation, not a snora
///   literal. On those two themes neither `primary.base` nor
///   `primary.strong`'s own paired `.text` clears with real margin
///   (4.43-4.58:1) because `primary.base.color`'s luminance there sits
///   almost exactly where black and white contrast it equally;
///   `primary.strong.color` with `Color::BLACK` measures **5.64:1**.
///
///   **Every number in this bullet is a stock-theme number, and the
///   literal black that came out of it was wrong on the other twenty
///   (RFC-111).** iced derives `primary.strong` from whatever palette
///   the application sets, and on Kanagawa Dragon that is a mid-blue
///   where black measures 2.42:1. Info now takes the better of its own
///   pair and the stronger pole, which is still black on stock.
/// - `Success` — unchanged; already passes with margin (`6.61:1` /
///   `6.91:1`).
/// - `Error` — unchanged; passes (`4.83:1` both themes) — thinner than
///   `Success`'s margin but does clear the floor, and Q-3 asked to
///   report passes, not to re-tune ones that already hold.
fn intent_colors(
    theme: &iced::Theme,
    intent: ToastIntent,
    overrides: Option<ToastIntentColors>,
) -> (Color, Color) {
    // The `design` path supplies the token palette's own status pairs
    // (RFC-104); without them the pairs are derived from the theme, and
    // the theme's pair is kept only where it clears AA (RFC-111).
    if let Some(overrides) = overrides {
        return overrides.pair(intent);
    }

    let ep = theme.extended_palette();
    match intent {
        ToastIntent::Debug => {
            let fill = ep.background.strong.color;
            (fill, readable_text(fill, ep.background.strong.text))
        }
        // Info takes the better of its pair and the stronger pole
        // (RFC-111 Q-1), rather than the unconditional `Color::BLACK`
        // this used to carry. That literal was measured on the two
        // stock themes, where black is the better choice at 5.63 — and
        // it stayed black on the other twenty, which is how Kanagawa
        // Dragon drew black on a mid-blue at 2.42, and how an
        // application rendering a token-derived theme through the
        // unstyled path drew 1.40-1.66.
        ToastIntent::Info => {
            let fill = ep.primary.strong.color;
            let paired = ep.primary.strong.text;
            let pole = stronger_pole(fill);
            let text = if contrast_ratio(paired, fill) >= contrast_ratio(pole, fill) {
                paired
            } else {
                pole
            };
            (fill, text)
        }
        ToastIntent::Success => {
            let fill = ep.success.base.color;
            (fill, readable_text(fill, ep.success.base.text))
        }
        // From the theme, not from a literal (RFC-104). iced 0.14's
        // extended palette does carry a `warning` pair — the comment
        // that said it does not predates it — so a host that themes its
        // warning color now gets it here, and the paired `.text` comes
        // with it instead of a hardcoded black.
        ToastIntent::Warning => {
            let fill = ep.warning.base.color;
            (fill, readable_text(fill, ep.warning.base.text))
        }
        ToastIntent::Error => {
            let fill = ep.danger.base.color;
            (fill, readable_text(fill, ep.danger.base.text))
        }
    }
}

/// **A toast's scroll bar** (RFC-160), drawn for the toast's own fill and not for the theme's page: the thumb holds 3:1 against the fill of its
/// intent, in every state of the bar, and there is no track (the fill is the track). The bar is the only sign that a toast has more to read.
fn toast_bar_style(
    theme: &iced::Theme,
    intent: ToastIntent,
    overrides: Option<ToastIntentColors>,
    status: iced::widget::scrollable::Status,
) -> iced::widget::scrollable::Style {
    let (fill, text) = intent_colors(theme, intent, overrides);
    snora_interaction::scrollbar_style_on(fill, text)(theme, status)
}

/// Style a toast surface based on its intent. Colors are pulled from the
/// theme's extended palette, including its `warning` pair — iced 0.14
/// carries one, and RFC-104 retired the hand-picked constant that this
/// comment used to describe. The text is the palette's own paired
/// value wherever that clears AA against the fill, and the stronger of
/// black and white where it does not (RFC-111).
fn toast_style(
    theme: &iced::Theme,
    intent: ToastIntent,
    overrides: Option<ToastIntentColors>,
) -> iced::widget::container::Style {
    use iced::widget::container::Style;

    let (background, text_color) = intent_colors(theme, intent, overrides);

    // **A `Debug` toast has an outline** (RFC-135): its fill is `surface_raised` on the design path
    // and `background.strong` on the theme path, neither of which is 3:1 against the page it floats
    // over (1.00 to 1.20 measured). The outline is the page's text color on the theme path and the
    // palette's `border` role on the design path, which holds 3:1 against every neutral surface.
    // **Every intent has a 1 px border; only its color differs.** The four status fills are
    // colors of their own (5.02:1 and up), so their border is their own fill and draws nothing
    // extra. That keeps the surface varying by intent through color alone, which RFC-093's channel
    // register asserts (`channel_register.rs`): a border *width* that depended on the intent would
    // be a new channel, and the register would be saying something false.
    let outline = if intent == ToastIntent::Debug {
        match overrides {
            Some(o) => o.debug_border,
            None => theme.extended_palette().background.base.text,
        }
    } else {
        background
    };
    let border = Border {
        radius: 8.0.into(),
        width: 1.0,
        color: outline,
    };

    Style {
        background: Some(Background::Color(background)),
        text_color: Some(text_color),
        border,
        shadow: Shadow::default(),
        ..Default::default()
    }
}

/// Style for the toast's dismiss `×`.
///
/// **Corrected (RFC-086 F-06, Q-2).** Previously hard-coded
/// `Color::WHITE` regardless of intent — a pairing fix, not a color
/// fix, the same category error as RFC-085's F-13: the mark must use
/// the *same* text color [`toast_style`] uses for the body, not a
/// literal that happened to work for four of five intents and measured
/// **1.58:1** (invisible) for `Debug`, whose body text is black on a
/// light-gray fill. Now shares [`intent_colors`] with the body, so the
/// two can never re-diverge.
///
/// The hover/rest alpha fade is **not applied to the dismiss mark's own
/// color** (unlike the previous version). **Correction (R-3, round 2,
/// 2026-09-02): this is a deliberate margin simplification, not a
/// floor fix.** The first submission claimed the fade "regressed
/// contrast... under the 3.0 non-text floor" for four of five intents
/// — false, and caught only because the reviewer re-measured directly
/// rather than accepting the claim. With these corrected colors, a
/// 0.75-alpha fade composited toward each toast's own background
/// clears the floor at every intent and both stock themes (worst case
/// `Error` at **3.38:1**) — the cited table was the *pre-fix*
/// hardcoded-white mark, which cannot support a claim about the fixed
/// one, and even that table showed two failures, not four. The real
/// and stated reason for removing the fade: it raises the worst case
/// from 3.38:1 to **4.83:1** and makes the mark's contrast independent
/// of interaction state, so no future color change can reintroduce a
/// floor risk through this specific channel. The mark is fully opaque
/// at every status; hover is signalled by underline-free color alone
/// remaining constant, a smaller affordance than before, traded for
/// that margin and that independence — not for correctness the fade
/// never lacked.
///
/// **If hover feedback on this mark is reintroduced later**, prefer a
/// background tint on the button itself, or a non-color cue (a
/// size/scale nudge), over alpha on the mark's own color — alpha
/// compositing toward the background still costs margin even where (as
/// here) it does not cost the floor, and re-verifying that trade for
/// every future color choice is exactly the recurring cost this
/// version avoids.
fn close_button_style(
    theme: &iced::Theme,
    intent: ToastIntent,
    _status: button::Status,
    overrides: Option<ToastIntentColors>,
) -> button::Style {
    let (_, text_color) = intent_colors(theme, intent, overrides);
    button::Style {
        background: None,
        text_color,
        border: Border::default(),
        shadow: Shadow::default(),
        snap: true,
    }
}

#[cfg(test)]
mod contrast_tests;

#[cfg(test)]
mod channel_register;

#[cfg(test)]
mod tests {
    use super::*;

    // -----------------------------------------------------------------------
    // horizontal_align — RTL Start/End mirroring (RFC-011-D / RFC-012-A ABDD)
    //
    // The ABDD contract: Start/End positions mirror under RTL so the newest
    // toast always lands on the correct logical side regardless of reading
    // direction. Center positions are unaffected by direction.
    // -----------------------------------------------------------------------

    #[test]
    fn top_end_ltr_resolves_right() {
        assert_eq!(
            horizontal_align(ToastPosition::TopEnd, LayoutDirection::Ltr),
            iced::alignment::Horizontal::Right,
        );
    }

    #[test]
    fn top_end_rtl_mirrors_to_left() {
        assert_eq!(
            horizontal_align(ToastPosition::TopEnd, LayoutDirection::Rtl),
            iced::alignment::Horizontal::Left,
        );
    }

    #[test]
    fn top_start_ltr_resolves_left() {
        assert_eq!(
            horizontal_align(ToastPosition::TopStart, LayoutDirection::Ltr),
            iced::alignment::Horizontal::Left,
        );
    }

    #[test]
    fn top_start_rtl_mirrors_to_right() {
        assert_eq!(
            horizontal_align(ToastPosition::TopStart, LayoutDirection::Rtl),
            iced::alignment::Horizontal::Right,
        );
    }

    #[test]
    fn center_positions_unaffected_by_direction() {
        for dir in [LayoutDirection::Ltr, LayoutDirection::Rtl] {
            assert_eq!(
                horizontal_align(ToastPosition::TopCenter, dir),
                iced::alignment::Horizontal::Center,
                "TopCenter must be unaffected by direction ({dir:?})",
            );
            assert_eq!(
                horizontal_align(ToastPosition::BottomCenter, dir),
                iced::alignment::Horizontal::Center,
                "BottomCenter must be unaffected by direction ({dir:?})",
            );
        }
    }
    //
    // The contract: applications push toasts in chronological order (oldest
    // at index 0, newest at the back). The newest must appear closest to the
    // anchor edge. In a top-down iced column:
    //   - top anchor → newest must be the first child → reverse iteration;
    //   - bottom anchor → newest must be the last child → chronological order.
    // -----------------------------------------------------------------------

    #[test]
    fn top_positions_render_reverse_chronological() {
        use ToastPosition::*;
        for pos in [TopEnd, TopStart, TopCenter] {
            assert_eq!(
                render_order_for(pos),
                ToastRenderOrder::ReverseChronological,
                "{pos:?} should use reverse-chronological order",
            );
        }
    }

    #[test]
    fn bottom_positions_render_chronological() {
        use ToastPosition::*;
        for pos in [BottomEnd, BottomStart, BottomCenter] {
            assert_eq!(
                render_order_for(pos),
                ToastRenderOrder::Chronological,
                "{pos:?} should use chronological order",
            );
        }
    }
}

#[cfg(test)]
mod ring_pin {
    //! **The toast close mark's ring color, pinned** (RFC-122 review, 3.4): the
    //! intent's own text color, which `readable_text` and `stronger_pole` chose before
    //! they moved to `snora-interaction`. Five intents in the 22 stock themes (the
    //! engine path) and in the 8 presets (the design path).
    use super::*;

    fn rgb(c: Color) -> [u8; 3] {
        [
            (c.r * 255.0).round() as u8,
            (c.g * 255.0).round() as u8,
            (c.b * 255.0).round() as u8,
        ]
    }

    const PINNED: &[(&str, &str, &str, [u8; 3])] = &[
        ("engine", "Light", "Debug", [0, 0, 0]),
        ("engine", "Light", "Info", [0, 0, 0]),
        ("engine", "Light", "Success", [249, 250, 250]),
        ("engine", "Light", "Warning", [0, 0, 0]),
        ("engine", "Light", "Error", [252, 250, 250]),
        ("engine", "Dark", "Debug", [230, 230, 230]),
        ("engine", "Dark", "Info", [0, 0, 0]),
        ("engine", "Dark", "Success", [255, 255, 255]),
        ("engine", "Dark", "Warning", [63, 45, 12]),
        ("engine", "Dark", "Error", [252, 250, 250]),
        ("engine", "Dracula", "Debug", [248, 248, 242]),
        ("engine", "Dracula", "Info", [0, 0, 0]),
        ("engine", "Dracula", "Success", [13, 62, 25]),
        ("engine", "Dracula", "Warning", [59, 62, 30]),
        ("engine", "Dracula", "Error", [63, 14, 14]),
        ("engine", "Nord", "Debug", [252, 255, 255]),
        ("engine", "Nord", "Info", [0, 0, 0]),
        ("engine", "Nord", "Success", [37, 45, 30]),
        ("engine", "Nord", "Warning", [57, 48, 30]),
        ("engine", "Nord", "Error", [0, 0, 0]),
        ("engine", "SolarizedLight", "Debug", [48, 47, 41]),
        ("engine", "SolarizedLight", "Info", [0, 0, 0]),
        ("engine", "SolarizedLight", "Success", [28, 34, 0]),
        ("engine", "SolarizedLight", "Warning", [42, 29, 0]),
        ("engine", "SolarizedLight", "Error", [255, 255, 255]),
        ("engine", "SolarizedDark", "Debug", [249, 250, 250]),
        ("engine", "SolarizedDark", "Info", [0, 0, 0]),
        ("engine", "SolarizedDark", "Success", [28, 34, 0]),
        ("engine", "SolarizedDark", "Warning", [42, 29, 0]),
        ("engine", "SolarizedDark", "Error", [255, 255, 255]),
        ("engine", "GruvboxLight", "Debug", [40, 40, 40]),
        ("engine", "GruvboxLight", "Info", [0, 0, 0]),
        ("engine", "GruvboxLight", "Success", [17, 17, 17]),
        ("engine", "GruvboxLight", "Warning", [17, 17, 17]),
        ("engine", "GruvboxLight", "Error", [253, 249, 249]),
        ("engine", "GruvboxDark", "Debug", [251, 241, 199]),
        ("engine", "GruvboxDark", "Info", [0, 0, 0]),
        ("engine", "GruvboxDark", "Success", [34, 33, 2]),
        ("engine", "GruvboxDark", "Warning", [52, 34, 3]),
        ("engine", "GruvboxDark", "Error", [253, 249, 249]),
        ("engine", "CatppuccinLatte", "Debug", [48, 51, 87]),
        ("engine", "CatppuccinLatte", "Info", [0, 0, 0]),
        ("engine", "CatppuccinLatte", "Success", [8, 36, 4]),
        ("engine", "CatppuccinLatte", "Warning", [24, 22, 68]),
        ("engine", "CatppuccinLatte", "Error", [253, 249, 250]),
        ("engine", "CatppuccinFrappe", "Debug", [238, 253, 255]),
        ("engine", "CatppuccinFrappe", "Info", [0, 0, 0]),
        ("engine", "CatppuccinFrappe", "Success", [38, 50, 29]),
        ("engine", "CatppuccinFrappe", "Warning", [56, 47, 31]),
        ("engine", "CatppuccinFrappe", "Error", [56, 27, 28]),
        ("engine", "CatppuccinMacchiato", "Debug", [232, 244, 255]),
        ("engine", "CatppuccinMacchiato", "Info", [0, 0, 0]),
        ("engine", "CatppuccinMacchiato", "Success", [38, 53, 33]),
        ("engine", "CatppuccinMacchiato", "Warning", [58, 51, 36]),
        ("engine", "CatppuccinMacchiato", "Error", [58, 29, 33]),
        ("engine", "CatppuccinMocha", "Debug", [205, 214, 244]),
        ("engine", "CatppuccinMocha", "Info", [0, 0, 0]),
        ("engine", "CatppuccinMocha", "Success", [38, 55, 36]),
        ("engine", "CatppuccinMocha", "Warning", [61, 55, 40]),
        ("engine", "CatppuccinMocha", "Error", [60, 30, 38]),
        ("engine", "TokyoNight", "Debug", [210, 228, 255]),
        ("engine", "TokyoNight", "Info", [0, 0, 0]),
        ("engine", "TokyoNight", "Success", [35, 49, 20]),
        ("engine", "TokyoNight", "Warning", [54, 40, 20]),
        ("engine", "TokyoNight", "Error", [61, 24, 31]),
        ("engine", "TokyoNightStorm", "Debug", [210, 228, 255]),
        ("engine", "TokyoNightStorm", "Info", [0, 0, 0]),
        ("engine", "TokyoNightStorm", "Success", [35, 49, 20]),
        ("engine", "TokyoNightStorm", "Warning", [54, 40, 20]),
        ("engine", "TokyoNightStorm", "Error", [61, 24, 31]),
        ("engine", "TokyoNightLight", "Debug", [30, 34, 74]),
        ("engine", "TokyoNightLight", "Info", [0, 0, 0]),
        ("engine", "TokyoNightLight", "Success", [250, 250, 249]),
        ("engine", "TokyoNightLight", "Warning", [251, 250, 249]),
        ("engine", "TokyoNightLight", "Error", [251, 250, 250]),
        ("engine", "KanagawaWave", "Debug", [220, 215, 186]),
        ("engine", "KanagawaWave", "Info", [0, 0, 0]),
        ("engine", "KanagawaWave", "Success", [24, 32, 20]),
        ("engine", "KanagawaWave", "Warning", [63, 35, 7]),
        ("engine", "KanagawaWave", "Error", [252, 250, 250]),
        ("engine", "KanagawaDragon", "Debug", [197, 201, 197]),
        ("engine", "KanagawaDragon", "Info", [255, 255, 255]),
        ("engine", "KanagawaDragon", "Success", [30, 34, 25]),
        ("engine", "KanagawaDragon", "Warning", [63, 35, 7]),
        ("engine", "KanagawaDragon", "Error", [46, 23, 22]),
        ("engine", "KanagawaLotus", "Debug", [32, 28, 64]),
        ("engine", "KanagawaLotus", "Info", [0, 0, 0]),
        ("engine", "KanagawaLotus", "Success", [0, 0, 0]),
        ("engine", "KanagawaLotus", "Warning", [32, 28, 64]),
        ("engine", "KanagawaLotus", "Error", [253, 250, 250]),
        ("engine", "Moonfly", "Debug", [189, 189, 189]),
        ("engine", "Moonfly", "Info", [0, 0, 0]),
        ("engine", "Moonfly", "Success", [30, 47, 17]),
        ("engine", "Moonfly", "Warning", [55, 47, 30]),
        ("engine", "Moonfly", "Error", [63, 14, 14]),
        ("engine", "Nightfly", "Debug", [189, 193, 198]),
        ("engine", "Nightfly", "Info", [0, 0, 0]),
        ("engine", "Nightfly", "Success", [36, 49, 17]),
        ("engine", "Nightfly", "Warning", [55, 50, 30]),
        ("engine", "Nightfly", "Error", [62, 13, 12]),
        ("engine", "Oxocarbon", "Debug", [241, 241, 241]),
        ("engine", "Oxocarbon", "Info", [0, 0, 0]),
        ("engine", "Oxocarbon", "Success", [0, 45, 16]),
        ("engine", "Oxocarbon", "Warning", [45, 33, 63]),
        ("engine", "Oxocarbon", "Error", [0, 0, 0]),
        ("engine", "Ferra", "Debug", [255, 235, 201]),
        ("engine", "Ferra", "Info", [0, 0, 0]),
        ("engine", "Ferra", "Success", [41, 42, 33]),
        ("engine", "Ferra", "Warning", [60, 52, 22]),
        ("engine", "Ferra", "Error", [54, 21, 24]),
        ("design", "light", "Debug", [21, 24, 28]),
        ("design", "light", "Info", [255, 255, 255]),
        ("design", "light", "Success", [255, 255, 255]),
        ("design", "light", "Warning", [255, 255, 255]),
        ("design", "light", "Error", [255, 255, 255]),
        ("design", "dark", "Debug", [241, 243, 246]),
        ("design", "dark", "Info", [8, 17, 31]),
        ("design", "dark", "Success", [6, 33, 15]),
        ("design", "dark", "Warning", [36, 22, 0]),
        ("design", "dark", "Error", [42, 6, 6]),
        ("design", "light_aaa", "Debug", [21, 24, 28]),
        ("design", "light_aaa", "Info", [255, 255, 255]),
        ("design", "light_aaa", "Success", [255, 255, 255]),
        ("design", "light_aaa", "Warning", [255, 255, 255]),
        ("design", "light_aaa", "Error", [255, 255, 255]),
        ("design", "dark_aaa", "Debug", [241, 243, 246]),
        ("design", "dark_aaa", "Info", [8, 17, 31]),
        ("design", "dark_aaa", "Success", [6, 33, 15]),
        ("design", "dark_aaa", "Warning", [36, 22, 0]),
        ("design", "dark_aaa", "Error", [42, 6, 6]),
        ("design", "high_contrast_light", "Debug", [0, 0, 0]),
        ("design", "high_contrast_light", "Info", [255, 255, 255]),
        ("design", "high_contrast_light", "Success", [255, 255, 255]),
        ("design", "high_contrast_light", "Warning", [255, 255, 255]),
        ("design", "high_contrast_light", "Error", [255, 255, 255]),
        ("design", "high_contrast_dark", "Debug", [255, 255, 255]),
        ("design", "high_contrast_dark", "Info", [0, 0, 0]),
        ("design", "high_contrast_dark", "Success", [0, 0, 0]),
        ("design", "high_contrast_dark", "Warning", [0, 0, 0]),
        ("design", "high_contrast_dark", "Error", [0, 0, 0]),
        // The soft pair is new in 0.69 (RFC-144): recorded from the drawn code, there being no earlier color to hold.
        ("design", "soft_light", "Debug", [48, 50, 56]),
        ("design", "soft_light", "Info", [248, 246, 240]),
        ("design", "soft_light", "Success", [248, 246, 240]),
        ("design", "soft_light", "Warning", [248, 246, 240]),
        ("design", "soft_light", "Error", [248, 246, 240]),
        ("design", "soft_dark", "Debug", [212, 212, 208]),
        ("design", "soft_dark", "Info", [29, 31, 35]),
        ("design", "soft_dark", "Success", [29, 31, 35]),
        ("design", "soft_dark", "Warning", [29, 31, 35]),
        ("design", "soft_dark", "Error", [29, 31, 35]),
    ];

    fn pinned(kind: &str, name: &str, intent: ToastIntent) -> [u8; 3] {
        PINNED
            .iter()
            .find(|(k, n, i, _)| *k == kind && *n == name && *i == format!("{intent:?}"))
            .unwrap_or_else(|| panic!("no pinned color for {kind} {name} {intent:?}"))
            .3
    }

    #[test]
    fn every_toast_ring_color_is_what_it_was_before_the_rule_moved() {
        let intents = [
            ToastIntent::Debug,
            ToastIntent::Info,
            ToastIntent::Success,
            ToastIntent::Warning,
            ToastIntent::Error,
        ];
        let mut off = Vec::new();
        let mut checked = 0;
        for theme in iced::Theme::ALL {
            for intent in intents {
                let got = rgb(intent_colors(theme, intent, None).1);
                let want = pinned("engine", &format!("{theme:?}"), intent);
                checked += 1;
                if got != want {
                    off.push(format!(
                        "engine {theme:?} {intent:?}: {got:?}, was {want:?}"
                    ));
                }
            }
        }
        #[cfg(feature = "design")]
        for (name, tokens) in snora_design::Tokens::presets() {
            let overrides = crate::design::render::toast_intent_colors(&tokens);
            let theme = snora_style::theme::theme(&tokens);
            for intent in intents {
                let got = rgb(intent_colors(&theme, intent, Some(overrides)).1);
                let want = pinned("design", name, intent);
                checked += 1;
                if got != want {
                    off.push(format!("design {name} {intent:?}: {got:?}, was {want:?}"));
                }
            }
        }
        assert!(checked >= 110, "only {checked} colors checked");
        assert!(off.is_empty(), "toast ring colors changed: {off:?}");
    }
}
