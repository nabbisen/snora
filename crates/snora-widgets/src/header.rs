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
    Element, Length, Padding,
    widget::{container, text},
};

use crate::flow_row::FlowRow;
use snora_core::{LayoutDirection, Menu, MenuAction};

use crate::menu::{MenuGeometry, build_menu};
use crate::row_look::RowLook;
use crate::style::{ControlGeometry, chrome_container_style_with_radius};

/// Geometry parameters [`build_header`] takes, letting [`app_header`]
/// (unstyled) and the `design`-gated styled variant (RFC-040) share one
/// implementation instead of two that could drift.
#[derive(Debug, PartialEq)]
pub(crate) struct HeaderGeometry {
    /// Gap between the title and the first menu, and between the filler
    /// and `end_controls`.
    pub(crate) gap: f32,
    /// Gap between two lines, when the header does not fit on one (RFC-158 R-2).
    pub(crate) line_gap: f32,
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
    /// Forwarded to each menu's items (RFC-162 A-1).
    pub(crate) menu_row: RowLook,
}

impl HeaderGeometry {
    /// Today's literals, unmodified.
    pub(crate) const fn unstyled() -> Self {
        Self {
            gap: 12.0,
            line_gap: 4.0,
            pad_x: 16.0,
            pad_y: 8.0,
            radius: 0.0,
            title_size: None,
            menu_gap: MenuGeometry::unstyled().gap,
            menu_label_size: MenuGeometry::unstyled().label_size,
            control: ControlGeometry::unstyled(),
            menu_row: RowLook::Theme,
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

    // One row that continues on a further line when it does not fit (RFC-158 R-2): the title first, then the menus, then the end
    // controls, which sit at the end edge of the line they land on. The 20 px that follows the title is part of the gap before
    // the first menu, so it is not a child that could start a line.
    let title_gap = geometry.gap + 20.0 + geometry.gap;
    let mut flow = FlowRow::new(geometry.gap, geometry.line_gap)
        .align_y(iced::Alignment::Center)
        .mirrored(direction == LayoutDirection::Rtl)
        .push(title_text);
    let mut first_menu = true;

    // What the header's titles are called, named once, which is how one is told apart after a rebuild: each menu takes the next place
    // (RFC-157 R-3).
    let titles: Vec<String> = menus.iter().map(|menu| menu.label.clone()).collect();
    for (menu, place) in menus
        .into_iter()
        .zip(snora_interaction::Places::new(&titles))
    {
        let is_active = active_menu_id == Some(&menu.id);
        let menu = build_menu(
            menu,
            on_menu_action,
            is_active,
            MenuGeometry {
                gap: geometry.menu_gap,
                label_size: geometry.menu_label_size,
                control: geometry.control,
                anchored: Some(direction == LayoutDirection::Rtl),
                direction,
                row: geometry.menu_row,
            },
            Some(place),
        );
        flow = if std::mem::take(&mut first_menu) {
            flow.push_after(title_gap, menu)
        } else {
            flow.push(menu)
        };
    }

    if let Some(controls) = end_controls {
        flow = flow.pin_last().push(controls);
    }

    container(flow)
        .width(Length::Fill)
        .padding(Padding::from([geometry.pad_y, geometry.pad_x]))
        .style(move |theme| chrome_container_style_with_radius(theme, geometry.radius))
        .into()
}
