//! **The vocabulary's public fields are readable from an application that depends on `snora` alone** (coverage tranche 4, P47:
//! A1-022).
//!
//! The book: "snora's public types expose enough fields directly that you can verify state-driven UI logic with plain `assert!`"
//! (`docs/src/guides/testing.md`), and an application "depends on `snora` alone". `Toast`'s `intent` and `lifetime` are read that
//! way by the testing guide's own snippet (`examples/book_snippets/src/guide_testing.rs`, run in CI). This reads the rest: every
//! public field of `AppLayout`, `Dialog` and `Sheet`, each type named through `snora::` (no `snora_core` in this file; it is not
//! a dependency of an application, and this target could not name it without a `use`).
//!
//! A field made `pub(crate)` stops this file compiling (E0616). **Today it also stops `snora` itself:** the engine reads these
//! fields from outside `snora-core` (both of commit 6's plants, `AppLayout::toast_marks` and `Sheet::size`, failed in `snora`'s
//! lib first). This file is what still fails for a field the engine stops reading and an application still does, which is the
//! claim: the fields are there for the application.
//!
//! **What it would not catch:** a new field nobody added here (the struct is `#[non_exhaustive]`, so the compiler does not ask),
//! a field renamed together with this file, and a field that is readable but no longer set by its builder in some case other
//! than the one built here.
#![allow(deprecated)] // `on_toast_attention`, deprecated in 0.70, is still a public field until the relay is removed.

use snora::keyboard::{Escape, Shortcuts};
use snora::{
    AppLayout, Dialog, LayoutDirection, Sheet, SheetEdge, SheetSize, Toast, ToastIntent,
    ToastPosition,
};

#[derive(Debug, Clone, PartialEq)]
enum Msg {
    CloseMenus,
    CloseModals,
    Escaped,
    Dismiss(u64),
    Attention(u64),
}

fn attention(id: u64, _: snora::ToastAttention) -> Msg {
    Msg::Attention(id)
}

/// **P47 (A1-022).** An `AppLayout` with every builder called, over a `Node` of `&str` (a layout is data: `Node` has no bound,
/// so an application's tests may build one of anything), and each public field read back and compared with what was given,
/// written out. Then a `Dialog` and a `Sheet`, each field read the same way.
#[test]
fn every_public_field_is_readable_through_snora() {
    let layout: AppLayout<&str, Msg> = AppLayout::new("body")
        .header("header")
        .side_bar("side bar")
        .footer("footer")
        .header_menu("header menu")
        .context_menu("context menu")
        .dialog(Dialog::new("dialog"))
        .sheet(
            Sheet::new("sheet")
                .at(SheetEdge::End)
                .with_size(SheetSize::Half),
        )
        .toasts(vec![Toast::new(
            7,
            ToastIntent::Warning,
            "Low disk",
            "1 GB left",
            Msg::Dismiss(7),
        )])
        .toast_position(ToastPosition::TopStart)
        .toast_marks(true)
        .direction(LayoutDirection::Rtl)
        .on_close_menus(Msg::CloseMenus)
        .on_close_modals(Msg::CloseModals)
        .on_toast_attention(attention)
        .shortcuts(Shortcuts::new())
        .escape(Escape {
            modal: Some(Msg::Escaped),
            menu: None,
        });

    assert_eq!(layout.body, "body");
    assert_eq!(layout.header, Some("header"));
    assert_eq!(layout.side_bar, Some("side bar"));
    assert_eq!(layout.footer, Some("footer"));
    assert_eq!(layout.header_menu, Some("header menu"));
    assert_eq!(layout.context_menu, Some("context menu"));
    assert_eq!(layout.dialog.as_ref().map(|d| d.content), Some("dialog"));
    assert_eq!(layout.sheet.as_ref().map(|s| s.content), Some("sheet"));
    assert_eq!(layout.toasts.len(), 1);
    let toast = &layout.toasts[0];
    assert_eq!(
        (
            toast.id,
            toast.intent,
            toast.title.as_str(),
            toast.message.as_str(),
            &toast.on_dismiss
        ),
        (
            7,
            ToastIntent::Warning,
            "Low disk",
            "1 GB left",
            &Msg::Dismiss(7)
        )
    );
    assert_eq!(layout.toast_position, ToastPosition::TopStart);
    assert!(layout.toast_marks);
    assert_eq!(layout.direction, LayoutDirection::Rtl);
    assert_eq!(layout.on_close_menus, Some(Msg::CloseMenus));
    assert_eq!(layout.on_close_modals, Some(Msg::CloseModals));
    assert_eq!(
        layout
            .on_toast_attention
            .map(|f| f(3, snora::ToastAttention::PointerEntered)),
        Some(Msg::Attention(3))
    );
    assert!(layout.shortcuts.is_some());
    assert_eq!(
        (&layout.escape.modal, &layout.escape.menu),
        (&Some(Msg::Escaped), &None)
    );

    // `Dialog` and `Sheet`, on their own.
    let dialog: Dialog<&str, Msg> = Dialog::new("are you sure?");
    assert_eq!(dialog.content, "are you sure?");
    let sheet: Sheet<&str, Msg> = Sheet::new("details")
        .at(SheetEdge::Top)
        .with_size(SheetSize::Pixels(240.0));
    assert_eq!(sheet.content, "details");
    assert_eq!(sheet.edge, SheetEdge::Top);
    assert_eq!(sheet.size, SheetSize::Pixels(240.0));
    // The defaults a reader of `Sheet::new` is told (`SheetEdge::Bottom`, `SheetSize::DEFAULT`), read the same way.
    let plain: Sheet<&str, Msg> = Sheet::new("plain");
    assert_eq!(
        (plain.edge, plain.size),
        (SheetEdge::Bottom, SheetSize::DEFAULT)
    );
}
