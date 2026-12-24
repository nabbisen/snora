//! # Example: header_menu
//!
//! Classic File / View / Help drop-down menu bar. Demonstrates:
//!
//! * `Menu` / `MenuItem` / `MenuAction` vocabulary from `snora-core`.
//! * The `snora::widget::app_header` helper consuming `Vec<Menu<_, _>>`.
//! * How to close an open header dropdown on a click outside it, or Escape:
//!   set `AppLayout::on_close_menus`. `app_header`'s dropdown floats over the
//!   page, and snora covers the page while it is open; there is nothing else
//!   to wire.
//! * Application-defined `MenuId` and `MenuItemId` enums.
//!
//! Run with:
//!
//! ```text
//! cargo run -p snora-example-header-menu
//! ```

use iced::{
    Element, Length, Subscription, Task,
    widget::{container, space, text},
};
use snora::{AppLayout, LayoutDirection, Menu, MenuAction, MenuItem, render, widget::app_header};

// ---------------------------------------------------------------------
// Application-defined menu identities.
// ---------------------------------------------------------------------
//
// These are your types, not snora's. snora threads them through the menu
// widget via generics and echoes them back on `MenuAction`.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MenuId {
    File,
    View,
    Help,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MenuItemId {
    New,
    Open,
    Quit,
    ToggleStatus,
    About,
}

#[derive(Debug, Clone)]
pub(crate) enum Message {
    HeaderAction(MenuAction<MenuId, MenuItemId>),
    CloseMenus,
    /// A key press, for Tab.
    KeyPressed(iced::keyboard::Key, iced::keyboard::Modifiers),
    Ignored,
}

#[derive(Default)]
pub(crate) struct App {
    /// Which menu is currently open, if any.
    active: Option<MenuId>,
    show_status: bool,
    last_action: String,
}

impl App {
    fn update(&mut self, msg: Message) -> Task<Message> {
        match msg {
            Message::HeaderAction(action) => match action {
                MenuAction::MenuPressed(id) => {
                    // Same menu → toggle closed; different menu → switch.
                    self.active = if self.active == Some(id) {
                        None
                    } else {
                        Some(id)
                    };
                }
                MenuAction::MenuItemPressed { menu_item_id, .. } => {
                    self.active = None;
                    match menu_item_id {
                        MenuItemId::New => self.last_action = "File / New".into(),
                        MenuItemId::Open => self.last_action = "File / Open".into(),
                        MenuItemId::Quit => self.last_action = "File / Quit".into(),
                        MenuItemId::ToggleStatus => {
                            self.show_status = !self.show_status;
                            self.last_action = "View / Toggle status".into();
                        }
                        MenuItemId::About => self.last_action = "Help / About".into(),
                    }
                }
            },
            Message::CloseMenus => self.active = None,
            // iced binds no Tab of its own: `traverse` moves focus on Tab and
            // Shift+Tab. Without this arm no control can be reached by key.
            Message::KeyPressed(key, modifiers) => {
                if let Some(task) = snora::keyboard::traverse(key, modifiers) {
                    return task;
                }
            }
            Message::Ignored => {}
        }
        Task::none()
    }

    /// Key presses, for Tab (see `update`).
    fn subscription(&self) -> Subscription<Message> {
        iced::keyboard::listen().map(|event| match event {
            iced::keyboard::Event::KeyPressed { key, modifiers, .. } => {
                Message::KeyPressed(key, modifiers)
            }
            _ => Message::Ignored,
        })
    }

    pub(crate) fn view(&self) -> Element<'_, Message> {
        // Build the menu definitions. The list is application-owned —
        // snora sees plain data.
        let menus = vec![
            Menu {
                id: MenuId::File,
                label: "File".into(),
                icon: None,
                items: vec![
                    item(MenuId::File, MenuItemId::New, "New"),
                    item(MenuId::File, MenuItemId::Open, "Open…"),
                    item(MenuId::File, MenuItemId::Quit, "Quit"),
                ],
            },
            Menu {
                id: MenuId::View,
                label: "View".into(),
                icon: None,
                items: vec![item(
                    MenuId::View,
                    MenuItemId::ToggleStatus,
                    "Toggle status line",
                )],
            },
            Menu {
                id: MenuId::Help,
                label: "Help".into(),
                icon: None,
                items: vec![item(MenuId::Help, MenuItemId::About, "About")],
            },
        ];

        let header = app_header(
            "snora — header menu",
            menus,
            &Message::HeaderAction,
            self.active.as_ref(),
            None,
            LayoutDirection::Ltr,
        );

        let body_column = iced::widget::column![
            text("Header menu demo").size(28),
            text(
                "Open any menu from the bar above. Picking an item updates \
                 the status line. Clicking outside an open menu, or pressing \
                 Escape, closes it — that happens because we set \
                 `on_close_menus` on the AppLayout.",
            )
            .size(13),
            space().height(Length::Fixed(12.0)),
            text(format!(
                "Last action: {}",
                if self.last_action.is_empty() {
                    "(none)"
                } else {
                    self.last_action.as_str()
                }
            ))
            .size(13),
            if self.show_status {
                text("Status line is ON.").size(12).into()
            } else {
                Element::<Message>::from(space().height(Length::Fixed(0.0)))
            },
        ]
        .spacing(8);

        let body = container(body_column)
            .padding(32)
            .width(Length::Fill)
            .height(Length::Fill);

        let layout = AppLayout::new(body.into())
            .header(header)
            .on_close_menus(Message::CloseMenus);

        render(layout)
    }
}

fn item(menu_id: MenuId, id: MenuItemId, label: &str) -> MenuItem<MenuId, MenuItemId> {
    MenuItem {
        menu_id,
        id,
        label: label.into(),
        icon: None,
    }
}

fn main() -> iced::Result {
    iced::application(App::default, App::update, App::view)
        .title(|_: &App| String::from("snora — header menu"))
        .subscription(App::subscription)
        .run()
}
