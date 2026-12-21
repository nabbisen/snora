//! Coverage tranche 4, P83 to P86: **what the crates' `Cargo.toml` files say about features and dependencies is what the book says
//! about them, and a build alone would not notice if it drifted.**
//!
//! A manifest is the one place where a wrong edit compiles. The matrix in `ci.yaml` builds each feature combination with
//! `cargo check`, and each of the edits below leaves every row green:
//!
//! - **P83** drops the `?` of `"snora-widgets?/design"` (the `design-only` row still compiles: Cargo then pulls `snora-widgets` in
//!   for `design` alone), or makes `snora-design` a plain dependency (nothing breaks, the token crate is simply always built).
//!   The book: `reference/feature-flags.md`, "`widgets` and `design` are **independent** (RFC-055) — neither requires the other", and
//!   "`snora-widgets` also takes `snora-style` as an optional dependency … That edge does not make `snora`'s `design` feature depend
//!   on `widgets`".
//! - **P84** moves `iced_test` from `[dev-dependencies]` to `[dependencies]` (it then ships to every application), or renames the
//!   two test files that `contributing/consumer-requirements.md` names ("the rendered tests (sidebar fit, …) are built on" it).
//! - **P85** adds a per-widget feature (`widget-header`), or makes `iced` optional. The book:
//!   `contributing/feature-gating-criteria.md`, "a single `widgets` feature on the `snora` crate switches the entire `snora-widgets`
//!   set on or off. There is no `widget-tab-bar` / `widget-breadcrumb` / `widget-header` distinction", and its table row that `snora`
//!   depends on `iced` whether or not any widget is on.
//! - **P86** puts `lucide-icons` in a `default`, or drops `iced/svg` from `svg-icons`. The book: `guides/icons.md`, "Keeping both
//!   optional means engine-only builds … stay small", and "`Icon::Svg` requires iced's `svg` feature".
//!
//! # How it is built
//!
//! `snora` has no TOML parser among its dependencies, and a guard must not add one, so [`entries`] reads the little of TOML a
//! manifest uses here: tables (`[features]`), `key = value` pairs whose value runs over several lines until its brackets close, `#`
//! comments, and strings. **The reader has tests of its own on literal sources** (the last section of this file), and each rule is a
//! pure function from manifest text to a list of problems, so that **a planted manifest, as a string, is shown to fail every rule**
//! as well as the real files being shown to pass. The plants on the real files (copying a named backup over the manifest) are in
//! the request.
//!
//! # What these do not hold
//!
//! That the book's sentence about a feature is true of what the feature *builds* (that is `cargo tree` in `ci.yaml`: the
//! "Dependency edges" steps, P96, and the matrix); only what the manifests say. They hold the `crates/*/Cargo.toml` files, not the
//! workspace root's `[workspace.dependencies]`, which names `iced` with its defaults off for every crate.

mod source_scan;
use source_scan::{
    crate_manifests, dep_has, entries, entry, feature, is_exactly, read, strings,
};

// ---- the rules, as pure functions from manifest text to problems ----------------------------------------------------------

