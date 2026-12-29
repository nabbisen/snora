//! Render a [`snora_core::Menu`] into an `iced::Element`.
//!
//! A menu is a trigger button and, while it is active, its list of items. A
//! header's menu floats the list as an overlay anchored to the trigger; a menu
//! in a layer of its own (the context menu) draws it below the trigger.
//!
//! **An open list asks to be closed itself**: inside `snora::render`, a press
//! outside it and Escape publish [`MenuAction::MenuCloseRequested`], unless the
//! application set a message of its own for them.

use std::fmt::Debug;

use iced::{
    Alignment::Center,
    Element,
    alignment::Horizontal,
    widget::{column, container, scrollable, text},
};

use crate::row_look::RowLook;
use crate::whole_rows::{StartPinned, WholeRows};
use snora_core::{LayoutDirection, Menu, MenuAction};
pub(crate) use snora_interaction::scrollbar_style;
use snora_interaction::{ItemPlace, MenuAnchor, MenuPart};

use crate::direction::LogicalRow;
use crate::icon::icon_beside_label;
use crate::style::{
    BUTTON_DEFAULT_PADDING, ControlGeometry, chrome_container_style, control, menu_button_style,
    page_background,
};

/// Geometry parameter [`build_menu`] takes, letting [`render_menu`]
/// (unstyled) and the `design`-gated styled variant (RFC-040) share one
/// implementation.
pub(crate) struct MenuGeometry {
    /// Gap between a menu/item's icon and its label.
    pub(crate) gap: f32,
    /// Trigger and item label size, or `None` to inherit the host's
    /// `default_text_size` (RFC-104). The unstyled path inherits; the
    /// styled path maps it to `Typography::label`.
    pub(crate) label_size: Option<f32>,
    /// The minimum-target token and the focus ring (RFC-116).
    pub(crate) control: ControlGeometry,
    /// `Some(end_aligned)` floats the dropdown as an overlay anchored to the trigger
    /// (the header's menus, RFC-124); `None` draws it inline below the trigger (a menu
    /// in a layer of its own: the context menu, RFC-124 R-4).
    pub(crate) anchored: Option<bool>,
    /// The direction the icon-and-label rows are laid out for (RFC-132): the icon
    /// is at the start edge. The header passes its own; a bare [`render_menu`] is given
    /// one (RFC-133).
    pub(crate) direction: LayoutDirection,
    /// How an item's row is drawn under the pointer and pressed: the look a select's row has (RFC-162 A-1). The title of the menu
    /// keeps `menu_button_style`.
    pub(crate) row: RowLook,
}

impl MenuGeometry {
    /// Today's literal, unmodified.
    pub(crate) const fn unstyled() -> Self {
        Self {
            gap: 6.0,
            label_size: None,
            control: ControlGeometry::unstyled(),
            anchored: None,
            direction: LayoutDirection::Ltr,
            row: RowLook::Theme,
        }
    }
}

/// Render a single menu (header button + dropdown when active).
///
/// `on_action` is called for every interaction and must map the resulting
/// [`MenuAction`] into the application's message type, including
/// [`MenuAction::MenuCloseRequested`], on which the application closes the menu. A plain function
/// item works well here because it has a zero-sized `'static` type and
/// can be passed by reference.
///
/// # Keyboard
///
/// Tab reaches the trigger and each item; Enter and Space press the focused one. **↓, ↑, Home
/// and End move between the items** (RFC-123), but only when the menu is rendered through
/// `snora::render` (as the header's menus and `AppLayout::context_menu` are): the engine's
/// layer stack answers them. A `render_menu` placed in an application's own widget tree gets
/// Tab, Enter and Space and **no arrows**.
///
/// # Direction
///
/// `direction` (RFC-133) lays out the icon-and-label rows of the trigger and of each item: the
/// icon is at the start edge of the label, the left under LTR and the right under RTL.
pub fn render_menu<'a, Message, MenuId, MenuItemId, F>(
    menu: Menu<MenuId, MenuItemId>,
    on_action: &'a F,
    is_active: bool,
    direction: LayoutDirection,
) -> Element<'a, Message>
where
    Message: Clone + 'a,
    MenuId: Clone + Debug + PartialEq + 'a,
    MenuItemId: Clone + Debug + 'a,
    F: Fn(MenuAction<MenuId, MenuItemId>) -> Message + 'a,
{
    build_menu(
        menu,
        on_action,
        is_active,
        MenuGeometry {
            direction,
            ..MenuGeometry::unstyled()
        },
        None,
    )
}

