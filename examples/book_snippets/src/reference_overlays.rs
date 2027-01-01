//! Anchored source for `docs/src/reference/overlay-interaction-semantics.md` (RFC-136).

use iced::Element;

#[derive(Clone)]
enum Message {
    OpenSettingsDialog,
    CloseModals,
    CloseMenus,
    CancelDelete,
}

enum DialogState {
    Settings,
}

struct App {
    header_menu: Option<u8>,
    context_menu: Option<u8>,
    dialog: Option<DialogState>,
    sheet: Option<u8>,
}

impl App {
    #[rustfmt::skip]
    fn update(&mut self, msg: Message) {
// ANCHOR: overlays_laws_update
match msg {
    Message::OpenSettingsDialog => {
        // Law 2: clear menus before opening a modal.
        self.header_menu = None;
        self.context_menu = None;
        self.dialog = Some(DialogState::Settings);
    }
    Message::CloseModals => {
        self.dialog = None;
        self.sheet = None;
    }
    Message::CloseMenus => {
        self.header_menu = None;
        self.context_menu = None;
    }
    _ => {}
}
// ANCHOR_END: overlays_laws_update
}
}

#[rustfmt::skip]
fn layout(body: Element<'static, Message>) -> Element<'static, Message> {
// ANCHOR: overlays_layout
let layout = snora::AppLayout::new(body)
    // a click outside, and Escape
    .dialog(
        snora::Dialog::new(iced::widget::space().into()),
        snora::Closes::OutsideOrEscape(Message::CloseModals),
    )
    .context_menu(iced::widget::space().into(), Message::CloseMenus)
    // Escape alone, for a question that a stray click must not answer.
    .sheet(
        snora::Sheet::new(iced::widget::space().into()),
        snora::Closes::EscapeOnly(Message::CancelDelete),
    );
// ANCHOR_END: overlays_layout
snora::render(layout)
}
