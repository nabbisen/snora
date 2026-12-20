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
//! 4. **nothing about icons is global, and each kind draws from its own source** (coverage tranche 4, P72, A2-075: "choose your
//!    icon source per call; nothing is global"): the two `icon.rs` files hold no `static`, `thread_local!`, `OnceLock`, `LazyLock`,
//!    `lazy_static` or `unsafe`, and one row of a Text, a Lucide and an Svg icon draws each from its own source, whatever order the
//!    three were built in;
//! 5. **a path is read in two files only** (P72, C3-T-12: "one exception: `Icon::Svg` takes a `PathBuf`; iced reads it at render
//!    time"): `PathBuf`, `Path` and `Handle::from_path` occur in no other non-test source of the six crates;
//! 6. **the trust warning is said where it is read** (P74, C3-T-14): the rustdoc above `Icon::Svg`, the icons guide and the threat
//!    model each say that snora does not validate the path or the file.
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
use std::path::{Path, PathBuf};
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
/// The icon is a file the test writes: a **right-angled triangle, its corner at the bottom left**, in a color nothing else on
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

// ---- A2-075, C3-T-12 (coverage tranche 4, P72): nothing about icons is global; a path is read in two files only -------------------

/// `src` as **code**: comments and the inside of string and character literals blanked (newlines kept), and every item under
/// `#[cfg(test)]` removed. A word the code does not run (in a comment, in a message, in a test) is not read.
///
/// **A text reading, not a parse.** It knows `//`, `/* */` (nested), `".."` with escapes, raw strings `r#".."#`, and character
/// literals against lifetimes. It removes only an item written exactly `#[cfg(test)]` (a `mod x { .. }` or a `mod x;`); another
/// spelling of a test `cfg` is not removed, and its words would be read.
fn code_only(src: &str) -> String {
    let b: Vec<char> = src.chars().collect();
    let mut out = String::with_capacity(src.len());
    let blank = |c: char| if c == '\n' { '\n' } else { ' ' };
    let mut i = 0;
    while i < b.len() {
        let c = b[i];
        let next = b.get(i + 1).copied();
        if c == '/' && next == Some('/') {
            while i < b.len() && b[i] != '\n' {
                out.push(' ');
                i += 1;
            }
        } else if c == '/' && next == Some('*') {
            let mut depth = 0;
            while i < b.len() {
                if b[i] == '/' && b.get(i + 1) == Some(&'*') {
                    depth += 1;
                    out.push_str("  ");
                    i += 2;
                } else if b[i] == '*' && b.get(i + 1) == Some(&'/') {
                    depth -= 1;
                    out.push_str("  ");
                    i += 2;
                    if depth == 0 {
                        break;
                    }
                } else {
                    out.push(blank(b[i]));
                    i += 1;
                }
            }
        } else if c == 'r'
            && matches!(next, Some('"') | Some('#'))
            && !b[..i]
                .last()
                .is_some_and(|p| p.is_alphanumeric() || *p == '_')
        {
            // A raw string: `r"..."` or `r#"..."#` (any number of `#`).
            let mut j = i + 1;
            let mut hashes = 0;
            while b.get(j) == Some(&'#') {
                hashes += 1;
                j += 1;
            }
            if b.get(j) != Some(&'"') {
                out.push(c);
                i += 1;
                continue;
            }
            j += 1;
            let close: Vec<char> = std::iter::once('"')
                .chain(std::iter::repeat_n('#', hashes))
                .collect();
            while j < b.len() && b[j..].len() >= close.len() && b[j..j + close.len()] != close[..] {
                j += 1;
            }
            let end = (j + close.len()).min(b.len());
            out.extend(b[i..end].iter().map(|&ch| blank(ch)));
            i = end;
        } else if c == '"' {
            out.push('"');
            i += 1;
            while i < b.len() {
                if b[i] == '\\' && i + 1 < b.len() {
                    out.push(' ');
                    out.push(blank(b[i + 1]));
                    i += 2;
                    continue;
                }
                if b[i] == '"' {
                    out.push('"');
                    i += 1;
                    break;
                }
                out.push(blank(b[i]));
                i += 1;
            }
        } else if c == '\'' {
            // A character literal (`'x'`, `'\n'`), not a lifetime (`'a`, `'static`).
            let is_char = (next == Some('\\') && b.get(i + 3) == Some(&'\''))
                || (next.is_some() && next != Some('\'') && b.get(i + 2) == Some(&'\''));
            if is_char {
                let len = if next == Some('\\') { 4 } else { 3 };
                out.extend(std::iter::repeat_n(' ', len));
                i += len;
            } else {
                out.push(c);
                i += 1;
            }
        } else {
            out.push(c);
            i += 1;
        }
    }
    remove_test_items(&out)
}