pub(crate) fn build_menu<'a, Message, MenuId, MenuItemId, F>(
    menu: Menu<MenuId, MenuItemId>,
    on_action: &'a F,
    is_active: bool,
    geometry: MenuGeometry,
    // For a header menu: its title's place among the header's titles.
    title_place: Option<ItemPlace>,
) -> Element<'a, Message>
where
    Message: Clone + 'a,
    MenuId: Clone + Debug + PartialEq + 'a,
    MenuItemId: Clone + Debug + 'a,
    F: Fn(MenuAction<MenuId, MenuItemId>) -> Message + 'a,
{
    // The icon-and-label rows are logical rows (RFC-132).
    let direction = geometry.direction;
    // Trigger button (always visible).
    let mut header_content = LogicalRow::new(direction)
        .spacing(geometry.gap)
        .align_y(Center);
    if let Some(ref ic) = menu.icon {
        header_content = header_content.push(icon_beside_label(ic, geometry.label_size));
    }
    // No literal size (RFC-104): inherited unless the geometry maps it.
    let mut trigger_label = text(menu.label).wrapping(iced::widget::text::Wrapping::WordOrGlyph);
    if let Some(size) = geometry.label_size {
        trigger_label = trigger_label.size(size);
    }
    header_content = header_content.push(trigger_label);

    let trigger_msg = on_action(MenuAction::MenuPressed(menu.id.clone()));
    let close_id = menu.id.clone();

    // RFC-116: `control` in place of `button`, so the trigger is a focus
    // target and Enter and Space open the menu. Padding is `button`'s own
    // default, set explicitly because `control` has none.
    let trigger = control(
        header_content,
        menu_button_style,
        geometry.control,
        geometry.label_size,
        page_background,
    )
    .padding(BUTTON_DEFAULT_PADDING)
    .on_press(trigger_msg);
    // A header menu's title does not move when the page changes, so it gets focus back when its
    // menu closes, whatever the page gained or lost (RFC-119).
    let trigger = match title_place {
        Some(place) => place.keep(trigger),
        // A menu on its own (`render_menu`) has no title list to be found by, and no id an application can
        // give: the debug warning never asks for one (RFC-149).
        None => snora_interaction::unwarned(trigger),
    };

    // Dropdown items — only built when this menu is active.
    let mut items: Vec<Element<'a, Message>> = Vec::new();
    if is_active {
        for item in menu.items {
            let mut btn_content = LogicalRow::new(direction)
                .spacing(geometry.gap)
                .align_y(Center);
            if let Some(ref ic) = item.icon {
                btn_content = btn_content.push(icon_beside_label(ic, geometry.label_size));
            }
            let mut item_label =
                text(item.label).wrapping(iced::widget::text::Wrapping::WordOrGlyph);
            if let Some(size) = geometry.label_size {
                item_label = item_label.size(size);
            }
            btn_content = btn_content.push(item_label);
            // The row is as wide as the card (RFC-162 R-1), and the label stands against the start edge of it: the left, or the right
            // under RTL, in a header's dropdown as in a menu in a layer of its own and in a select (RFC-162 A-2; RFC-133 had left the
            // header's at the left).
            let btn_content = StartPinned::new(
                btn_content,
                match direction {
                    LayoutDirection::Ltr => Horizontal::Left,
                    LayoutDirection::Rtl => Horizontal::Right,
                },
            );

            let msg = on_action(MenuAction::MenuItemPressed {
                menu_id: item.menu_id.clone(),
                menu_item_id: item.id.clone(),
            });

            // The items are snora's own, and an application cannot name one: the debug warning never
            // asks for an id (RFC-149).
            items.push(
                snora_interaction::unwarned(
                    control(
                        btn_content,
                        geometry.row.style(),
                        geometry.control,
                        geometry.label_size,
                        page_background,
                    )
                    .padding(BUTTON_DEFAULT_PADDING)
                    .on_press(msg),
                )
                .into(),
            );
        }
    }

    match geometry.anchored {
        None => {
            // The trigger and the items hug the start edge of the menu (RFC-133): the left under
            // LTR, the right under RTL, where `column`'s own alignment is physical.
            let start = match direction {
                LayoutDirection::Ltr => iced::Alignment::Start,
                LayoutDirection::Rtl => iced::Alignment::End,
            };
            let mut stack = column![MenuPart::trigger(trigger)].align_x(start);
            if !items.is_empty() {
                // **What does not fit scrolls** (RFC-159 A-1): a menu in a layer of its own is as tall as its items unless the room
                // is less, and then the items scroll beneath the trigger. A menu that fits is laid out as it was.
                let measure = snora_interaction::SheetMeasure {
                    body: geometry.label_size.map(iced::Pixels),
                    min_target: geometry.control.min_target,
                    ring_reach: geometry.control.ring_offset,
                };
                stack = stack.push(MenuPart::items(snora_interaction::scrolling_layer(
                    WholeRows::new(items).into(),
                    |scroller| scroller,
                    measure,
                    snora_interaction::ScrollKeys::WhenFocusInside,
                    None,
                )));
            }
            container(stack).into()
        }
        Some(end_aligned) => {
            // A menu with no items opens nothing: there is no empty card. The items are in
            // a `scrollable`, which is what lets a dropdown taller than the window
            // scroll (RFC-124); it is always there, so the tree does not change shape
            // with the item count.
            //
            // **The items are inset by the ring's reach inside the scrollable**, because a
            // scrollable clips what it holds: an item's focus ring is drawn outside it,
            // and without the inset the ring would lose its left and right sides, and its
            // top on the first item and bottom on the last.
            let reach = geometry.control.ring_offset;
            let dropdown = (!items.is_empty()).then(|| {
                container(
                    // `spacing`: when the list overflows, the scrollbar is beside the items, not over the end side of their
                    // rings; a list that fits is laid out as before.
                    scrollable(container(WholeRows::new(items)).padding(reach))
                        .spacing(0)
                        .style(scrollbar_style),
                )
                .style(dropdown_card)
                .into()
            });
            // A press outside the open menu and Escape ask the application to close it, where it set no `on_close_menus` (RFC-164 F-4).
            MenuAnchor::new(trigger, dropdown, end_aligned, geometry.control.ring_offset)
                .asks_with(move || on_action(MenuAction::MenuCloseRequested(close_id.clone())))
                .into()
        }
    }
}

/// The dropdown's own surface: it floats over the page, so it has a fill of its own
/// (inline, it sat on the header's).
pub(crate) fn dropdown_card(theme: &iced::Theme) -> container::Style {
    container::Style {
        background: Some(iced::Background::Color(page_background(theme))),
        ..chrome_container_style(theme)
    }
}
