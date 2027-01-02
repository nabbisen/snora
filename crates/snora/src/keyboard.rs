//! Keyboard navigation helpers ([`focus_zone`] with [`cycle_zones`], and [`answer_tab`]), and the shortcuts router.
//!
//! **Shortcuts (RFC-116 R-2).** [`Shortcuts`], passed with
//! [`AppLayout::shortcuts`](snora_core::AppLayout::shortcuts), is the one router for
//! the keys that jump: `Ctrl/Cmd + 1…9`, next and previous tab, the breadcrumb's
//! parent. [`Digits`] says where the digits go. The rules and the bindings are in
//! [`snora_core::shortcuts`]. What Escape does on an overlay is said where the overlay is shown
//! ([`Closes`](snora_core::Closes), and the message of a menu slot).
//! **The macOS bindings follow Apple's conventions but have not been checked on
//! a Mac.**
//!
//! **Reading the routes.** [`Shortcuts::routes`](crate::keyboard::Shortcuts::routes) returns
//! [`ShortcutRoute`]s, each with the
//! [`TargetRole`] of the control it answers for; both are named here,
//! beside the router that returns them:
//!
//! ```rust
//! use snora::keyboard::{Digits, ShortcutRoute, Shortcuts, TargetRole};
//! use snora::{Tab, TabAction, TabBar};
//!
//! #[derive(Clone, PartialEq, Debug)]
//! enum View { Library, Editor }
//! #[derive(Clone, Debug, PartialEq)]
//! enum Message { Tab(TabAction<View>) }
//!
//! let bar = TabBar {
//!     tabs: vec![
//!         Tab { id: View::Library, label: "Library".into(), icon: None },
//!         Tab { id: View::Editor, label: "Editor".into(), icon: None },
//!     ],
//!     active: View::Library,
//! };
//! let shortcuts = Shortcuts::new().tabs(&bar, &Message::Tab).digits(Digits::Tabs);
//! let routes: Vec<ShortcutRoute<Message>> = shortcuts.routes();
//! // `TargetRole` is `#[non_exhaustive]`: compare it, or match it with a `_` arm.
//! assert!(routes.iter().any(|r| r.role == TargetRole::Tab));
//! ```
//!
//! Beyond those, Snora does not own application shortcut routing, but it provides
//! small helpers for the patterns every multi-region application
//! needs: cycling between frame-level zones, and (for a window that holds more than `render`) Tab. Escape on an overlay is
//! the overlay's own message, and an overlay of your own, outside `AppLayout`, writes
//! the three-line `match` itself. See
//! [overlay interaction semantics](https://nabbisen.github.io/snora/reference/overlay-interaction-semantics.html)
//! Laws 7 and 8 for the normative policy.

use iced::keyboard::{Key, Modifiers, key::Named};
use snora_core::focus::Cycle;

pub use snora_core::{Digits, Platform, ShortcutAction, ShortcutRoute, Shortcuts, TargetRole};

/// Returns the [`Cycle`] direction for `F6` / `Shift+F6`, snora's recommended binding for
/// frame-level zone navigation. Pass it to [`focus_zone`], which moves focus.
///
/// **Not the only legitimate binding.** F6 / Shift+F6 is the desktop convention for region
/// cycling: Tab already means "next control", so it is not a zone key. An application that
/// wants another key maps that key to a [`Cycle`] itself and calls [`focus_zone`]; this helper
/// exists so the common case does not require re-deriving which modifier means "backward."
///
/// Returns `None` for any other key, so it composes with the application's own key handling in
/// the same `if let Some(...) = ... else if let Some(...) = ...` chain without either needing to
/// know about the other.
///
/// # Example
///
/// Two lines in your key handler, with no state of your own:
///
/// ```
/// # use iced::keyboard::{Key, Modifiers};
/// # #[derive(Clone)] enum Message {}
/// fn on_key(key: Key, modifiers: Modifiers) -> iced::Task<Message> {
///     if let Some(cycle) = snora::keyboard::cycle_zones(key, modifiers) {
///         return snora::keyboard::focus_zone(cycle);
///     }
///     iced::Task::none()
/// }
/// ```
#[must_use]
pub fn cycle_zones(key: Key, modifiers: Modifiers) -> Option<Cycle> {
    if key != Key::Named(Named::F6) {
        return None;
    }
    if modifiers.shift() {
        Some(Cycle::Backward)
    } else {
        Some(Cycle::Forward)
    }
}