/// **P83** (V2-006, B1-018, B1-019, A3-049, A3-050): `snora` takes `snora-core` plainly and `snora-design` only behind `design`;
/// `design` reaches `snora-widgets` only through `"snora-widgets?/design"`; `snora-widgets` takes the token and style crates
/// optionally, for its own `design`; `widgets` pulls no `design`.
fn design_edge_problems(snora: &str, widgets: &str) -> Vec<String> {
    let mut p = Vec::new();
    let mut want = |ok: bool, what: &str| {
        if !ok {
            p.push(what.to_owned());
        }
    };
    want(
        dep_has(snora, "dependencies", "snora-core", "workspace=true") == Some(true)
            && dep_has(snora, "dependencies", "snora-core", "optional") == Some(false),
        "crates/snora/Cargo.toml: `snora-core` must be a plain dependency (`snora-core = { workspace = true }`, not optional)",
    );
    want(
        dep_has(snora, "dependencies", "snora-design", "optional=true") == Some(true),
        "crates/snora/Cargo.toml: `snora-design` must be `optional = true`: the token crate is built only for `design`",
    );
    want(
        dep_has(snora, "dependencies", "snora-style", "optional=true") == Some(true),
        "crates/snora/Cargo.toml: `snora-style` must be `optional = true`",
    );
    let design = feature(snora, "design");
    want(
        is_exactly(
            &design,
            &[
                "dep:snora-design",
                "dep:snora-style",
                "snora-widgets?/design",
            ],
        ),
        "crates/snora/Cargo.toml: `design` must be exactly [\"dep:snora-design\", \"dep:snora-style\", \"snora-widgets?/design\"], with the `?`: \
         without it, `design` alone pulls `snora-widgets` in and `widgets` and `design` are no longer independent (RFC-054/RFC-055)",
    );
    want(
        design
            .as_ref()
            .is_some_and(|d| !d.iter().any(|s| s.contains("dep:snora-widgets"))),
        "crates/snora/Cargo.toml: `design` must not contain `dep:snora-widgets`: it would make `design` require `widgets`",
    );
    want(
        feature(snora, "widgets").is_some_and(|w| w.iter().all(|s| !s.contains("design"))),
        "crates/snora/Cargo.toml: `widgets` must not mention `design`: `widgets` pulls no token or style crate",
    );
    want(
        is_exactly(
            &feature(widgets, "design"),
            &["dep:snora-design", "dep:snora-style"],
        ),
        "crates/snora-widgets/Cargo.toml: `design` must be exactly [\"dep:snora-design\", \"dep:snora-style\"]",
    );
    want(
        dep_has(widgets, "dependencies", "snora-design", "optional=true") == Some(true)
            && dep_has(widgets, "dependencies", "snora-style", "optional=true") == Some(true),
        "crates/snora-widgets/Cargo.toml: `snora-design` and `snora-style` must both be `optional = true`: the default configuration \
         (`widgets` without `design`) compiles no style code",
    );
    p
}

/// **P84** (A3-017, A3-025): `iced_test` is a dev-dependency of `snora` and `snora-interaction`, and named in no `[dependencies]`,
/// `[build-dependencies]` or `[features]` of any crate.
fn iced_test_problems(manifests: &[(String, String)]) -> Vec<String> {
    let mut p = Vec::new();
    for (name, text) in manifests {
        for table in ["dependencies", "build-dependencies"] {
            if entry(text, table, "iced_test").is_some() {
                p.push(format!("crates/{name}/Cargo.toml: `iced_test` is under [{table}]: it must be a dev-dependency only"));
            }
        }
        for (feat, value) in entries(text, "features") {
            if value.contains("iced_test") {
                p.push(format!("crates/{name}/Cargo.toml: feature `{feat}` names `iced_test`: it must reach no build or feature"));
            }
        }
    }
    for needed in ["snora", "snora-interaction"] {
        let has = manifests
            .iter()
            .find(|(n, _)| n == needed)
            .is_some_and(|(_, t)| entry(t, "dev-dependencies", "iced_test").is_some());
        if !has {
            p.push(format!("crates/{needed}/Cargo.toml: `iced_test` must be under [dev-dependencies]: the rendered tests are built on it"));
        }
    }
    p
}

