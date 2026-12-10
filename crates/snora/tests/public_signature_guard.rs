//! 0.67 follow-up, Unit 2, guard 2: **every workspace type that occurs in a public signature reachable from `snora` is
//! nameable through `snora`.**
//!
//! An application depends on `snora` alone. If a public function returns `ShortcutRoute` and `snora` does not re-export it,
//! the application can hold the value and cannot write its type: the audit found `ShortcutRoute` and `TargetRole` this way,
//! and this guard's first run found `TextContrast` (the type of the public field `Palette::text_contrast`).
//!
//! # How it works (a source parse: mechanism B of the Unit 2 request)
//!
//! The six crates' sources are read (every `.rs` under `src`, test files excluded), comments and string literals are
//! stripped, and the text is cut into tokens. From them:
//!
//! 1. **What `snora` exposes.** The public modules of `snora` (`lib.rs` and every `pub mod` below it) are walked: the types
//!    defined there, and every `pub use`. A `pub use` of a type exposes that type; of a **module** (resolved to its file in
//!    the source crate) exposes the module's public items and its own `pub use`s; of a **function** exposes the function.
//! 2. **What a caller can see of each.** For an exposed type: its public fields (or every field of an enum), the signatures
//!    of the `pub fn` and `pub const` of its inherent `impl` blocks; for an exposed trait: everything in it; for an exposed
//!    function: its signature. The workspace types named there are **checked**, and what *they* expose is read in turn (a type
//!    the caller can hold shows its fields and methods, nameable or not: this is how `TargetRole`, which is only a field of
//!    `ShortcutRoute`, is found).
//! 3. **The failure:** a checked type that is not exposed.
//!
//! # Its limits (known, so that meeting one is not a new bug)
//!
//! It reads **names**, not resolved paths. (a) Two types with the same name in different crates are told apart by the crate
//! whose text names them; two with one name in one crate are one. (b) **Items a macro generates** are not seen. (c) A type
//! written as a **qualified path** is read by its last segment. Also: `#[cfg]` is not evaluated (every feature is on, as in
//! `--all-features`); trait-impl methods and associated types are not read; a private inline `mod` hides its items.
//! The measurement it was checked against, `rustdoc --output-format json` on a nightly, is in
//! `.git-exclude/review-request/followup-0-67-unit2/evidence/walk_json.py`; the two agreed on today's tree and on nine
//! planted shapes. The planted shapes are also **this file's own tests**, below, on literal source.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

// ---------------------------------------------------------------------------------------------------------------------
// Lexing: comments and strings out, then tokens.
// ---------------------------------------------------------------------------------------------------------------------

fn strip(src: &str) -> String {
    let b: Vec<char> = src.chars().collect();
    let mut out = String::with_capacity(src.len());
    let mut i = 0;
    let is_word = |c: char| c.is_alphanumeric() || c == '_';
    while i < b.len() {
        let c = b[i];
        let n = b.get(i + 1).copied();
        if c == '/' && n == Some('/') {
            while i < b.len() && b[i] != '\n' {
                i += 1;
            }
            continue;
        }
        if c == '/' && n == Some('*') {
            let mut depth = 1;
            i += 2;
            while i < b.len() && depth > 0 {
                if b[i] == '/' && b.get(i + 1) == Some(&'*') {
                    depth += 1;
                    i += 2;
                } else if b[i] == '*' && b.get(i + 1) == Some(&'/') {
                    depth -= 1;
                    i += 2;
                } else {
                    if b[i] == '\n' {
                        out.push('\n');
                    }
                    i += 1;
                }
            }
            continue;
        }
        let prev_word = i > 0 && is_word(b[i - 1]);
        // raw strings: r"..", r#".."#, br".."
        if !prev_word && (c == 'r' || (c == 'b' && n == Some('r'))) {
            let mut j = i + if c == 'b' { 2 } else { 1 };
            let mut hashes = 0;
            while b.get(j) == Some(&'#') {
                hashes += 1;
                j += 1;
            }
            if b.get(j) == Some(&'"') {
                j += 1;
                loop {
                    if j >= b.len() {
                        break;
                    }
                    if b[j] == '"' && (0..hashes).all(|k| b.get(j + 1 + k) == Some(&'#')) {
                        j += 1 + hashes;
                        break;
                    }
                    j += 1;
                }
                out.push_str(" \"\" ");
                i = j;
                continue;
            }
        }
        if c == '"' {
            i += 1;
            while i < b.len() && b[i] != '"' {
                if b[i] == '\\' {
                    i += 1;
                }
                i += 1;
            }
            i += 1;
            out.push_str(" \"\" ");
            continue;
        }
        if c == '\'' {
            // a char literal, or a lifetime
            if n == Some('\\') {
                i += 2;
                while i < b.len() && b[i] != '\'' {
                    i += 1;
                }
                i += 1;
                out.push_str(" '' ");
                continue;
            }
            if b.get(i + 2) == Some(&'\'') {
                i += 3;
                out.push_str(" '' ");
                continue;
            }
        }
        out.push(c);
        i += 1;
    }
    out
}

fn tokens(src: &str) -> Vec<String> {
    let s: Vec<char> = strip(src).chars().collect();
    let mut t = Vec::new();
    let mut i = 0;
    while i < s.len() {
        let c = s[i];
        if c.is_whitespace() {
            i += 1;
        } else if c.is_alphanumeric() || c == '_' {
            let mut j = i;
            while j < s.len() && (s[j].is_alphanumeric() || s[j] == '_') {
                j += 1;
            }
            t.push(s[i..j].iter().collect());
            i = j;
        } else if (c == '-' || c == '=') && s.get(i + 1) == Some(&'>') {
            t.push(format!("{c}>"));
            i += 2;
        } else {
            t.push(c.to_string());
            i += 1;
        }
    }
    t
}

