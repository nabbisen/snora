//! A minimal desktop-style header bar.
//!
//! Layout (logical, ABDD):
//!
//! ```text
//!  ┌────────────────────────────────────────────────────────────────┐
//!  │ [title] [menu] [menu] [menu] ...           ...   [end_controls]│
//!  └────────────────────────────────────────────────────────────────┘
//!    └────────── start ──────────┘            └────── end ─────────┘
//! ```
//!
//! Under [`LayoutDirection::Rtl`] the header is **mirrored whole** (RFC-132): the
//! title is at the right edge, the menus follow it to the left, and the end
//! controls are at the left edge. Every row inside it is a logical row, not only
//! the two groups, so the picture is the left-to-right one reflected. The
//! widgets stay in the same order in the tree under both directions: Tab visits
//! the menus before the end controls under both, and a change of direction
//! keeps focus.

use std::fmt::Debug;

use iced::{
    Alignment::Center,
    Element, Length, Padding,
    widget::{container, space, text},
};

use snora_core::{LayoutDirection, Menu, MenuAction};

use crate::direction::{LogicalRow, row_dir};
use crate::menu::{MenuGeometry, build_menu};
use crate::style::{ControlGeometry, chrome_container_style_with_radius};

/// Geometry parameters [`build_header`] takes, letting [`app_header`]
/// (unstyled) and the `design`-gated styled variant (RFC-040) share one
/// implementation instead of two that could drift.
#[derive(Debug, PartialEq)]
pub(crate) struct HeaderGeometry {
    /// Gap between the title and the first menu, and between the filler
    /// and `end_controls`.
    pub(crate) gap: f32,
    /// Horizontal container padding.
    pub(crate) pad_x: f32,
    /// Vertical container padding.
    pub(crate) pad_y: f32,
    /// Chrome container corner radius.
    pub(crate) radius: f32,
    /// Title size, or `None` to inherit the host's `default_text_size`
    /// (RFC-104). The unstyled path inherits; the styled path maps it to
    /// `Typography::title`. The title's **bold weight is not a size** and
    /// is unchanged either way.
    pub(crate) title_size: Option<f32>,
    /// The size the header's menus label themselves with, mirrored into
    /// [`MenuGeometry`] the same way `menu_gap` is.
    pub(crate) menu_label_size: Option<f32>,
    /// Forwarded to each rendered [`Menu`]'s icon-label gap.
    pub(crate) menu_gap: f32,
    /// Forwarded to each menu's controls (RFC-116).
    pub(crate) control: ControlGeometry,
}

impl HeaderGeometry {
    /// Today's literals, unmodified.
    pub(crate) const fn unstyled() -> Self {
        Self {
            gap: 12.0,
            pad_x: 16.0,
            pad_y: 8.0,
            radius: 0.0,
            title_size: None,
            menu_gap: MenuGeometry::unstyled().gap,
            menu_label_size: MenuGeometry::unstyled().label_size,
            control: ControlGeometry::unstyled(),
        }
    }
}

/// Build an application header.
///
/// * `title` — the app name, rendered bold at the start edge.
/// * `menus` — drop-down menus (File / View / ...). Rendered immediately
///   after the title. Pass `vec![]` for a title-only header.
/// * `on_menu_action` — maps [`MenuAction`] events into your message type.
/// * `active_menu_id` — the currently-open menu, if any. Needed so the
///   menu widget can render its dropdown items. Usually a field on your
///   application state.
/// * `end_controls` — optional element pinned to the end edge
///   (right under LTR, left under RTL). Typically status indicators,
///   theme toggles, etc.
/// * `direction` — application's reading direction.
pub fn app_header<'a, Message, MenuId, MenuItemId, F>(
    title: &'a str,
    menus: Vec<Menu<MenuId, MenuItemId>>,
    on_menu_action: &'a F,
    active_menu_id: Option<&MenuId>,
    end_controls: Option<Element<'a, Message>>,
    direction: LayoutDirection,
) -> Element<'a, Message>
where
    Message: Clone + 'a,
    MenuId: Clone + Debug + PartialEq + 'a,
    MenuItemId: Clone + Debug + 'a,
    F: Fn(MenuAction<MenuId, MenuItemId>) -> Message + 'a,
{
    build_header(
        title,
        menus,
        on_menu_action,
        active_menu_id,
        end_controls,
        direction,
        HeaderGeometry::unstyled(),
    )
}

pub(crate) fn build_header<'a, Message, MenuId, MenuItemId, F>(
    title: &'a str,
    menus: Vec<Menu<MenuId, MenuItemId>>,
    on_menu_action: &'a F,
    active_menu_id: Option<&MenuId>,
    end_controls: Option<Element<'a, Message>>,
    direction: LayoutDirection,
    geometry: HeaderGeometry,
) -> Element<'a, Message>
where
    Message: Clone + 'a,
    MenuId: Clone + Debug + PartialEq + 'a,
    MenuItemId: Clone + Debug + 'a,
    F: Fn(MenuAction<MenuId, MenuItemId>) -> Message + 'a,
{
    // Start group: [title, gap, menus...].
    // The weight stays; the size does not (RFC-104). Without a mapped
    // size the title inherits the host's `default_text_size`.
    let mut title_text = text(title)
        .font(iced::Font {
            weight: iced::font::Weight::Bold,
            ..Default::default()
        })
        .wrapping(iced::widget::text::Wrapping::WordOrGlyph);
    if let Some(size) = geometry.title_size {
        title_text = title_text.size(size);
    }

    let mut start_group = LogicalRow::new(direction)
        .push(title_text)
        .push(container(space()).width(Length::Fixed(20.0)))
        .align_y(Center)
        .spacing(geometry.gap);

    // What the header's titles are called, named once, which is how one is told apart after a rebuild: each menu takes the next place
    // (RFC-157 R-3).
    let titles: Vec<String> = menus.iter().map(|menu| menu.label.clone()).collect();
    for (menu, place) in menus
        .into_iter()
        .zip(snora_interaction::Places::new(&titles))
    {
        let is_active = active_menu_id == Some(&menu.id);
        start_group = start_group.push(build_menu(
            menu,
            on_menu_action,
            is_active,
            MenuGeometry {
                gap: geometry.menu_gap,
                label_size: geometry.menu_label_size,
                control: geometry.control,
                anchored: Some(direction == LayoutDirection::Rtl),
                direction,
            },
            Some(place),
        ));
    }

    // Middle filler — pushes end_controls to the far edge.
    let filler = container(space()).width(Length::Fill);

    // Compose start + filler + end in logical order. The filler is a child of
    // its own row so that the end controls sit at the end edge under both
    // directions; both rows are logical rows (RFC-132).
    let end_side: Element<'_, Message> = match end_controls {
        Some(ctrls) => LogicalRow::new(direction)
            .push(filler)
            .push(ctrls)
            .align_y(Center)
            .spacing(geometry.gap)
            .into(),
        None => filler.into(),
    };

    let header_row = row_dir(direction, start_group, end_side).align_y(Center);

    container(header_row)
        .width(Length::Fill)
        .padding(Padding::from([geometry.pad_y, geometry.pad_x]))
        .style(move |theme| chrome_container_style_with_radius(theme, geometry.radius))
        .into()
}
