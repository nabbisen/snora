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
//! * The keyboard's data: [`Shortcuts`] and its routes.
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
//! * **No trait-driven rendering.** An application does not implement a page
//!   trait: every slot and every overlay is a plain field on [`AppLayout`].
//!
//! * **No user-extensible close hooks.** Closing an overlay is the layout's
//!   concern, not each overlay's: a press outside publishes the message a
//!   menu slot was given ([`AppLayout::context_menu`], [`AppLayout::header_menu`])
//!   or the [`Closes`] a dialog or a sheet was given ([`AppLayout::dialog`],
//!   [`AppLayout::sheet`]), and Escape publishes the same message, where its name says so.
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
/// A menu's vocabulary ([`Menu`], [`MenuItem`], [`MenuAction`]): the header's menus, and a control's context menu
/// (`snora::widget::context_menu`). A panel of the application's own in [`AppLayout::context_menu`] uses none of them.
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
pub use overlay::{Closes, Dialog, Sheet, SheetEdge, SheetSize};
pub use shortcuts::{Digits, Platform, ShortcutAction, ShortcutRoute, Shortcuts, TargetRole};
pub use sidebar::{SideBar, SideBarItem};
pub use tab::{Tab, TabAction, TabBar};
pub use toast::{Toast, ToastIntent, ToastLifetime, ToastPosition};