fn is_ident(t: &str) -> bool {
    t.chars()
        .next()
        .is_some_and(|c| c.is_alphabetic() || c == '_')
}

fn is_type_name(t: &str) -> bool {
    t.chars().next().is_some_and(|c| c.is_uppercase()) && t.chars().any(|c| c.is_lowercase())
}

/// Index just past the group that opens at `t[i]` (`{`, `(` or `[`).
fn after_group(t: &[String], i: usize) -> usize {
    let mut depth = 0;
    let mut j = i;
    while j < t.len() {
        match t[j].as_str() {
            "{" | "(" | "[" => depth += 1,
            "}" | ")" | "]" => {
                depth -= 1;
                if depth == 0 {
                    return j + 1;
                }
            }
            _ => {}
        }
        j += 1;
    }
    t.len()
}

/// The names a `<A, B: X, const N: usize>` list declares, for the tokens that start at `t[0] == "<"`.
fn declared_generics(t: &[String]) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    if t.first().map(String::as_str) != Some("<") {
        return out;
    }
    let (mut depth, mut expect) = (0i32, true);
    let mut j = 0;
    while j < t.len() {
        match t[j].as_str() {
            "<" => {
                depth += 1;
                if depth == 1 {
                    expect = true;
                }
            }
            ">" => {
                depth -= 1;
                if depth == 0 {
                    break;
                }
            }
            "," if depth == 1 => expect = true,
            "const" if depth == 1 && expect => {}
            "'" if depth == 1 && expect => expect = false,
            x if depth == 1 && expect && is_ident(x) => {
                out.insert(x.to_string());
                expect = false;
            }
            _ => {}
        }
        j += 1;
    }
    out
}

/// The end (exclusive) of a `<...>` list that starts at `t[i]`.
fn after_angle(t: &[String], i: usize) -> usize {
    let mut depth = 0;
    let mut j = i;
    while j < t.len() {
        match t[j].as_str() {
            "<" => depth += 1,
            ">" => {
                depth -= 1;
                if depth == 0 {
                    return j + 1;
                }
            }
            _ => {}
        }
        j += 1;
    }
    t.len()
}

fn type_idents(t: &[String], skip: &BTreeSet<String>) -> Vec<String> {
    let mut v: Vec<String> = t
        .iter()
        .filter(|x| is_type_name(x) && !skip.contains(*x))
        .cloned()
        .collect();
    v.sort();
    v.dedup();
    v
}

// ---------------------------------------------------------------------------------------------------------------------
// Items.
// ---------------------------------------------------------------------------------------------------------------------

#[derive(Default, Debug)]
struct Items {
    defs: Vec<Def>,
    /// The tokens after `use` of each `pub use ... ;`.
    uses: Vec<Vec<String>>,
    /// Public free functions: name and the type names of the signature.
    free_fns: Vec<(String, Vec<String>)>,
    /// Public `fn` and `const` of inherent impls: the self type's name and the type names of the signature.
    impls: Vec<(String, Vec<String>)>,
    /// `pub mod name;` declarations.
    mod_decls: Vec<String>,
}

#[derive(Debug)]
struct Def {
    name: String,
    /// What a caller sees of it, as type names.
    surface: Vec<String>,
    /// Defined inside a private inline `mod`.
    hidden: bool,
}

enum Ctx {
    Module,
    Impl(String, BTreeSet<String>),
}

/// The type names of the public fields in the tokens of a struct body, split at the commas outside any bracket.
fn public_fields(body: &[String], skip: &BTreeSet<String>) -> Vec<String> {
    let mut out = Vec::new();
    let (mut depth, mut start) = (0i32, 0usize);
    let push = |field: &[String], out: &mut Vec<String>| {
        let mut k = 0;
        while field.get(k).map(String::as_str) == Some("#") {
            k = after_group(field, k + 1);
        }
        if field.get(k).map(String::as_str) == Some("pub")
            && field.get(k + 1).map(String::as_str) != Some("(")
        {
            out.extend(type_idents(&field[k + 1..], skip));
        }
    };
    for (j, tk) in body.iter().enumerate() {
        match tk.as_str() {
            "(" | "[" | "{" | "<" => depth += 1,
            ")" | "]" | "}" | ">" => depth -= 1,
            "," if depth == 0 => {
                push(&body[start..j], &mut out);
                start = j + 1;
            }
            _ => {}
        }
    }
    push(&body[start..], &mut out);
    out
}

