//! Coverage tranche 4, P89 and P92 (B1-030, B1-031, B1-055, B2-061, C1-W04, B1-033): **each feature gate sits where the book puts it,
//! and `snora::design` exports exactly what the book's flag table says.**
//!
//! `reference/feature-flags.md`'s table: with neither flag, "Engine only — `AppLayout`, `render`, no prefab widgets, no design
//! tokens"; with `design` alone, "engine + design tokens, … no prefab widgets"; and the `design` row's own sentence: "and, **only when
//! `widgets` is *also* on**, `widget`, `button`, `card`, `notice`, `chip`, `progress` and the five form controls". The matrix compiles
//! each combination and a test in each combination can run (`engine_only.rs`, `design_only.rs`), but **nothing said that an item
//! absent from a combination stayed absent**: removing the `#[cfg(feature = "widgets")]` above `pub mod widget` makes a build with
//! the feature off fail to compile its own `snora-widgets` path, which is one way to notice, and a gate dropped from an item that
//! happens to compile without the feature (`pub mod card` over a re-export that exists either way) is no way at all.
//!
//! # What it reads
//!
//! - **The gates, from the source** (`src/lib.rs` and `src/design.rs`, read by the item scanner in `source_scan/mod.rs`): every
//!   `pub use snora_widgets::..` and `pub mod widget` of `lib.rs` is directly under `#[cfg(feature = "widgets")]`, `pub mod design` under
//!   `"design"`, `snora::lucide` under both `widgets` and `lucide-icons`, and `render` and `responsive_render` under neither; in
//!   `design.rs`, `widget`, `button`, `card`, `notice`, `chip`, `progress` and the form controls are gated on `widgets`, and `contrast`,
//!   `surfaces`, `style`, `render`, `responsive_render`, `control`, `theme` and the token types are **not**.
//! - **That the rule can see a break:** the same function, on literal sources, fails for each edit it names.
//! - **P92, the exact set** of public items of `snora::design`, from `design.rs`, equals the set written out below, and every name the
//!   flag table's `design` row backticks is in it (and the row's "five form controls" are five).
//!
//! The absence itself (a build without the feature fails to resolve the path) is `src/feature_doctests.rs`: `compile_fail` doc-tests,
//! run by `cargo test --doc` in the matrix rows that have the combination.
//!
//! # What it would not catch
//!
//! A gate that is right in form and wrong in meaning (`#[cfg(feature = "design")]` where `widgets` was meant is caught only where this
//! file names the item); a re-export reached through a path this scanner does not read (an item inside an inline `pub mod { .. }`
//! block, such as the contents of `design::style`, is read as that module's name and not item by item: the eight style modules are
//! `design_only.rs`'s names). And the `design` row says "the token types (`Tokens`, `Palette`, `Typography` and the rest)": the rest
//! are written out in [`TOKEN_TYPES`], so a token type added to `snora-design` and re-exported is added here on purpose.

mod source_scan;
use source_scan::{Item, item_named, items, read};

/// What `snora::design` re-exports from `snora-design`, by name: the row's "the token types (`Tokens`, `Palette`, `Typography` and the
/// rest)". Written out, not read from the source: a type added to the facade is a decision.
const TOKEN_TYPES: [&str; 22] = [
    "Appearance",
    "Color",
    "ContrastLevel",
    "Density",
    "Elevation",
    "FocusTokens",
    "Palette",
    "PaletteFailure",
    "PaletteProblem",
    "PaletteReport",
    "Radius",
    "RoleUsage",
    "Scheme",
    "Spacing",
    "TargetTokens",
    "TextContrast",
    "TextRole",
    "TextScale",
    "ThresholdClass",
    "Tokens",
    "Tone",
    "Typography",
];

/// The items `snora::design` has **only with `widgets`**: the row's list (the six names, then `text_input`, from 0.74), with its "five form controls" named.
const WIDGETS_ONLY: [&str; 12] = [
    "widget",
    "button",
    "card",
    "notice",
    "chip",
    "progress",
    "text_input",
    "checkbox",
    "radio_group",
    "select",
    "slider",
    "toggler",
];

/// The items `snora::design` has with `design` alone, other than the token types: the row's "`contrast`, `style`, `theme`, `control`,
/// `render`, `responsive_render`", and `surfaces`, which the row does not name (see [`SURFACES`]).
const DESIGN_ALONE: [&str; 7] = [
    "contrast",
    "surfaces",
    "style",
    "theme",
    "control",
    "render",
    "responsive_render",
];

/// `surfaces` is the one item of `snora::design` that the flag table's row does not name. It is named on `stability.md` (the frozen
/// surface), and the exception is checked live: the day the row names it, this entry fails and is removed.
const SURFACES: &str = "surfaces";

