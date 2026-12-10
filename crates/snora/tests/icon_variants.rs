//! RFC-142: **`Icon` is `#[non_exhaustive]`, so the compiler no longer tells `snora-widgets` that a variant has no renderer.**
//! This is what keeps that guarantee. Under `--all-features` (the only build that has every variant):
//!
//! 1. **every variant is built and drawn through both renderers' functions** (`icon_element`, `icon_element_sized`), and **none
//!    takes the `_` arm**: that arm draws nothing, so the element the function returns has no size, and every variant's has one;
//! 2. **the list below is the enum's**: the test reads the variant names out of `snora-core`'s source and fails if the enum has
//!    one the list does not construct, or the list one the enum has lost. (A hand-written list that nothing checks is how a new
//!    variant is left out of the test that is meant to cover it.)
//! 3. **the book's listings are the enum's.** `examples/book_snippets` held a `match` on `snora::Icon` whose only job was to stop
//!    compiling when the book's listing of the enum fell behind the real one; `#[non_exhaustive]` turned that off, so the
//!    comparison is made here, on the names.
//!
//! That the attribute itself stays is `snora-core`'s `compile_fail` doctest on `Icon`.
#![cfg(all(
    feature = "widgets",
    feature = "design",
    feature = "lucide-icons",
    feature = "svg-icons"
))]
mod common;

use std::collections::BTreeSet;
use std::sync::{Arc, Mutex};

use common::removal::Rig;
use common::sweep::Msg;
use iced::widget::container;
use iced::{Element, Rectangle};
use iced_runtime::core::widget::{Id, Operation};
use snora::Icon;
use snora::widget::{icon_element, icon_element_sized};

/// One of every variant, by name. A variant added to the enum without a line here fails `the_list_is_the_enums`.
fn every_variant() -> Vec<(&'static str, Icon)> {
    vec![
        ("Text", Icon::Text("\u{2605}".into())),
        ("Lucide", Icon::Lucide(snora::lucide::Settings)),
        ("Svg", Icon::Svg("an-icon-that-is-not-there.svg".into())),
    ]
}

/// The size an element lays out to: the bounds of a container around it (a container shrinks to its content).
fn size_of(el: Element<'static, Msg>) -> (f32, f32) {
    struct Collect(Arc<Mutex<Vec<Rectangle>>>);
    impl Operation for Collect {
        fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
            operate(self);
        }
        fn container(&mut self, _id: Option<&Id>, bounds: Rectangle) {
            self.0.lock().unwrap().push(bounds);
        }
    }
    let mut rig = Rig::new(container(el).into());
    let out = Arc::new(Mutex::new(Vec::new()));
    rig.run(Box::new(Collect(out.clone())));
    let first = out.lock().unwrap()[0];
    (first.width, first.height)
}

/// **No variant is drawn by the fallback**, through both functions. Under `--all-features` there is no build in which one may be.
#[test]
fn every_variant_is_drawn_and_none_takes_the_fallback() {
    let mut failures = Vec::new();
    for (name, icon) in every_variant() {
        for (how, el) in [
            ("icon_element", icon_element::<Msg>(&icon)),
            (
                "icon_element_sized(16)",
                icon_element_sized::<Msg>(&icon, 16.0),
            ),
        ] {
            let (w, h) = size_of(el);
            if w <= 0.0 || h <= 0.0 {
                failures.push(format!(
                    "Icon::{name} through {how} has no size ({w} x {h}): it took the fallback arm, which draws nothing"
                ));
            }
        }
    }
    assert!(
        failures.is_empty(),
        "{} failure(s):\n  {}",
        failures.len(),
        failures.join("\n  ")
    );
}

