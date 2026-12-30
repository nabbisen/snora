//! The cover an open menu puts over the layer it is in (RFC-124).
//!
//! Its rules are on the public page of [`Inert::beneath_menus`](super::Inert::beneath_menus), which docs.rs renders; this module is private.

use iced::keyboard::{self, key};
use iced_core::widget::{Id, Operation, Tree};
use iced_core::{Event, Shell, mouse, touch};
use iced_core::{Rectangle, layout::Layout};

use super::{Inert, State};

/// What a covered-by-menu layer publishes.
pub(super) struct Cover<Message> {
    /// A press the menu did not take, if the application set a message for it (`on_close_menus`). `None`: a list that has a message of
    /// its own asks with that (RFC-164).
    pub(super) close: Option<Message>,
    /// Escape: the application's escape message, else `close`. `None` where there is no `close`: `escape.menu` alone does not silence a
    /// list, which asks with its own message (RFC-164 F-5).
    pub(super) escape: Option<Message>,
}

/// What the last survey found.
#[derive(Default)]
pub(super) struct Seen {
    /// A menu was open in the content that the page is covered for.
    pub(super) open: bool,
    /// A menu was open in the content at all, covered for or released (RFC-164 F-2): Escape is answered for it either way.
    pub(super) any: bool,
    /// The survey is of this build of the tree.
    pub(super) current: bool,
}

/// Is a menu open in the content that the layer covers for? Tells each one what the application set (RFC-164).
struct FindOpenMenu {
    /// The application set `on_close_menus`: for a press and for Escape alike (RFC-164 F-5).
    app_press: bool,
    /// A menu is open that this layer is covered for.
    open: bool,
    /// A menu is open.
    any: bool,
}

impl Operation for FindOpenMenu {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn custom(&mut self, _id: Option<&Id>, _bounds: Rectangle, state: &mut dyn std::any::Any) {
        if let Some(mark) = state.downcast_mut::<crate::menu_anchor::OpenMenu>() {
            mark.app_press = self.app_press;
            self.any = true;
            // Covered for a list whose press somebody answers: the application, or the list itself, **unless it asked and was not
            // answered** (RFC-164 F-2): then the page is as live as it was.
            if (self.app_press || mark.own) && !mark.released {
                self.open = true;
            }
        }
    }
}

/// Tells every open list that the press about to go through is for it to answer (RFC-164).
struct HandOver;

impl Operation for HandOver {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn custom(&mut self, _id: Option<&Id>, _bounds: Rectangle, state: &mut dyn std::any::Any) {
        if let Some(mark) = state.downcast_mut::<crate::menu_anchor::OpenMenu>() {
            mark.press_now = mark.own;
        }
    }
}

impl<'a, Message: Clone> Inert<'a, Message> {
    /// While a menu is open in the content, this layer is covered by it. `close` is what a press outside the menu publishes; `escape`
    /// is what Escape publishes if the application set one, else `close` is.
    ///
    /// **With neither** (RFC-164), a list that has a message of its own asks with that, for a press outside and for Escape: see
    /// [`MenuAnchor::asks_with`](crate::MenuAnchor::asks_with). A list that has none leaves the layer uncovered, as it was.
    ///
    /// # The cover (RFC-124)
    ///
    /// An [`Inert`](super::Inert) built with
    /// [`beneath_menus`](super::Inert::beneath_menus) is covered **while a menu is open in
    /// its content**, with no signal from the application: the menu's anchor reports a
    /// mark ([`MenuAnchor`](crate::MenuAnchor)) and the layer surveys for it. Covered by a
    /// menu means, for the layer's content:
    ///
    /// - **the keyboard does not reach it** and its focus targets are hidden, exactly as
    ///   under a modal (RFC-119), and the focus it held is set aside and comes back when
    ///   the menu closes. **The trigger of the open list is the exception** (RFC-164): it
    ///   keeps its focus and its ring, Tab reaches it, and Enter or Space on it reach it;
    ///   F6 does not land on it. **A modal that comes over the page takes its focus too,** and when the modal
    ///   goes with the list still open, the trigger has it again;
    /// - **the pointer does not reach it either**: a press that the menu did not take
    ///   closes the menu and goes no further, and the page gets no cursor at all, so no
    ///   hover, no pointer cursor, and a tooltip already showing goes away;
    /// - **Escape closes the menu** (Law 7: the application's escape message if it set
    ///   one, otherwise the close message);
    /// - **the menu's own overlay is let through** where any other overlay of a covered
    ///   layer is hidden. `Inert` is handed an overlay it cannot look into, so it cannot
    ///   pick the menu's out of a group; it relies on the page having no cursor instead.
    ///
    /// **A modal switches this off** (the engine builds the page's layer without it): nothing of a covered layer
    /// floats above the dim.
    ///
    /// # A known limit
    ///
    /// Because `Inert` cannot tell the menu's overlay from another overlay of the page, an
    /// overlay that does **not** depend on the pointer and is open when a menu opens would
    /// stay above the menu. A `pick_list`'s open list is one: an application would have to
    /// open the menu from its own code while the list is open, since a press anywhere else
    /// closes the list first. Overlays that need the pointer (a tooltip) go on their own,
    /// because the page is given none. So "nothing from a covered layer floats above what covers it" has
    /// this one exception for a menu, and none for a modal.
    ///
    /// # When it looks
    ///
    /// A menu opens or closes only when the application rebuilds its view, so the survey
    /// runs **once per rebuild** (`diff` marks it stale), at the first call that has a
    /// layout and a renderer. That can be `overlay()`, which the runtime asks for before
    /// it updates anything: a survey that waited for the first event would draw the
    /// dropdown a frame late.
    #[must_use]
    pub fn beneath_menus(mut self, close: Option<Message>, escape: Option<Message>) -> Self {
        self.menu = Some(Cover {
            escape: close
                .as_ref()
                .map(|close| escape.unwrap_or_else(|| close.clone())),
            close,
        });
        self
    }
}

