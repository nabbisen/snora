//! Anchored source for `docs/src/getting-started/04-toasts.md` (RFC-136): the application, in the pieces the page shows.

// ANCHOR: toasts_state
use iced::Task;
use snora::{Toast, ToastIntent};

struct App {
    toasts: Vec<Toast<Message>>,
    next_id: u64,
}

#[derive(Debug, Clone)]
enum Message {
    ShowSaved,
    Dismiss(u64), // the × was pressed, or the toast's time ran out
}
// ANCHOR_END: toasts_state

impl App {
    #[rustfmt::skip]
    // ANCHOR: toasts_update
    fn update(&mut self, msg: Message) -> Task<Message> {
    if let Message::ShowSaved = msg {
        let id = self.next_id;
        self.next_id += 1;
        self.toasts.push(Toast::new(
            id,
            ToastIntent::Success,
            "Saved",
            "Document written to disk.",
            Message::Dismiss(id),
        ));
    }
    if let Message::Dismiss(id) = msg {
        self.toasts.retain(|t| t.id != id);
    }
    Task::none()
}
    // ANCHOR_END: toasts_update
}

impl App {
    // The reader's own content.
    fn my_body(&self) -> iced::Element<'_, Message> {
        iced::widget::space().into()
    }

#[rustfmt::skip]
    // ANCHOR: toasts_view
    fn view(&self) -> iced::Element<'_, Message> {
    let body: iced::Element<'_, Message> = self.my_body();
    let layout = snora::AppLayout::new(body).toasts(self.toasts.clone());
    snora::render(layout)
}
    // ANCHOR_END: toasts_view
}