/// `code` without every item under `#[cfg(test)]`: from the attribute to the item's closing `}` (or its `;`).
fn remove_test_items(code: &str) -> String {
    const ATTR: &str = "#[cfg(test)]";
    let attr: Vec<char> = ATTR.chars().collect();
    let mut chars: Vec<char> = code.chars().collect();
    let mut from = 0;
    while let Some(found) = (from..chars.len()).find(|&i| chars[i..].starts_with(&attr)) {
        let mut j = found + attr.len();
        // Past any further attributes.
        loop {
            while chars.get(j).is_some_and(|c| c.is_whitespace()) {
                j += 1;
            }
            if chars.get(j) == Some(&'#') && chars.get(j + 1) == Some(&'[') {
                while j < chars.len() && chars[j] != ']' {
                    j += 1;
                }
                j += 1;
            } else {
                break;
            }
        }
        // The item: to its `;`, or to the `}` that closes its first `{`.
        let mut end = chars.len();
        let mut k = j;
        while k < chars.len() {
            if chars[k] == ';' {
                end = k + 1;
                break;
            }
            if chars[k] == '{' {
                let mut depth = 0;
                while k < chars.len() {
                    match chars[k] {
                        '{' => depth += 1,
                        '}' => {
                            depth -= 1;
                            if depth == 0 {
                                break;
                            }
                        }
                        _ => {}
                    }
                    k += 1;
                }
                end = (k + 1).min(chars.len());
                break;
            }
            k += 1;
        }
        for c in chars.iter_mut().take(end).skip(found) {
            if *c != '\n' {
                *c = ' ';
            }
        }
        from = end;
    }
    chars.into_iter().collect()
}

/// Whether `word` occurs in `code` as a whole identifier that is not a lifetime (`'static` is a lifetime, `static` an item).
fn has_ident(code: &str, word: &str) -> bool {
    let is_id = |c: char| c.is_alphanumeric() || c == '_';
    code.match_indices(word).any(|(i, _)| {
        let before = code[..i].chars().next_back();
        let after = code[i + word.len()..].chars().next();
        !before.is_some_and(is_id) && before != Some('\'') && !after.is_some_and(is_id)
    })
}

/// What an icon must not be built on: a global the first icon sets and the next one reads.
const GLOBAL_STATE: [&str; 8] = [
    "static",
    "thread_local",
    "OnceLock",
    "OnceCell",
    "LazyLock",
    "LazyCell",
    "lazy_static",
    "unsafe",
];

/// The `GLOBAL_STATE` words that `code` uses, in the order the list has them.
fn global_state_in(code: &str) -> Vec<&'static str> {
    GLOBAL_STATE
        .iter()
        .copied()
        .filter(|w| has_ident(code, w))
        .collect()
}

/// The reader, on literal source. **Each line below is a thing it must say yes or no to.**
#[test]
fn the_code_reader_reads_code_and_only_code() {
    // Found: each global word, as code.
    for (src, word) in [
        (
            "static ICON_SOURCE: std::sync::OnceLock<u8> = std::sync::OnceLock::new();",
            "static",
        ),
        ("thread_local! { static X: u8 = 0; }", "thread_local"),
        ("let x = unsafe { f() };", "unsafe"),
        ("use std::sync::LazyLock;", "LazyLock"),
        ("lazy_static! { }", "lazy_static"),
    ] {
        assert!(
            global_state_in(&code_only(src)).contains(&word),
            "`{word}` in code is not found in {src:?}"
        );
    }
    // Not found: the same words where nothing runs.
    for src in [
        "// static ICON_SOURCE: OnceLock<u8>",
        "/// unsafe { } and thread_local!",
        "/* static /* nested unsafe */ static */ fn f() {}",
        "let s = \"static unsafe OnceLock\";",
        "let s = \"an escaped \\\" static quote\";",
        "let s = r#\"a raw \" static unsafe\"#;",
        "fn f(x: &'static str) -> &'static str { x }",
        "let c = 'u'; let d = '\\n';",
        "#[cfg(test)]\nmod tests {\n    static X: u8 = 0;\n    fn f() { unsafe { } }\n}\nfn real() {}",
        "#[cfg(test)]\nmod tests;\nfn real() {}",
        "#[cfg(test)]\n#[allow(dead_code)]\nfn t() { unsafe { } }\nfn real() {}",
        "fn unsafely() { let statics = 1; }",
    ] {
        assert_eq!(
            global_state_in(&code_only(src)),
            Vec::<&str>::new(),
            "a word that is not code is found in {src:?}"
        );
    }
    // What follows a removed test item is still read.
    assert_eq!(
        global_state_in(&code_only(
            "#[cfg(test)]\nmod tests { fn f() {} }\nstatic AFTER: u8 = 0;\n"
        )),
        vec!["static"],
        "the item after a test module is not read"
    );
    assert_eq!(
        code_only("a\n// c\nb \"s\"\n").lines().count(),
        3,
        "line numbers must stay line numbers"
    );
}

