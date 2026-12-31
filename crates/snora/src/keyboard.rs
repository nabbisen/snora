//! Keyboard navigation helpers ([`focus_zone`] with [`cycle_zones`], and [`answer_tab`]), and the shortcuts router.
//!
//! **Shortcuts (RFC-116 R-2).** [`Shortcuts`], passed with
//! [`AppLayout::shortcuts`](snora_core::AppLayout::shortcuts), is the one router for
//! the keys that jump: `Ctrl/Cmd + 1…9`, next and previous tab, the breadcrumb's
//! parent. [`Digits`] says where the digits go, and
//! [`Escape`], passed with
//! [`AppLayout::escape`](snora_core::AppLayout::escape), says what Escape does on each
//! overlay. The rules and the bindings are in [`snora_core::shortcuts`].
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
//! `AppLayout::escape`, and an overlay of your own, outside `AppLayout`, writes
//! the three-line `match` itself. See
//! [overlay interaction semantics](https://nabbisen.github.io/snora/reference/overlay-interaction-semantics.html)
//! Laws 7 and 8 for the normative policy.

use iced::keyboard::{Key, Modifiers, key::Named};
use snora_core::focus::Cycle;

pub use snora_core::{
    Digits, Escape, Platform, ShortcutAction, ShortcutRoute, Shortcuts, TargetRole,
};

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

#[cfg(test)]
mod tests {
    use super::*;

    const ESC: Key = Key::Named(Named::Escape);
    const ENTER: Key = Key::Named(Named::Enter);

    const F6: Key = Key::Named(Named::F6);

    /// RFC-147: a focus task is its operation and then a redraw, so that a move made with no message
    /// in front of it is drawn.
    #[test]
    #[allow(deprecated)]
    fn a_focus_task_asks_for_a_redraw_after_its_operation() {
        use iced::futures::StreamExt;
        use iced_runtime::{Action, window};
        let tab = traverse::<()>(Key::Named(Named::Tab), Modifiers::empty()).expect("claimed");
        for (name, task) in [
            ("traverse", tab),
            ("focus_zone", focus_zone(Cycle::Forward)),
        ] {
            let stream = iced_runtime::task::into_stream(task).expect("work");
            let actions: Vec<Action<()>> = iced::futures::executor::block_on(stream.collect());
            assert!(
                matches!(
                    actions[..],
                    [Action::Widget(_), Action::Window(window::Action::RedrawAll)]
                ),
                "{name}: {} action(s), the last not a redraw",
                actions.len()
            );
        }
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
    snora_interaction::TabKeys::whole_view(view).into()
}

// ---------------------------------------------------------------------
// Focus traversal (RFC-116 Unit 0)
// ---------------------------------------------------------------------

/// Moves focus with Tab and Shift+Tab, as the application's own `update` runs it.
///
/// **Deprecated since 0.77.0, and removed in 0.80.0: delete this call if `render` is the whole window; wrap the view in
/// [`answer_tab`] if it holds more.** `render` now answers Tab and Shift+Tab itself. An application that calls this from
/// `iced::keyboard::listen()` moves focus **once** per press: the key is taken before that listener hears it. **One that calls it from
/// `iced::event::listen_with` and ignores the event's status moves focus twice; delete the call.** Where the key is not taken (a window
/// that is not `render`), this still moves focus as it always did, until it is removed.
///
/// # What Tab reaches while an overlay is open (RFC-119)
///
/// **Only what the pointer can press.** Under an open dialog or sheet, and
/// under a menu that has its outside-click backdrop, the page is out of
/// reach: Tab moves between the overlay and the toasts (a dialog, or a sheet if
/// there is no dialog; **a sheet beneath a dialog is covered by it**, so it is
/// skipped), and nothing beneath takes focus or key presses. A menu with no
/// backdrop leaves the page pressable, so Tab reaches it. Where focus starts
/// when an overlay opens is still yours: give the control an id with
/// [`Control::id`](crate::Control::id) and return iced's
/// `iced::widget::operation::focus(id)` from the same `update` that opens it.
///
/// # What this was for
///
/// iced binds no Tab: focus moves only when something runs `iced::widget::operation::focus_next()` or `focus_previous()`. Until
/// RFC-161 the application ran this function from `update` for every key; now `render` (and [`answer_tab`] around a larger window)
/// does the same move itself, and the application wires nothing.
///
/// Returns `None` for anything that is not Tab.
///
/// # After a click, Tab carries on from the clicked control (RFC-121)
///
/// **A click presses a control and does not focus it**, so no ring appears and
/// no key answers for a control the reader only clicked. But a pointer user who
/// then reaches for the keyboard does not start again from the top: **the next
/// Tab moves to the control after the one clicked, and Shift+Tab to the one
/// before it.** After a press anywhere else, Tab starts from the top. Once
/// anything has focus, Tab moves from that, as it always did, and **goes round** at the ends (below). This function runs
/// that operation rather than iced's `focus_next` and `focus_previous`; it needs
/// nothing from you.
///
/// # Tab goes round (RFC-163)
///
/// **Tab on the last focus target goes to the first, and Shift+Tab on the first goes to the last.** While anything in the window can
/// take focus, a press leaves something focused: nothing is ever left with no ring and no control to press. It holds from a focused
/// control, a clicked one, and one that was disabled while it had focus. With one control, it stays on it; with none, nothing moves.
/// In an open dialog or a sheet it goes round within what covers the page, as Tab is already limited to that.
///
/// This is not iced's `focus_next`, which lets focus go at the ends. The move is over the whole window (`render` answers when it
/// fills the window, and `snora::keyboard::answer_tab` wraps the view of any other), so nothing in the window is outside the circle
/// and there is nowhere for focus to leave to. Leaving a dialog is Escape's work, and the window's own way out is the system's.
///
/// # What this does not do
///
/// It does not know about snora's zones ([`crate::focus::Cycle`], F6):
/// that cycles between *regions*, this moves between *controls*. The
/// two are different axes and RFC-116 Unit 0 does not join them.
#[must_use]
#[deprecated(
    since = "0.77.0",
    note = "`render` answers Tab and Shift+Tab itself: delete this call if `render` is the whole window; wrap the view in `snora::keyboard::answer_tab` if it holds more. Removed in 0.80.0."
)]
pub fn traverse<Message: 'static>(key: Key, modifiers: Modifiers) -> Option<iced::Task<Message>> {
    // **Plain Tab and Shift+Tab only** (RFC-116 R-2). `Ctrl+Tab`, `Alt+Tab` and
    // `Cmd+Tab` are not Tab: `Ctrl+Tab` is "next tab" in the shortcuts router, and
    // when the router is silent (under an overlay, or with that route left out)
    // it must not fall through and move focus.
    if key != Key::Named(Named::Tab) || modifiers.control() || modifiers.alt() || modifiers.logo() {
        return None;
    }

    // Not iced's `focus_next` / `focus_previous`: the same two passes, except
    // that when nothing has focus they start from the control last clicked
    // (RFC-121 R-2) and not from the top. With something focused they behave
    // exactly as iced's do.
    Some(then_redraw(snora_interaction::sequential_focus::<()>(
        !modifiers.shift(),
    )))
}

