//! Coverage tranche 4, P87 and P88 (B1-004, B1-022, B1-023, B1-020): **the Flags table and the feature graph of
//! `reference/feature-flags.md` say what the manifests and the sources do.**
//!
//! The page's **Flags** table lists six flags with a default mark each, and what each activates; its prose says which prefab widgets
//! style themselves with `snora-style` ("its own prefab widgets (`button`, `card`, `notice`, `chip`, `progress`) style themselves with
//! it internally"). `scripts/check-book-defaults.py` reads the page's `default = [..]` spellings, and the matrix compiles each flag
//! combination; **neither reads the table's Default column** (a ✅ turned ❌ passes), **nor compares the list "only when `widgets` is
//! *also* on" with the items `design.rs` actually gates**, which is how a card could stop needing `widgets` (or the page keep a name
//! the source dropped) with every build green.
//!
//! # What it reads
//!
//! - **P87, the table against `crates/snora/Cargo.toml`** (read by `source_scan`): the flags are exactly the features other than
//!   `default`; each ✅ is in `default` and each ❌ is not; `widgets` activates `dep:snora-widgets` and its row names the crate;
//!   `lucide-icons` and `svg-icons` are "Independent of `design`" on the page, and in the manifest neither names `design`, its crates
//!   or each other's, nor does `design` name an icon feature.
//! - **P87, the list against `design.rs`:** the names the row gives for "only when `widgets` is *also* on" (six names and "the five form
//!   controls") are **exactly** the items `design.rs` puts under `#[cfg(feature = "widgets")]`, in both directions.
//! - **P88, the prefab widgets and the style bridge:** each of the page's five widgets (`button`, `card`, `notice`, `chip`,
//!   `progress`) has a source file in `snora-widgets/src/design/` that imports `snora_style`; the modules `snora-widgets/src/design.rs`
//!   declares are the page's five **plus `form` and `widget`**, which the page does not list, and the reason each is not is written
//!   below and checked to be true.
//! - **The rules, on literal sources:** each rule is a pure function and is shown to fail on the edit it names.
//!
//! # What it would not catch
//!
//! That a table cell says anything true beyond the feature it names (what "Activates" means is the page's prose); and a style import
//! that is present and unused (clippy's). The page's *Four expressible configurations* table is held by the matrix and
//! `engine_only.rs` / `design_only.rs`.

mod source_scan;
use source_scan::{entries, feature, item_named, items, read};

/// The five form controls the page's "only when `widgets` is also on" list counts: written out, not read from the source.
const FORM_CONTROLS: [&str; 5] = ["checkbox", "radio_group", "select", "slider", "toggler"];

/// The prefab widgets of the page's list, which style themselves with `snora-style` (P88).
const BOOK_WIDGETS: [&str; 5] = ["button", "card", "notice", "chip", "progress"];

/// The two modules of `snora-widgets/src/design.rs` the page's sentence does not list, with why they are not (P88: "agree, or the
/// omission is explicit"). Each reason is checked: the file named holds the `snora_style::` path the reason says it does.
const OMITTED: [(&str, &str, &str); 2] = [
    (
        "form",
        "crates/snora-widgets/src/form.rs",
        "the five form controls are built in `snora-widgets/src/form.rs`, which reaches `snora_style::form::row` and `snora_style::color` by full path, so `design/form.rs` has no style import of its own",
    ),
    (
        "widget",
        "crates/snora-widgets/src/design/widget.rs",
        "the chrome (header, side bar, tab bar, footer, breadcrumb) calls `snora_style::{container, tab, text}` by full path, so `design/widget.rs` has no style import",
    ),
];

// ---- P87: the Flags table against the manifest ---------------------------------------------------------------------------

/// One row of the Flags table: the flag, whether it is marked on by default, and the Activates cell.
struct Flag {
    name: String,
    on: bool,
    activates: String,
}

/// The rows of the table under `## Flags`, in order.
fn flags(page: &str) -> Vec<Flag> {
    let mut out = Vec::new();
    let mut in_table = false;
    for line in page.lines() {
        if line.starts_with("## ") {
            in_table = line.trim() == "## Flags";
            continue;
        }
        if !in_table || !line.starts_with("| `") {
            continue;
        }
        let cells: Vec<&str> = line.split('|').map(str::trim).collect();
        // `| a | b | c |` splits to ["", a, b, c, ""]
        let name = cells[1].trim_matches('`').to_owned();
        out.push(Flag {
            name,
            on: cells[2].contains('✅'),
            activates: cells[3].to_owned(),
        });
    }
    out
}