/// **P85** (D2-07, D2-18): no per-widget feature on `snora` or `snora-widgets`; `widgets` is `["dep:snora-widgets"]` and nothing
/// else; `snora`'s `iced` dependency is not optional.
fn feature_table_problems(snora: &str, widgets: &str) -> Vec<String> {
    let mut p = Vec::new();
    for (crate_name, text) in [("snora", snora), ("snora-widgets", widgets)] {
        for (feat, _) in entries(text, "features") {
            if feat.starts_with("widget-") {
                p.push(format!(
                    "crates/{crate_name}/Cargo.toml: feature `{feat}` is a per-widget feature: `widgets` switches the whole set \
                     (`contributing/feature-gating-criteria.md`); a deliberate split edits this test and that page together"
                ));
            }
        }
    }
    if !is_exactly(&feature(snora, "widgets"), &["dep:snora-widgets"]) {
        p.push(
            "crates/snora/Cargo.toml: `widgets` must be exactly [\"dep:snora-widgets\"]".to_owned(),
        );
    }
    match dep_has(snora, "dependencies", "iced", "optional") {
        Some(false) => {}
        Some(true) => p.push(
            "crates/snora/Cargo.toml: `iced` must not be optional: snora depends on iced whether or not any widget is on, so \
             per-widget gating cannot reduce the iced closure (`contributing/feature-gating-criteria.md`)"
                .to_owned(),
        ),
        None => p.push("crates/snora/Cargo.toml: `iced` is not under [dependencies]".to_owned()),
    }
    p
}

/// **P86** (D2-49, A2-100): neither icon feature is in any crate's `default`; `lucide-icons` is `optional = true` wherever a crate
/// takes it as a dependency; `svg-icons` reaches `iced/svg` and `snora-core/svg-icons`, and `snora` passes it on to `snora-widgets`.
fn icon_feature_problems(manifests: &[(String, String)]) -> Vec<String> {
    let mut p = Vec::new();
    for (name, text) in manifests {
        if let Some(default) = feature(text, "default") {
            for icon in ["lucide-icons", "svg-icons"] {
                if default
                    .iter()
                    .any(|s| s == icon || s.ends_with(&format!("/{icon}")))
                {
                    p.push(format!("crates/{name}/Cargo.toml: `{icon}` is in `default`: the icon features are off unless asked for"));
                }
            }
        }
        if dep_has(text, "dependencies", "lucide-icons", "optional=true") == Some(false) {
            p.push(format!(
                "crates/{name}/Cargo.toml: the `lucide-icons` dependency must be `optional = true`"
            ));
        }
    }
    let manifest = |n: &str| {
        manifests
            .iter()
            .find(|(m, _)| m == n)
            .map(|(_, t)| t.as_str())
            .unwrap_or("")
    };
    for (crate_name, must) in [
        (
            "snora",
            &[
                "snora-core/svg-icons",
                "snora-widgets?/svg-icons",
                "iced/svg",
            ][..],
        ),
        ("snora-widgets", &["snora-core/svg-icons", "iced/svg"][..]),
    ] {
        let have = feature(manifest(crate_name), "svg-icons").unwrap_or_default();
        for m in must {
            if !have.iter().any(|s| s == m) {
                p.push(format!(
                    "crates/{crate_name}/Cargo.toml: `svg-icons` must list \"{m}\" (`Icon::Svg` needs iced's `svg` feature, and the core's \
                     feature of the same name); it lists {have:?}"
                ));
            }
        }
    }
    p
}

// ---- the real manifests ---------------------------------------------------------------------------------------------------

// ---- RFC-155 S1: the crate graph the architecture page draws, as the manifests say it ----------------------------------------

/// The six crates the architecture page names, in the order it names them.
const SIX: [&str; 6] = [
    "snora",
    "snora-core",
    "snora-design",
    "snora-interaction",
    "snora-style",
    "snora-widgets",
];

