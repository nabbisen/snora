//! Anchored source for `docs/src/guides/keyboard.md` (RFC-136).

use iced::Task;
use iced::keyboard::Key;

#[derive(Clone)]
enum Message {
    CloseMyOverlay,
}

struct App {
    my_overlay_open: bool,
}

impl App {
    fn update(&mut self, msg: Message) -> Task<Message> {
        Task::none()
    }

#[rustfmt::skip]
    fn on_key(&mut self, key: Key) -> Task<Message> {
// ANCHOR: keyboard_escape
if key == iced::keyboard::Key::Named(iced::keyboard::key::Named::Escape) && self.my_overlay_open {
    return self.update(Message::CloseMyOverlay);
}
// ANCHOR_END: keyboard_escape
Task::none()
}
}

// RFC-137: a disclosure keeps focus.
mod disclosure {
    use iced::Element;
    use iced::widget::text;

    #[derive(Clone)]
    enum Message {
        Toggle(String),
    }

    struct Node {
        path: String,
        name: String,
    }

    #[rustfmt::skip]
    fn node_row(node: &Node, direction: snora::LayoutDirection) -> Element<'_, Message> {
// ANCHOR: keeps_focus
snora::control(text(node.name.as_str()), direction)
    .on_press(Message::Toggle(node.path.clone()))
    // The node's path names the node; a row number would name another one after a folder above opens.
    .keeps_focus(format!("node:{}", node.path))
    .into()
// ANCHOR_END: keeps_focus
}
}

// RFC-149: a row's id stays the same, so focus stays on it when rows arrive.
mod rows {
    use iced::Element;
    use iced::widget::text;

    #[derive(Clone)]
    enum Message {
        Open(u64),
    }

    struct Row {
        key: u64,
        title: String,
    }

    #[rustfmt::skip]
    fn row(row: &Row, direction: snora::LayoutDirection) -> Element<'_, Message> {
// ANCHOR: rows_id
snora::control(text(row.title.as_str()), direction)
    .on_press(Message::Open(row.key))
    // The row's own key names it, not its place: focus stays on this row when rows arrive above it.
    .id(format!("row:{}", row.key))
    .into()
// ANCHOR_END: rows_id
}
}

// RFC-149 part 2: a list keeps each row's state with its key, so no id is needed.
mod rows_list {
    use iced::Element;
    use iced::widget::text;

    #[derive(Clone)]
    enum Message {
        Open(u64),
        Typed(String),
    }

    struct Row {
        key: u64,
        title: String,
    }

    // One key type for the rows the items give and for the row that no item gives.
    #[derive(Clone, PartialEq, Eq, Hash)]
    enum Key {
        Row(u64),
        Draft,
    }

    #[rustfmt::skip]
    fn rows<'a>(rows: &'a [Row], draft: &'a str, direction: snora::LayoutDirection) -> Element<'a, Message> {
// ANCHOR: rows_list
snora::list(
    rows,
    |row| Key::Row(row.key),
    |row| snora::control(text(row.title.as_str()), direction).on_press(Message::Open(row.key)).into(),
)
// An input of the same list keeps its caret when rows arrive above it.
.push(Key::Draft, snora::text_input(draft, snora::LayoutDirection::Ltr).hint("Say something").on_input(Message::Typed))
.into()
// ANCHOR_END: rows_list
}
}