fn table_problems(page: &str, snora_manifest: &str) -> Vec<String> {
    let mut p = Vec::new();
    let table = flags(page);
    let real: Vec<String> = entries(snora_manifest, "features")
        .into_iter()
        .map(|(k, _)| k)
        .filter(|k| k != "default")
        .collect();
    for f in &real {
        if !table.iter().any(|t| &t.name == f) {
            p.push(format!("`{f}` is a feature of `crates/snora/Cargo.toml` and is not a row of the Flags table"));
        }
    }
    let default = feature(snora_manifest, "default").unwrap_or_default();
    for t in &table {
        if !real.contains(&t.name) {
            p.push(format!(
                "the Flags table lists `{}`, which `crates/snora/Cargo.toml` has no feature of",
                t.name
            ));
            continue;
        }
        let in_default = default.contains(&t.name);
        if t.on != in_default {
            p.push(format!(
                "the Flags table marks `{}` {}, and `default` {} it ({default:?})",
                t.name,
                if t.on {
                    "✅ (on by default)"
                } else {
                    "❌ (off by default)"
                },
                if in_default {
                    "contains"
                } else {
                    "does not contain"
                }
            ));
        }
    }
    match table.iter().find(|t| t.name == "widgets") {
        Some(w) if w.activates.contains("`snora-widgets`") => {}
        _ => p.push("the `widgets` row must say it activates the `snora-widgets` crate".to_owned()),
    }
    if !feature(snora_manifest, "widgets")
        .unwrap_or_default()
        .contains(&"dep:snora-widgets".to_owned())
    {
        p.push("`widgets` must activate `dep:snora-widgets`".to_owned());
    }
    for icon in ["lucide-icons", "svg-icons"] {
        match table.iter().find(|t| t.name == icon) {
            Some(r) if r.activates.contains("Independent of `design`") => {}
            _ => p.push(format!(
                "the `{icon}` row must say \"Independent of `design`\""
            )),
        }
        for s in feature(snora_manifest, icon).unwrap_or_default() {
            if s.contains("design") || s.contains("snora-style") {
                p.push(format!("the manifest's `{icon}` names `{s}`: an icon feature must not name `design` or its crates (the page: independent)"));
            }
        }
    }
    for s in feature(snora_manifest, "design").unwrap_or_default() {
        if s.contains("lucide") || s.contains("svg") {
            p.push(format!("the manifest's `design` names `{s}`: `design` must not name an icon feature (the page: independent)"));
        }
    }
    p
}

// ---- P87: the list against design.rs --------------------------------------------------------------------------------------

/// The names of `design.rs` under `#[cfg(feature = "widgets")]`, and the page's "only when `widgets` is also on" list; problems if
/// they differ in either direction.
fn only_with_widgets_problems(page: &str, design_rs: &str) -> Vec<String> {
    let mut p = Vec::new();
    let row = page
        .lines()
        .find(|l| l.starts_with("| `design` |"))
        .unwrap_or("");
    let activates = row.split('|').nth(3).unwrap_or("");
    let Some((_, tail)) = activates.split_once("only when `widgets` is *also* on") else {
        return vec!["the `design` row of the Flags table lost its \"only when `widgets` is *also* on\" list".to_owned()];
    };
    let listed: Vec<&str> = tail.split('`').skip(1).step_by(2).collect();
    let five = tail.contains("the five form controls");
    let mut gated: Vec<String> = items(design_rs)
        .into_iter()
        .filter(|i| i.gated_on("widgets"))
        .flat_map(|i| i.names)
        .collect();
    gated.sort();
    for name in &gated {
        let ok =
            listed.contains(&name.as_str()) || (five && FORM_CONTROLS.contains(&name.as_str()));
        if !ok {
            p.push(format!(
                "`{name}` is under `#[cfg(feature = \"widgets\")]` in design.rs and the Flags table's \"only when `widgets` is also on\" list does not name it"
            ));
        }
    }
    for name in &listed {
        if !gated.iter().any(|g| g == name) {
            p.push(format!("the page lists `{name}` as available only with `widgets`, and design.rs has no such item under that gate"));
        }
    }
    if !five {
        p.push("the list lost \"the five form controls\"".to_owned());
    }
    for control in FORM_CONTROLS {
        if !gated.iter().any(|g| g == control) {
            p.push(format!("the form control `{control}` is not under `#[cfg(feature = \"widgets\")]` in design.rs"));
        }
    }
    p
}