/// **C1-A01: Snora is six crates.** The workspace's publishable library crates are the six the page names (not "at least six"), and
/// the page's first sentence says six. `members` are the root manifest's patterns (`dir/*` or a path); `read_dir` lists a `dir/*`.
fn six_crates_problems(
    root: &str,
    page: &str,
    listing: &dyn Fn(&str) -> Vec<(String, String)>,
) -> Vec<String> {
    let mut p = Vec::new();
    let members = entry(root, "workspace", "members")
        .map(|v| strings(&v))
        .unwrap_or_default();
    if members.is_empty() {
        return vec!["Cargo.toml: no workspace `members` read".to_owned()];
    }
    let mut published = Vec::new();
    for pattern in &members {
        for (dir, text) in listing(pattern) {
            let says_false = entry(&text, "package", "publish").is_some_and(|v| v == "false");
            let name = entry(&text, "package", "name").map(|v| v.trim_matches('"').to_owned());
            match (says_false, name) {
                (false, Some(name)) => published.push(name),
                (false, None) => {
                    p.push(format!("{dir}/Cargo.toml: a member with no [package] name"))
                }
                _ => {}
            }
        }
    }
    published.sort();
    let want: Vec<String> = SIX.iter().map(|s| (*s).to_owned()).collect();
    if published != want {
        p.push(format!("the workspace's publishable crates are {published:?}, the architecture page names {want:?} (\"Snora is six crates\"): a new crate is a decision, in this list and on that page together"));
    }
    if !page.contains("Snora is six crates") {
        p.push("docs/src/reference/architecture.md: the page no longer opens with \"Snora is six crates\": change `SIX` with it".to_owned());
    }
    p
}

/// The members a root `members` pattern lists, as (directory, manifest text): `dir/*` reads the directory, a plain path is itself.
fn list_members(pattern: &str) -> Vec<(String, String)> {
    let base = source_scan::root();
    let dirs: Vec<std::path::PathBuf> = match pattern.strip_suffix("/*") {
        Some(parent) => {
            let mut v: Vec<_> = std::fs::read_dir(base.join(parent))
                .unwrap_or_else(|e| panic!("members pattern {pattern}: {e}"))
                .flatten()
                .map(|e| e.path())
                .filter(|d| d.join("Cargo.toml").is_file())
                .collect();
            v.sort();
            v
        }
        None => {
            assert!(
                !pattern.contains('*'),
                "members pattern {pattern}: only `dir/*` and a plain path are read; teach `list_members` the new form"
            );
            vec![base.join(pattern)]
        }
    };
    dirs.into_iter()
        .map(|d| {
            let text = std::fs::read_to_string(d.join("Cargo.toml"))
                .unwrap_or_else(|e| panic!("{d:?}: {e}"));
            (
                d.strip_prefix(&base)
                    .unwrap()
                    .to_string_lossy()
                    .into_owned(),
                text,
            )
        })
        .collect()
}

fn snora_toml() -> String {
    read("crates/snora/Cargo.toml")
}
fn widgets_toml() -> String {
    read("crates/snora-widgets/Cargo.toml")
}

fn assert_none(problems: Vec<String>) {
    assert!(problems.is_empty(), "\n  {}\n", problems.join("\n  "));
}

/// **P83 (V2-006, B1-018, B1-019, A3-049, A3-050): `design` and `widgets` are independent, in the manifests.**
/// `reference/feature-flags.md`: "`widgets` and `design` are **independent** (RFC-055) — neither requires the other." The manifest
/// holds it in five lines: `snora-core` plain, `snora-design` and `snora-style` optional, `design` verbatim with the `?`, `widgets`
/// naming no `design`, and `snora-widgets`' own `design` taking the two optional crates.
///
/// **What it would not catch:** an edge that appears in a *different* feature (`iced-default` reaching `snora-widgets` without a `?`
/// would pull it in): `cargo tree` in the "Dependency edges" steps of `ci.yaml` (P96) reads what Cargo resolves, and this reads what
/// the manifest says. **And it holds the text, not the build:** that `?` makes `design` alone leave `snora-widgets` out is Cargo's
/// rule, shown by those steps.
#[test]
fn design_reaches_widgets_only_through_the_question_mark_entry() {
    assert_none(design_edge_problems(&snora_toml(), &widgets_toml()));
}