/// The variant names of `enum Icon { .. }` as `src` writes it: a line at four spaces that starts `Name(`, after any `#[..]`
/// attributes on the same line (the book's first listing puts a `#[cfg]` and its variant on one line).
fn variants_in(src: &str, enum_header: &str) -> BTreeSet<String> {
    let start = src
        .find(enum_header)
        .unwrap_or_else(|| panic!("`{enum_header}` not found"));
    let body = &src[start + enum_header.len()..];
    let end = body.find("\n}").expect("the enum's closing brace");
    body[..end]
        .lines()
        .filter(|l| l.starts_with("    ") && !l.starts_with("     "))
        .filter_map(|l| {
            let mut t = l.trim_start();
            while t.starts_with("#[") {
                t = t[t.find(']')? + 1..].trim_start();
            }
            let name: String = t.chars().take_while(|c| c.is_alphanumeric()).collect();
            (name.chars().next().is_some_and(char::is_uppercase)
                && t[name.len()..].starts_with('('))
            .then_some(name)
        })
        .collect()
}

fn source(path: &str) -> String {
    std::fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR")))
        .unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// **The list above is the enum's**, read from `snora-core`'s source.
#[test]
fn the_list_is_the_enums() {
    let in_enum = variants_in(&source("../snora-core/src/icon.rs"), "pub enum Icon {");
    let listed: BTreeSet<String> = every_variant()
        .into_iter()
        .map(|(n, _)| n.to_owned())
        .collect();
    assert!(
        !in_enum.is_empty(),
        "read no variants out of the enum: the reader is broken"
    );
    assert_eq!(
        listed, in_enum,
        "`every_variant` and `enum Icon` disagree: a variant needs a line in the list, and a renderer arm"
    );
}

/// **The book's two listings of the enum name every variant the real one has.**
#[test]
fn the_books_listings_name_every_variant() {
    let real = variants_in(&source("../snora-core/src/icon.rs"), "pub enum Icon {");
    let listings = source("../../examples/book_snippets/src/listings.rs");
    for module in ["mod l_icon {", "mod l_icon_guide {"] {
        let from = listings
            .find(module)
            .unwrap_or_else(|| panic!("`{module}` not found"));
        let listed = variants_in(&listings[from..], "pub enum Icon {");
        assert_eq!(
            listed, real,
            "the book's listing in `{module}` has fallen behind (or ahead of) `snora_core::Icon`"
        );
    }
}

// ---- W2-D32: snora does not flip an SVG icon, in either direction (0.69 tranche 3) --------------------------------------

/// What the book says (`direction.md`): **snora does not flip icons.** An SVG icon is drawn the same in either direction,
/// though the control it sits in is mirrored. `Icon` has `Text`, `Lucide` and `Svg` and no raster variant, and the workspace
/// has no `image` feature, so the SVG is the only picture snora draws.
///
/// The icon is a file the test writes: a **right-angled triangle, its corner at the bottom left**, in a colour nothing else on
/// the screen has (magenta). Its centre of mass is left of the middle of its box (a third in), so a horizontal flip puts it a
/// third from the right. The centre of mass is what is compared, not pixels, because the icon lands on a different sub-pixel
/// position in the mirrored scene and its anti-aliased edge moves with it; the flip it must tell is a third of the icon's width
/// away, which no sub-pixel can fake.
///
/// **The probe is shown able to see a flip first** (the premises): the same triangle written the other way round reads on
/// the right, in the very same scene; and a symmetric square reads in the middle, so "left of the middle" is the triangle's.
const ICON_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="24" height="24"><polygon points="2,2 22,22 2,22" fill="#ff00ff"/></svg>"##;
const FLIPPED_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="24" height="24"><polygon points="22,2 2,22 22,22" fill="#ff00ff"/></svg>"##;
const SQUARE_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="24" height="24"><rect x="2" y="2" width="20" height="20" fill="#ff00ff"/></svg>"##;

mod rtl_icons {
    use super::*;
    use iced::widget::text;
    use snora::{
        AppLayout, LayoutDirection, Menu, MenuAction, MenuItem, SideBar, SideBarItem, Tab,
        TabAction, TabBar,
    };

    static ON_MENU: fn(MenuAction<u8, u8>) -> Msg = Msg::Menu;
    static ON_TAB: fn(TabAction<u8>) -> Msg = Msg::Tab;

    /// One file per distinct picture: iced caches an SVG by its **path**, so two pictures written to one path would draw the
    /// first twice (the first run of this test did, and read "the probe cannot tell them apart").
    fn write(svg: &str) -> String {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        svg.hash(&mut h);
        let name = format!("icon-{:016x}.svg", h.finish());
        let dir = std::env::temp_dir().join(format!("snora-icon-rtl-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join(name);
        std::fs::write(&path, svg).unwrap();
        path.to_string_lossy().into_owned()
    }

    /// Where the icon is in a frame: the magenta pixels' box and centre of mass, as fractions of the box.
    #[derive(Debug, Clone, Copy)]
    struct Seen {
        x: f32,
        width: f32,
        /// 0 is the box's left edge, 1 its right.
        mass_x: f32,
        mass_y: f32,
    }

    fn seen(frame: &[u8], width: usize) -> Seen {
        let (mut x0, mut x1, mut y0, mut y1) = (usize::MAX, 0usize, usize::MAX, 0usize);
        let (mut n, mut sx, mut sy) = (0f32, 0f32, 0f32);
        for (i, p) in frame.as_chunks::<4>().0.iter().enumerate() {
            if p[0] > 200 && p[1] < 90 && p[2] > 200 {
                let (x, y) = (i % width, i / width);
                x0 = x0.min(x);
                x1 = x1.max(x);
                y0 = y0.min(y);
                y1 = y1.max(y);
                n += 1.0;
                sx += x as f32;
                sy += y as f32;
            }
        }
        assert!(
            n > 20.0,
            "the icon is drawn: only {n} magenta pixels in the frame"
        );
        let (w, h) = ((x1 - x0 + 1) as f32, (y1 - y0 + 1) as f32);
        Seen {
            x: x0 as f32,
            width: w,
            mass_x: (sx / n - x0 as f32 + 0.5) / w,
            mass_y: (sy / n - y0 as f32 + 0.5) / h,
        }
    }

    type Scene = fn(LayoutDirection, Icon) -> Element<'static, Msg>;

    fn sidebar(dir: LayoutDirection, icon: Icon) -> Element<'static, Msg> {
        let bar = SideBar {
            items: vec![SideBarItem {
                view_id: 0u8,
                icon,
                tooltip: "Item".into(),
                on_press: Msg::Go,
            }],
            active: 0,
        };
        snora::render(
            AppLayout::new(text("page").into())
                .side_bar(snora::widget::app_side_bar_with(
                    bar,
                    dir,
                    snora::widget::SideBarLabels::Beneath,
                ))
                .direction(dir),
        )
    }

    fn tab(dir: LayoutDirection, icon: Icon) -> Element<'static, Msg> {
        let bar = TabBar {
            tabs: vec![Tab {
                id: 0u8,
                label: "Tab".into(),
                icon: Some(icon),
            }],
            active: 0,
        };
        snora::widget::app_tab_bar(bar, &ON_TAB, dir)
    }

    fn menu_item(dir: LayoutDirection, icon: Icon) -> Element<'static, Msg> {
        let menu = Menu {
            id: 0u8,
            label: "File".into(),
            icon: None,
            items: vec![MenuItem {
                menu_id: 0,
                id: 0u8,
                label: "Open".into(),
                icon: Some(icon),
            }],
        };
        let header = snora::widget::app_header("App", vec![menu], &ON_MENU, Some(&0u8), None, dir);
        snora::render(
            AppLayout::new(text("page").into())
                .header(header)
                .direction(dir),
        )
    }

    fn drawn(scene: Scene, dir: LayoutDirection, svg: &str) -> Seen {
        let mut rig = Rig::new(scene(dir, Icon::Svg(write(svg).into())));
        rig.redraw();
        let frame = rig.frame();
        seen(&frame, 800)
    }

    #[test]
    fn an_svg_icon_is_not_flipped_under_rtl_in_a_sidebar_a_tab_and_a_menu() {
        let scenes: [(&str, Scene); 3] = [
            ("a side bar item", sidebar),
            ("a tab", tab),
            ("a menu item", menu_item),
        ];
        for (what, scene) in scenes {
            // The probe can see a flip, and tells the triangle from a square, in the same scene. (Under LTR only: under RTL
            // the same read is the test, and a premise there would fail first, with a message about the probe.)
            {
                let dir = LayoutDirection::Ltr;
                let (t, f, s) = (
                    drawn(scene, dir, ICON_SVG),
                    drawn(scene, dir, FLIPPED_SVG),
                    drawn(scene, dir, SQUARE_SVG),
                );
                assert!(
                    t.mass_x < 0.45 && f.mass_x > 0.55 && (s.mass_x - 0.5).abs() < 0.06,
                    "premise, {what} {dir:?}: the probe must tell the triangle ({:.2}), its flip ({:.2}) and a square ({:.2}) apart",
                    t.mass_x,
                    f.mass_x,
                    s.mass_x
                );
                assert!(
                    t.mass_y > 0.55 && f.mass_y > 0.55,
                    "premise, {what} {dir:?}: the triangle's bulk is at the bottom ({:.2}, {:.2})",
                    t.mass_y,
                    f.mass_y
                );
            }
            // The icon, as drawn: the same under both directions. Not reflected.
            let (l, r) = (
                drawn(scene, LayoutDirection::Ltr, ICON_SVG),
                drawn(scene, LayoutDirection::Rtl, ICON_SVG),
            );
            assert!(
                (l.mass_x - r.mass_x).abs() < 0.08
                    && (l.mass_y - r.mass_y).abs() < 0.08
                    && (l.width - r.width).abs() <= 1.0,
                "{what}: the icon is drawn differently under RTL: LTR {l:?}, RTL {r:?}. snora does not flip icons (direction.md)"
            );
            assert!(
                r.mass_x < 0.45,
                "{what}: under RTL the triangle's corner is on the right (flipped): {r:?}"
            );
            // And its place did move with the control: it is not at the same x in both (the mirroring happened).
            assert!(
                (l.x - r.x).abs() > 20.0,
                "premise, {what}: the control is mirrored, so the icon's place differs: LTR x {}, RTL x {}",
                l.x,
                r.x
            );
        }
    }
}

