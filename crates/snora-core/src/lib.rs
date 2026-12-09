//! # snora-core
//!
//! The contract and vocabulary layer of the Snora GUI framework.
//!
//! This crate has **no dependency on iced**. It defines, among others:
//!
//! * The shape of an application layout ([`AppLayout`]) — the skeleton an
//!   engine implementation is expected to render.
//! * Vocabulary enums that spell out the canonical *choices* an application
//!   can make: [`LayoutDirection`], [`ToastIntent`], [`ToastLifetime`],
//!   [`ToastPosition`], [`SheetEdge`], [`SheetSize`], [`Icon`].
//! * Data contracts for secondary surfaces: [`Toast`], [`Dialog`],
//!   [`Sheet`], [`Menu`], [`MenuItem`], [`SideBar`], [`SideBarItem`],
//!   [`TabBar`], [`Tab`], [`Crumb`].
//! * The messages those surfaces publish: [`MenuAction`], [`TabAction`],
//!   [`BreadcrumbAction`], [`ShortcutAction`].
//! * The keyboard's data: [`Shortcuts`] and its routes, and [`Escape`].
//!
//! The full list is the crate's item index.
//!
//! The `snora` sibling crate binds these contracts to iced and provides the
//! actual render engine. Other engines (e.g. a test double, a WGPU frontend,
//! a WASM/HTML backend) could be built against this vocabulary without
//! depending on iced.
//!
//! # Non-goals
//!
//! * **No trait-driven rendering.** Earlier drafts of snora exposed a
//!   `PageContract` trait that declared `view`, `dialog`, `toasts`, etc.
//!   In practice the render engine did not consume the non-`view` methods,
//!   forcing users to plumb them manually. v0.4 drops the trait and keeps
//!   all overlay state as plain fields on [`AppLayout`].
//!
//! * **No user-extensible close hooks.** Closing an overlay is the layout's
//!   concern, not each overlay's: a press outside publishes
//!   [`AppLayout::on_close_menus`] or [`AppLayout::on_close_modals`], and
//!   Escape publishes those or [`AppLayout::escape`]'s own messages.
//!   Individual `Dialog` / `Sheet` values do *not* carry their own close
//!   messages.

#![warn(missing_docs)]
#![forbid(unsafe_code)]
#![cfg_attr(docsrs, feature(doc_cfg))]

/// Breadcrumb trail — [`Crumb`], [`BreadcrumbAction`].
pub mod crumb;
/// Reading direction and logical edges (`Start`, `End`).
pub mod direction;
/// Frame-level keyboard zone navigation — [`focus::Cycle`], the direction `snora::keyboard::focus_zone` takes.
pub mod focus;
/// Icon enum and its source variants (text, Lucide, SVG).
pub mod icon;
/// The application skeleton ([`AppLayout`]).
pub mod layout;
/// The header's menus ([`Menu`], [`MenuItem`], [`MenuAction`]). A context menu is an
/// element of the application's own ([`AppLayout::context_menu`]) and uses none of them.
pub mod menu;
/// Modal overlay surfaces — [`Dialog`], [`Sheet`].
pub mod overlay;
pub mod shortcuts;
pub mod sidebar;
/// Horizontal tab bar — [`TabBar`], [`Tab`], [`TabAction`].
pub mod tab;
/// Toast notifications and lifetime / position vocabulary.
pub mod toast;

pub use crumb::{BreadcrumbAction, Crumb};
pub use direction::{Edge, LayoutDirection};
pub use focus::Cycle;
pub use icon::Icon;
pub use layout::AppLayout;
pub use menu::{Menu, MenuAction, MenuItem};
pub use overlay::{Dialog, Sheet, SheetEdge, SheetSize};
pub use shortcuts::{
    Digits, Escape, Platform, ShortcutAction, ShortcutRoute, Shortcuts, TargetRole,
};
pub use sidebar::{SideBar, SideBarItem};
pub use tab::{Tab, TabAction, TabBar};
// The relay's type, deprecated in 0.70 and still exported until it is removed.
#[allow(deprecated)]
pub use toast::ToastAttention;
pub use toast::{Toast, ToastIntent, ToastLifetime, ToastPosition};
