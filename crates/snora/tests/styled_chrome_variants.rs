//! **Each prefab chrome widget has a styled twin that takes `&Tokens` first** (coverage tranche 4, P71; W1-044).
//!
//! The book (`docs/src/design/chrome-geometry.md`): "`snora::design::widget::*` (RFC-040) adds a styled variant of each
//! prefab chrome widget that takes `&Tokens` first and maps its padding, inter-element gaps, and corner radii to the
//! `Spacing`/`Radius` scales, leaving `snora::widget::*` exactly as it renders today."
//!
//! The drawn suites call each twin (`design_chrome_drawn.rs`); nothing compared the two **sets**. Read from the source
//! here (comments and strings out):
//!
//! 1. every name `snora::widget` makes visible is in `snora::design::widget` too, or in `EXEMPT` with its reason;
//! 2. `snora::design::widget` has nothing `snora::widget` lacks, and every `EXEMPT` entry is live (in `snora::widget`, not
//!    in `snora::design::widget`), so a stale exemption fails instead of hiding a hole;
//! 3. each styled twin that is a function (in `snora-widgets/src/design/widget.rs`) takes `&Tokens` as its first
//!    parameter.
//!
//! So a new prefab widget cannot ship in `snora::widget` without a twin or a written decision.
//!
//! **What it would not catch:** a twin that exists but maps a geometry the unstyled widget does not have (that is the
//! drawn suites' work); a widget made visible in `snora::widget` by a glob (`pub use x::*`), which is read as the name
//! `*` and fails (1) rather than being expanded.

use std::collections::BTreeSet;
use std::path::Path;

/// The names of `snora::widget` with no styled twin, each with why.
const EXEMPT: &[(&str, &str)] = &[
    (
        "render_menu",
        "a menu is not chrome of its own: the header draws its menus (`design::widget::app_header` styles them through \
         the header's tokens), and a bare `render_menu` is the application's to place",
    ),
    (
        "icon_element",
        "an icon is 1 em of the text it sits with (RFC-115): it has no padding, gap or radius for the tokens to map",
    ),
    (
        "icon_element_sized",
        "the same: an icon at a size the caller gives, with no geometry of its own",
    ),
    (
        "icon",
        "the module that holds the two icon functions under one more path (`snora::widget::icon::icon_element`)",
    ),
];

/// The source with comments removed and every string or char literal emptied, as tokens.
fn tokens(src: &str) -> Vec<String> {
    let b: Vec<char> = src.chars().collect();
    let mut s = String::with_capacity(src.len());
    let mut i = 0;
    while i < b.len() {
        let (c, n) = (b[i], b.get(i + 1).copied());
        if c == '/' && n == Some('/') {
            while i < b.len() && b[i] != '\n' {
                i += 1;
            }
        } else if c == '/' && n == Some('*') {
            let mut depth = 0;
            while i < b.len() {
                if b[i] == '/' && b.get(i + 1) == Some(&'*') {
                    depth += 1;
                    i += 2;
                } else if b[i] == '*' && b.get(i + 1) == Some(&'/') {
                    depth -= 1;
                    i += 2;
                    if depth == 0 {
                        break;
                    }
                } else {
                    i += 1;
                }
            }
        } else if c == '"' {
            i += 1;
            while i < b.len() && b[i] != '"' {
                i += if b[i] == '\\' { 2 } else { 1 };
            }
            i += 1;
            s.push_str(" \"\" ");
        } else {
            s.push(c);
            i += 1;
        }
    }
    let ch: Vec<char> = s.chars().collect();
    let mut t = Vec::new();
    let mut i = 0;
    while i < ch.len() {
        let c = ch[i];
        if c.is_whitespace() {
            i += 1;
        } else if c.is_alphanumeric() || c == '_' {
            let j = (i..ch.len())
                .find(|&j| !(ch[j].is_alphanumeric() || ch[j] == '_'))
                .unwrap_or(ch.len());
            t.push(ch[i..j].iter().collect());
            i = j;
        } else {
            t.push(c.to_string());
            i += 1;
        }
    }
    t
}

/// Index just past the bracket group that opens at `t[i]`.
fn after_group(t: &[String], i: usize) -> usize {
    let mut depth = 0;
    for (j, x) in t.iter().enumerate().skip(i) {
        match x.as_str() {
            "{" | "(" | "[" => depth += 1,
            "}" | ")" | "]" => {
                depth -= 1;
                if depth == 0 {
                    return j + 1;
                }
            }
            _ => {}
        }
    }
    t.len()
}