/// **P84 (A3-017, A3-025): `iced_test` is a dev-dependency and nothing else.** A headless test harness that reached `[dependencies]`
/// would ship in every application and change its closure; `contributing/consumer-requirements.md` says the rendered tests (sidebar
/// fit, …) "are built on" it, and the two files below are the ones a reader would look for.
///
/// **What it would not catch:** a test that stopped using `iced_test` while keeping the dependency (a dev-dependency nothing uses
/// costs only compile time); `render_semantics.rs` and `side_bar_fit.rs` are required to *name* it, not to use it well.
#[test]
fn iced_test_is_a_dev_dependency_only_and_two_named_tests_use_it() {
    assert_none(iced_test_problems(&crate_manifests()));
    for file in ["render_semantics.rs", "side_bar_fit.rs"] {
        let text = read(&format!("crates/snora/tests/{file}"));
        assert!(
            text.contains("iced_test"),
            "crates/snora/tests/{file} no longer names `iced_test`: the book points readers at it"
        );
    }
}

/// **P85 (D2-07, D2-18): one `widgets` feature, and `iced` always there.**
/// `contributing/feature-gating-criteria.md`: "a single `widgets` feature on the `snora` crate switches the entire `snora-widgets`
/// set on or off. There is no `widget-tab-bar` / `widget-breadcrumb` / `widget-header` distinction." And its measurement: "`snora`
/// depends on `iced` regardless".
///
/// **What it would not catch:** a per-widget feature named another way (`tab-bar`, `header`); the test reads the prefix the book
/// uses. A deliberate split changes this test and that page in one commit.
#[test]
fn widgets_is_one_feature_and_iced_is_not_optional() {
    assert_none(feature_table_problems(&snora_toml(), &widgets_toml()));
}

/// **P86 (D2-49, A2-100): the icon features are off by default, and `svg-icons` reaches iced.**
/// `guides/icons.md`: "Keeping both optional means engine-only builds (`--no-default-features`) stay small", and "`Icon::Svg`
/// requires iced's `svg` feature". The matrix compiles each combination; a feature added to `default` would still build, and so
/// would an `svg-icons` that no longer turned on `iced/svg` where another feature happens to.
///
/// **What it would not catch:** `Icon::Svg` working end to end (that is `icon_variants.rs`, drawn); and an icon feature spelt with
/// another name in `default`.
#[test]
fn icon_features_are_off_by_default_and_svg_icons_reaches_iced() {
    assert_none(icon_feature_problems(&crate_manifests()));
}

/// The premise of the three above: the manifests are found, and have the tables the rules read. A reader that found no entries
/// would pass every "must not" rule.
#[test]
fn the_manifests_are_read_and_have_the_tables_the_rules_need() {
    let manifests = crate_manifests();
    assert!(
        manifests.len() >= 6,
        "found {} crate manifests under crates/, expected at least six",
        manifests.len()
    );
    let snora = snora_toml();
    assert!(
        entries(&snora, "features").len() >= 6,
        "crates/snora/Cargo.toml: too few [features] entries read: the reader stopped reading"
    );
    assert!(
        entries(&snora, "dependencies").len() >= 6,
        "crates/snora/Cargo.toml: too few [dependencies] read"
    );
    assert!(
        is_exactly(&feature(&snora, "default"), &["widgets", "iced-default"]),
        "the premise: `default` is read, and is what `feature-flags.md` says it is"
    );
}

/// **RFC-155 S1 (C1-A01): Snora is six crates.** The workspace's publishable crates (members that do not say `publish = false`) are
/// the six the page names, no more and no fewer, and the page opens with "Snora is six crates". `forbid_unsafe_guard.rs` asserts
/// `>= 6`: a seventh crate passed it.
///
/// **What it would not catch:** a seventh crate that says `publish = false` while being shipped some other way; a crate outside
/// `crates/*` and `examples/*` (a new `members` pattern of another shape stops this test with a message rather than passing).
#[test]
fn snora_is_six_crates() {
    assert_none(six_crates_problems(
        &read("Cargo.toml"),
        &read("docs/src/reference/architecture.md"),
        &list_members,
    ));
}