#[cfg(test)]
#[allow(deprecated)]
mod traverse_tests {
    use super::*;

    /// Tab and Shift+Tab are claimed; nothing else is: not with Ctrl, Alt or
    /// Command either (RFC-116 R-2).
    ///
    /// **What this cannot assert**, and why there is a rendered test
    /// for it instead: a `Task` is opaque, so this cannot tell
    /// `focus_next` from `focus_previous`. It asserts only which keys
    /// are claimed. That the two directions actually differ is shown in
    /// `crates/snora/tests/sidebar_keyboard.rs`, by focusing through a
    /// rail and reading which item answers.
    #[test]
    fn only_tab_is_claimed() {
        assert!(traverse::<()>(Key::Named(Named::Tab), Modifiers::empty()).is_some());
        assert!(traverse::<()>(Key::Named(Named::Tab), Modifiers::SHIFT).is_some());
        assert!(traverse::<()>(Key::Named(Named::Enter), Modifiers::empty()).is_none());
        assert!(traverse::<()>(Key::Named(Named::Escape), Modifiers::empty()).is_none());
        assert!(traverse::<()>(Key::Character("a".into()), Modifiers::empty()).is_none());
    }

    /// **`Ctrl+Tab`, `Alt+Tab` and `Cmd+Tab` do not move focus**, with or without
    /// Shift: they were Tab with a modifier, and `Ctrl+Tab` is "next tab".
    #[test]
    fn tab_with_ctrl_alt_or_command_is_not_claimed() {
        let tab = || Key::Named(Named::Tab);
        for modifiers in [
            Modifiers::CTRL,
            Modifiers::ALT,
            Modifiers::LOGO,
            Modifiers::CTRL | Modifiers::SHIFT,
            Modifiers::ALT | Modifiers::SHIFT,
            Modifiers::LOGO | Modifiers::SHIFT,
        ] {
            assert!(
                traverse::<()>(tab(), modifiers).is_none(),
                "Tab with {modifiers:?} was claimed"
            );
        }
    }
}