// ---- the rule, as a pure function from the two sources to problems -------------------------------------------------------

fn surface_problems(lib_rs: &str, design_rs: &str) -> Vec<String> {
    let mut p = Vec::new();
    let lib = items(lib_rs);
    let design = items(design_rs);

    for it in &lib {
        if it.head.contains("snora_widgets") && !it.gated_on("widgets") {
            p.push(format!("src/lib.rs:{}: `{}` re-exports snora-widgets with no `#[cfg(feature = \"widgets\")]` above it", it.line, it.head));
        }
    }
    let lib_gate = |name: &str, feature: &str, p: &mut Vec<String>| {
        match item_named(&lib, name) {
        None => p.push(format!("src/lib.rs: no top-level item exports `{name}`")),
        Some(it) if !it.gated_on(feature) => {
            p.push(format!("src/lib.rs:{}: `{name}` must be under `#[cfg(feature = \"{feature}\")]`, and is under {:?}", it.line, it.cfgs))
        }
        Some(_) => {}
    }
    };
    lib_gate("widget", "widgets", &mut p);
    lib_gate("direction", "widgets", &mut p);
    lib_gate("style", "widgets", &mut p);
    lib_gate("lucide", "widgets", &mut p);
    lib_gate("lucide", "lucide-icons", &mut p);
    lib_gate("design", "design", &mut p);
    for name in ["render", "responsive_render"] {
        match item_named(&lib, name) {
            None => p.push(format!("src/lib.rs: no top-level item exports `{name}`")),
            Some(it) if it.gated_on("widgets") || it.gated_on("design") => {
                p.push(format!("src/lib.rs:{}: `{name}` is the engine's and must be under no `widgets` or `design` gate: {:?}", it.line, it.cfgs))
            }
            Some(_) => {}
        }
    }

    for name in WIDGETS_ONLY {
        match item_named(&design, name) {
            None => p.push(format!("src/design.rs: no top-level item exports `{name}`")),
            Some(it) if !it.gated_on("widgets") => {
                p.push(format!("src/design.rs:{}: `{name}` must be under `#[cfg(feature = \"widgets\")]` (the flag table: only when `widgets` is also on)", it.line))
            }
            Some(_) => {}
        }
    }
    for name in DESIGN_ALONE
        .iter()
        .chain(&["Tokens", "Palette", "Typography"])
    {
        match item_named(&design, name) {
            None => p.push(format!("src/design.rs: no top-level item exports `{name}`")),
            Some(it) if it.gated_on("widgets") => p.push(format!(
                "src/design.rs:{}: `{name}` is gated on `widgets`, and `design` alone must have it (the flag table's `design` row)",
                it.line
            )),
            Some(_) => {}
        }
    }
    p
}

fn assert_none(problems: Vec<String>) {
    assert!(problems.is_empty(), "\n  {}\n", problems.join("\n  "));
}

fn lib_rs() -> String {
    read("crates/snora/src/lib.rs")
}
fn design_rs() -> String {
    read("crates/snora/src/design.rs")
}

/// **P89 (B1-030, B1-031, B1-055, B2-061, C1-W04): every gate is where `feature-flags.md` puts it.** See the module's list.
///
/// **What it would not catch:** the section above; and a gate that is present and wrong only for a name this file does not list (a
/// new `pub use snora_widgets::..` is held, by its path; a new `pub mod` on `design.rs` is held by [`the_design_surface_is_the_flag_tables`]).
#[test]
fn every_feature_gate_is_where_the_flag_table_puts_it() {
    assert_none(surface_problems(&lib_rs(), &design_rs()));
}