// ---- the reader and the rules, shown to see what they are for, on literal sources ----------------------------------------

const GOOD_SNORA: &str = r#"
[features]
default = ["widgets", "iced-default"]
widgets = ["dep:snora-widgets"]
# a comment with "quotes" and a [bracket
design = [
    "dep:snora-design", # inline comment
    "dep:snora-style",
    "snora-widgets?/design",
]
svg-icons = ["snora-core/svg-icons", "snora-widgets?/svg-icons", "iced/svg"]
lucide-icons = ["snora-core/lucide-icons", "snora-widgets?/lucide-icons"]

[dependencies]
snora-core = { workspace = true }
snora-widgets = { workspace = true, optional = true }
snora-design = { workspace = true, optional = true }
snora-style = { workspace = true, optional = true }
iced = { workspace = true }

[dev-dependencies]
iced_test = "0.14"
"#;

const GOOD_WIDGETS: &str = r#"
[features]
design = ["dep:snora-design", "dep:snora-style"]
svg-icons = ["snora-core/svg-icons", "iced/svg"]
lucide-icons = ["snora-core/lucide-icons", "dep:lucide-icons"]

[dependencies]
snora-core = { workspace = true }
snora-design = { workspace = true, optional = true }
snora-style = { workspace = true, optional = true }
iced = { workspace = true }
lucide-icons = { workspace = true, optional = true }
"#;

/// The reader: tables, comments, a value over several lines, a key under another table, and strings holding `#` and brackets.
#[test]
fn the_reader_reads_tables_comments_and_multi_line_values() {
    let design = feature(GOOD_SNORA, "design").unwrap();
    assert_eq!(
        design,
        [
            "dep:snora-design",
            "dep:snora-style",
            "snora-widgets?/design"
        ],
        "a multi-line array with a comment inside it"
    );
    assert_eq!(
        feature(GOOD_SNORA, "widgets").unwrap(),
        ["dep:snora-widgets"]
    );
    assert_eq!(
        entry(GOOD_SNORA, "dependencies", "snora-widgets").unwrap(),
        "{workspace=true,optional=true}"
    );
    assert_eq!(
        entry(GOOD_SNORA, "dev-dependencies", "iced_test").unwrap(),
        "\"0.14\""
    );
    assert!(
        entry(GOOD_SNORA, "dependencies", "iced_test").is_none(),
        "a key under [dev-dependencies] is not under [dependencies]"
    );
    assert!(feature(GOOD_SNORA, "no-such-feature").is_none());
    let tricky =
        "[features]\nk = [\"a#b\", \"c[d\"] # tail\n[other]\nk2 = [\n  \"x\",\n]\nk3 = 1\n";
    assert_eq!(
        feature(tricky, "k").unwrap(),
        ["a#b", "c[d"],
        "a `#` or a bracket inside a string is part of the string"
    );
    assert!(
        entries(tricky, "features").len() == 1,
        "the entries of [other] are not [features]'s"
    );
    assert_eq!(
        entries(tricky, "other").len(),
        2,
        "k2 over three lines, then k3"
    );
}