/// Moves focus to the first control of the next zone (`Cycle::Forward`) or the previous one
/// (`Cycle::Backward`), counted from **the zone that holds focus when it runs**, read from the
/// tree at that moment (RFC-126). The application routes the key:
///
/// ```
/// # use iced::keyboard::{Key, Modifiers};
/// # #[derive(Clone)] enum Message {}
/// # fn on_key(key: Key, modifiers: Modifiers) -> iced::Task<Message> {
/// if let Some(cycle) = snora::keyboard::cycle_zones(key, modifiers) {
///     return snora::keyboard::focus_zone(cycle);
/// }
/// # iced::Task::none()
/// # }
/// ```
///
/// snora does not answer F6 by itself: an application may already use F6 (a debugger's "step
/// over"), and an upgrade must not take a key away silently. The rule a reader can predict:
/// **snora answers Tab, Escape, and the keys inside its own controls and menus. F6 and shortcuts are the application's to ask for.**
/// Enter and Space, in a control, are the plain keys: a chord with Ctrl, Alt or the logo key is
/// not answered by the control and reaches the application (RFC-130).
///
/// # The rules
///
/// The four zones are the header, the sidebar, the body and the footer of
/// [`AppLayout`](snora_core::AppLayout), in that order, wrapping. The order is **logical**: it does
/// not mirror under RTL.
///
/// 1. **Forward and backward.** F6 goes to the next zone, Shift+F6 to the previous, and lands on
///    the zone's **first control** (a memory of the last control per zone is not kept).
/// 2. **A zone with no control that can take focus is skipped**, whether it is absent or holds
///    none (a footer of plain text).
/// 3. **With focus in no zone** (nothing focused and no click since, a toast, an inline context
///    menu), F6 goes to the first zone that has a control, and Shift+F6 to the last. After a click
///    on a control nothing is focused, but Tab's starting point is that control (RFC-121), so F6
///    counts from **its** zone instead: click in the sidebar, press F6, and focus goes to the body.
///    A press anywhere that is not a control clears the starting point, and so does a move of
///    focus by F6 or Tab. (A dialog's or a sheet's control is rule 5's, not this one's: the page is
///    covered and no zone has a control.)
/// 4. **F6 lands only on a zone's own controls, never inside an open menu.** An open
///    `app_header` dropdown **belongs to its trigger's zone** for finding where focus is: with
///    focus on one of its items, F6 moves on to the next zone. A context menu
///    (`AppLayout::context_menu`) is in **no zone** by comparison: the application opens it at a
///    point, and snora does not know which zone that point means. So F6 from a context menu's
///    control is "focus in no zone" (rule 3). The dropdown differs because it has a trigger, and
///    the trigger's zone is known.
/// 5. **While the page is covered, F6 does nothing:** under a dialog or a sheet, a menu with its
///    backdrop, or an open `app_header` dropdown with a close message. The zones are beneath the
///    cover, and the keyboard does what the pointer can.
/// 6. **F6 never presses anything.** Held, it keeps moving, one zone per repeat, as Tab does.
///
/// The decision is made when the key is pressed, from the tree: nothing is remembered between
/// presses, so a position held by the application cannot go stale, and a focus moved by Tab, a
/// click's starting point or a task is where the next F6 counts from.
///
/// It replaced `snora_core::focus::next_zone` (with `FocusZone` and `ZonePresence`), removed in
/// 0.64.0: an application no longer passes a stale answer, and has nothing left to pass.
///
pub fn focus_zone<Message: 'static>(cycle: Cycle) -> iced::Task<Message> {
    use crate::identifiers::{BODY_REGION, FOOTER_REGION, HEADER_REGION, SIDEBAR_REGION};
    then_redraw(snora_interaction::zone_focus::<()>(
        [HEADER_REGION, SIDEBAR_REGION, BODY_REGION, FOOTER_REGION],
        matches!(cycle, Cycle::Forward),
    ))
}

/// A focus operation, and a redraw after it. iced asks for none after an operation, so focus moved
/// by a task that completes with no message in front of it would not be drawn, ringed or scrolled
/// into view until the next event (RFC-147).
fn then_redraw<Message: 'static>(
    operation: impl iced_runtime::core::widget::Operation<()> + 'static,
) -> iced::Task<Message> {
    let redraw = iced_runtime::Action::Window(iced_runtime::window::Action::RedrawAll);
    iced_runtime::task::effect(iced_runtime::Action::widget(operation))
        .chain(iced_runtime::task::effect(redraw))
}

// ---------------------------------------------------------------------
// Tab for a window that holds more than `render` (RFC-161)
// ---------------------------------------------------------------------