/// **P46 (C3-T-13): snora validates neither an SVG icon's path nor its file.** The book: "snora validates neither the path nor
/// the file … snora adds no sandbox, no path restriction, and no size or complexity limit beyond the SVG renderer's own"
/// (`docs/src/reference/threat-model.md`). Four paths that are not an SVG icon, each given to both
/// functions:
///
/// | path | what it is |
/// |---|---|
/// | `an-icon-that-is-not-there.svg` | missing |
/// | this crate's `src` | a directory |
/// | `<this crate>/../snora/Cargo.toml` | a path with `..` |
/// | this crate's `Cargo.toml` | a file that is not SVG |
///
/// **Each lays out to the size asked, without a panic:** `icon_element` to a **16 x 16** box (1 em of the rig's 16 px text) and
/// **32 x 32** with the host's text at 200 % (32 px), and `icon_element_sized(.., 20.0)` to **20 x 20** at both; and a frame of
/// each is drawn. Then, from `snora-widgets/src/icon.rs`'s source
/// (comments out): **both `Icon::Svg` arms hand the path to `svg::Handle::from_path(path.clone())` unchanged**, and the file
/// calls none of `exists`, `canonicalize`, `metadata` or `starts_with`. A check that sent a bad path to the fallback arm would
/// lay out to nothing (`every_variant_is_drawn_and_none_takes_the_fallback`), and a check of any of the four kinds is named.
///
/// **What it would not catch:** a check by another name (`try_exists`, `read_dir`, `is_file`), a path changed before it reaches
/// `Icon::Svg` (in an application's own code, which is not snora's), and what the renderer does with a file it cannot read (it
/// draws nothing in the box: iced's, not snora's).
#[test]
fn an_svg_path_is_passed_through_unvalidated() {
    let here = env!("CARGO_MANIFEST_DIR");
    let paths = [
        ("missing", "an-icon-that-is-not-there.svg".to_owned()),
        ("a directory", format!("{here}/src")),
        ("a path with `..`", format!("{here}/../snora/Cargo.toml")),
        ("not SVG", format!("{here}/Cargo.toml")),
    ];
    assert!(
        std::path::Path::new(&paths[1].1).is_dir() && std::path::Path::new(&paths[3].1).is_file(),
        "premise: the directory and the file exist"
    );
    let mut failures = Vec::new();
    for (what, path) in &paths {
        let icon = Icon::Svg(path.into());
        for (how, el, want) in [
            ("icon_element", icon_element::<Msg>(&icon), 16.0_f32),
            (
                "icon_element_sized(20)",
                icon_element_sized::<Msg>(&icon, 20.0),
                20.0,
            ),
        ] {
            let (w, h) = size_of(el);
            if (w - want).abs() > 0.01 || (h - want).abs() > 0.01 {
                failures.push(format!(
                    "{what} ({path}) through {how}: {w} x {h}, not {want} x {want}"
                ));
            }
        }
        // At 200 % text: 1 em is 32 px; the named size stays 20.
        for (how, el, want) in [
            (
                "icon_element at 200 % text",
                icon_element::<Msg>(&icon),
                32.0_f32,
            ),
            (
                "icon_element_sized(20) at 200 % text",
                icon_element_sized::<Msg>(&icon, 20.0),
                20.0,
            ),
        ] {
            let (w, h) = size_at_double_text(el);
            if (w - want).abs() > 0.01 || (h - want).abs() > 0.01 {
                failures.push(format!(
                    "{what} ({path}) through {how}: {w} x {h}, not {want} x {want}"
                ));
            }
        }
        // Drawn, too: a frame of each, which must not panic.
        let _ = Rig::new(container(icon_element::<Msg>(&icon)).into()).frame();
        let _ = Rig::new(container(icon_element_sized::<Msg>(&icon, 20.0)).into()).frame();
    }

    let src = strip_comments(&source("../snora-widgets/src/icon.rs"));
    let handed = src.matches("Icon::Svg(path) =>").count();
    let from_path = src
        .matches("iced::widget::svg::Handle::from_path(path.clone())")
        .count();
    if handed != 2 || from_path != 2 {
        failures.push(format!(
            "icon.rs: {handed} `Icon::Svg(path) =>` arm(s) and {from_path} `Handle::from_path(path.clone())`; the two functions each have one arm that hands the path through unchanged (2 and 2)"
        ));
    }
    for check in ["exists", "canonicalize", "metadata", "starts_with"] {
        if src.contains(check) {
            failures.push(format!(
                "icon.rs calls `{check}`: snora validates neither path nor file"
            ));
        }
    }
    assert!(
        failures.is_empty(),
        "{} failure(s):\n  {}",
        failures.len(),
        failures.join("\n  ")
    );
}

/// [`size_of`], in a rig whose host text is 32 px (200 %).
fn size_at_double_text(el: Element<'static, Msg>) -> (f32, f32) {
    struct Collect(Arc<Mutex<Vec<Rectangle>>>);
    impl Operation for Collect {
        fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
            operate(self);
        }
        fn container(&mut self, _id: Option<&Id>, bounds: Rectangle) {
            self.0.lock().unwrap().push(bounds);
        }
    }
    let mut rig = Rig::sized_hosted(container(el).into(), common::removal::WINDOW, 32.0);
    let out = Arc::new(Mutex::new(Vec::new()));
    rig.run(Box::new(Collect(out.clone())));
    let first = out.lock().unwrap()[0];
    (first.width, first.height)
}

/// `src` with `//` comments removed (the doc comments of `icon.rs` say what the code does not do, in words this reads).
fn strip_comments(src: &str) -> String {
    src.lines()
        .map(|l| l.find("//").map_or(l, |i| &l[..i]))
        .collect::<Vec<_>>()
        .join("\n")
}
