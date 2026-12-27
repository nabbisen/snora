//! Breadcrumb trail — a horizontal sequence of ancestor links plus
//! the current page as a non-clickable leaf.
//!
//! Layout (logical, ABDD):
//!
//! ```text
//!  Home › Library › Books › The Hobbit
//!  └────┘ └───────┘ └────┘  └────────┘
//!  ancestor ancestor ancestor   leaf
//!  (clickable)                   (plain text)
//! ```
//!
//! Under [`LayoutDirection::Rtl`] the trail is mirrored as a whole (it starts at
//! the right edge) and the separator glyph flips (`›` → `‹`). **The order is
//! logical** (RFC-132): the crumbs stay in trail order in the tree, so Tab
//! visits the first crumb first under both directions, and a change of
//! direction keeps every crumb's state.

use std::fmt::Debug;

use iced::{
    Alignment::Center,
    Color, Element, Length, Padding, Theme,
    widget::{button, column, container, space, text},
};

use snora_core::{BreadcrumbAction, Crumb, LayoutDirection};

use crate::direction::LogicalRow;
use crate::flow_row::FlowRow;
use crate::style::{ControlGeometry, control, page_background};

/// Geometry parameters [`build_breadcrumb`] takes, letting
/// [`app_breadcrumb`] (unstyled) and the `design`-gated styled variant
/// (RFC-040) share one implementation.
#[derive(Debug, PartialEq)]
pub(crate) struct CrumbGeometry {
    /// Gap between a crumb and its trailing separator.
    pub(crate) gap: f32,
    /// Trail container's horizontal padding.
    pub(crate) row_pad_x: f32,
    /// Trail container's vertical padding.
    pub(crate) row_pad_y: f32,
    /// Per-crumb button horizontal padding.
    pub(crate) btn_pad_x: f32,
    /// Per-crumb button vertical padding.
    pub(crate) btn_pad_y: f32,
    /// Per-crumb button corner radius.
    pub(crate) btn_radius: f32,
    /// Crumb and separator label size, or `None` to inherit the host's
    /// `default_text_size` (RFC-104). The unstyled path inherits; the
    /// styled path maps it to `Typography::label`.
    pub(crate) label_size: Option<f32>,
    /// The minimum-target token and the focus ring (RFC-116).
    pub(crate) control: ControlGeometry,
    /// **The share of the page's text color the separator takes**, mixed with the page's background (the rest). `0.5` is the
    /// share it has always had, and what the unstyled path keeps (iced's stock themes, each swept). The styled path takes the
    /// smallest share from 0.5 up that holds 3:1 on every surface (RFC-144 step 1), which is 0.5 itself in every preset but
    /// `soft_light`, so no other preset's pixels move.
    pub(crate) separator_share: f32,
}

impl CrumbGeometry {
    /// Today's literals, unmodified.
    pub(crate) const fn unstyled() -> Self {
        Self {
            gap: 6.0,
            row_pad_x: 12.0,
            row_pad_y: 4.0,
            btn_pad_x: 4.0,
            btn_pad_y: 2.0,
            btn_radius: 3.0,
            label_size: None,
            control: ControlGeometry::unstyled(),
            separator_share: SEPARATOR_SHARE,
        }
    }
}

/// The share of the text color the separator has always been drawn with: half text, half page.
pub(crate) const SEPARATOR_SHARE: f32 = 0.5;

