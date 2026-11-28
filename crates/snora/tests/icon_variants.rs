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