/// Makes Tab and Shift+Tab move focus in a window's whole view. **You need it only if the window holds more than `render`, or no
/// `render` at all.** A window that is only `render` (or `design::render`, or `responsive_render`) answers Tab with nothing from you.
///
/// Wrap the **whole** view of the window, once, in the function that builds it. It needs no subscription, no message and no handler:
///
/// ```
/// use iced::widget::{container, stack, text};
/// use iced::{Element, Length};
/// use snora::AppLayout;
///
/// #[derive(Clone)]
/// enum Message {}
///
/// fn view<'a>() -> Element<'a, Message> {
///     // A layer of the application's own, stacked over `render`. `render` fills the window here, and cannot see the layer: only the
///     // wrapper reaches the controls on both.
///     let page = snora::render(AppLayout::new(text("the page").into()));
///     let layer = container(text("a layer of the application's own"))
///         .width(Length::Fill)
///         .height(Length::Fill);
///     snora::keyboard::answer_tab(stack![page, layer])
/// }
/// # let _ = view();
/// ```
///
/// What it does, in the order of a window's focus stops:
///
/// - **The same move as `render`'s**, over everything in the view and the menus and lists it has open: Tab to the next control, Shift+Tab
///   to the previous one, in the same order and with the same ends. A `Tab` held down moves one stop for each repeat.
/// - **Plain Tab and Shift+Tab only.** Ctrl, Alt or the logo key with Tab is not Tab: `Ctrl+Tab` is still the shortcut router's, and
///   reaches your application when no route has it.
/// - **Only when nothing else took the key.** A widget that takes Tab (an iced `text_editor` with a key binding for it) keeps it.
/// - **Page Up, Page Down, Home and End for text that scrolls, as `render` answers them** (RFC-169): the innermost `scrollable` around the
///   focused control, else the only one with more to show; such an area with no control in it is a Tab stop, with the ring. An application that answers
///   these four keys itself hears them only where no area takes them.
/// - **Around a window that is only `render` it changes nothing**, and so does a second one inside it: only the outermost answers.
/// - **The ring and the scroll into view come with the press,** with no other event after it.
/// - **In the window the key reached, and in no other.**
///
/// **If you stack a layer of your own over `render`, wrap the view in `answer_tab`.** `render` fills the window there and takes Tab, and
/// it cannot see your layer: without the wrapper Tab does not reach the layer's controls, and nothing warns you when it runs.
///
/// Where `render` does not fill the window (controls beside it, padding around it), the key is left to the application, as before, and
/// a debug build says so once: the first time Tab is pressed and nothing takes it, naming this function.
#[must_use]
pub fn answer_tab<'a, Message: Clone + 'a>(
    view: impl Into<iced::Element<'a, Message>>,
) -> iced::Element<'a, Message> {
    // A `render` inside draws the ring of a text in it, with its own tokens; this one is for a text that is in none.
    let (width, offset, preferred, behind) = crate::render::UNSTYLED_PAGE_RING;
    snora_interaction::TabKeys::whole_view(view)
        .ring(crate::control::page_ring(width, offset, preferred, behind))
        .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    const ESC: Key = Key::Named(Named::Escape);
    const ENTER: Key = Key::Named(Named::Enter);

    const F6: Key = Key::Named(Named::F6);

    /// RFC-147: a focus task is its operation and then a redraw, so that a move made with no message
    /// in front of it is drawn.
    #[test]
    fn a_focus_task_asks_for_a_redraw_after_its_operation() {
        use iced::futures::StreamExt;
        use iced_runtime::{Action, window};
        let task = focus_zone::<()>(Cycle::Forward);
        let stream = iced_runtime::task::into_stream(task).expect("work");
        let actions: Vec<Action<()>> = iced::futures::executor::block_on(stream.collect());
        assert!(
            matches!(
                actions[..],
                [Action::Widget(_), Action::Window(window::Action::RedrawAll)]
            ),
            "focus_zone: {} action(s), the last not a redraw",
            actions.len()
        );
    }

    #[test]
    fn f6_without_shift_cycles_forward() {
        assert_eq!(cycle_zones(F6, Modifiers::empty()), Some(Cycle::Forward));
    }

    #[test]
    fn shift_f6_cycles_backward() {
        assert_eq!(cycle_zones(F6, Modifiers::SHIFT), Some(Cycle::Backward));
    }

    #[test]
    fn non_f6_key_returns_none_even_with_shift() {
        assert_eq!(cycle_zones(ESC, Modifiers::SHIFT), None);
        assert_eq!(cycle_zones(ENTER, Modifiers::empty()), None);
    }

    #[test]
    fn other_modifiers_alongside_f6_do_not_change_direction() {
        // Ctrl+F6 (no Shift) is still forward; Ctrl+Shift+F6 is still backward.
        assert_eq!(cycle_zones(F6, Modifiers::CTRL), Some(Cycle::Forward));
        assert_eq!(
            cycle_zones(F6, Modifiers::CTRL | Modifiers::SHIFT),
            Some(Cycle::Backward)
        );
    }
}
