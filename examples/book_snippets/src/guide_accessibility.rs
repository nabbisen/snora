//! Anchored source for `docs/src/guides/accessibility.md` (RFC-136): the Tab fragment (a window that holds more than `render`) and the F6 fragment.

use iced::keyboard::{Key, Modifiers};
use iced::widget::{container, stack, text};
use iced::{Element, Length, Task};
use snora::{AppLayout, render};

#[derive(Clone)]
enum Message {}

struct App;

impl App {
    /// A window that holds more than `render`: a layer of its own over it. `render` alone answers Tab for a window it fills;
    /// this window needs `answer_tab` (RFC-161).
    #[rustfmt::skip]
    fn view(&self) -> Element<'_, Message> {
// ANCHOR: accessibility_tab
  snora::keyboard::answer_tab(stack![
      render(AppLayout::new(text("Body").into())),
      container(text("A layer of the application's own")).width(Length::Fill),
  ])
// ANCHOR_END: accessibility_tab
}
}

impl App {
    #[rustfmt::skip]
    fn on_key(&mut self, key: Key, modifiers: Modifiers) -> Task<Message> {
// ANCHOR: accessibility_f6
  if let Some(cycle) = snora::keyboard::cycle_zones(key, modifiers) {
      return snora::keyboard::focus_zone(cycle);
  }
// ANCHOR_END: accessibility_f6
Task::none()
}
}
