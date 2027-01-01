//! Anchored source for `docs/src/guides/overlays.md` (RFC-136).

use iced::Element;
use snora::AppLayout;

#[derive(Clone)]
enum Message {
    CloseModals,
    CloseMenus,
}

fn my_card_element() -> Element<'static, Message> {
    iced::widget::space().into()
}

fn my_drawer_content() -> Element<'static, Message> {
    iced::widget::space().into()
}

fn my_floating_menu(point: iced::Point) -> Element<'static, Message> {
    iced::widget::space().into()
}

#[rustfmt::skip]
fn close(body: Element<'static, Message>) -> Element<'static, Message> {
// ANCHOR: overlays_close
let layout = AppLayout::new(body)
    // a dialog and a sheet say how they close in the call that shows them
    .dialog(snora::Dialog::new(my_card_element()), snora::Closes::OutsideOrEscape(Message::CloseModals))
    // a context or header menu is given its close message with it
    .context_menu(my_floating_menu(iced::Point::ORIGIN), Message::CloseMenus);
// ANCHOR_END: overlays_close
snora::render(layout)
}

#[rustfmt::skip]
fn dialog(body: Element<'static, Message>) -> Element<'static, Message> {
// ANCHOR: overlays_dialog
use snora::{AppLayout, Closes, Dialog};

let layout = AppLayout::new(body)
    .dialog(Dialog::new(my_card_element()), Closes::OutsideOrEscape(Message::CloseModals));
// ANCHOR_END: overlays_dialog
snora::render(layout)
}

#[rustfmt::skip]
fn sheet(body: Element<'static, Message>) -> Element<'static, Message> {
// ANCHOR: overlays_sheet
use snora::{AppLayout, Closes, Sheet, SheetEdge, SheetSize};

let sheet = Sheet::new(my_drawer_content())
    .at(SheetEdge::Bottom)
    .with_size(SheetSize::Half);

let layout = AppLayout::new(body)
    .sheet(sheet, Closes::OutsideOrEscape(Message::CloseModals));
// ANCHOR_END: overlays_sheet
snora::render(layout)
}

#[rustfmt::skip]
fn context_menu(body: Element<'static, Message>, point: iced::Point) -> Element<'static, Message> {
// ANCHOR: overlays_context_menu
let layout = AppLayout::new(body)
    .context_menu(my_floating_menu(point), Message::CloseMenus);
// ANCHOR_END: overlays_context_menu
snora::render(layout)
}
