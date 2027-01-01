//! **P41: `design` is purely additive** (B1-034, B2-023, B2-025): turning the feature on changes nothing an application
//! that does not call it draws.
//!
//! The claims: "no existing configuration lost a path; `design` alone is purely additive" (B1-034); the dialog card,
//! dim and chrome spacing are token-derived as of 0.27.0, **not automatically** (B2-023); "`design` changes nothing
//! unless you call it" (B2-025).
//!
//! **This file asserts no constant. It prints one.** The claim is a relation between two builds, and a value pinned in a
//! test is not that relation: a change to how tiny-skia or iced draws a quad or a glyph would fail a pin with no
//! regression at all, and a maintainer would update a number they cannot check (the 0.71 review, Q-2). So the test draws one
//! engine-path scene through `snora::render` on tiny-skia, **with its text** (both builds run on one machine, with one set of
//! fonts, so text cannot differ between them), and prints a line `design_additive_hash <hex>`; `scripts/check-design-additive.sh`
//! runs it in a `widgets` build and in a `widgets,design` build, reads the two lines and **fails if they differ**. Run on its
//! own, the test checks only its premise.
#![cfg(feature = "widgets")]
mod common;

use common::removal::Rig;
use iced::widget::{container, text};
use iced::{Element, Theme};
use snora::LayoutDirection::Ltr;
use snora::widget::SideBarLabels;
use snora::{AppLayout, Dialog, Icon, MenuAction, SideBar, SideBarItem, Toast, ToastIntent};

#[derive(Debug, Clone, PartialEq)]
enum Msg {
    Menu(MenuAction<u8, u8>),
    Go(u8),
    Dismiss(u64),
}
static ON_MENU: fn(MenuAction<u8, u8>) -> Msg = Msg::Menu;

/// The engine-path scene: a header, a side bar, a modal dialog and a toast, through `snora::render`; `without` names a
/// part left out (for the premise).
fn scene(without: Option<&str>) -> Element<'static, Msg> {
    let header = snora::widget::app_header("Snora", Vec::new(), &ON_MENU, None, None, Ltr);
    let side_bar = snora::widget::app_side_bar_with(
        SideBar {
            items: (0..3u8)
                .map(|i| SideBarItem {
                    view_id: i,
                    icon: Icon::Text(String::new()),
                    tooltip: format!("Item {i}"),
                    on_press: Msg::Go(i),
                })
                .collect(),
            active: 1,
        },
        Ltr,
        SideBarLabels::Tooltip,
    );
    let dialog = Dialog::new(
        container(text("Delete this item?"))
            .width(240)
            .height(120)
            .into(),
    );
    // An error toast stays until dismissed, so nothing in the frame depends on the time.
    let toast = Toast::new(
        1,
        ToastIntent::Error,
        "Saved",
        "It did not save",
        Msg::Dismiss(1),
    );
    let mut layout = AppLayout::new(text("The body").into());
    if without != Some("header") {
        layout = layout.header(header);
    }
    if without != Some("side bar") {
        layout = layout.side_bar(side_bar);
    }
    if without != Some("dialog") {
        layout = layout.dialog(dialog, snora::Closes::FromInside);
    }
    if without != Some("toast") {
        layout = layout.toasts(vec![toast]);
    }
    snora::render(layout)
}

/// FNV-1a, 64 bits: a hash written out here, so that the printed value does not depend on a library's choice.
fn fnv1a(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |h, b| {
        (h ^ u64::from(*b)).wrapping_mul(0x0000_0100_0000_01b3)
    })
}

/// Which build this is, for the message.
fn build() -> &'static str {
    if cfg!(feature = "design") {
        "a build with `design`"
    } else {
        "a build without `design`"
    }
}

/// **P41 (B1-034, B2-023, B2-025). Draws the engine-path scene and prints its frame's hash**, for
/// `scripts/check-design-additive.sh` to compare between a `widgets` build and a `widgets,design` build. Its own assertion is
/// the premise: each of the four parts changes the frame (the scene without it hashes to something else), so the hash is of
/// all four and the comparison sees each.
///
/// **Runs on tiny-skia only:** the hash is of tiny-skia's bytes. On another backend it prints that it is skipped and returns
/// (the script runs it on tiny-skia).
///
/// **What it would not catch:** a change in a part of the engine path this scene does not reach (a sheet, a context menu,
/// the header's menus, the footer, the tab bar, the breadcrumb); a `design`-only change that the scene's text does not show
/// and no quad shows (text in another font size, say); and a difference between two machines, because both builds run on one.
/// **On its own it passes whatever `design` does**: it is half of the check, and the script is the other.
#[test]
fn the_engine_path_prints_its_frame_for_the_two_build_comparison() {
    if common::removal::backend() != "tiny-skia" {
        println!(
            "skipped on {}: the hash is tiny-skia's",
            common::removal::backend()
        );
        return;
    }
    let hash = |element: Element<'static, Msg>| {
        let mut rig = Rig::new(element);
        rig.point_at(None);
        rig.redraw();
        fnv1a(&rig.frame_scaled(&Theme::Light, 1.0))
    };
    let whole = hash(scene(None));
    for part in ["header", "side bar", "dialog", "toast"] {
        assert_ne!(
            whole,
            hash(scene(Some(part))),
            "the premise: the scene without its {part} draws the same frame, so the hash does not see the {part}"
        );
    }
    println!("design_additive_hash {whole:#018x} ({})", build());
}