// ---- P88: the prefab widgets and the style bridge ------------------------------------------------------------------------

/// Whether `src` imports `snora_style` (a `use` line naming it; `//` comments dropped).
fn imports_style(src: &str) -> bool {
    src.lines()
        .map(|l| l.find("//").map_or(l, |i| &l[..i]).trim())
        .any(|l| (l.starts_with("use ") || l.starts_with("pub use ")) && l.contains("snora_style"))
}

/// The names the page's sentence "its own prefab widgets (`a`, `b`, ..) style themselves with it internally" lists.
fn book_widgets(page: &str) -> Vec<String> {
    let flat = page.split_whitespace().collect::<Vec<_>>().join(" ");
    let at = flat
        .find("prefab widgets (")
        .expect("the sentence \"its own prefab widgets (..)\" in feature-flags.md");
    let inside = &flat[at + "prefab widgets (".len()..];
    let inside = &inside[..inside.find(')').expect("its closing parenthesis")];
    inside
        .split('`')
        .skip(1)
        .step_by(2)
        .map(str::to_owned)
        .collect()
}

/// `modules`: the `pub mod` names of `snora-widgets/src/design.rs`; `sources`: (module, its source text) for each.
fn style_import_problems(
    book: &[String],
    modules: &[String],
    sources: &[(String, String)],
) -> Vec<String> {
    let mut p = Vec::new();
    for m in book {
        match sources.iter().find(|(n, _)| n == m) {
            Some((_, src)) if imports_style(src) => {}
            Some(_) => p.push(format!("snora-widgets/src/design/{m}.rs does not import `snora_style`, and the page says `{m}` styles itself with it")),
            None => p.push(format!("the page lists `{m}` and snora-widgets/src/design.rs has no such module")),
        }
    }
    for m in modules {
        if !book.contains(m) && !OMITTED.iter().any(|(o, _, _)| o == m) {
            p.push(format!("snora-widgets/src/design.rs declares `pub mod {m}`, which the page's list does not name and OMITTED does not explain"));
        }
    }
    for (o, _, _) in OMITTED {
        if book.iter().any(|b| b == o) {
            p.push(format!("the page now lists `{o}` among the widgets that style themselves with snora-style: remove it from OMITTED"));
        }
        if !modules.iter().any(|m| m == o) {
            p.push(format!("OMITTED names `{o}`, which snora-widgets/src/design.rs no longer declares: remove it"));
        }
    }
    p
}

fn assert_none(problems: Vec<String>) {
    assert!(problems.is_empty(), "\n  {}\n", problems.join("\n  "));
}

fn page() -> String {
    read("docs/src/reference/feature-flags.md")
}

/// **P87 (B1-022, B1-023): the Flags table's flags, defaults and independence are the manifest's.**
/// The page: "| `widgets` | ✅ |", "| `design` | ❌ |", "Independent of `design`".
///
/// **What it would not catch:** a cell whose words are wrong and whose mark is right; and a feature added to the manifest *with* a
/// matching row that nobody checked (the table and the manifest then agree).
#[test]
fn the_flags_table_is_the_manifests() {
    assert_none(table_problems(&page(), &read("crates/snora/Cargo.toml")));
}

/// **P87 (B1-004): the list "only when `widgets` is also on" is what `design.rs` gates.** `cards.md` names no feature, and the table
/// does: this is where a card that stopped needing `widgets` (or the table keeping a name the source dropped) is seen.
///
/// **What it would not catch:** that an item the list names does what its own page says.
#[test]
fn the_only_with_widgets_list_is_what_design_rs_gates() {
    assert_none(only_with_widgets_problems(
        &page(),
        &read("crates/snora/src/design.rs"),
    ));
}

