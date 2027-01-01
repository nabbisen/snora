//! Header menus (File / Edit / View / ... drop-downs).
//!
//! A menu is a **pure data contract**. The application supplies a list of
//! [`Menu`] values, the engine renders them into a header bar, and
//! interaction is reported back via [`MenuAction`] messages. snora-core
//! has no opinion on how the menu is rendered.
//!
//! `MenuId` and `MenuItemId` are application-defined types. Both must
//! implement `Clone` (for message dispatch) and `Debug`; `MenuId` must also
//! implement `PartialEq`, for tracking which menu is currently open.
//!
//! The recommended pattern is a pair of application-owned enums:
//!
//! ```rust
//! #[derive(Clone, Debug, PartialEq, Eq)]
//! enum MyMenuId { File, View, Help }
//!
//! #[derive(Clone, Debug, PartialEq, Eq)]
//! enum MyMenuItemId { New, Open, Quit, ToggleLogs, About }
//! ```

use std::fmt::Debug;

use crate::icon::Icon;

/// An event emitted by a header menu.
///
/// **This enum is exhaustive on purpose** (RFC-164). A `match` over it with no wildcard stops compiling when a variant is added, and that
/// tells its author: a menu that is left open and never closed is one a reader could not leave. The answer to the newest variant is one line:
///
/// ```
/// # use snora_core::MenuAction;
/// # struct State { active_menu: Option<u8> }
/// # let mut state = State { active_menu: Some(1) };
/// # let action: MenuAction<u8, u8> = MenuAction::MenuCloseRequested(1);
/// # match action {
/// MenuAction::MenuCloseRequested(_) => state.active_menu = None,
/// # _ => {}
/// # }
/// # assert_eq!(state.active_menu, None);
/// ```
///
/// A `match` with a wildcard compiles, ignores it, and loses nothing of what a reader could do before: a list that asked and is still
/// open in the next view lets the page go, and Escape goes on asking.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MenuAction<MenuId, MenuItemId> {
    /// The menu header (not an item) was pressed. Convention: toggle open /
    /// closed, or switch the currently-open menu.
    ///
    /// **For a control's context menu** (`snora::widget::context_menu`) this is the ask: a right-click on the control, Shift+F10 or the
    /// Menu key with focus in it. Open the menu.
    MenuPressed(MenuId),

    /// The reader left the open menu, by a press outside it or by Escape. The application decides: close it. It can arrive more than
    /// once. It is not sent where `on_close_menus` is set.
    ///
    /// It comes from a header's menu (`app_header`) and from a control's context menu (`snora::widget::context_menu`). **A menu in a
    /// layer of its own** (`render_menu` in `AppLayout::header_menu` or `context_menu`) does not send it: it closes with the message its
    /// slot was given (`context_menu(menu, on_close)`).
    MenuCloseRequested(MenuId),

    /// An item within a menu was chosen.
    MenuItemPressed {
        /// Id of the parent menu.
        menu_id: MenuId,
        /// Id of the chosen item.
        menu_item_id: MenuItemId,
    },
}

/// A top-level menu in the header (e.g. "File", "View").
#[derive(Debug, Clone)]
pub struct Menu<MenuId, MenuItemId>
where
    MenuId: Clone + Debug + PartialEq,
    MenuItemId: Clone + Debug,
{
    /// Application-defined identity of this menu.
    pub id: MenuId,
    /// Visible label (e.g. "File", "View").
    pub label: String,
    /// Optional icon shown next to the label.
    pub icon: Option<Icon>,
    /// Items shown in the dropdown when this menu is active.
    pub items: Vec<MenuItem<MenuId, MenuItemId>>,
}

/// A single entry in a menu's dropdown.
#[derive(Debug, Clone)]
pub struct MenuItem<MenuId, MenuItemId>
where
    MenuId: Clone + Debug + PartialEq,
    MenuItemId: Clone + Debug,
{
    /// The id of the parent menu. Stored on each item so that
    /// [`MenuAction::MenuItemPressed`] can carry it without a second lookup.
    ///
    /// **A control's context menu does not read it:** what it publishes is always the `id` given to `snora::widget::context_menu`.
    pub menu_id: MenuId,
    /// Application-defined identity of this item.
    pub id: MenuItemId,
    /// Visible label.
    pub label: String,
    /// Optional icon shown before the label.
    pub icon: Option<Icon>,
}