/// Build a breadcrumb trail.
///
/// * `crumbs` — the ordered sequence from root to leaf. The application
///   is responsible for marking exactly one entry as the leaf
///   ([`Crumb::leaf`]); ancestor entries ([`Crumb::ancestor`]) emit a
///   [`BreadcrumbAction::Pressed`] when clicked.
/// * `on_action` — maps [`BreadcrumbAction`] into your message type.
/// * `direction` — application's reading direction. Determines the
///   visual order *and* the separator glyph.
///
/// Empty crumb lists are valid and render as an empty row — no special
/// case for "no breadcrumb".
///
/// **Where focus goes when an ancestor is pressed (RFC-120).** Pressing an
/// ancestor makes it the current page: it becomes plain text, and the crumbs
/// deeper than it go. If it had focus, focus moves to **the nearest crumb still
/// there in the bar, the one before it** (its new parent), so it stays in the
/// bar. It is the same crumb under right-to-left, where Tab also follows the
/// reading order.
/// From the root crumb there is no crumb left, and **nothing is focused**: not
/// the controls beyond the bar.
///
/// If your container is left with no control in it, snora cannot tell that it is still
/// there, and treats it as gone: focus moves to the nearest control in the container
/// around it.
pub fn app_breadcrumb<'a, Message, CrumbId, F>(
    crumbs: Vec<Crumb<CrumbId>>,
    on_action: &'a F,
    direction: LayoutDirection,
) -> Element<'a, Message>
where
    Message: Clone + 'a,
    CrumbId: Clone + Debug + 'a,
    F: Fn(BreadcrumbAction<CrumbId>) -> Message + 'a,
{
    build_breadcrumb(crumbs, on_action, direction, CrumbGeometry::unstyled())
}

pub(crate) fn build_breadcrumb<'a, Message, CrumbId, F>(
    crumbs: Vec<Crumb<CrumbId>>,
    on_action: &'a F,
    direction: LayoutDirection,
    geometry: CrumbGeometry,
) -> Element<'a, Message>
where
    Message: Clone + 'a,
    CrumbId: Clone + Debug + 'a,
    F: Fn(BreadcrumbAction<CrumbId>) -> Message + 'a,
{
    let separator = match direction {
        LayoutDirection::Ltr => "›",
        LayoutDirection::Rtl => "‹",
    };

    // Pressing an ancestor makes it the current page, and the crumbs deeper than
    // it go: how many targets go with it (RFC-120), counted in the trail's own
    // order, which is also the tree's order under both directions (RFC-132).
    let deeper: Vec<usize> = (0..crumbs.len())
        .map(|i| crumbs[i + 1..].iter().filter(|c| !c.is_leaf).count())
        .collect();
    // Each crumb also carries its place in the trail **as declared**, so a
    // shortcut to the parent finds it whichever way the row is mirrored
    // (RFC-116 R-2).
    let crumbs: Vec<_> = crumbs
        .into_iter()
        .zip(deeper)
        .enumerate()
        .map(|(index, (crumb, deeper))| (index, crumb, deeper))
        .collect();
    // `Fill` wide, so the trail starts at the start edge of its bar: a trail
    // as wide as its content would be reflected about its own width and stay
    // at the left under RTL.
    // **A trail that does not fit continues on a further line** (RFC-158 R-2), breaking between crumbs: each crumb is a unit with
    // the separator that follows it, which stays with it, and the crumb is what yields (it wraps) when the unit is wider than the line.
    let mut trail = FlowRow::new(geometry.gap, 2.0)
        .align_y(iced::Alignment::Center)
        .mirrored(direction == LayoutDirection::Rtl);

    let last = crumbs.len().saturating_sub(1);
    for (i, (index, crumb, deeper)) in crumbs.into_iter().enumerate() {
        let is_leaf = crumb.is_leaf;
        let crumb = render_crumb(
            // In Tab order the deeper crumbs come after this one, under both
            // directions (RFC-132).
            (crumb, index, (0, deeper)),
            on_action,
            geometry.btn_pad_x,
            geometry.btn_pad_y,
            geometry.btn_radius,
            geometry.label_size,
            geometry.control,
        );
        if i < last {
            // The separator follows the crumbs' own size (RFC-104).
            let share = geometry.separator_share;
            let mut glyph = text(separator).style(move |theme: &Theme| iced::widget::text::Style {
                color: Some(separator_color(theme, share)),
            });
            if let Some(size) = geometry.label_size {
                glyph = glyph.size(size);
            }
            let unit = LogicalRow::new(direction)
                .spacing(geometry.gap)
                .align_y(Center)
                .push(crumb)
                .push(glyph)
                .first_yields();
            trail = place(trail, is_leaf, geometry.btn_pad_x, unit);
        } else {
            trail = place(trail, is_leaf, geometry.btn_pad_x, crumb);
        }
    }

    // The bar stays when its last ancestor is pressed (it holds the current
    // page's name), so it is the group focus stays in, and an empty bar means
    // nothing is focused, not the footer beyond it (RFC-120 D-3).
    snora_interaction::Group::new(
        container(trail)
            .width(Length::Fill)
            .padding(Padding::from([geometry.row_pad_y, geometry.row_pad_x])),
    )
    .into()
}