/// **P92 (B1-033): the exact set of items `snora::design` has is the flag table's row, and the one exception is written down.**
/// The row: "the token types (…), `contrast`, `style`, `theme`, `control`, `render`, `responsive_render`, and, only when `widgets` is
/// *also* on, `widget`, `button`, `card`, `notice`, `chip`, `progress` and the five form controls". A `pub mod banner` added to
/// `design.rs` is a public item the page does not name, and every build still passes.
///
/// **What it would not catch:** that an item the row names does what the page says; and the *contents* of an inline module (the
/// style bridge's modules).
#[test]
fn the_design_surface_is_the_flag_tables() {
    let src = design_rs();
    let mut have: Vec<String> = items(&src)
        .into_iter()
        .flat_map(|it: Item| it.names)
        .collect();
    have.sort();
    let mut want: Vec<String> = TOKEN_TYPES
        .iter()
        .chain(&DESIGN_ALONE)
        .chain(&WIDGETS_ONLY)
        .map(|s| (*s).to_owned())
        .collect();
    want.sort();
    let extra: Vec<&String> = have.iter().filter(|n| !want.contains(n)).collect();
    let missing: Vec<&String> = want.iter().filter(|n| !have.contains(n)).collect();
    assert!(
        extra.is_empty() && missing.is_empty(),
        "the public items of `snora::design` (src/design.rs) and the set this test and the flag table's `design` row name differ.\n  \
         in the source and not named here: {extra:?}\n  named here and not in the source: {missing:?}\n  \
         A new item is a decision: add it to the row of `docs/src/reference/feature-flags.md` and to this list in one commit."
    );

    // The book's row: every non-type name here is backticked in it, and every backticked name in it is an item.
    let page = read("docs/src/reference/feature-flags.md");
    let row = page
        .lines()
        .find(|l| l.starts_with("| `design` |"))
        .expect("the `design` row of the Flags table");
    let activates = row
        .split('|')
        .nth(3)
        .expect("the row's third cell, \"Activates\"");
    let named: Vec<&str> = activates.split('`').skip(1).step_by(2).collect();
    for name in DESIGN_ALONE
        .iter()
        .filter(|n| **n != SURFACES)
        .chain(&WIDGETS_ONLY[..7])
        .chain(&["Tokens", "Palette", "Typography"])
    {
        assert!(
            named.contains(name),
            "the `design` row of feature-flags.md no longer names `{name}`: update the row, or this list"
        );
    }
    assert!(
        row.contains("the five form controls"),
        "the row must still say \"the five form controls\""
    );
    assert_eq!(
        WIDGETS_ONLY[7..].len(),
        5,
        "the row says five form controls: this list must name five"
    );
    for token in &named {
        let page_only = ["snora-design", "snora-style", "snora::design::*", "widgets"];
        assert!(
            page_only.contains(token) || have.iter().any(|h| h == token),
            "the `design` row of feature-flags.md names `{token}`, which `snora::design` does not export"
        );
    }
    assert!(
        !named.contains(&SURFACES),
        "the row now names `{SURFACES}`: remove the exception (SURFACES) from this test"
    );
    let stability = read("docs/src/design/stability.md");
    assert!(
        stability.contains(SURFACES),
        "`{SURFACES}` is the one export the flag table's row does not name; `stability.md` must"
    );
}

/// The premise: both sources are found and are the files this guard means (a reader that found nothing would pass every rule).
#[test]
fn the_sources_are_read_and_have_the_items_the_rules_need() {
    let (lib, design) = (items(&lib_rs()), items(&design_rs()));
    assert!(
        lib.len() >= 12,
        "src/lib.rs: only {} top-level items read",
        lib.len()
    );
    assert!(
        design.len() >= 15,
        "src/design.rs: only {} top-level items read",
        design.len()
    );
    assert!(
        lib.iter().any(|i| i.gated_on("widgets")),
        "no item of lib.rs is read as gated on `widgets`: the cfg reader found nothing"
    );
    assert!(
        design.iter().any(|i| i.gated_on("widgets")),
        "no item of design.rs is read as gated on `widgets`"
    );
}

// ---- the scanner and the rule, shown to see what they are for, on literal sources --------------------------------------

const GOOD_LIB: &str = r#"
pub use control::{Control, control};
pub use render::render;
pub use responsive::responsive_render;

/// Direction-aware row helpers.
#[cfg(feature = "widgets")]
pub use snora_widgets::direction;

#[cfg(feature = "widgets")]
pub use snora_widgets::style;

/// The prefab builders.
#[cfg(feature = "widgets")]
pub mod widget;

#[cfg(feature = "widgets")]
pub use snora_widgets::{
    Checkbox, RadioGroup, // a comment inside
    checkbox, radio_group,
};

#[cfg(all(feature = "widgets", feature = "lucide-icons"))]
pub use snora_widgets::lucide;

#[cfg(feature = "design")]
pub mod design;
"#;

const GOOD_DESIGN: &str = r#"
pub use snora_design::{Palette, Tokens, Typography};
pub mod contrast {
    pub use snora_design::contrast::contrast_ratio;
}
pub mod surfaces {
    pub use snora_design::surfaces::DIM_ALPHA;
}
pub mod style {
    pub use snora_style::button;
}
pub fn control() {}
pub use snora_style::theme::theme;
pub mod render;
pub use render::{render, responsive_render};