/// P83's rule on the manifests as written passes, and each edit it names is a problem.
#[test]
fn the_design_edge_rule_passes_good_manifests_and_fails_each_edit() {
    assert_none(design_edge_problems(GOOD_SNORA, GOOD_WIDGETS));
    let cases: [(&str, String, String, &str); 5] = [
        (
            "the `?` dropped",
            GOOD_SNORA.replace("snora-widgets?/design", "snora-widgets/design"),
            GOOD_WIDGETS.into(),
            "with the `?`",
        ),
        (
            "snora-design made plain",
            GOOD_SNORA.replace(
                "snora-design = { workspace = true, optional = true }",
                "snora-design = { workspace = true }",
            ),
            GOOD_WIDGETS.into(),
            "`snora-design` must be `optional = true`",
        ),
        (
            "design requiring widgets",
            GOOD_SNORA.replace(
                "\"snora-widgets?/design\",",
                "\"snora-widgets?/design\", \"dep:snora-widgets\",",
            ),
            GOOD_WIDGETS.into(),
            "design",
        ),
        (
            "widgets pulling design",
            GOOD_SNORA.replace(
                "widgets = [\"dep:snora-widgets\"]",
                "widgets = [\"dep:snora-widgets\", \"snora-widgets/design\"]",
            ),
            GOOD_WIDGETS.into(),
            "`widgets` must not mention `design`",
        ),
        (
            "snora-style made plain in widgets",
            GOOD_SNORA.into(),
            GOOD_WIDGETS.replace(
                "snora-style = { workspace = true, optional = true }",
                "snora-style = { workspace = true }",
            ),
            "both be `optional = true`",
        ),
    ];
    for (what, snora, widgets, expect) in cases {
        let found = design_edge_problems(&snora, &widgets);
        assert!(
            found.iter().any(|f| f.contains(expect)),
            "{what}: expected a problem naming {expect:?}, got {found:?}"
        );
    }
}

/// P84's rule on literal manifests: a dev-dependency passes; `[dependencies]`, `[build-dependencies]` and a feature naming it fail,
/// and a crate missing its dev-dependency fails.
#[test]
fn the_iced_test_rule_passes_a_dev_dependency_and_fails_the_rest() {
    let good = || {
        vec![
            ("snora".to_owned(), GOOD_SNORA.to_owned()),
            ("snora-interaction".to_owned(), GOOD_SNORA.to_owned()),
        ]
    };
    assert_none(iced_test_problems(&good()));
    let mut moved = good();
    moved[0].1 = GOOD_SNORA.replace(
        "[dev-dependencies]\niced_test = \"0.14\"",
        "iced_test = \"0.14\"\n[dev-dependencies]",
    );
    assert!(
        iced_test_problems(&moved)
            .iter()
            .any(|f| f.contains("is under [dependencies]")),
        "moved to [dependencies]"
    );
    let mut feat = good();
    feat[1].1 = GOOD_SNORA.replace(
        "widgets = [\"dep:snora-widgets\"]",
        "widgets = [\"dep:snora-widgets\", \"iced_test/x\"]",
    );
    assert!(
        iced_test_problems(&feat)
            .iter()
            .any(|f| f.contains("feature `widgets` names `iced_test`")),
        "named by a feature"
    );
    let mut gone = good();
    gone[0].1 = GOOD_SNORA.replace("iced_test = \"0.14\"", "");
    assert!(iced_test_problems(&gone).iter().any(|f| {
        f.contains("crates/snora/Cargo.toml: `iced_test` must be under [dev-dependencies]")
    }));
}

/// P85's rule on literal manifests: a `widget-` feature, an optional `iced`, and a `widgets` that lists more than one entry fail.
#[test]
fn the_feature_table_rule_fails_a_per_widget_feature_and_an_optional_iced() {
    assert_none(feature_table_problems(GOOD_SNORA, GOOD_WIDGETS));
    let header = GOOD_SNORA.replace("[dependencies]", "widget-header = []\n[dependencies]");
    assert!(
        feature_table_problems(&header, GOOD_WIDGETS)
            .iter()
            .any(|f| f.contains("per-widget feature")),
        "widget-header"
    );
    let optional = GOOD_SNORA.replace(
        "iced = { workspace = true }",
        "iced = { workspace = true, optional = true }",
    );
    assert!(
        feature_table_problems(&optional, GOOD_WIDGETS)
            .iter()
            .any(|f| f.contains("`iced` must not be optional")),
        "optional iced"
    );
    let more = GOOD_SNORA.replace(
        "widgets = [\"dep:snora-widgets\"]",
        "widgets = [\"dep:snora-widgets\", \"lucide-icons\"]",
    );
    assert!(
        feature_table_problems(&more, GOOD_WIDGETS)
            .iter()
            .any(|f| f.contains("`widgets` must be exactly")),
        "more than one entry"
    );
}