/// Height of an ancestor's underline, in logical pixels (RFC-109).
///
/// One pixel is the minimum that can be drawn at all; the rule is a
/// mark, not a weight, so it takes the minimum.
pub(crate) const RULE_HEIGHT: f32 = 1.0;

/// The ancestor's underline (RFC-109 Q-1/Q-2).
///
/// **`snap: true` changes nothing that has been measured, and is kept
/// anyway.** The flag reaches the quad (`iced_widget::container`
/// forwards it to `renderer::Quad::snap`), but in iced 0.14 only
/// `iced_wgpu` reads it — `iced_tiny_skia` has no snapping at all, so
/// the harness, pinned to tiny-skia, cannot observe it: with and
/// without the flag the drawn rows are byte-identical. **And on wgpu
/// they are byte-identical too**, measured on this rule at the
/// simulator's scale 2: wgpu already draws it as two solid rows.
///
/// An earlier version of this comment said snapping removed a smear on
/// wgpu, citing RFC-108's Unit 0. That table compared wgpu against
/// tiny-skia rather than snapped against unsnapped, and tiny-skia
/// ignores the flag, so it could not have shown that.
///
/// The offset is fractional either way and cannot be made whole in
/// layout: it includes the label's height, which is the host's
/// `default_text_size` times the line height — 26.8 at the default
/// size, 26.2 on the design path. The flag stays because it is iced's
/// documented instruction for aligning a quad to the grid, and because
/// only scale 2 has been measured.
///
/// **The color is the resting label color, `background.base.text`,
/// in every status.** A container's style closure receives the theme
/// and nothing else — it cannot see whether the button above it is
/// hovered — so the rule cannot follow `crumb_button_style`'s hovered
/// arm (`background.weak.text`). On the four design presets and on 14
/// of iced's 22 stock themes those two colors are the same value, so
/// the rule matches the label exactly; on the other 8 the hovered
/// label shifts by one tier while the rule holds.
///
/// **On hover the rule is drawn over `background.weak.color`, and
/// `base.text` is not iced's pairing for that tier** — it is the
/// pairing for `base.color`. So nothing guarantees it, and it is
/// asserted instead:
/// `contrast_tests::crumb_rule_stays_visible_on_the_hover_fill`
/// measures it over all 22 stock themes and all four presets. Lowest
/// is Kanagawa Lotus at 4.51:1, against a 3.0 floor.
pub(crate) fn crumb_rule_style(theme: &Theme) -> container::Style {
    use iced::Background;
    container::Style {
        background: Some(Background::Color(
            theme.extended_palette().background.base.text,
        )),
        snap: true,
        ..container::Style::default()
    }
}

/// Puts a unit of the trail in the flow. **The current page is plain text and the ancestors are buttons with padding**, so when a
/// line begins with the current page its words would start `pad` before the words of the crumbs above it. On a further line it
/// is indented by that padding, so the words line up; on the first line it is not, so a trail that fits has the pixels it had.
fn place<'a, Message: 'a>(
    trail: FlowRow<'a, Message>,
    is_leaf: bool,
    pad: f32,
    unit: impl Into<Element<'a, Message>>,
) -> FlowRow<'a, Message> {
    if is_leaf {
        trail.push_indented(pad, unit)
    } else {
        trail.push(unit)
    }
}