/// **P88 (B1-020): the five prefab widgets import the style bridge, and the two modules the page does not list are named and explained.**
/// The page: "its own prefab widgets (`button`, `card`, `notice`, `chip`, `progress`) style themselves with it internally — not to
/// re-export it". `snora-widgets/src/design.rs` declares **seven** modules; the page lists five, and this holds that the other two
/// are a stated omission with a reason that is true today.
///
/// **What it would not catch:** a widget that imports `snora_style` and draws a color of its own anyway (the drawn tests do).
#[test]
fn the_five_prefab_widgets_import_snora_style_and_the_other_two_modules_say_why_not() {
    let book = book_widgets(&page());
    assert_eq!(
        book, BOOK_WIDGETS,
        "the page's list, read from its sentence, is not the one this test names"
    );
    let design = read("crates/snora-widgets/src/design.rs");
    let modules: Vec<String> = items(&design)
        .into_iter()
        .filter(|i| i.head.starts_with("pub mod "))
        .flat_map(|i| i.names)
        .collect();
    let sources: Vec<(String, String)> = modules
        .iter()
        .map(|m| {
            (
                m.clone(),
                read(&format!("crates/snora-widgets/src/design/{m}.rs")),
            )
        })
        .collect();
    assert_none(style_import_problems(&book, &modules, &sources));
    assert_eq!(
        modules.len(),
        7,
        "snora-widgets/src/design.rs declares seven modules (the page's five, `form` and `widget`): {modules:?}"
    );
    for (module, file, reason) in OMITTED {
        assert!(
            read(file).contains("snora_style::"),
            "{module}: the reason given for its omission is \"{reason}\", and {file} no longer has a `snora_style::` path"
        );
    }
}

/// The premise: the page, the manifest and the sources are read, and have what the rules look for.
#[test]
fn the_page_and_the_sources_are_read_and_have_what_the_rules_look_for() {
    let table = flags(&page());
    assert_eq!(
        table.len(),
        6,
        "the Flags table has six rows (`system-appearance` joined in RFC-144 step 3): {:?}",
        table.iter().map(|f| &f.name).collect::<Vec<_>>()
    );
    assert!(
        table.iter().any(|f| f.on) && table.iter().any(|f| !f.on),
        "the table's marks were not read"
    );
    assert!(
        items(&read("crates/snora/src/design.rs"))
            .iter()
            .any(|i| i.gated_on("widgets"))
    );
}

// ---- the rules, shown to see what they are for, on literal sources -----------------------------------------------------

const GOOD_PAGE: &str = "\
## Flags

| Flag | Default | Activates |
|---|---|---|
| `widgets` | ✅ | `snora-widgets` crate; `snora::widget::*` re-exports |
| `iced-default` | ✅ | iced's own default features |
| `design` | ❌ | `snora-design`; and, only when `widgets` is *also* on, `widget`, `button`, `card`, `notice`, `chip`, `progress`, `text_input` and the five form controls |
| `lucide-icons` | ❌ | `Icon::Lucide`. Independent of `design`. |
| `svg-icons` | ❌ | `Icon::Svg`. Independent of `design`. |

## Four expressible configurations

| `widgets` | `design` | What you get |
| `x` | ✅ | not a flag row |

its own
prefab widgets (`button`, `card`, `notice`,
`chip`, `progress`) style themselves with it internally.
";

const GOOD_MANIFEST: &str = r#"
[features]
default = ["widgets", "iced-default"]
iced-default = ["iced/default"]
widgets = ["dep:snora-widgets"]
design = ["dep:snora-design", "dep:snora-style", "snora-widgets?/design"]
lucide-icons = ["snora-core/lucide-icons", "snora-widgets?/lucide-icons"]
svg-icons = ["snora-core/svg-icons", "iced/svg"]
"#;

const GOOD_DESIGN: &str = r#"
pub use snora_design::Tokens;
#[cfg(feature = "widgets")]
pub mod widget {}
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