/// P86's rule on literal manifests: an icon feature in `default`, a plain `lucide-icons` dependency, and an `svg-icons` without
/// `iced/svg` all fail.
#[test]
fn the_icon_rule_fails_each_edit_it_names() {
    let good = |s: &str, w: &str| {
        vec![
            ("snora".to_owned(), s.to_owned()),
            ("snora-widgets".to_owned(), w.to_owned()),
        ]
    };
    assert_none(icon_feature_problems(&good(GOOD_SNORA, GOOD_WIDGETS)));
    let in_default = GOOD_SNORA.replace(
        "default = [\"widgets\", \"iced-default\"]",
        "default = [\"widgets\", \"iced-default\", \"lucide-icons\"]",
    );
    assert!(
        icon_feature_problems(&good(&in_default, GOOD_WIDGETS))
            .iter()
            .any(|f| f.contains("`lucide-icons` is in `default`"))
    );
    let plain = GOOD_WIDGETS.replace(
        "lucide-icons = { workspace = true, optional = true }",
        "lucide-icons = { workspace = true }",
    );
    assert!(
        icon_feature_problems(&good(GOOD_SNORA, &plain))
            .iter()
            .any(|f| f.contains("`lucide-icons` dependency must be `optional = true`"))
    );
    let no_svg = GOOD_WIDGETS.replace(
        "\"snora-core/svg-icons\", \"iced/svg\"",
        "\"snora-core/svg-icons\"",
    );
    assert!(
        icon_feature_problems(&good(GOOD_SNORA, &no_svg))
            .iter()
            .any(|f| f.contains("must list \"iced/svg\""))
    );
}

// ---- RFC-155 S1: each rule shown failing, on the real manifests with one edit each --------------------------------------------

#[test]
fn the_six_crates_rule_fails_a_seventh_a_missing_one_and_a_changed_page() {
    let root = read("Cargo.toml");
    let page = read("docs/src/reference/architecture.md");
    assert_none(six_crates_problems(&root, &page, &list_members));
    // A seventh publishable crate under crates/.
    let seventh = |pattern: &str| {
        let mut v = list_members(pattern);
        if pattern == "crates/*" {
            v.push((
                "crates/snora-extra".to_owned(),
                "[package]\nname = \"snora-extra\"\nversion = \"0.1.0\"\n".to_owned(),
            ));
        }
        v
    };
    let found = six_crates_problems(&root, &page, &seventh);
    assert!(
        found
            .iter()
            .any(|f| f.contains("snora-extra") && f.contains("six")),
        "{found:?}"
    );
    // The same crate saying `publish = false` is not a seventh crate (the examples are such).
    let unpublished = |pattern: &str| {
        let mut v = list_members(pattern);
        v.push((
            "examples/more".to_owned(),
            "[package]\nname = \"more\"\npublish = false\n".to_owned(),
        ));
        v
    };
    assert_none(six_crates_problems(&root, &page, &unpublished));
    // One of the six gone.
    let fewer = |pattern: &str| {
        let mut v = list_members(pattern);
        v.retain(|(d, _)| d != "crates/snora-style");
        v
    };
    let found = six_crates_problems(&root, &page, &fewer);
    assert!(found.iter().any(|f| f.contains("six")), "{found:?}");
    // The page's number.
    let found = six_crates_problems(
        &root,
        &page.replace("Snora is six crates", "Snora is seven crates"),
        &list_members,
    );
    assert!(
        found.iter().any(|f| f.contains("Snora is six crates")),
        "{found:?}"
    );
    // The reader finding no members is a failure, not a pass.
    assert!(!six_crates_problems("[workspace]\n", &page, &list_members).is_empty());
}