#[cfg(feature = "widgets")]
pub mod widget {
    pub use snora_widgets::SideBarLabels;
}
#[cfg(feature = "widgets")]
pub mod button {}
#[cfg(feature = "widgets")]
pub mod card {}
#[cfg(feature = "widgets")]
pub mod notice {}
#[cfg(feature = "widgets")]
pub mod chip {}
#[cfg(feature = "widgets")]
pub mod progress {}
#[cfg(feature = "widgets")]
pub use snora_widgets::design::form::{checkbox, radio_group, select, slider, text_input, toggler};
"#;

/// The scanner: column-0 items only, cfgs through doc and comment lines, multi-line `pub use`, a comment inside it, `as`, `pub fn`.
#[test]
fn the_scanner_reads_items_names_and_the_cfgs_above_them() {
    let found = items(GOOD_LIB);
    let widget = item_named(&found, "widget").unwrap();
    assert_eq!(
        widget.cfgs,
        ["feature=\"widgets\""],
        "a doc line between the attribute and the item is read through"
    );
    let checkbox = item_named(&found, "checkbox").unwrap();
    assert_eq!(
        checkbox.names,
        ["Checkbox", "RadioGroup", "checkbox", "radio_group"],
        "a multi-line `pub use` with a comment inside it"
    );
    assert!(checkbox.gated_on("widgets") && !checkbox.gated_on("design"));
    let lucide = item_named(&found, "lucide").unwrap();
    assert!(
        lucide.gated_on("widgets") && lucide.gated_on("lucide-icons"),
        "`all(..)` names both features: {:?}",
        lucide.cfgs
    );
    assert!(
        item_named(&found, "render").unwrap().cfgs.is_empty(),
        "an item with no attribute above it has no cfg"
    );
    assert!(item_named(&found, "design").unwrap().gated_on("design"));

    let design = items(GOOD_DESIGN);
    assert!(
        item_named(&design, "SideBarLabels").is_none(),
        "an indented item inside a module is not a top-level item"
    );
    assert_eq!(
        item_named(&design, "control").unwrap().names,
        ["control"],
        "a `pub fn`"
    );
    let renamed = items("pub use a::b as c;\n#[cfg(test)]\nmod tests;\n");
    assert_eq!(renamed[0].names, ["c"], "an `as` rename gives the new name");
    assert_eq!(renamed.len(), 1, "a private `mod` is no item");
}

/// P89's rule on the literal sources as written passes, and fails for each edit it names.
#[test]
fn the_gate_rule_passes_good_sources_and_fails_each_edit() {
    assert_none(surface_problems(GOOD_LIB, GOOD_DESIGN));
    let w = "#[cfg(feature = \"widgets\")]\n";
    let cases: [(&str, String, String, &str); 7] = [
        (
            "the gate above `pub mod widget` removed",
            GOOD_LIB.replace(&format!("{w}pub mod widget;"), "pub mod widget;"),
            GOOD_DESIGN.into(),
            "`widget` must be under",
        ),
        (
            "the gate above `snora_widgets::style` removed",
            GOOD_LIB.replace(
                &format!("{w}pub use snora_widgets::style;"),
                "pub use snora_widgets::style;",
            ),
            GOOD_DESIGN.into(),
            "re-exports snora-widgets with no",
        ),
        (
            "`pub mod design` ungated",
            GOOD_LIB.replace(
                "#[cfg(feature = \"design\")]\npub mod design;",
                "pub mod design;",
            ),
            GOOD_DESIGN.into(),
            "`design` must be under",
        ),
        (
            "`lucide` gated on widgets alone",
            GOOD_LIB.replace(
                "all(feature = \"widgets\", feature = \"lucide-icons\")",
                "feature = \"widgets\"",
            ),
            GOOD_DESIGN.into(),
            "`lucide` must be under `#[cfg(feature = \"lucide-icons\")]`",
        ),
        (
            "`responsive_render` gated on design",
            GOOD_LIB.replace(
                "pub use responsive::responsive_render;",
                "#[cfg(feature = \"design\")]\npub use responsive::responsive_render;",
            ),
            GOOD_DESIGN.into(),
            "is the engine's",
        ),
        (
            "`card` ungated in design.rs",
            GOOD_LIB.into(),
            GOOD_DESIGN.replace(&format!("{w}pub mod card {{}}"), "pub mod card {}"),
            "`card` must be under",
        ),
        (
            "`render` gated on widgets in design.rs",
            GOOD_LIB.into(),
            GOOD_DESIGN.replace("pub mod render;", &format!("{w}pub mod render;")),
            "`render` is gated on `widgets`",
        ),
    ];
    for (what, lib, design, expect) in cases {
        let found = surface_problems(&lib, &design);
        assert!(
            found.iter().any(|f| f.contains(expect)),
            "{what}: expected a problem naming {expect:?}, got {found:?}"
        );
    }
}