/// One crumb, with how many focus targets go with it when it is pressed
/// (`removes`: before it and after it, in Tab order; RFC-120).
fn render_crumb<'a, Message, CrumbId, F>(
    (crumb, index, removes): (Crumb<CrumbId>, usize, (usize, usize)),
    on_action: &'a F,
    btn_pad_x: f32,
    btn_pad_y: f32,
    btn_radius: f32,
    label_size: Option<f32>,
    control_geometry: ControlGeometry,
) -> Element<'a, Message>
where
    Message: Clone + 'a,
    CrumbId: Clone + Debug + 'a,
    F: Fn(BreadcrumbAction<CrumbId>) -> Message + 'a,
{
    let mut label = text(crumb.label).wrapping(iced::widget::text::Wrapping::WordOrGlyph);
    if let Some(size) = label_size {
        label = label.size(size);
    }

    if crumb.is_leaf {
        // Plain text — the user is here, and the absence of the rule
        // below is what says so (RFC-109).
        label.into()
    } else {
        let id_for_msg = crumb.id.clone();
        // The rule goes inside the button, under the label and spanning
        // it: inside, so the whole mark is part of the same pointer
        // target and moves with it; `Length::Fill` inside a column that
        // shrinks to its content, so it takes the label's width rather
        // than a width this function would have to guess.
        let underlined = column![
            label,
            container(space())
                .width(Length::Fill)
                .height(RULE_HEIGHT)
                .style(crumb_rule_style),
        ]
        .width(Length::Shrink);
        // RFC-116: `control` in place of `button`, so an ancestor crumb is a
        // focus target and Enter and Space press it.
        //
        // **Not `ItemPlace::keep`** (RFC-149 round 2): pressing an ancestor removes the crumbs deeper than
        // it (`removes` below), and a control that goes away cannot also keep focus. The trail is
        // snora's own and an application cannot name a crumb, so the warning never asks for an id.
        snora_interaction::unwarned(
            control(
                underlined,
                move |theme: &Theme, status| crumb_button_style(theme, status, btn_radius),
                control_geometry,
                label_size,
                page_background,
            )
            .on_press_with(move || on_action(BreadcrumbAction::Pressed(id_for_msg.clone())))
            .removes(removes.0, removes.1)
            .tag(snora_interaction::Role::Crumb, index)
            .padding(Padding::from([btn_pad_y, btn_pad_x])),
        )
        .into()
    }
}

/// Plain text-only style for ancestor crumbs. Hover gets a subtle
/// background to signal interactivity.
///
/// **Corrected (RFC-085, found by the widget-layer suite's own derived
/// coverage — not one of F-13/F-14/F-15).** `text_color` was always
/// `primary.base.color`, a **background-tier** family used as a
/// foreground against `background.weak.color` (hovered/pressed) or the
/// page background (default) — neither of which it was calibrated
/// against. Measured: 3.42:1 (stock light), 2.99–2.03:1 (stock dark).
/// `background.base.text` / `background.weak.text` are iced's own
/// guaranteed pairings for the two backgrounds this actually paints.
pub(crate) fn crumb_button_style(
    theme: &Theme,
    status: button::Status,
    radius: f32,
) -> button::Style {
    use iced::{Background, Border};
    let palette = theme.extended_palette();
    let (background, text_color) = match status {
        button::Status::Hovered | button::Status::Pressed => (
            Some(Background::Color(palette.background.weak.color)),
            palette.background.weak.text,
        ),
        _ => (None, palette.background.base.text),
    };
    button::Style {
        background,
        text_color,
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: radius.into(),
        },
        ..button::Style::default()
    }
}

/// Subtle gray for the separator glyph — not the same color as
/// clickable ancestor labels, so the eye reads "punctuation".
///
/// `share` of the page's text color, the rest the page's background: [`SEPARATOR_SHARE`] unless a styled breadcrumb found that a
/// palette needs more to hold 3:1 (RFC-144 step 1).
fn separator_color(theme: &Theme, share: f32) -> Color {
    let p = theme.extended_palette();
    let fg = p.background.base.text;
    let bg = p.background.base.color;
    Color {
        r: fg.r * share + bg.r * (1.0 - share),
        g: fg.g * share + bg.g * (1.0 - share),
        b: fg.b * share + bg.b * (1.0 - share),
        a: 1.0,
    }
}