/// The names a module body makes public at its own level: each `pub use` leaf (its alias, else its last segment),
/// each `pub mod`, each `pub fn`/`struct`/`enum`/.. name. Nested blocks are skipped, so an inline module's names are not
/// its parent's.
fn public_names(t: &[String]) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    let mut i = 0;
    while i < t.len() {
        match t[i].as_str() {
            "{" | "(" | "[" => {
                i = after_group(t, i);
                continue;
            }
            "pub" if t.get(i + 1).map(String::as_str) != Some("(") => {
                let kw = t.get(i + 1).map(String::as_str).unwrap_or("");
                if kw == "use" {
                    let end = (i..t.len()).find(|&j| t[j] == ";").unwrap_or(t.len());
                    // the leaves: an identifier (or `*`) followed by `,`, `}` or `;`, or the alias after `as`
                    for j in i + 2..end {
                        let next = t.get(j + 1).map(String::as_str);
                        let x = t[j].as_str();
                        let leaf =
                            matches!(next, Some(",") | Some("}") | Some(";")) || j + 1 == end;
                        if leaf
                            && (x == "*"
                                || x.chars()
                                    .next()
                                    .is_some_and(|c| c.is_alphabetic() || c == '_'))
                        {
                            names.insert(x.to_owned());
                        }
                    }
                    i = end + 1;
                    continue;
                } else if let Some(name) = t.get(i + 2) {
                    names.insert(name.clone());
                }
            }
            _ => {}
        }
        i += 1;
    }
    names
}

/// The tokens inside `pub mod <name> { .. }` at the top level of `t`.
fn inline_module<'t>(t: &'t [String], name: &str) -> &'t [String] {
    let at = t
        .windows(4)
        .position(|w| w[0] == "pub" && w[1] == "mod" && w[2] == name && w[3] == "{")
        .unwrap_or_else(|| panic!("no `pub mod {name} {{ .. }}`"));
    let open = at + 3;
    &t[open + 1..after_group(t, open) - 1]
}

fn read(rel: &str) -> Vec<String> {
    let p = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(rel);
    tokens(&std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{rel}: {e}")))
}

/// **P71 (W1-044).** See the module documentation for the sentence and what this reads.
#[test]
fn each_prefab_chrome_widget_has_a_tokens_first_twin() {
    let unstyled = public_names(&read("crates/snora/src/widget.rs"));
    let styled = public_names(inline_module(&read("crates/snora/src/design.rs"), "widget"));
    for premise in [
        "app_header",
        "app_footer",
        "app_side_bar",
        "app_tab_bar",
        "app_breadcrumb",
    ] {
        assert!(
            unstyled.contains(premise) && styled.contains(premise),
            "premise: both sets were read (`{premise}`; snora::widget {unstyled:?}, snora::design::widget {styled:?})"
        );
    }

    let exempt: BTreeSet<String> = EXEMPT.iter().map(|(n, _)| (*n).to_owned()).collect();
    let without_twin: Vec<&String> = unstyled
        .iter()
        .filter(|n| !styled.contains(*n) && !exempt.contains(*n))
        .collect();
    assert!(
        without_twin.is_empty(),
        "these widgets of snora::widget have no styled twin in snora::design::widget and no written reason in EXEMPT; \
         chrome-geometry.md promises a styled variant of each prefab chrome widget: {without_twin:?}"
    );
    let styled_only: Vec<&String> = styled.difference(&unstyled).collect();
    assert!(
        styled_only.is_empty(),
        "snora::design::widget has names snora::widget lacks (a styled variant of what?): {styled_only:?}"
    );
    for (n, why) in EXEMPT {
        assert!(
            unstyled.contains(*n) && !styled.contains(*n),
            "the exemption for `{n}` ({why}) is stale: it must name a widget of snora::widget that has no twin"
        );
    }

    // 3. Each twin that is a function takes `&Tokens` first.
    let t = read("crates/snora-widgets/src/design/widget.rs");
    let mut checked = BTreeSet::new();
    for i in 0..t.len().saturating_sub(2) {
        if t[i] == "pub" && t[i + 1] == "fn" && styled.contains(&t[i + 2]) {
            let mut p = i + 3;
            if t[p] == "<" {
                let mut depth = 0;
                while p < t.len() {
                    match t[p].as_str() {
                        "<" => depth += 1,
                        ">" => {
                            depth -= 1;
                            if depth == 0 {
                                p += 1;
                                break;
                            }
                        }
                        _ => {}
                    }
                    p += 1;
                }
            }
            assert_eq!(t[p], "(", "the parameters of {}", t[i + 2]);
            let first: Vec<&str> = t[p + 1..]
                .iter()
                .take_while(|x| *x != ",")
                .map(String::as_str)
                // the parameter's name, `mut` and a lifetime's name are lowercase words; the `'` is the lifetime's
                .filter(|x| *x != "'" && !x.chars().all(|c| c.is_ascii_lowercase() || c == '_'))
                .collect();
            assert_eq!(
                first,
                [":", "&", "Tokens"],
                "snora::design::widget::{}'s first parameter is not `&Tokens` (chrome-geometry.md: each takes \
                 `&Tokens` first)",
                t[i + 2]
            );
            checked.insert(t[i + 2].clone());
        }
    }
    let functions: BTreeSet<String> = styled
        .iter()
        // every twin that is a function: `app_*` and `context_menu` (RFC-167); a type starts with a capital
        .filter(|n| n.starts_with(char::is_lowercase))
        .cloned()
        .collect();
    assert_eq!(
        checked, functions,
        "every styled twin that is a function was found in snora-widgets/src/design/widget.rs and checked"
    );
}