impl<Message: Clone> Inert<'_, Message> {
    /// Covered: by the flag, or by a menu open in the content.
    pub(super) fn covered(&self, tree: &Tree) -> bool {
        self.inert || self.covered_by_menu(tree)
    }

    pub(super) fn covered_by_menu(&self, tree: &Tree) -> bool {
        self.menu.is_some() && tree.state.downcast_ref::<State>().menu.open
    }

    /// Looks for an open menu in the content, if the tree was rebuilt since the last look.
    pub(super) fn refresh_menu(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
    ) {
        if self.menu.is_none() || tree.state.downcast_ref::<State>().menu.current {
            return;
        }
        let cover = self.menu.as_ref().expect("checked above");
        let mut find = FindOpenMenu {
            app_press: cover.close.is_some(),
            open: false,
            any: false,
        };
        self.content
            .as_widget_mut()
            .operate(&mut tree.children[0], layout, renderer, &mut find);
        let seen = &mut tree.state.downcast_mut::<State>().menu;
        seen.open = find.open;
        seen.any = find.any;
        seen.current = true;
    }

    /// A press the menu did not take, or Escape, while covered by a menu: publishes
    /// and **captures**, and the content never sees it. `true` if it did.
    pub(super) fn answer_menu(
        &self,
        tree: &Tree,
        event: &Event,
        shell: &mut Shell<'_, Message>,
    ) -> bool {
        let Some(cover) = self.menu.as_ref() else {
            return false;
        };
        let message = match event {
            // Escape is answered while a menu is open, whether the page is covered for it or has been released (RFC-164 F-2).
            Event::Keyboard(keyboard::Event::KeyPressed {
                key: keyboard::Key::Named(key::Named::Escape),
                repeat: false,
                ..
            }) if tree.state.downcast_ref::<State>().menu.any => &cover.escape,
            Event::Mouse(mouse::Event::ButtonPressed(_))
            | Event::Touch(touch::Event::FingerPressed { .. })
                if self.covered_by_menu(tree) =>
            {
                &cover.close
            }
            _ => return false,
        };
        // No message of the application's: the open list asks with its own (the overlay for Escape, the hand-over for a press).
        let Some(message) = message.as_ref() else {
            return false;
        };
        shell.publish(message.clone());
        shell.capture_event();
        true
    }

    /// Is this press **the list's** (RFC-164)? It is, while a list that asks with a message of its own covers the page and the
    /// application set no `on_close_menus`: the press is handed to the list and goes no further. This layer is where today's cover
    /// answers, beneath what stands above the page (a toast, a dialog's own layer): those had the press first.
    pub(super) fn press_is_the_lists(&self, tree: &Tree, event: &Event) -> bool {
        let is_press = matches!(
            event,
            Event::Mouse(mouse::Event::ButtonPressed(_))
                | Event::Touch(touch::Event::FingerPressed { .. })
        );
        is_press
            && self.covered_by_menu(tree)
            && self
                .menu
                .as_ref()
                .is_some_and(|cover| cover.close.is_none())
    }

    /// Tells the lists that ask that the press now being delivered is theirs. The content is then given the press **without a cursor**,
    /// as a covered layer always is, so that nothing in it is pressed.
    pub(super) fn hand_over(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
    ) {
        self.content.as_widget_mut().operate(
            &mut tree.children[0],
            layout,
            renderer,
            &mut HandOver,
        );
    }

    /// The pointer the content is given: **none, while the layer is covered**, by a modal, by
    /// a menu's backdrop or by an open menu (RFC-125 R-1). It is what the keyboard cannot
    /// reach that the pointer cannot reach either: no hover, no pointer shape, no drag.
    pub(super) fn cursor_for_content(&self, tree: &Tree, cursor: mouse::Cursor) -> mouse::Cursor {
        if self.covered(tree) {
            mouse::Cursor::Unavailable
        } else {
            cursor
        }
    }

    /// A wheel event that reaches a covered layer is **captured and never acted on**
    /// (RFC-125 R-2). The layer above it (a dialog's card, a menu's own list) was offered the
    /// wheel first, so a scroll over the card still scrolls the card; what falls through to a
    /// covered layer is a wheel over the dim or a backdrop, and it does nothing: it does not
    /// publish, it does not close what is open, and it does not scroll the page beneath.
    /// `true` if it did.
    pub(super) fn swallow_wheel(
        &self,
        tree: &Tree,
        event: &Event,
        shell: &mut Shell<'_, Message>,
    ) -> bool {
        if self.covered(tree) && matches!(event, Event::Mouse(mouse::Event::WheelScrolled { .. })) {
            shell.capture_event();
            true
        } else {
            false
        }
    }
}