#[test]
fn the_table_rule_passes_a_good_page_and_fails_each_edit() {
    assert_none(table_problems(GOOD_PAGE, GOOD_MANIFEST));
    let cases: [(&str, String, String, &str); 6] = [
        (
            "a tick turned into a cross",
            GOOD_PAGE.replace("| `widgets` | ✅", "| `widgets` | ❌"),
            GOOD_MANIFEST.into(),
            "marks `widgets` ❌",
        ),
        (
            "a cross turned into a tick",
            GOOD_PAGE.replace("| `design` | ❌", "| `design` | ✅"),
            GOOD_MANIFEST.into(),
            "marks `design` ✅",
        ),
        (
            "a feature with no row",
            GOOD_PAGE.into(),
            GOOD_MANIFEST.replace("[features]", "[features]\nextra = []"),
            "`extra` is a feature",
        ),
        (
            "a row with no feature",
            GOOD_PAGE.replace("| `svg-icons` |", "| `phantom` |"),
            GOOD_MANIFEST.into(),
            "`phantom`, which",
        ),
        (
            "an icon feature naming design",
            GOOD_PAGE.into(),
            GOOD_MANIFEST.replace("\"iced/svg\"]", "\"iced/svg\", \"snora-widgets?/design\"]"),
            "an icon feature must not name `design`",
        ),
        (
            "widgets no longer activating its crate",
            GOOD_PAGE.into(),
            GOOD_MANIFEST.replace("widgets = [\"dep:snora-widgets\"]", "widgets = []"),
            "`widgets` must activate",
        ),
    ];
    for (what, page, manifest, expect) in cases {
        let found = table_problems(&page, &manifest);
        assert!(
            found.iter().any(|f| f.contains(expect)),
            "{what}: expected a problem naming {expect:?}, got {found:?}"
        );
    }
}

#[test]
fn the_list_rule_passes_a_good_pair_and_fails_each_edit_in_both_directions() {
    assert_none(only_with_widgets_problems(GOOD_PAGE, GOOD_DESIGN));
    let w = "#[cfg(feature = \"widgets\")]\n";
    let ungated = GOOD_DESIGN.replace(&format!("{w}pub mod card {{}}"), "pub mod card {}");
    assert!(
        only_with_widgets_problems(GOOD_PAGE, &ungated)
            .iter()
            .any(|f| f.contains("lists `card` as available only with `widgets`")),
        "design::card gated on `design` alone: the page lists it, the source does not gate it"
    );
    let extra = format!("{GOOD_DESIGN}{w}pub mod banner {{}}\n");
    assert!(
        only_with_widgets_problems(GOOD_PAGE, &extra)
            .iter()
            .any(|f| f.contains("`banner` is under")),
        "an item gated on `widgets` that the list does not name"
    );
    let dropped_form = GOOD_PAGE.replace(" and the five form controls", "");
    assert!(
        only_with_widgets_problems(&dropped_form, GOOD_DESIGN)
            .iter()
            .any(|f| f.contains("lost \"the five form controls\""))
    );
    let unlisted = GOOD_PAGE.replace("`progress`, `text_input` and", "`text_input` and");
    assert!(
        only_with_widgets_problems(&unlisted, GOOD_DESIGN)
            .iter()
            .any(|f| f.contains("`progress` is under"))
    );
}

#[test]
fn the_style_rule_passes_a_good_set_and_fails_each_edit() {
    let book: Vec<String> = BOOK_WIDGETS.iter().map(|s| (*s).to_owned()).collect();
    let modules: Vec<String> = [
        "button", "card", "notice", "chip", "progress", "form", "widget",
    ]
    .iter()
    .map(|s| (*s).to_owned())
    .collect();
    let good = |m: &String| (m.clone(), "use snora_style as style;\n".to_owned());
    let sources: Vec<(String, String)> = modules.iter().map(good).collect();
    assert_none(style_import_problems(&book, &modules, &sources));

    let mut local = sources.clone();
    local[3].1 = "// use snora_style as style;\nconst CHIP_FILL: u32 = 0xff00ff;\n".to_owned();
    assert!(
        style_import_problems(&book, &modules, &local)
            .iter()
            .any(|f| f.contains("design/chip.rs does not import `snora_style`")),
        "chip styled with a local color: the commented-out import does not count"
    );
    let mut extra = modules.clone();
    extra.push("banner".to_owned());
    assert!(
        style_import_problems(&book, &extra, &sources)
            .iter()
            .any(|f| f.contains("`pub mod banner`")),
        "a module nobody explained"
    );
    let mut listed = book.clone();
    listed.push("form".to_owned());
    assert!(
        style_import_problems(&listed, &modules, &sources)
            .iter()
            .any(|f| f.contains("remove it from OMITTED")),
        "the page now lists `form`"
    );
    assert!(
        imports_style("pub use snora_style::button;\n")
            && !imports_style("let x = snora_style::button::primary;\n"),
        "an import is a `use` line"
    );
    assert_eq!(
        item_named(&items("pub mod a;\n"), "a").map(|i| i.line),
        Some(1)
    );
}
