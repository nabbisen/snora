//! # Example: context_menu
//!
//! A context menu for each row of a list, asked for by the pointer, by the keyboard and by a
//! button. Demonstrates:
//!
//! * `snora::widget::context_menu(content, id, menu, on_action, direction)`: **a control has
//!   its context menu**, as a select has its list. A right-click on the row, and Shift+F10 or the
//!   Menu key with focus in it, ask for it; the application answers by giving `menu`. Nothing
//!   listens for a key, and nothing places the menu: snora puts it beside the press, or beside
//!   the row for a key, whole and in the window.
//! * **One handler for every row.** The menu's three messages are a header menu's
//!   ([`MenuAction`]): `MenuPressed(id)` asks for it, `MenuCloseRequested(id)` closes it (a press
//!   outside, Escape), `MenuItemPressed { .. }` is an item.
//! * **The "…" button** asks for the same menu with a click, a touch or Enter. A finger has no
//!   right-click, so give a touch reader a button. ↓ is the first item; Escape closes the menu and
//!   gives focus back.
//!
//! Run with:
//!
//! ```text
//! cargo run -p snora-example-context-menu
//! ```

use iced::{
    Element, Length,
    widget::{column, row, space, text},
};
use snora::{AppLayout, LayoutDirection, MenuAction, MenuItem, render, widget::context_menu};

/// The rows: an id, and what they show.
const FILES: [(u8, &str); 4] = [
    (0, "Report.txt"),
    (1, "Budget.csv"),
    (2, "Notes.md"),
    (3, "Photo.png"),
];

/// What the menu does, by the item's id.
const COMMANDS: [&str; 3] = ["Copy", "Paste", "Delete"];

#[derive(Debug, Clone)]
pub(crate) enum Message {
    /// From the menu of one row: asked for, left, or an item.
    Menu(MenuAction<u8, &'static str>),
    /// The row itself was pressed.
    Select(u8),
}

#[derive(Default)]
pub(crate) struct App {
    /// The row whose menu is open.
    open: Option<u8>,
    selected: Option<u8>,
    last_pick: Option<(&'static str, u8)>,
}

impl App {
    fn update(&mut self, msg: Message) {
        match msg {
            Message::Menu(MenuAction::MenuPressed(id)) => self.open = Some(id),
            Message::Menu(MenuAction::MenuCloseRequested(_)) => self.open = None,
            Message::Menu(MenuAction::MenuItemPressed {
                menu_id,
                menu_item_id,
            }) => {
                self.last_pick = Some((menu_item_id, menu_id));
                self.open = None;
            }
            Message::Select(id) => self.selected = Some(id),
        }
    }

    pub(crate) fn view(&self) -> Element<'_, Message> {
        let direction = LayoutDirection::Ltr;
        let mut rows = column![].spacing(8);
        for (id, name) in FILES {
            // The row: the file, and the button that asks for its menu with a click, a touch or Enter.
            let content = row![
                snora::control(text(name).size(13), direction)
                    .id(format!("file-{id}"))
                    .width(Length::Fill)
                    .on_press(Message::Select(id)),
                snora::control(text("…").size(13), direction)
                    .id(format!("more-{id}"))
                    .on_press(Message::Menu(MenuAction::MenuPressed(id))),
            ]
            .spacing(8);
            // The menu is given while it is open, and not otherwise: the state is said once.
            let menu = (self.open == Some(id)).then(|| commands(id));
            rows = rows.push(context_menu(content, id, menu, &Message::Menu, direction));
        }

        let body = column![
            text("Context menu demo").size(28),
            text(
                "Right-click a row, or Tab to it and press Shift+F10 or the Menu key. \
                 The … button asks for the same menu: use it with a finger.",
            )
            .size(13),
            space().height(Length::Fixed(8.0)),
            rows,
            text(match (self.selected, self.last_pick) {
                (_, Some((command, id))) => format!("Last pick: {command} on file {id}"),
                (Some(id), None) => format!("Selected: file {id}"),
                _ => "Last pick: (nothing yet)".into(),
            })
            .size(13),
        ]
        .spacing(12)
        .padding(32)
        .width(Length::Fill);

        render(AppLayout::new(body.into()))
    }
}

/// The menu of row `id`: the same items for each, given the row's own id.
fn commands(id: u8) -> Vec<MenuItem<u8, &'static str>> {
    COMMANDS
        .map(|command| MenuItem {
            menu_id: id,
            id: command,
            label: command.into(),
            icon: None,
        })
        .into()
}

fn main() -> iced::Result {
    iced::application(App::default, App::update, App::view)
        .title(|_: &App| String::from("snora — context menu"))
        .run()
}