fn scan(t: &[String], mut i: usize, end: usize, ctx: &Ctx, hidden: bool, out: &mut Items) {
    while i < end {
        // the item's header: up to the first `{` or `;` outside parentheses and brackets
        let start = i;
        let mut depth = 0i32;
        let mut in_use = false; // in `use a::{b, c};` the braces are part of the header
        let mut j = i;
        while j < end {
            match t[j].as_str() {
                "use" if depth == 0 => in_use = true,
                "(" | "[" => depth += 1,
                ")" | "]" => depth -= 1,
                "{" if in_use => depth += 1,
                "}" if in_use && depth > 0 => depth -= 1,
                "{" | ";" if depth == 0 => break,
                "}" if depth == 0 => break,
                _ => {}
            }
            j += 1;
        }
        if j >= end {
            break;
        }
        let header = &t[start..j];
        let terminator = t[j].as_str();
        if terminator == "}" {
            i = j + 1;
            continue;
        }

        // attributes
        let mut k = 0;
        let mut is_test = false;
        while header.get(k).map(String::as_str) == Some("#") {
            let mut g = k + 1;
            if header.get(g).map(String::as_str) == Some("!") {
                g += 1;
            }
            let ge = after_group(header, g);
            let attr = &header[g..ge.min(header.len())];
            if attr
                .windows(4)
                .any(|w| w[0] == "cfg" && w[1] == "(" && w[2] == "test" && w[3] == ")")
            {
                is_test = true;
            }
            k = ge;
        }
        let mut is_pub = false;
        if header.get(k).map(String::as_str) == Some("pub") {
            if header.get(k + 1).map(String::as_str) == Some("(") {
                k = after_group(header, k + 1);
            } else {
                is_pub = true;
                k += 1;
            }
        }
        // modifiers before `fn`
        let mut m = k;
        loop {
            match header.get(m).map(String::as_str) {
                Some("const") | Some("async") | Some("unsafe") | Some("default")
                    if matches!(
                        header.get(m + 1).map(String::as_str),
                        Some("fn") | Some("async") | Some("unsafe") | Some("extern")
                    ) =>
                {
                    m += 1
                }
                Some("extern") if header.get(m + 1).map(String::as_str) == Some("\"") => m += 3,
                _ => break,
            }
        }
        let kw = header.get(m).map(String::as_str).unwrap_or("");
        let name = header.get(m + 1).cloned().unwrap_or_default();
        let after_name = m + 2;
        let body_end = if terminator == "{" {
            after_group(t, j)
        } else {
            j + 1
        };

        match (terminator, kw) {
            ("{", "mod") => {
                if !is_test {
                    scan(t, j + 1, body_end - 1, &Ctx::Module, hidden || !is_pub, out);
                }
            }
            ("{", "fn") | (";", "fn") => {
                let generics = declared_generics(header.get(after_name..).unwrap_or(&[]));
                let mut skip = generics;
                if let Ctx::Impl(_, g) = ctx {
                    skip.extend(g.iter().cloned());
                }
                let sig = type_idents(header.get(after_name..).unwrap_or(&[]), &skip);
                if is_pub && !hidden && !is_test {
                    match ctx {
                        Ctx::Module => out.free_fns.push((name, sig)),
                        Ctx::Impl(self_ty, _) => out.impls.push((self_ty.clone(), sig)),
                    }
                }
            }
            ("{", "struct") | ("{", "union") if is_pub && !is_test => {
                let generics = declared_generics(header.get(after_name..).unwrap_or(&[]));
                let surface = public_fields(&t[j + 1..body_end - 1], &generics);
                out.defs.push(Def {
                    name,
                    surface,
                    hidden,
                });
            }
            ("{", "enum") if is_pub && !is_test => {
                let generics = declared_generics(header.get(after_name..).unwrap_or(&[]));
                let mut surface = type_idents(&t[j + 1..body_end - 1], &generics);
                surface.retain(|x| x != &name);
                out.defs.push(Def {
                    name,
                    surface,
                    hidden,
                });
            }
            ("{", "trait") if is_pub && !is_test => {
                let generics = declared_generics(header.get(after_name..).unwrap_or(&[]));
                let mut all: Vec<String> = header.get(after_name..).unwrap_or(&[]).to_vec();
                all.extend_from_slice(&t[j + 1..body_end - 1]);
                let mut surface = type_idents(&all, &generics);
                surface.retain(|x| x != &name);
                out.defs.push(Def {
                    name,
                    surface,
                    hidden,
                });
            }
            ("{", "impl") if !is_test => {
                // `impl<G> Type<..> {` is inherent; anything with a `for` before the brace is a trait impl
                let mut a = m + 1;
                let mut generics = BTreeSet::new();
                if header.get(a).map(String::as_str) == Some("<") {
                    generics = declared_generics(&header[a..]);
                    a = after_angle(header, a);
                }
                let rest = &header[a.min(header.len())..];
                let upto_where = rest.iter().position(|x| x == "where").unwrap_or(rest.len());
                let head = &rest[..upto_where];
                if !head.iter().any(|x| x == "for") {
                    let mut self_ty = String::new();
                    for x in head {
                        if x == "<" {
                            break;
                        }
                        if is_ident(x) {
                            self_ty = x.clone();
                        }
                    }
                    if !self_ty.is_empty() {
                        scan(
                            t,
                            j + 1,
                            body_end - 1,
                            &Ctx::Impl(self_ty, generics),
                            hidden,
                            out,
                        );
                    }
                }
            }
            (";", "use") if is_pub && !hidden && !is_test => {
                out.uses.push(header[m + 1..].to_vec());
            }
            (";", "mod") if is_pub && !is_test => out.mod_decls.push(name),
            (";", "struct") if is_pub && !is_test => {
                let generics = declared_generics(header.get(after_name..).unwrap_or(&[]));
                let surface = match header.iter().position(|x| x == "(") {
                    Some(p) => {
                        let e = after_group(header, p);
                        public_fields(&header[p + 1..e - 1], &generics)
                    }
                    None => Vec::new(),
                };
                out.defs.push(Def {
                    name,
                    surface,
                    hidden,
                });
            }
            (";", "type") if is_pub && !is_test && !matches!(ctx, Ctx::Impl(..)) => {
                let generics = declared_generics(header.get(after_name..).unwrap_or(&[]));
                let eq = header.iter().position(|x| x == "=").unwrap_or(header.len());
                let surface = type_idents(header.get(eq..).unwrap_or(&[]), &generics);
                out.defs.push(Def {
                    name,
                    surface,
                    hidden,
                });
            }
            (";", "const") if is_pub && !hidden && !is_test => {
                if let Ctx::Impl(self_ty, g) = ctx {
                    let eq = header.iter().position(|x| x == "=").unwrap_or(header.len());
                    out.impls
                        .push((self_ty.clone(), type_idents(&header[m + 1..eq], g)));
                }
            }
            _ => {}
        }
        i = body_end;
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// The workspace, and the analysis.
// ---------------------------------------------------------------------------------------------------------------------

struct Crate {
    name: String,
    files: BTreeMap<String, Items>,
}

struct Workspace {
    crates: BTreeMap<String, Crate>,
}

impl Workspace {
    /// `sources`: for each crate (name with underscores), its files as (path under `src`, text).
    fn from_sources(sources: &[(&str, Vec<(String, String)>)]) -> Workspace {
        let mut crates = BTreeMap::new();
        for (name, files) in sources {
            let mut parsed = BTreeMap::new();
            for (rel, text) in files {
                let t = tokens(text);
                let mut items = Items::default();
                scan(&t, 0, t.len(), &Ctx::Module, false, &mut items);
                parsed.insert(rel.clone(), items);
            }
            crates.insert(
                name.to_string(),
                Crate {
                    name: name.to_string(),
                    files: parsed,
                },
            );
        }
        Workspace { crates }
    }
}

fn module_segs(rel: &str) -> Vec<String> {
    let stem = rel.strip_suffix(".rs").unwrap_or(rel);
    let mut v: Vec<String> = stem.split('/').map(str::to_string).collect();
    if v.last().map(String::as_str) == Some("mod") || v == ["lib"] {
        v.pop();
    }
    v
}

fn find_module(c: &Crate, segs: &[String]) -> Option<String> {
    if segs.is_empty() {
        return c.files.contains_key("lib.rs").then(|| "lib.rs".to_string());
    }
    let base = segs.join("/");
    [format!("{base}.rs"), format!("{base}/mod.rs")]
        .into_iter()
        .find(|p| c.files.contains_key(p))
}

fn public_files(c: &Crate) -> Vec<String> {
    let mut seen = vec!["lib.rs".to_string()];
    let mut i = 0;
    while i < seen.len() {
        let rel = seen[i].clone();
        if let Some(items) = c.files.get(&rel) {
            for d in &items.mod_decls {
                let mut segs = module_segs(&rel);
                segs.push(d.clone());
                if let Some(child) = find_module(c, &segs)
                    && !seen.contains(&child)
                {
                    seen.push(child);
                }
            }
        }
        i += 1;
    }
    seen.retain(|f| c.files.contains_key(f));
    seen
}

/// The leaves of a `use` tree: each as its path segments.
fn use_leaves(t: &[String]) -> Vec<Vec<String>> {
    fn rec(t: &[String], prefix: &[String], out: &mut Vec<Vec<String>>) {
        let mut seg: Vec<String> = Vec::new();
        let mut i = 0;
        let mut local = prefix.to_vec();
        while i < t.len() {
            match t[i].as_str() {
                ":" => {}
                "{" => {
                    let e = after_group(t, i);
                    let inner = &t[i + 1..e - 1];
                    // split at the top-level commas
                    let (mut d, mut s) = (0i32, 0usize);
                    let mut parts: Vec<&[String]> = Vec::new();
                    for (j, x) in inner.iter().enumerate() {
                        match x.as_str() {
                            "{" => d += 1,
                            "}" => d -= 1,
                            "," if d == 0 => {
                                parts.push(&inner[s..j]);
                                s = j + 1;
                            }
                            _ => {}
                        }
                    }
                    parts.push(&inner[s..]);
                    for p in parts.into_iter().filter(|p| !p.is_empty()) {
                        let mut pre = local.clone();
                        pre.extend(seg.iter().cloned());
                        rec(p, &pre, out);
                    }
                    return;
                }
                "as" => {
                    // `X as Y`: the original name is what matters
                    break;
                }
                "*" => seg.push("*".to_string()),
                x if is_ident(x) => seg.push(x.to_string()),
                _ => {}
            }
            i += 1;
        }
        if !seg.is_empty() {
            local.extend(seg);
            out.push(local);
        }
    }
    let mut out = Vec::new();
    rec(t, &[], &mut out);
    out
}

struct Report {
    /// The type names (keys) exposed through `snora`.
    exposed: BTreeSet<String>,
    /// The workspace types seen in an exposed signature (and what they expose), with where first seen.
    checked: BTreeMap<String, String>,
    /// `checked` minus `exposed`.
    unnameable: BTreeMap<String, String>,
}

fn analyse(ws: &Workspace) -> Report {
    // the universe: public type names, and in which crates they are defined
    let mut names: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for c in ws.crates.values() {
        for it in c.files.values() {
            for d in it.defs.iter().filter(|d| !d.hidden) {
                names
                    .entry(d.name.clone())
                    .or_default()
                    .insert(c.name.clone());
            }
        }
    }
    let key = |name: &str, near: &str| -> String {
        match names.get(name) {
            Some(cs) if cs.len() > 1 => {
                let c = if cs.contains(near) {
                    near.to_string()
                } else {
                    cs.iter().next().unwrap().clone()
                };
                format!("{c}::{name}")
            }
            _ => name.to_string(),
        }
    };

    let mut exposed: BTreeSet<String> = BTreeSet::new();
    let mut fn_sigs: Vec<(String, Vec<String>, String)> = Vec::new(); // (crate, type names, label)
    let mut done_modules: BTreeSet<(String, String)> = BTreeSet::new();

    struct Walk<'a, K: Fn(&str, &str) -> String> {
        ws: &'a Workspace,
        key: &'a K,
    }
    impl<K: Fn(&str, &str) -> String> Walk<'_, K> {
        fn expose_module(
            &self,
            cname: &str,
            rel: &str,
            exposed: &mut BTreeSet<String>,
            fn_sigs: &mut Vec<(String, Vec<String>, String)>,
            done: &mut BTreeSet<(String, String)>,
        ) {
            if !done.insert((cname.to_string(), rel.to_string())) {
                return;
            }
            let c = &self.ws.crates[cname];
            let Some(items) = c.files.get(rel) else {
                return;
            };
            for d in items.defs.iter().filter(|d| !d.hidden) {
                exposed.insert((self.key)(&d.name, cname));
            }
            for (n, sig) in &items.free_fns {
                fn_sigs.push((cname.to_string(), sig.clone(), format!("fn {n}")));
            }
            for d in &items.mod_decls {
                let mut segs = module_segs(rel);
                segs.push(d.clone());
                if let Some(child) = find_module(c, &segs) {
                    self.expose_module(cname, &child, exposed, fn_sigs, done);
                }
            }
            for u in &items.uses {
                self.expose_use(cname, rel, u, exposed, fn_sigs, done);
            }
        }

        fn expose_use(
            &self,
            cur_crate: &str,
            cur_rel: &str,
            tokens: &[String],
            exposed: &mut BTreeSet<String>,
            fn_sigs: &mut Vec<(String, Vec<String>, String)>,
            done: &mut BTreeSet<(String, String)>,
        ) {
            for leaf in use_leaves(tokens) {
                let first = leaf[0].as_str();
                // which crate, and the path inside it
                let (cname, rest): (String, Vec<String>) = if self.ws.crates.contains_key(first) {
                    (first.to_string(), leaf[1..].to_vec())
                } else {
                    let here = &self.ws.crates[cur_crate];
                    let bm = module_segs(cur_rel);
                    let (base, tail): (Vec<String>, &[String]) = match first {
                        "crate" => (Vec::new(), &leaf[1..]),
                        "self" => (bm.clone(), &leaf[1..]),
                        "super" => (bm[..bm.len().saturating_sub(1)].to_vec(), &leaf[1..]),
                        _ => {
                            let mut a = bm.clone();
                            a.push(first.to_string());
                            if find_module(here, &a).is_some() {
                                (bm.clone(), &leaf[..])
                            } else {
                                (Vec::new(), &leaf[..])
                            }
                        }
                    };
                    let mut full = base;
                    full.extend(tail.iter().cloned());
                    (cur_crate.to_string(), full)
                };
                let c = &self.ws.crates[&cname];
                let Some(last) = rest.last() else { continue };
                if last == "*" {
                    if let Some(rel) = find_module(c, &rest[..rest.len() - 1]) {
                        self.expose_module(&cname, &rel, exposed, fn_sigs, done);
                    }
                } else if is_type_name(last) {
                    exposed.insert((self.key)(last, &cname));
                } else if is_ident(last) && last.chars().next().is_some_and(|ch| ch.is_lowercase())
                {
                    if let Some(rel) = find_module(c, &rest) {
                        self.expose_module(&cname, &rel, exposed, fn_sigs, done);
                    } else {
                        // a function: in its module's file, else anywhere in that crate, by name
                        let parent = find_module(c, &rest[..rest.len() - 1]);
                        let mut found = false;
                        let look = |rel: &str, found: &mut bool, fn_sigs: &mut Vec<(String, Vec<String>, String)>| {
                            if let Some(it) = c.files.get(rel) {
                                for (n, sig) in it.free_fns.iter().filter(|(n, _)| n == last) {
                                    fn_sigs.push((cname.clone(), sig.clone(), format!("fn {n}")));
                                    *found = true;
                                }
                            }
                        };
                        if let Some(p) = parent {
                            look(&p, &mut found, fn_sigs);
                        }
                        if !found {
                            for rel in c.files.keys() {
                                look(rel, &mut found, fn_sigs);
                            }
                        }
                    }
                }
            }
        }
    }
    let walk = Walk { ws, key: &key };

    let facade = &ws.crates["snora"];
    for rel in public_files(facade) {
        walk.expose_module("snora", &rel, &mut exposed, &mut fn_sigs, &mut done_modules);
    }

    // what a caller sees of each exposed or reached type
    let surfaces_of = |k: &str| -> Vec<(String, Vec<String>)> {
        let mut v = Vec::new();
        for c in ws.crates.values() {
            for it in c.files.values() {
                for d in it
                    .defs
                    .iter()
                    .filter(|d| !d.hidden && key(&d.name, &c.name) == k)
                {
                    v.push((c.name.clone(), d.surface.clone()));
                    for (selfty, sig) in &it.impls {
                        if selfty == &d.name {
                            v.push((c.name.clone(), sig.clone()));
                        }
                    }
                }
            }
        }
        // impl blocks may sit in another file of the same crate
        for c in ws.crates.values() {
            for it in c.files.values() {
                for (selfty, sig) in &it.impls {
                    let owned_here = c.files.values().any(|f| {
                        f.defs
                            .iter()
                            .any(|d| &d.name == selfty && !d.hidden && key(&d.name, &c.name) == k)
                    });
                    let in_same_file = it.defs.iter().any(|d| &d.name == selfty);
                    if owned_here && !in_same_file {
                        v.push((c.name.clone(), sig.clone()));
                    }
                }
            }
        }
        v
    };

    let mut checked: BTreeMap<String, String> = BTreeMap::new();
    let mut queue: Vec<(String, Vec<String>, String)> = fn_sigs;
    for k in exposed.clone() {
        for (c, s) in surfaces_of(&k) {
            queue.push((c, s, k.clone()));
        }
    }
    while let Some((near, idents, label)) = queue.pop() {
        for n in idents {
            if !names.contains_key(&n) {
                continue;
            }
            let k = key(&n, &near);
            if checked.contains_key(&k) {
                continue;
            }
            checked.insert(k.clone(), label.clone());
            for (c, s) in surfaces_of(&k) {
                queue.push((c, s, k.clone()));
            }
        }
    }
    let unnameable = checked
        .iter()
        .filter(|(k, _)| !exposed.contains(*k))
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect();
    Report {
        exposed,
        checked,
        unnameable,
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// The real workspace.
// ---------------------------------------------------------------------------------------------------------------------

fn rs_files(dir: &Path, base: &Path, out: &mut Vec<(String, PathBuf)>) {
    let mut entries: Vec<PathBuf> = std::fs::read_dir(dir)
        .unwrap_or_else(|e| panic!("cannot read {}: {e}", dir.display()))
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .collect();
    entries.sort();
    for p in entries {
        let name = p.file_name().unwrap().to_string_lossy().into_owned();
        if p.is_dir() {
            if name != "tests" && name != "benches" {
                rs_files(&p, base, out);
            }
        } else if name.ends_with(".rs") && name != "tests.rs" {
            let rel = p
                .strip_prefix(base)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/");
            out.push((rel, p));
        }
    }
}

fn real_workspace() -> Workspace {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../crates");
    let mut sources: Vec<(String, Vec<(String, String)>)> = Vec::new();
    let mut dirs: Vec<PathBuf> = std::fs::read_dir(&root)
        .expect("crates/")
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|d| d.join("Cargo.toml").is_file() && d.join("src/lib.rs").is_file())
        .collect();
    dirs.sort();
    for d in dirs {
        let name = d.file_name().unwrap().to_string_lossy().replace('-', "_");
        let src = d.join("src");
        let mut files = Vec::new();
        rs_files(&src, &src, &mut files);
        let texts = files
            .into_iter()
            .map(|(rel, p)| (rel, std::fs::read_to_string(p).expect("a source file")))
            .collect();
        sources.push((name, texts));
    }
    let borrowed: Vec<(&str, Vec<(String, String)>)> = sources
        .iter()
        .map(|(n, f)| (n.as_str(), f.clone()))
        .collect();
    Workspace::from_sources(&borrowed)
}

#[test]
fn every_type_in_a_public_signature_is_nameable_through_snora() {
    let report = analyse(&real_workspace());

    // The premise: the walk reached what `main` has. A parser that silently reads little would find nothing wrong.
    assert!(
        report.exposed.len() >= EXPOSED_FLOOR,
        "the walk found {} exposed types (floor {EXPOSED_FLOOR}): the parser is reading too little",
        report.exposed.len()
    );
    assert!(
        report.checked.len() >= CHECKED_FLOOR,
        "the walk checked {} signature types (floor {CHECKED_FLOOR}): the parser is reading too little",
        report.checked.len()
    );

    // ...and it reached the two types the audit found, which are only seen through a method's return and a field:
    // `Shortcuts::routes()` returns `ShortcutRoute`, and its `role` field is a `TargetRole`.
    for found_by_the_audit in ["ShortcutRoute", "TargetRole"] {
        assert!(
            report.checked.contains_key(found_by_the_audit),
            "the walk did not reach `{found_by_the_audit}` through a signature: the parser is not reading methods or fields"
        );
    }

    assert!(
        report.unnameable.is_empty(),
        "these types occur in a public signature (or are exposed by one) and cannot be named through `snora`; add them to a \
         `pub use` (as `snora::keyboard` does for `ShortcutRoute`): {:#?}",
        report.unnameable
    );
}

/// Today the walk exposes 52 types and checks 50. The floors sit below, so a type removed on purpose needs no edit here, and
/// a parser that loses most of the tree fails.
const EXPOSED_FLOOR: usize = 45;
const CHECKED_FLOOR: usize = 40;

// ---------------------------------------------------------------------------------------------------------------------
// The parser's own tests, on literal source: one per planted shape, and a control.
// ---------------------------------------------------------------------------------------------------------------------

fn one_crate_pair(snora_lib: &str, core_lib: &str) -> Workspace {
    Workspace::from_sources(&[
        ("snora", vec![("lib.rs".to_string(), snora_lib.to_string())]),
        (
            "snora_core",
            vec![("lib.rs".to_string(), core_lib.to_string())],
        ),
    ])
}

fn unnameable(snora_lib: &str, core_lib: &str) -> Vec<String> {
    analyse(&one_crate_pair(snora_lib, core_lib))
        .unnameable
        .keys()
        .cloned()
        .collect()
}

/// The shared core: `Shortcuts<M>` is exposed, `Digits` is exposed, `Hidden` is not.
const CORE_BASE: &str = "
pub struct Shortcuts<M> { pub f: M }
pub enum Digits { Tabs }
pub struct Hidden;
";
const SNORA_BASE: &str = "pub use snora_core::{Shortcuts, Digits};\n";

#[test]
fn the_planted_shapes_are_each_found_and_the_control_is_not() {
    // (shape, extra core source, extra snora source, the one type that must be reported)
    let cases: [(&str, &str, &str, &str); 9] = [
        (
            "a return on an exposed type's method",
            "impl<M> Shortcuts<M> { pub fn f(&self) -> Hidden { Hidden } }",
            "",
            "Hidden",
        ),
        (
            "a return of a free function of snora",
            "",
            "pub fn g() -> snora_core::Hidden { loop {} }",
            "Hidden",
        ),
        (
            "Option<Vec<T>>",
            "impl<M> Shortcuts<M> { pub fn f(&self) -> Option<Vec<Hidden>> { None } }",
            "",
            "Hidden",
        ),
        (
            "an `impl Fn(T)` parameter",
            "impl<M> Shortcuts<M> { pub fn f(&self, _x: impl Fn(Hidden)) {} }",
            "",
            "Hidden",
        ),
        (
            "a variant payload of an exposed enum",
            "pub enum Kind { A(Hidden) }",
            "pub use snora_core::Kind;",
            "Hidden",
        ),
        (
            "Box<dyn Trait>",
            "pub trait Tr {}\nimpl<M> Shortcuts<M> { pub fn f(&self) -> Option<Box<dyn Tr>> { None } }",
            "",
            "Tr",
        ),
        (
            "a public field of an exposed struct",
            "pub struct Holder { pub f: Hidden }",
            "pub use snora_core::Holder;",
            "Hidden",
        ),
        (
            "reached only through a type alias",
            "pub type Alias = Hidden;\nimpl<M> Shortcuts<M> { pub fn f(&self) -> Option<Alias> { None } }",
            "",
            "Alias",
        ),
        (
            "a type that is only a field of an unnameable type",
            "pub struct Route { pub role: Hidden }\nimpl<M> Shortcuts<M> { pub fn f(&self) -> Vec<Route> { vec![] } }",
            "",
            "Route",
        ),
    ];
    for (shape, core_extra, snora_extra, must) in cases {
        let found = unnameable(
            &format!("{SNORA_BASE}{snora_extra}"),
            &format!("{CORE_BASE}{core_extra}"),
        );
        assert!(
            found.iter().any(|f| f == must),
            "{shape}: `{must}` was not reported; found {found:?}"
        );
    }

    // the field-only case reports the field's type as well (that is how `TargetRole` was found)
    let both = unnameable(
        SNORA_BASE,
        &format!(
            "{CORE_BASE}pub struct Route {{ pub role: Hidden }}\nimpl<M> Shortcuts<M> {{ pub fn f(&self) -> Vec<Route> {{ vec![] }} }}"
        ),
    );
    assert!(
        both.contains(&"Route".to_string()) && both.contains(&"Hidden".to_string()),
        "{both:?}"
    );

    // the control, all exposed: a method returning an exposed type, a private field, a `pub(crate)` method and a generic named
    // like a type: nothing is reported
    let control = unnameable(
        &format!("{SNORA_BASE}pub use snora_core::{{Private, generic}};"),
        &format!(
            "{CORE_BASE}impl<M> Shortcuts<M> {{ pub fn digits(&self) -> Digits {{ Digits::Tabs }} pub(crate) fn h(&self) -> Hidden {{ Hidden }} }}\n\
             pub struct Private {{ f: Hidden }}\n\
             pub fn generic<Hidden>(x: Hidden) -> Hidden {{ x }}"
        ),
    );
    assert!(control.is_empty(), "the control reported {control:?}");
}

#[test]
fn a_reexport_of_the_type_makes_it_nameable_in_every_spelling() {
    let core =
        format!("{CORE_BASE}impl<M> Shortcuts<M> {{ pub fn f(&self) -> Hidden {{ Hidden }} }}");
    assert_eq!(unnameable(SNORA_BASE, &core), vec!["Hidden"]);
    for spelling in [
        "pub use snora_core::Hidden;",
        "pub use snora_core::{Hidden};",
        "pub use snora_core::{Digits as D, Hidden as H};",
        "pub mod m { pub use snora_core::Hidden; }",
    ] {
        let snora = format!("{SNORA_BASE}{spelling}");
        assert!(
            unnameable(&snora, &core).is_empty(),
            "`{spelling}` should name it"
        );
    }
}

#[test]
fn a_type_with_the_same_name_in_another_crate_is_not_the_exposed_one() {
    // `Notice` is exposed from `snora_widgets`; `snora_core` has its own `Notice`, used in a signature and not exposed.
    let ws = Workspace::from_sources(&[
        ("snora", vec![("lib.rs".to_string(), "pub use snora_widgets::Notice;\npub use snora_core::Shortcuts;".to_string())]),
        ("snora_core", vec![("lib.rs".to_string(), "pub struct Notice;\npub struct Shortcuts;\nimpl Shortcuts { pub fn n(&self) -> Notice { Notice } }".to_string())]),
        ("snora_widgets", vec![("lib.rs".to_string(), "pub struct Notice;".to_string())]),
    ]);
    let r = analyse(&ws);
    assert_eq!(
        r.unnameable.keys().cloned().collect::<Vec<_>>(),
        vec!["snora_core::Notice"]
    );
}

#[test]
fn a_reexported_module_exposes_its_items_and_a_reexported_function_its_signature() {
    let ws = Workspace::from_sources(&[
        (
            "snora",
            vec![(
                "lib.rs".to_string(),
                "pub use snora_core::focus;\npub use snora_core::make::build;".to_string(),
            )],
        ),
        (
            "snora_core",
            vec![
                (
                    "lib.rs".to_string(),
                    "pub mod focus;\npub mod make;\npub struct Orphan;".to_string(),
                ),
                (
                    "focus.rs".to_string(),
                    "pub struct Cycle;\npub fn next() -> Cycle { Cycle }".to_string(),
                ),
                (
                    "make.rs".to_string(),
                    "pub fn build() -> super::Orphan { super::Orphan }".to_string(),
                ),
            ],
        ),
    ]);
    let r = analyse(&ws);
    assert!(
        r.exposed.contains("Cycle"),
        "a module's types are exposed by `pub use module`"
    );
    assert_eq!(
        r.unnameable.keys().cloned().collect::<Vec<_>>(),
        vec!["Orphan"],
        "a function re-exported by name has its signature read"
    );
}

// ---------------------------------------------------------------------------------------------------------------------
// Coverage tranche 4, P45 (A3-086): every slot is a plain `Node`; no trait to implement.
// ---------------------------------------------------------------------------------------------------------------------

/// The text of `src` from the first `start` (in tokens joined by one space) to the next `{`, exclusive.
fn header_from(joined: &str, start: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut from = 0;
    while let Some(i) = joined[from..].find(start) {
        let i = from + i;
        let end = joined[i..].find('{').map_or(joined.len(), |e| i + e);
        out.push(joined[i..end].trim().to_owned());
        from = end;
    }
    out
}

/// **P45 (A3-086): every slot of `AppLayout` is an `iced::Element`, with no trait to implement.** The book: "Every slot is a
/// `Node` value of the same generic type — in practice, `iced::Element<'a, Message>` … without any wrapping trait or enum"
/// (`snora-core/src/layout.rs`, "Why no `PageContract`?"; `docs/src/reference/architecture.md`). Read from `layout.rs`'s source,
/// comments and strings out:
///
/// 1. **`Node` has no bound:** the struct's header is `pub struct AppLayout < Node , Message > where Message : Clone ,`, written
///    out, and every inherent `impl … AppLayout < Node , Message >` header has no `Node :`;
/// 2. **the slot-taking builders are exactly these, each taking the slot as written:** `header`, `side_bar`, `footer`,
///    `header_menu` and `context_menu` take `Node`; `dialog` takes `Dialog < Node , Message >`; `sheet` takes
///    `Sheet < Node , Message >` (a builder whose argument names `Node` in another shape, `impl Into<Node>` or a wrapper, fails);
/// 3. **and a layout with every one of those slots set from a plain `iced::Element`** (a `text`, nothing of snora's) renders
///    through `snora::render`: each slot's word is found.
///
/// A bound such as `Node: Clone` would stop compiling here (an `Element` is not `Clone`); a bound every `Element` meets would
/// compile everywhere, and only (1) sees it.
///
/// **What it would not catch:** a bound put on a method that is not a slot builder, a bound introduced through a trait impl
/// (`impl<Node: X> From<..> for AppLayout<Node, ..>`), and a new slot whose builder takes some other type: (2) fails only for a
/// builder that names `Node`.
#[test]
fn every_slot_is_a_plain_node_with_no_trait_to_implement() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../snora-core/src/layout.rs");
    let src = std::fs::read_to_string(&path).expect("snora-core/src/layout.rs");
    let joined = tokens(&src).join(" ");

    // 1. No bound on `Node`.
    let structs = header_from(&joined, "pub struct AppLayout <");
    assert_eq!(
        structs,
        vec!["pub struct AppLayout < Node , Message > where Message : Clone ,".to_owned()],
        "AppLayout's header has changed: `Node` must take no bound (A3-086: no trait to implement)"
    );
    let impls: Vec<String> = header_from(&joined, "impl <")
        .into_iter()
        .filter(|h| h.contains("AppLayout < Node , Message >") && !h.contains(" for "))
        .collect();
    assert!(
        !impls.is_empty(),
        "premise: AppLayout's inherent impl is found"
    );
    for h in &impls {
        assert!(
            !h.contains("Node :") && !h.contains("Node +"),
            "an inherent impl of AppLayout bounds `Node`: `{h}`"
        );
    }

    // 2. The slot builders and what each takes.
    let t: Vec<&str> = joined.split(' ').collect();
    let mut builders: BTreeMap<String, String> = BTreeMap::new();
    for i in 0..t.len().saturating_sub(8) {
        if t[i] == "pub"
            && t[i + 1] == "fn"
            && t[i + 3] == "("
            && t[i + 4] == "mut"
            && t[i + 5] == "self"
            && t[i + 6] == ","
        {
            // `name ( mut self , arg : TYPE )`: the type runs to the `)` that closes the list.
            let mut j = i + 9;
            let mut depth = 0i32;
            let mut ty = Vec::new();
            while j < t.len() {
                match t[j] {
                    "(" | "<" => depth += 1,
                    ")" if depth == 0 => break,
                    ")" | ">" => depth -= 1,
                    _ => {}
                }
                ty.push(t[j]);
                j += 1;
            }
            if ty.contains(&"Node") {
                builders.insert(t[i + 2].to_owned(), ty.join(" "));
            }
        }
    }
    let want: BTreeMap<String, String> = [
        ("header", "Node"),
        ("side_bar", "Node"),
        ("footer", "Node"),
        ("header_menu", "Node"),
        ("context_menu", "Node"),
        ("dialog", "Dialog < Node , Message >"),
        ("sheet", "Sheet < Node , Message >"),
    ]
    .into_iter()
    .map(|(a, b)| (a.to_owned(), b.to_owned()))
    .collect();
    assert_eq!(
        builders, want,
        "the builders that take a slot, and the type each takes, are not the plain `Node` ones the book describes"
    );

    // 3. Every slot from a plain `iced::Element`, through `snora::render`.
    #[derive(Debug, Clone)]
    enum Msg {}
    let plain = |w: &'static str| -> iced::Element<'static, Msg> { iced::widget::text(w).into() };
    let layout = snora::AppLayout::new(plain("body-word"))
        .header(plain("header-word"))
        .side_bar(plain("side-word"))
        .footer(plain("footer-word"))
        .header_menu(plain("menu-word"))
        .context_menu(plain("context-word"))
        .dialog(snora::Dialog::new(plain("dialog-word")))
        .sheet(snora::Sheet::new(plain("sheet-word")));
    let mut sim = iced_test::simulator(snora::render(layout));
    for w in [
        "body-word",
        "header-word",
        "side-word",
        "footer-word",
        "menu-word",
        "context-word",
        "dialog-word",
        "sheet-word",
    ] {
        assert!(
            sim.find(w).is_ok(),
            "a slot set from a plain iced text, `{w}`, is not in what snora::render drew"
        );
    }
}