/// **A2-075: "choose your icon source per call; nothing is global"** (the Icons guide). An icon is a value
/// (`Icon::Text`, `Icon::Lucide`, `Icon::Svg(path)`), and `icon_element` turns it into an element on each call. A `static`, a
/// `thread_local!`, a `OnceLock` / `OnceCell`, a `LazyLock` / `LazyCell` or `lazy_static!` in the two files that define and draw
/// `Icon`, or an `unsafe` block, is the way a first icon could set what the next one reads. This reads the non-test code of both
/// files and fails on any of them. (`'static` as a lifetime is not the item: the reader tells them apart.)
///
/// **What it would not catch:** a global kept in another file that `icon.rs` calls (`snora-widgets`' `Glyph`, `EmBox` or
/// iced's own caches: iced caches an SVG by its path, which is iced's, and the reason the drawn test below writes one file per
/// picture), and a global spelled with a macro or a crate this list does not name. The drawn test below is what sees
/// behaviour: it fails when whichever icon was built first changes what another draws, by any means.
#[test]
fn nothing_about_icons_is_global() {
    let mut failures = Vec::new();
    for file in ["../snora-core/src/icon.rs", "../snora-widgets/src/icon.rs"] {
        let code = code_only(&source(file));
        assert!(
            code.contains("Icon::Text") || code.contains("Text(String)"),
            "{file}: the reader found no icon code: it has stopped reading the file"
        );
        for word in global_state_in(&code) {
            failures.push(format!(
                "{file} uses `{word}`: an icon's source is a global"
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

/// The files of the six crates' `src` that are not test code, as (path under `crates/`, text), sorted. A file is test code if it is
/// named `tests.rs` or `*_tests.rs`, sits under a `tests/` directory, or is named by a `#[cfg(test)] mod name;` of the same crate.
fn non_test_sources() -> Vec<(String, String)> {
    fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
        let mut entries: Vec<PathBuf> = std::fs::read_dir(dir)
            .unwrap_or_else(|e| panic!("{}: {e}", dir.display()))
            .flatten()
            .map(|e| e.path())
            .collect();
        entries.sort();
        for p in entries {
            if p.is_dir() {
                walk(&p, out);
            } else if p.extension().is_some_and(|x| x == "rs") {
                out.push(p);
            }
        }
    }
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut crate_dirs: Vec<PathBuf> = std::fs::read_dir(&crates)
        .expect("crates/")
        .flatten()
        .map(|e| e.path())
        .filter(|d| d.join("src/lib.rs").is_file())
        .collect();
    crate_dirs.sort();
    let mut out = Vec::new();
    for dir in crate_dirs {
        let mut files = Vec::new();
        walk(&dir.join("src"), &mut files);
        let texts: Vec<(PathBuf, String)> = files
            .into_iter()
            .map(|p| {
                let t = std::fs::read_to_string(&p).expect("a source file");
                (p, t)
            })
            .collect();
        // The module names a `#[cfg(test)] mod name;` declares anywhere in this crate.
        let mut test_modules = BTreeSet::new();
        for (_, t) in &texts {
            let lines: Vec<&str> = t.lines().map(str::trim).collect();
            for w in lines.windows(2) {
                if w[0] == "#[cfg(test)]"
                    && let Some(rest) = w[1]
                        .strip_prefix("mod ")
                        .or_else(|| w[1].strip_prefix("pub mod "))
                    && let Some(name) = rest.strip_suffix(';')
                {
                    test_modules.insert(name.trim().to_owned());
                }
            }
        }
        for (p, t) in texts {
            let rel = p
                .strip_prefix(&crates)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/");
            let stem = p.file_stem().unwrap().to_string_lossy().into_owned();
            let in_tests_dir = rel.contains("/tests/");
            if stem == "tests"
                || stem.ends_with("_tests")
                || in_tests_dir
                || test_modules.contains(&stem)
            {
                continue;
            }
            out.push((rel, t));
        }
    }
    out
}

/// For each file, which of `PathBuf`, `Path` and `from_path` its code uses; a file that uses none is left out.
fn path_words_by_file(
    files: &[(String, String)],
) -> std::collections::BTreeMap<String, Vec<&'static str>> {
    let mut out = std::collections::BTreeMap::new();
    for (rel, text) in files {
        let code = code_only(text);
        let words: Vec<&'static str> = ["PathBuf", "Path", "from_path"]
            .into_iter()
            .filter(|w| has_ident(&code, w))
            .collect();
        if !words.is_empty() {
            out.insert(rel.clone(), words);
        }
    }
    out
}

/// The scan, on literal sources.
#[test]
fn the_path_scan_finds_a_path_word_in_code_in_any_file() {
    let files = vec![
        (
            "a/src/icon.rs".to_owned(),
            "pub enum Icon { Svg(std::path::PathBuf) }".to_owned(),
        ),
        (
            "b/src/other.rs".to_owned(),
            "fn load(p: &std::path::Path) {}\n// PathBuf in a comment\n".to_owned(),
        ),
        (
            "c/src/more.rs".to_owned(),
            "fn h() { svg::Handle::from_path(x) }\n#[cfg(test)]\nmod tests { use std::path::PathBuf; }\n".to_owned(),
        ),
        (
            "d/src/clean.rs".to_owned(),
            "fn f() { let s = \"PathBuf\"; } // Path".to_owned(),
        ),
    ];
    let found = path_words_by_file(&files);
    assert_eq!(found.len(), 3, "{found:?}");
    assert_eq!(found["a/src/icon.rs"], vec!["PathBuf"]);
    assert_eq!(found["b/src/other.rs"], vec!["Path"]);
    assert_eq!(found["c/src/more.rs"], vec!["from_path"]);
}

/// **C3-T-12: "one exception: `Icon::Svg` takes a `PathBuf`; iced reads it at render time"** (`threat-model.md`: "`Icon::Svg` takes a
/// `std::path::PathBuf`"). The sentence says *one* exception: no second public way in takes a path. Read from the non-test code of
/// all six crates: `PathBuf` occurs only in `snora-core/src/icon.rs` (the variant), `from_path` only in `snora-widgets/src/icon.rs`
/// (the two functions that hand it to iced), and `Path` nowhere; and no `pub fn` of those two files names a `path` in its
/// signature. The expected map is written out here: a path anywhere else, or a different word in these files, fails.
///
/// **What it would not catch:** a path taken as a `&str` or an `impl AsRef<OsStr>` (no `Path` word), a file read through
/// `std::fs` by another name, and a public function that takes an `Icon` and so a path by another route.
#[test]
fn an_svg_path_is_read_in_the_two_icon_files_only() {
    let files = non_test_sources();
    assert!(
        files.len() >= 100,
        "read only {} non-test source files; the six crates had 112 when this was written: the reader has stopped reading",
        files.len()
    );
    let found = path_words_by_file(&files);
    let mut want = std::collections::BTreeMap::new();
    want.insert("snora-core/src/icon.rs".to_owned(), vec!["PathBuf"]);
    want.insert("snora-widgets/src/icon.rs".to_owned(), vec!["from_path"]);
    assert_eq!(
        found, want,
        "a path word is used outside the two icon files, or a different one inside them: \
         `Icon::Svg` is the one place a path comes in"
    );
    // No public function of the two files takes a path.
    for file in ["../snora-core/src/icon.rs", "../snora-widgets/src/icon.rs"] {
        let code = code_only(&source(file));
        for (i, _) in code.match_indices("pub fn ") {
            let header = &code[i..i + code[i..].find(['{', ';']).unwrap_or(code.len() - i)];
            assert!(
                !has_ident(header, "path"),
                "{file}: a public function takes a path: {header}"
            );
        }
    }
}

/// **A2-075, behaviour: each kind draws from its own source, whatever order the three were built in.** One row, 40 px slots, in
/// the order Text, Lucide, Svg; the three elements are *built* in each of the six orders and put in the same slots. Each slot's
/// pixels are compared with that icon drawn alone in a lone slot at the start of a row: the same bytes, since a slot is a whole
/// number of pixels wide.
///
/// **Premise, so the probe can see:** the three lone drawings differ from each other, and each has ink. (The Text icon is a
/// `★`, the Lucide icon is `Settings` and needs the Lucide font, which `common::simulator` loads, and the Svg icon is a
/// magenta triangle in its own file; one file per picture, because iced caches an SVG by its path.)
///
/// **What it would not catch:** a global that changes what an icon draws only after more than three icons, or that depends on
/// the *content* of the second Svg; and anything the renderer does with a file it cannot read.
#[test]
fn each_icon_kind_draws_from_its_own_source_whatever_order_it_was_built_in() {
    use iced::widget::{container, row};
    use iced::{Length, Theme};

    const SLOT: f32 = 40.0;
    let svg = {
        let dir = std::env::temp_dir().join(format!("snora-icon-sources-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("one-picture-per-file.svg");
        std::fs::write(&path, ICON_SVG).unwrap();
        path
    };
    let icon_of = |kind: usize| -> Icon {
        match kind {
            0 => Icon::Text("\u{2605}".into()),
            1 => Icon::Lucide(snora::lucide::Settings),
            _ => Icon::Svg(svg.clone()),
        }
    };
    let slot = |el: Element<'static, Msg>| -> Element<'static, Msg> {
        container(el)
            .width(Length::Fixed(SLOT))
            .height(Length::Fixed(SLOT))
            .into()
    };
    let theme = Theme::Dark;
    let crop = |frame: &common::Frame, k: usize| -> Vec<[u8; 4]> {
        frame.pixels_in(Rectangle {
            x: k as f32 * SLOT,
            y: 0.0,
            width: SLOT,
            height: SLOT,
        })
    };
    let ink = |pixels: &[[u8; 4]]| -> usize {
        let background = pixels[0];
        pixels.iter().filter(|p| **p != background).count()
    };

    // The three, each alone in the first slot.
    let alone: Vec<Vec<[u8; 4]>> = (0..3)
        .map(|kind| {
            let el: Element<'static, Msg> = row![slot(icon_element::<Msg>(&icon_of(kind)))].into();
            let mut ui = common::simulator(el);
            let frame = common::frame_pixels(&mut ui, &theme, &format!("icon-alone-{kind}"));
            crop(&frame, 0)
        })
        .collect();
    for (kind, name) in ["Text", "Lucide", "Svg"].iter().enumerate() {
        assert!(
            ink(&alone[kind]) > 20,
            "premise: Icon::{name} drawn alone has ink ({} pixels differ from the slot's background)",
            ink(&alone[kind])
        );
    }
    for (a, b) in [(0, 1), (0, 2), (1, 2)] {
        assert_ne!(
            alone[a], alone[b],
            "premise: icons {a} and {b} drawn alone look the same, so the probe cannot tell them apart"
        );
    }

    // The six orders of building them.
    let mut failures = Vec::new();
    for order in [
        [0, 1, 2],
        [0, 2, 1],
        [1, 0, 2],
        [1, 2, 0],
        [2, 0, 1],
        [2, 1, 0],
    ] {
        let mut built: [Option<Element<'static, Msg>>; 3] = [None, None, None];
        for kind in order {
            built[kind] = Some(slot(icon_element::<Msg>(&icon_of(kind))));
        }
        let [Some(a), Some(b), Some(c)] = built else {
            unreachable!("each kind was built once")
        };
        let mut ui = common::simulator(row![a, b, c]);
        let frame = common::frame_pixels(&mut ui, &theme, &format!("icon-order-{order:?}"));
        for (k, name) in ["Text", "Lucide", "Svg"].iter().enumerate() {
            if crop(&frame, k) != alone[k] {
                failures.push(format!(
                    "built in the order {order:?}: Icon::{name} (slot {k}) does not look as it does drawn alone"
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

// ---- C3-T-14 (coverage tranche 4, P74): the trust warning is said where it is read -----------------------------------------------

/// `text` as one line of words: the comment markers (`///`), emphasis (`*`) and backticks removed, runs of white space one space.
fn flat(text: &str) -> String {
    text.lines()
        .map(|l| {
            l.trim_start()
                .trim_start_matches("///")
                .trim_start_matches("//!")
        })
        .collect::<Vec<_>>()
        .join(" ")
        .replace(['*', '`'], "")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// The doc lines directly above the line that has `Svg(` as a variant: the run of `///` and `#[..]` lines before it.
fn doc_above(src: &str, anchor: &str) -> String {
    let lines: Vec<&str> = src.lines().collect();
    let at = lines
        .iter()
        .position(|l| l.trim_start().starts_with(anchor))
        .unwrap_or_else(|| panic!("`{anchor}` not found"));
    let mut from = at;
    while from > 0 {
        let above = lines[from - 1].trim_start();
        if above.starts_with("///") || above.starts_with("#[") {
            from -= 1;
        } else {
            break;
        }
    }
    lines[from..at]
        .iter()
        .filter(|l| l.trim_start().starts_with("///"))
        .copied()
        .collect::<Vec<_>>()
        .join("\n")
}

/// **C3-T-14: the page says it "at the call site too"** (`threat-model.md`: "The guide says this at the call site too, because a
/// type signature that takes a `PathBuf` does not tell you which of the two situations you are in"). Three texts say that snora
/// does not check the path or the file, each in its own words, and these are the words **written out here, as the book has them**:
///
/// | where | it says |
/// |---|---|
/// | the rustdoc above `Icon::Svg` (the call site) | "snora does not validate the path or the file", and to "validate it before constructing the Icon" |
/// | `docs/src/guides/icons.md` | "snora does not validate the path or the file", and "Validate before you construct the Icon" |
/// | `docs/src/reference/threat-model.md` | "snora validates neither the path nor the file", and "the trust boundary is yours" |
///
/// (The threat model page does not use the words "does not validate", and has no instruction to validate: it tells the reader
/// the boundary is theirs. The test holds each page's own sentence, not one sentence copied to all three.) Read with the
/// markers and emphasis removed and the lines joined, because a sentence wraps.
///
/// **What it would not catch:** a sentence kept and made untrue (the warning said, and the code validating after all: P72's scan
/// and the `an_svg_path_is_passed_through_unvalidated` test hold the code), and the warning moved to another page.
#[test]
fn the_trust_warning_is_said_at_the_call_site_in_the_guide_and_in_the_threat_model() {
    let want: [(&str, String, [&str; 2]); 3] = [
        (
            "the rustdoc above Icon::Svg (snora-core/src/icon.rs)",
            flat(&doc_above(
                &source("../snora-core/src/icon.rs"),
                "#[cfg(feature = \"svg-icons\")]",
            )),
            [
                "snora does not validate the path or the file",
                "validate it before constructing the Icon",
            ],
        ),
        (
            "docs/src/guides/icons.md",
            flat(&source("../../docs/src/guides/icons.md")),
            [
                "snora does not validate the path or the file",
                "Validate before you construct the Icon",
            ],
        ),
        (
            "docs/src/reference/threat-model.md",
            flat(&source("../../docs/src/reference/threat-model.md")),
            [
                "snora validates neither the path nor the file",
                "the trust boundary is yours",
            ],
        ),
    ];
    let mut failures = Vec::new();
    for (place, text, sentences) in &want {
        assert!(text.len() > 40, "{place}: read almost nothing");
        for sentence in sentences {
            if !text.contains(sentence) {
                failures.push(format!("{place} does not say \"{sentence}\""));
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

/// The two helpers of the test above, on literal text.
#[test]
fn the_warning_readers_join_wrapped_lines_and_find_the_docs_above_a_variant() {
    assert_eq!(
        flat("/// **snora does not\n    /// validate** the `path`\n    ///   again"),
        "snora does not validate the path again"
    );
    let src = "    Text(String),\n\n    /// one\n    /// two\n    #[cfg(feature = \"svg-icons\")]\n    Svg(PathBuf),\n";
    assert_eq!(
        doc_above(src, "#[cfg(feature = \"svg-icons\")]"),
        "    /// one\n    /// two"
    );
}

// ---------------------------------------------------------------------------------------------------------------------------
// RFC-155 batch B3: the colors an icon is drawn in (`docs/src/guides/icons.md:84-89`)
// ---------------------------------------------------------------------------------------------------------------------------

mod icon_colors {
    use super::*;
    use iced::Theme;
    use snora::design::Tokens;
    use snora::{Tab, TabAction, TabBar};

    static ON_TAB: fn(TabAction<u8>) -> Msg = Msg::Tab;

    fn px(frame: &[u8], x: u32, y: u32) -> [u8; 3] {
        let i = ((y * 800 + x) * 4) as usize;
        [frame[i], frame[i + 1], frame[i + 2]]
    }

    fn close(a: [u8; 3], b: [u8; 3], tol: i32) -> bool {
        (0..3).all(|i| (a[i] as i32 - b[i] as i32).abs() <= tol)
    }

    /// One file per distinct picture, named by what it is (iced caches an SVG by its path).
    fn square(name: &str, fill: [u8; 3]) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("snora-b3-svg-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join(format!("{name}.svg"));
        std::fs::write(
            &path,
            format!(
                r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="24" height="24"><rect x="0" y="0" width="24" height="24" fill="#{:02x}{:02x}{:02x}"/></svg>"##,
                fill[0], fill[1], fill[2]
            ),
        )
        .unwrap();
        path
    }

    fn count_exactly(frame: &[u8], color: [u8; 3]) -> usize {
        (0..600u32)
            .flat_map(|y| (0..800u32).map(move |x| (x, y)))
            .filter(|&(x, y)| px(frame, x, y) == color)
            .count()
    }

    /// **A2-085, A2-086. "An SVG icon keeps the file's own colors. snora draws it with iced's `svg` widget and no style, so neither the
    /// theme nor the tokens recolor it. A black icon stays black on a dark theme"** (`docs/src/guides/icons.md:84-87`). A 24 x 24 magenta square and a black one,
    /// each drawn through `snora::design::render` in every preset this target runs, in that preset's own theme, and through
    /// `snora::render` on iced's Light and on its Dark theme: the frame with that file has at least 100 more pixels of exactly the file's
    /// color than the frame with the other file (the icon is 16 logical px, 256 pixels at the rig's 1.0 scale; the floor is 100 so that a
    /// different default size still passes). The difference is the control: the two files are two pictures and the page's own pixels
    /// cancel, which matters on `high_contrast_dark`, whose page is black, where a count of black alone would pass a recolored black icon.
    /// **Would not catch** an SVG with several colors (the one rect is one), a gradient, or an icon sized by `icon_element_sized`
    /// (it reaches the same widget).
    #[test]
    fn an_svg_icon_keeps_the_files_colors_on_every_theme_and_both_render_paths() {
        use snora::AppLayout;
        let magenta = [255u8, 0, 255];
        let black = [0u8, 0, 0];
        let pictures = [
            ("magenta", magenta, square("magenta", magenta)),
            ("black", black, square("black", black)),
        ];
        let mut checked = 0;
        let mut all: Vec<Vec<(String, Vec<u8>)>> = Vec::new();
        for (_, _, path) in &pictures {
            let icon = Icon::Svg(path.clone());
            let page = || -> Element<'static, Msg> {
                container(icon_element::<Msg>(&icon)).padding(30).into()
            };
            let mut frames: Vec<(String, Vec<u8>)> = Vec::new();
            for (name, tokens) in common::par::presets() {
                let t: &'static Tokens = Box::leak(Box::new(tokens));
                let mut rig = Rig::new(snora::design::render(AppLayout::new(page()), t));
                frames.push((
                    format!("design::render, {name}"),
                    rig.frame_scaled(&snora::design::theme(t), 1.0),
                ));
            }
            for (theme_name, theme) in [("Light", Theme::Light), ("Dark", Theme::Dark)] {
                let mut rig = Rig::new(snora::render(AppLayout::new(page())));
                frames.push((
                    format!("snora::render, iced {theme_name}"),
                    rig.frame_scaled(&theme, 1.0),
                ));
            }
            all.push(frames);
        }
        // On each page, the file's color is the icon's, by difference: the frame with that file has at least 100 more pixels of
        // exactly its color than the frame with the other file (the page's own pixels cancel: a black page, as high_contrast_dark's,
        // has black in both, so counting black alone would pass a black icon that had been recolored).
        for (i, (what, _)) in all[0].iter().enumerate() {
            for (k, (file, fill, _)) in pictures.iter().enumerate() {
                let (own, other) = (&all[k][i].1, &all[1 - k][i].1);
                let gained = count_exactly(own, *fill) as i64 - count_exactly(other, *fill) as i64;
                assert!(
                    gained >= 100,
                    "the {file} icon on {what}: {gained} more pixels of exactly {fill:?} than the page with the other file, wanted 100: the file's color is not kept"
                );
                checked += 1;
            }
        }
        assert!(checked >= 8, "at least one preset ran: {checked}");
        let _ = std::fs::remove_dir_all(
            std::env::temp_dir().join(format!("snora-b3-svg-{}", std::process::id())),
        );
    }

    /// The pixel in `r` farthest from the rectangle's most common color (the background): the glyph's ink.
    fn ink(frame: &[u8], r: Rectangle) -> [u8; 3] {
        use std::collections::HashMap;
        let mut count: HashMap<[u8; 3], usize> = HashMap::new();
        let (x0, x1) = (
            r.x.floor().max(0.0) as u32,
            (r.x + r.width).ceil().min(799.0) as u32,
        );
        let (y0, y1) = (
            r.y.floor().max(0.0) as u32,
            (r.y + r.height).ceil().min(599.0) as u32,
        );
        for y in y0..=y1 {
            for x in x0..=x1 {
                *count.entry(px(frame, x, y)).or_default() += 1;
            }
        }
        let bg = *count.iter().max_by_key(|(_, n)| **n).unwrap().0;
        let d = |c: [u8; 3]| {
            (0..3)
                .map(|i| (c[i] as i32 - bg[i] as i32).abs())
                .sum::<i32>()
        };
        *count.keys().max_by_key(|c| d(**c)).unwrap()
    }

    /// **A2-087. "A `Text` or `Lucide` icon is different: it is drawn as text, in the color of the text around it"** (`docs/src/guides/icons.md:88-89`).
    /// A tab bar of two tabs, each with a label and an icon (`Icon::Text("M")`, and then `Icon::Lucide(Settings)`), on the engine and on
    /// every preset this target runs, drawn in the preset's own theme (the engine's in iced's Light): the icon's ink color is its tab
    /// label's ink color (within 12 per channel), on the **active** tab and on the **inactive** one, which are two different colors in
    /// every one of these (the premise, read in the same frame). The ink is the pixel of the glyph's box farthest from the box's own
    /// most common color. **Would not catch** an icon next to text it is not a tab label of (a button, a menu item), or two colors
    /// within 12 of each other that differ (the premise reads the two tabs' ink apart by more).
    #[test]
    fn a_text_or_lucide_icon_takes_the_color_of_the_text_beside_it() {
        let glyph = char::from(snora::lucide::Settings).to_string();
        let mut checked = 0;
        for (kind, icon, run) in [
            ("Text", Icon::Text("M".to_owned()), "M".to_owned()),
            ("Lucide", Icon::Lucide(snora::lucide::Settings), glyph),
        ] {
            let bar = || TabBar {
                tabs: vec![
                    Tab {
                        id: 0u8,
                        label: "Wide".to_owned(),
                        icon: Some(icon.clone()),
                    },
                    Tab {
                        id: 1u8,
                        label: "Other".to_owned(),
                        icon: Some(icon.clone()),
                    },
                ],
                active: 0,
            };
            let mut cases: Vec<(String, Element<'static, Msg>, Theme)> = vec![(
                "engine".to_owned(),
                snora::widget::app_tab_bar(bar(), &ON_TAB, snora::LayoutDirection::Ltr),
                Theme::Light,
            )];
            for (name, tokens) in common::par::presets() {
                let t: &'static Tokens = Box::leak(Box::new(tokens));
                cases.push((
                    format!("design {name}"),
                    snora::design::widget::app_tab_bar(
                        t,
                        bar(),
                        &ON_TAB,
                        snora::LayoutDirection::Ltr,
                    ),
                    snora::design::theme(t),
                ));
            }
            for (what, el, theme) in cases {
                let mut rig = Rig::new(el);
                let frame = rig.frame_scaled(&theme, 1.0);
                let runs = rig.text_runs();
                let icons: Vec<Rectangle> = runs
                    .iter()
                    .filter(|(s, _)| *s == run)
                    .map(|(_, r)| *r)
                    .collect();
                assert_eq!(icons.len(), 2, "{kind} on {what}: one icon per tab");
                let label = |s: &str| {
                    runs.iter()
                        .find(|(t, _)| t == s)
                        .unwrap_or_else(|| panic!("{kind} on {what}: no run {s:?}"))
                        .1
                };
                let (active_icon, active_label) =
                    (ink(&frame, icons[0]), ink(&frame, label("Wide")));
                let (idle_icon, idle_label) = (ink(&frame, icons[1]), ink(&frame, label("Other")));
                assert!(
                    close(active_icon, active_label, 12),
                    "{kind} on {what}: the active tab's icon ink {active_icon:?} is not its label's {active_label:?}"
                );
                assert!(
                    close(idle_icon, idle_label, 12),
                    "{kind} on {what}: the inactive tab's icon ink {idle_icon:?} is not its label's {idle_label:?}"
                );
                assert!(
                    !close(active_label, idle_label, 12),
                    "{kind} on {what}: the premise: the two tabs' ink differs ({active_label:?} against {idle_label:?}), so the equality is not a coincidence"
                );
                checked += 1;
            }
        }
        assert!(checked >= 4, "at least one preset ran per kind: {checked}");
    }
}
