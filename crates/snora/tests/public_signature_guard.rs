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
///    `header_menu` and `context_menu` take `Node` and the message that closes it; `dialog` takes `Dialog < Node , Message >`; `sheet` takes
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
        ("header_menu", "Node , on_close : Message"),
        ("context_menu", "Node , on_close : Message"),
        (
            "dialog",
            "Dialog < Node , Message > , closes : Closes < Message >",
        ),
        (
            "sheet",
            "Sheet < Node , Message > , closes : Closes < Message >",
        ),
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
    enum Msg {
        Close,
    }
    let plain = |w: &'static str| -> iced::Element<'static, Msg> { iced::widget::text(w).into() };
    let layout = snora::AppLayout::new(plain("body-word"))
        .header(plain("header-word"))
        .side_bar(plain("side-word"))
        .footer(plain("footer-word"))
        .header_menu(plain("menu-word"), Msg::Close)
        .context_menu(plain("context-word"), Msg::Close)
        .dialog(
            snora::Dialog::new(plain("dialog-word")),
            snora::Closes::FromInside,
        )
        .sheet(
            snora::Sheet::new(plain("sheet-word")),
            snora::Closes::FromInside,
        );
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

// =====================================================================================================================
// Coverage tranche 4, commit 8: the public surface, by name (P61 to P69).
//
// The walk above reads **types** through signatures. These tests read **names**: which items each crate declares, with
// what visibility, under which attributes. They share one reader, below, which keeps the walk's lexer (comments and
// strings out) and adds what the walk does not record: every item's visibility, `#[deprecated]`, whether it is test
// code, the inline modules it sits in, and the self type of an `impl` member.
// =====================================================================================================================

/// How an item is visible: `pub`, `pub(..)` (crate, super, in path), or private.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Vis {
    Pub,
    Restricted,
    Private,
}

/// One item, as its source declares it.
#[derive(Debug, Clone)]
struct Decl {
    /// The keyword: `fn`, `struct`, `enum`, `trait`, `const`, `static`, `type`, `mod`, `use`, `impl`, `macro_rules` ..
    kind: String,
    /// The item's name; for an `impl`, its self type; for a `use`, empty.
    name: String,
    /// The self type, for a member of an `impl` block.
    owner: Option<String>,
    vis: Vis,
    /// Carries `#[deprecated(..)]`.
    deprecated: bool,
    /// Under `#[cfg(test)]` (or a `cfg` naming `test` other than `not(test)`), under `#[test]`, or inside such a module.
    test: bool,
    /// The tokens from the item's first attribute to the `{` or `;` that ends its header, exclusive.
    header: Vec<String>,
    /// The tokens inside its `{ .. }`, without the braces; empty for an item ended by `;`.
    body: Vec<String>,
    /// Where the item is in the file's tokens: from its first attribute to just past its end.
    span: (usize, usize),
}

/// A `cfg` attribute (the tokens from `[` to `]`) that names `test`, other than as `not(test)`.
fn cfg_names_test(attr: &[String]) -> bool {
    attr.get(1).map(String::as_str) == Some("cfg")
        && attr
            .iter()
            .enumerate()
            .any(|(i, x)| x == "test" && !(i >= 2 && attr[i - 1] == "(" && attr[i - 2] == "not"))
}

/// The self type of an `impl` header (the tokens after `impl`): the last name before the first `<`, after `for` if
/// there is one.
fn impl_self_type(after_impl: &[String]) -> String {
    let mut a = 0;
    if after_impl.first().map(String::as_str) == Some("<") {
        a = after_angle(after_impl, 0);
    }
    let rest = &after_impl[a.min(after_impl.len())..];
    let head = &rest[..rest.iter().position(|x| x == "where").unwrap_or(rest.len())];
    let head = match head.iter().position(|x| x == "for") {
        Some(p) => &head[p + 1..],
        None => head,
    };
    let mut self_ty = String::new();
    for x in head {
        if x == "<" {
            break;
        }
        if is_ident(x) {
            self_ty = x.clone();
        }
    }
    self_ty
}

/// Every item in `t`, with the items of inline modules and `impl` blocks after their container. `base` is the index of
/// `t[0]` in the file's tokens, for the spans.
fn walk_decls(t: &[String], base: usize, owner: Option<&str>, in_test: bool, out: &mut Vec<Decl>) {
    let mut i = 0;
    while i < t.len() {
        let start = i;
        let (mut depth, mut in_use) = (0i32, false);
        let mut j = i;
        while j < t.len() {
            match t[j].as_str() {
                "use" if depth == 0 => in_use = true,
                "(" | "[" => depth += 1,
                ")" | "]" => depth -= 1,
                "{" if in_use => depth += 1,
                "}" if in_use && depth > 0 => depth -= 1,
                "{" | ";" | "}" if depth == 0 => break,
                _ => {}
            }
            j += 1;
        }
        if j >= t.len() {
            break;
        }
        if t[j] == "}" {
            i = j + 1;
            continue;
        }
        let header = &t[start..j];
        let end = if t[j] == "{" {
            after_group(t, j)
        } else {
            j + 1
        };
        let body: &[String] = if t[j] == "{" { &t[j + 1..end - 1] } else { &[] };

        let (mut k, mut deprecated, mut test) = (0, false, in_test);
        while header.get(k).map(String::as_str) == Some("#") {
            let mut g = k + 1;
            if header.get(g).map(String::as_str) == Some("!") {
                g += 1;
            }
            let ge = after_group(header, g).min(header.len());
            let attr = &header[g..ge];
            match attr.get(1).map(String::as_str) {
                Some("deprecated") => deprecated = true,
                Some("test") if attr.len() == 3 => test = true,
                _ if cfg_names_test(attr) => test = true,
                _ => {}
            }
            k = ge;
        }
        let vis = match (
            header.get(k).map(String::as_str),
            header.get(k + 1).map(String::as_str),
        ) {
            (Some("pub"), Some("(")) => {
                k = after_group(header, k + 1);
                Vis::Restricted
            }
            (Some("pub"), _) => {
                k += 1;
                Vis::Pub
            }
            _ => Vis::Private,
        };
        let mut m = k;
        while let Some(x) = header.get(m).map(String::as_str) {
            let next = header.get(m + 1).map(String::as_str);
            match x {
                "const" | "async" | "unsafe" | "default"
                    if matches!(
                        next,
                        Some("fn" | "async" | "unsafe" | "extern" | "impl" | "trait")
                    ) =>
                {
                    m += 1
                }
                "extern" if next == Some("\"") => m += 3,
                _ => break,
            }
        }
        let kind = header.get(m).cloned().unwrap_or_default();
        let name = match kind.as_str() {
            "impl" => impl_self_type(&header[(m + 1).min(header.len())..]),
            "use" => String::new(),
            "macro_rules" => header.get(m + 2).cloned().unwrap_or_default(),
            _ => header.get(m + 1).cloned().unwrap_or_default(),
        };
        out.push(Decl {
            kind: kind.clone(),
            name: name.clone(),
            owner: owner.map(str::to_owned),
            vis,
            deprecated,
            test,
            header: header.to_vec(),
            body: body.to_vec(),
            span: (base + start, base + end),
        });
        match kind.as_str() {
            "mod" if t[j] == "{" => walk_decls(body, base + j + 1, None, test, out),
            "impl" if !name.is_empty() => walk_decls(body, base + j + 1, Some(&name), test, out),
            _ => {}
        }
        i = end;
    }
}

fn decls(t: &[String]) -> Vec<Decl> {
    let mut out = Vec::new();
    walk_decls(t, 0, None, false, &mut out);
    out
}

/// What a `pub use` makes visible: each leaf's path, and the name it is visible by (its alias, else its last segment).
fn use_names(after_use: &[String]) -> Vec<(Vec<String>, String)> {
    fn rec(t: &[String], prefix: &[String], out: &mut Vec<(Vec<String>, String)>) {
        let mut seg: Vec<String> = Vec::new();
        let mut alias = None;
        let mut i = 0;
        while i < t.len() {
            match t[i].as_str() {
                "{" => {
                    let e = after_group(t, i);
                    let inner = &t[i + 1..e - 1];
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
                    let mut pre = prefix.to_vec();
                    pre.extend(seg.iter().cloned());
                    for p in parts.into_iter().filter(|p| !p.is_empty()) {
                        rec(p, &pre, out);
                    }
                    return;
                }
                "as" => {
                    alias = t.get(i + 1).cloned();
                    break;
                }
                "*" => seg.push("*".to_owned()),
                x if is_ident(x) => seg.push(x.to_owned()),
                _ => {}
            }
            i += 1;
        }
        let mut path = prefix.to_vec();
        path.extend(seg);
        // `a::b::{self}` is `a::b` itself
        if path.last().map(String::as_str) == Some("self") {
            path.pop();
        }
        if let Some(last) = path.last().cloned() {
            out.push((path, alias.unwrap_or(last)));
        }
    }
    let mut out = Vec::new();
    rec(after_use, &[], &mut out);
    out
}

/// The tokens after `use` in a `use` item's header.
fn after_use(d: &Decl) -> &[String] {
    match d.header.iter().position(|x| x == "use") {
        Some(p) => &d.header[p + 1..],
        None => &[],
    }
}

/// The public fields of a struct body: name and type tokens (`pub(..)` fields are not public).
fn pub_fields(body: &[String]) -> Vec<(String, Vec<String>)> {
    let mut out = Vec::new();
    let (mut depth, mut start) = (0i32, 0usize);
    let mut fields: Vec<&[String]> = Vec::new();
    for (j, tk) in body.iter().enumerate() {
        match tk.as_str() {
            "(" | "[" | "{" | "<" => depth += 1,
            ")" | "]" | "}" | ">" => depth -= 1,
            "," if depth == 0 => {
                fields.push(&body[start..j]);
                start = j + 1;
            }
            _ => {}
        }
    }
    fields.push(&body[start..]);
    for f in fields {
        let mut k = 0;
        while f.get(k).map(String::as_str) == Some("#") {
            k = after_group(f, k + 1);
        }
        if f.get(k).map(String::as_str) == Some("pub")
            && f.get(k + 1).map(String::as_str) != Some("(")
            && f.get(k + 2).map(String::as_str) == Some(":")
        {
            out.push((f[k + 1].clone(), f[k + 3..].to_vec()));
        }
    }
    out
}

/// The tokens of a `fn` header's parameter list, without the parentheses.
fn fn_params(header: &[String]) -> &[String] {
    let Some(f) = header.iter().position(|x| x == "fn") else {
        return &[];
    };
    let mut p = f + 2;
    if header.get(p).map(String::as_str) == Some("<") {
        p = after_angle(header, p);
    }
    if header.get(p).map(String::as_str) != Some("(") {
        return &[];
    }
    let e = after_group(header, p);
    &header[p + 1..e - 1]
}

/// The tokens of a `fn` header's return type: after `->`, up to `where` (empty when it returns `()`).
fn fn_return(header: &[String]) -> Vec<String> {
    let Some(f) = header.iter().position(|x| x == "fn") else {
        return Vec::new();
    };
    let mut p = f + 2;
    if header.get(p).map(String::as_str) == Some("<") {
        p = after_angle(header, p);
    }
    let e = after_group(header, p);
    let rest = &header[e.min(header.len())..];
    match rest.first().map(String::as_str) {
        Some("->") => rest[1..]
            .iter()
            .take_while(|x| *x != "where")
            .cloned()
            .collect(),
        _ => Vec::new(),
    }
}

/// One source file of one crate, read.
struct Src {
    /// The crate's name with underscores.
    krate: String,
    /// The path under the crate's `src`.
    rel: String,
    tokens: Vec<String>,
    decls: Vec<Decl>,
    /// Test code as a whole: declared by a `mod` under a test `cfg`, or by such a file.
    test: bool,
    /// The file as written, comments and strings included (P67 reads its doc text).
    text: String,
}

impl Src {
    fn new(krate: &str, rel: &str, text: &str) -> Src {
        let tokens = tokens(text);
        let decls = decls(&tokens);
        Src {
            krate: krate.to_owned(),
            rel: rel.to_owned(),
            tokens,
            decls,
            test: false,
            text: text.to_owned(),
        }
    }

    /// The items a caller of this crate could name: `pub`, and not test code.
    fn public(&self) -> impl Iterator<Item = &Decl> {
        self.decls
            .iter()
            .filter(move |d| !self.test && d.vis == Vis::Pub && !d.test)
    }
}

/// Mark the files that are test code: a file a `mod` under a test `cfg` declares, and every file a test file declares.
fn mark_test_files(files: &mut [Src]) {
    loop {
        let mut found: Vec<(String, String)> = Vec::new();
        for f in files.iter() {
            for d in f
                .decls
                .iter()
                .filter(|d| d.kind == "mod" && d.body.is_empty())
            {
                if f.test || d.test {
                    let mut segs = module_segs(&f.rel);
                    segs.push(d.name.clone());
                    let b = segs.join("/");
                    found.push((f.krate.clone(), format!("{b}.rs")));
                    found.push((f.krate.clone(), format!("{b}/mod.rs")));
                }
            }
        }
        let mut changed = false;
        for f in files.iter_mut() {
            if !f.test && found.iter().any(|(k, r)| *k == f.krate && *r == f.rel) {
                f.test = true;
                changed = true;
            }
        }
        if !changed {
            return;
        }
    }
}

/// Every `.rs` file under each crate's `src`, read, with test files marked.
fn crate_sources() -> Vec<Src> {
    fn walk(dir: &Path, base: &Path, out: &mut Vec<(String, PathBuf)>) {
        let mut entries: Vec<PathBuf> = std::fs::read_dir(dir)
            .unwrap_or_else(|e| panic!("cannot read {}: {e}", dir.display()))
            .filter_map(|e| e.ok())
            .map(|e| e.path())
            .collect();
        entries.sort();
        for p in entries {
            if p.is_dir() {
                walk(&p, base, out);
            } else if p.extension().is_some_and(|x| x == "rs") {
                let rel = p
                    .strip_prefix(base)
                    .unwrap()
                    .to_string_lossy()
                    .replace('\\', "/");
                out.push((rel, p));
            }
        }
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../crates");
    let mut dirs: Vec<PathBuf> = std::fs::read_dir(&root)
        .expect("crates/")
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|d| d.join("Cargo.toml").is_file() && d.join("src/lib.rs").is_file())
        .collect();
    dirs.sort();
    let mut files = Vec::new();
    for d in dirs {
        let krate = d.file_name().unwrap().to_string_lossy().replace('-', "_");
        let src = d.join("src");
        let mut found = Vec::new();
        walk(&src, &src, &mut found);
        for (rel, p) in found {
            let text = std::fs::read_to_string(&p).expect("a source file");
            files.push(Src::new(&krate, &rel, &text));
        }
    }
    mark_test_files(&mut files);
    files
}

fn source<'s>(files: &'s [Src], krate: &str, rel: &str) -> &'s Src {
    files
        .iter()
        .find(|f| f.krate == krate && f.rel == rel)
        .unwrap_or_else(|| panic!("{krate}/src/{rel} was not read"))
}

/// The names a file makes public at its own level (not in its inline modules): `pub use` names, `pub mod`, `pub` items.
fn top_level_names(f: &Src) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    let nested: Vec<(usize, usize)> = f
        .decls
        .iter()
        .filter(|d| d.kind == "mod" && !d.body.is_empty())
        .map(|d| d.span)
        .collect();
    for d in f.public() {
        let inside = nested.iter().any(|&(a, b)| a < d.span.0 && d.span.1 <= b);
        if inside || d.owner.is_some() {
            continue;
        }
        if d.kind == "use" {
            names.extend(use_names(after_use(d)).into_iter().map(|(_, n)| n));
        } else if !d.name.is_empty() {
            names.insert(d.name.clone());
        }
    }
    names
}

fn names(list: &[&str]) -> BTreeSet<String> {
    list.iter().map(|s| (*s).to_owned()).collect()
}

// ---------------------------------------------------------------------------------------------------------------------
// The reader's own tests, on literal source.
// ---------------------------------------------------------------------------------------------------------------------

/// The reader tells `pub` from `pub(crate)` and private, sees `#[deprecated]`, a test `cfg` (also `all(test, ..)`, not
/// `not(test)`), `#[test]`, an inline module's items, an `impl` member's self type, and a `use`'s alias.
#[test]
fn the_name_reader_reads_visibility_attributes_and_owners() {
    let f = Src::new(
        "x",
        "lib.rs",
        "#[deprecated(note = \"pub fn hidden_in_a_string() {}\")]\n\
         pub struct Old;\n\
         // pub fn in_a_comment() {}\n\
         pub(crate) const INNER: u8 = 1;\n\
         const PRIVATE: u8 = 2;\n\
         #[cfg(all(test, feature = \"design\"))]\n\
         pub fn only_in_tests() {}\n\
         #[cfg(not(test))]\n\
         pub fn never_in_tests() {}\n\
         pub mod inner { pub fn nested() {} #[test] fn a_test() {} }\n\
         impl<'a, T: Clone> Old where T: 'a { pub fn method(&self) -> u8 { 0 } pub(crate) fn private_method(&self) {} }\n\
         impl std::fmt::Debug for Old { fn fmt(&self, _: &mut std::fmt::Formatter) -> std::fmt::Result { Ok(()) } }\n\
         pub use crate::inner::{nested as renamed, self};\n",
    );
    let got: Vec<String> = f
        .decls
        .iter()
        .map(|d| {
            format!(
                "{} {}{} {:?}{}{}",
                d.kind,
                d.owner
                    .as_deref()
                    .map(|o| format!("{o}::"))
                    .unwrap_or_default(),
                d.name,
                d.vis,
                if d.deprecated { " deprecated" } else { "" },
                if d.test { " test" } else { "" },
            )
        })
        .collect();
    assert_eq!(
        got,
        vec![
            "struct Old Pub deprecated",
            "const INNER Restricted",
            "const PRIVATE Private",
            "fn only_in_tests Pub test",
            "fn never_in_tests Pub",
            "mod inner Pub",
            "fn nested Pub",
            "fn a_test Private test",
            "impl Old Private",
            "fn Old::method Pub",
            "fn Old::private_method Restricted",
            "impl Old Private",
            "fn Old::fmt Private",
            "use  Pub",
        ],
        "the reader's items"
    );
    assert_eq!(
        top_level_names(&f),
        names(&["Old", "inner", "never_in_tests", "renamed"]),
        "the names the file makes public at its own level: a nested item, a test item and a method are not; an alias is \
         visible by the alias (and `self` in a `use` list is the module's own path)"
    );
}

// ---------------------------------------------------------------------------------------------------------------------
// P61: the removed names stay removed.
// ---------------------------------------------------------------------------------------------------------------------

/// A public name that was removed: in which crate it is looked for (`None`: every crate), on which self type (`None`: a
/// free item, a field or a `use` anywhere), and when it went.
struct Removed {
    krate: Option<&'static str>,
    owner: Option<&'static str>,
    name: &'static str,
    went: &'static str,
}

const REMOVED: &[Removed] = &[
    Removed {
        krate: Some("snora_design"),
        owner: None,
        name: "Emphasis",
        went: "0.45.0 (RFC-095)",
    },
    Removed {
        krate: Some("snora_design"),
        owner: None,
        name: "Size",
        went: "0.45.0 (RFC-095); it also shadowed iced::Size",
    },
    Removed {
        krate: None,
        owner: None,
        name: "sweep_expired",
        went: "0.57.0",
    },
    Removed {
        krate: None,
        owner: Some("ToastLifetime"),
        name: "DEFAULT",
        went: "0.57.0 (deprecated in 0.54.0)",
    },
    Removed {
        krate: None,
        owner: None,
        name: "on_toast_hover",
        went: "0.59.0",
    },
    Removed {
        krate: None,
        owner: None,
        name: "ToastHover",
        went: "0.59.0",
    },
    Removed {
        krate: None,
        owner: Some("Holds"),
        name: "hover",
        went: "0.59.0",
    },
    Removed {
        krate: None,
        owner: None,
        name: "dismiss_on_escape",
        went: "0.60.0 (deprecated in 0.57.0)",
    },
    Removed {
        krate: None,
        owner: None,
        name: "next_zone",
        went: "0.64.0 (deprecated in 0.61.0, RFC-126)",
    },
    Removed {
        krate: None,
        owner: None,
        name: "FocusZone",
        went: "0.64.0 (deprecated in 0.61.0, RFC-126)",
    },
    Removed {
        krate: None,
        owner: None,
        name: "ZonePresence",
        went: "0.64.0 (deprecated in 0.61.0, RFC-126)",
    },
    Removed {
        krate: None,
        owner: Some("AppLayout"),
        name: "on_toast_attention",
        went: "0.73.0 (deprecated in 0.70.0, RFC-148): the method and the field",
    },
    Removed {
        krate: None,
        owner: None,
        name: "ToastAttention",
        went: "0.73.0 (deprecated in 0.70.0, RFC-148)",
    },
    Removed {
        krate: None,
        owner: Some("Toast"),
        name: "with_created_at",
        went: "0.73.0 (deprecated in 0.70.0, RFC-148)",
    },
    Removed {
        krate: None,
        owner: Some("Toast"),
        name: "is_expired",
        went: "0.73.0 (deprecated in 0.70.0, RFC-148)",
    },
    Removed {
        krate: Some("snora"),
        owner: None,
        name: "subscription",
        went: "0.73.0 (deprecated in 0.70.0, RFC-148): the toast tick, `toast::subscription`",
    },
    Removed {
        krate: None,
        owner: None,
        name: "Holds",
        went: "0.73.0 (deprecated in 0.70.0, RFC-148)",
    },
    Removed {
        krate: None,
        owner: Some("Holds"),
        name: "attend",
        went: "0.73.0 (deprecated in 0.70.0, RFC-148)",
    },
    Removed {
        krate: None,
        owner: Some("Holds"),
        name: "sweep",
        went: "0.73.0 (deprecated in 0.70.0, RFC-148)",
    },
];

/// Each removed name that `files` declare public again: as an item, an `impl` member, a `pub` field of a struct, or a
/// name a `pub use` makes visible (its alias, or a path through it).
fn removed_names_present(files: &[Src]) -> Vec<String> {
    let mut hits = Vec::new();
    for r in REMOVED {
        for f in files
            .iter()
            .filter(|f| r.krate.is_none_or(|k| k == f.krate))
        {
            for d in f.public() {
                let hit = match (d.kind.as_str(), r.owner) {
                    ("use", None) => use_names(after_use(d))
                        .iter()
                        .any(|(path, n)| n == r.name || path.iter().any(|s| s == r.name)),
                    ("struct", owner) => {
                        (owner.is_none() && d.owner.is_none() && d.name == r.name)
                            || pub_fields(&d.body)
                                .iter()
                                .any(|(n, _)| n == r.name && owner.is_none_or(|o| o == d.name))
                    }
                    (_, None) => d.owner.is_none() && d.name == r.name,
                    (_, Some(o)) => d.owner.as_deref() == Some(o) && d.name == r.name,
                };
                if hit {
                    let o = r.owner.map(|o| format!("{o}::")).unwrap_or_default();
                    hits.push(format!(
                        "{o}{} (removed in {}): {}/src/{}",
                        r.name, r.went, f.krate, f.rel
                    ));
                }
            }
        }
    }
    hits
}

/// **P61 (A3-068, A3-069, A3-070, A3-071, A3-073, A3-081, C1-V22, C1-A26, C1-A27, C1-V08, C1-V10, A1-078). The removed
/// names stay removed.** The records (`changelog/`, the migration guides, and the source's own notes, such as
/// `snora-design/src/variants.rs`: "`Emphasis` and `Size` were removed in 0.45.0 (RFC-095)", and `snora/src/lib.rs`:
/// "`FocusZone`, `ZonePresence` and `next_zone` were **removed in 0.64.0**") say each of these is gone. Read from every
/// crate's source, comments, strings and test code out, none is public again, under any of its forms: the table
/// `REMOVED` above, written out.
///
/// **And the crate:** `snora-interaction` was renamed from `snora-control` in 0.57.0. No manifest under `crates/` is named
/// `snora-control` or depends on it under that name, and `snora-interaction`'s package name is `snora-interaction`.
///
/// (A1-078 and C1-A26 also held that the 0.70 replacements were deprecated, not live. That half ended in 0.73.0, when they
/// were removed and their names moved to `REMOVED`.)
///
/// Each removed name is shown caught by the reader on a planted literal source in
/// `each_removed_name_is_caught_by_the_reader_on_a_planted_source`.
///
/// **What it would not catch:** a name generated by a macro; an item revived under another name; a removed name
/// re-introduced as an enum variant; a revived `Emphasis` or `Size` in a crate other than `snora-design` (those two are
/// common words, so they are looked for where they lived).
#[test]
fn the_removed_names_stay_removed() {
    let files = crate_sources();
    let hits = removed_names_present(&files);
    assert!(
        hits.is_empty(),
        "these removed names are public again; a removal is recorded in the changelog and the migration guide, so \
         bringing one back needs a decision, not an edit: {hits:#?}"
    );

    // The crate's old name, in the manifests: as a package name, a dependency key or a `package =` rename.
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut manifests: Vec<PathBuf> = std::fs::read_dir(root.join("crates"))
        .expect("crates/")
        .filter_map(|e| e.ok())
        .map(|e| e.path().join("Cargo.toml"))
        .filter(|p| p.is_file())
        .collect();
    manifests.push(root.join("Cargo.toml"));
    manifests.sort();
    let mut old_name = Vec::new();
    for m in &manifests {
        let text = std::fs::read_to_string(m).expect("a manifest");
        for (n, line) in text.lines().enumerate() {
            let code = line.split('#').next().unwrap_or("").trim();
            let key = code.split('=').next().unwrap_or("").trim();
            let value = code.split_once('=').map(|(_, v)| v.trim()).unwrap_or("");
            let old = |s: &str| {
                let s = s.trim_matches(|c| c == '"' || c == '[' || c == ']');
                s == "snora-control" || s == "snora_control" || s.ends_with(".snora-control")
            };
            if old(key) || ((key == "name" || key == "package") && old(value)) {
                old_name.push(format!("{}:{}: {line}", m.display(), n + 1));
            }
        }
    }
    assert!(
        old_name.is_empty(),
        "a manifest names the crate by its old name `snora-control` (renamed to `snora-interaction` in 0.57.0): \
         {old_name:#?}"
    );
    let interaction = std::fs::read_to_string(root.join("crates/snora-interaction/Cargo.toml"))
        .expect("snora-interaction's manifest");
    let package_name = interaction
        .lines()
        .map(|l| l.split('#').next().unwrap_or("").trim())
        .find(|l| l.split('=').next().map(str::trim) == Some("name"))
        .map(|l| l.split_once('=').unwrap().1.trim().to_owned());
    assert_eq!(
        package_name.as_deref(),
        Some("\"snora-interaction\""),
        "crates/snora-interaction's package name"
    );
}

/// P61's reader, on one planted source per removed name: each is caught, and only it. A control source names every one
/// of them where a caller cannot reach it (a comment, a string, `pub(crate)`, a test module, a private `impl` member).
#[test]
fn each_removed_name_is_caught_by_the_reader_on_a_planted_source() {
    let planted: [(&str, &str); 19] = [
        ("snora_design", "pub enum Emphasis { Low, High }"),
        ("snora_design", "pub use crate::variants::Size;"),
        ("snora", "pub mod toast { pub fn sweep_expired() {} }"),
        (
            "snora_core",
            "impl ToastLifetime { pub const DEFAULT: Self = Self::Persistent; }",
        ),
        (
            "snora_core",
            "pub struct AppLayout<M> { pub on_toast_hover: Option<M> }",
        ),
        (
            "snora_core",
            "#[derive(Debug)] pub enum ToastHover { Entered }",
        ),
        (
            "snora",
            "impl Holds { pub fn hover(&mut self, id: u64) {} }",
        ),
        ("snora", "pub fn dismiss_on_escape<M>(m: M) -> M { m }"),
        ("snora_core", "pub mod focus { pub fn next_zone() {} }"),
        ("snora", "pub use snora_core::focus::FocusZone as Zone;"),
        ("snora_core", "pub struct ZonePresence;"),
        (
            "snora_core",
            "impl<N, M> AppLayout<N, M> { pub fn on_toast_attention(mut self, f: M) -> Self { self } }",
        ),
        ("snora_core", "pub use toast::ToastAttention;"),
        (
            "snora_core",
            "impl<M: Clone> Toast<M> { pub fn with_created_at(mut self) -> Self { self } }",
        ),
        (
            "snora_core",
            "impl<M: Clone> Toast<M> { pub fn is_expired(&self) -> bool { false } }",
        ),
        ("snora", "pub mod toast { pub fn subscription() {} }"),
        ("snora", "pub struct Holds { _private: () }"),
        (
            "snora",
            "impl Holds { pub fn attend(&mut self, id: u64) {} }",
        ),
        ("snora", "impl Holds { pub fn sweep(&mut self) {} }"),
    ];
    assert_eq!(
        planted.len(),
        REMOVED.len(),
        "one planted source per removed name"
    );
    for ((krate, text), r) in planted.iter().zip(REMOVED) {
        let hits = removed_names_present(&[Src::new(krate, "lib.rs", text)]);
        assert_eq!(
            hits.len(),
            1,
            "the planted `{text}` should be caught as `{}` alone: {hits:?}",
            r.name
        );
        assert!(
            hits[0].starts_with(&format!(
                "{}{} ",
                r.owner.map(|o| format!("{o}::")).unwrap_or_default(),
                r.name
            )),
            "the planted `{text}` was caught as another name: {hits:?}"
        );
    }
    let control = "// pub fn sweep_expired() {}\n\
                   /// `ZonePresence` and `FocusZone` were removed.\n\
                   pub const NOTE: &str = \"pub fn next_zone() {}\";\n\
                   pub(crate) fn dismiss_on_escape() {}\n\
                   #[cfg(test)] mod tests { pub fn on_toast_hover() {} pub struct ToastHover; }\n\
                   impl Holds { fn hover(&self) {} fn attend(&mut self) {} fn sweep(&mut self) {} }\n\
                   pub(crate) fn subscription() {} pub(crate) struct ToastAttention;\n\
                   impl Toast { pub(crate) fn with_created_at(self) {} fn is_expired(&self) {} }\n\
                   impl AppLayout { fn on_toast_attention(self) {} }\n\
                   impl Other { pub const DEFAULT: u8 = 0; }\n\
                   pub struct Sized { pub size: u8 }";
    for krate in ["snora", "snora_core", "snora_design"] {
        assert_eq!(
            removed_names_present(&[Src::new(krate, "lib.rs", control)]),
            Vec::<String>::new(),
            "the control source names the removed names only where no caller reaches them"
        );
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// P62: `snora_widgets::design` has no `style` or `theme`, and `snora-widgets` re-exports nothing of `snora_style`.
// ---------------------------------------------------------------------------------------------------------------------

/// **P62 (B1-021, C1-A22). `snora_widgets::design::{style, theme}` stay removed (RFC-056).** `snora-widgets/src/design.rs`
/// declares exactly the public modules `button`, `card`, `notice`, `chip`, `progress`, `form` and `widget`, and makes
/// visible no name `style` or `theme` (a module, a `use` or an item); and no file of `snora-widgets` has a `pub use` of
/// `snora_style`. The style functions are reached as `snora::design::style` (the facade), not through the widgets crate
/// (`design.rs`: "the style functions these widgets are built on — is `snora_style`, not this module").
///
/// **What it would not catch:** a `pub mod style` declared in another file of `snora-widgets` (only `design.rs`'s own
/// level is read for the two names; the `snora_style` re-export is looked for in every file); a re-export of a
/// `snora_style` item through an intermediate private `use` and a `pub use` of that.
#[test]
fn snora_widgets_design_has_no_style_or_theme() {
    let files = crate_sources();
    let design = source(&files, "snora_widgets", "design.rs");
    let mods: BTreeSet<String> = design
        .public()
        .filter(|d| d.kind == "mod" && d.owner.is_none())
        .map(|d| d.name.clone())
        .collect();
    assert_eq!(
        mods,
        names(&[
            "button", "card", "chip", "form", "notice", "progress", "widget"
        ]),
        "snora_widgets::design's public modules (RFC-056 removed `style` and `theme`)"
    );
    let visible = top_level_names(design);
    for gone in ["style", "theme"] {
        assert!(
            !visible.contains(gone),
            "snora_widgets::design makes `{gone}` visible again; RFC-056 removed it (the style functions are \
             `snora::design::style`)"
        );
    }
    let reexports: Vec<String> = files
        .iter()
        .filter(|f| f.krate == "snora_widgets")
        .flat_map(|f| {
            f.public()
                .filter(|d| d.kind == "use" && after_use(d).iter().any(|x| x == "snora_style"))
                .map(move |d| format!("src/{}: {}", f.rel, d.header.join(" ")))
        })
        .collect();
    assert!(
        reexports.is_empty(),
        "snora-widgets re-exports snora_style (RFC-056 took that path away): {reexports:#?}"
    );
}

// ---------------------------------------------------------------------------------------------------------------------
// P63: what `snora` re-exports, as exact sets.
// ---------------------------------------------------------------------------------------------------------------------

/// **P63 (C1-A08, C1-A28, C1-A41, A1-024). An application depends on `snora` alone, and the re-exports are exactly these.**
/// The sentences (`docs/src/reference/architecture.md`, "`snora` — engine"): "Re-exports of `snora-widgets` (when the
/// `widgets` feature is on): its widgets under `snora::widget`, and `snora::direction`, `snora::style`, `snora::lucide` (with
/// `lucide-icons` too) and the five form controls (`checkbox`, `toggler`, `radio_group`, `select`, `slider` and their
/// types) at the crate root"; and "No data-table or chart components" (C1-A41). Read from the source:
///
/// 1. **every public type of `snora-core` is exposed by `snora`** (the walk above, which follows every `pub use`);
/// 2. **`snora::widget` makes visible exactly** `SideBarLabels`, `app_breadcrumb`, `app_footer`, `app_header`,
///    `app_side_bar`, `app_side_bar_with`, `app_tab_bar`, `context_menu`, `icon` (a module of `icon_element` and `icon_element_sized`),
///    `icon_element`, `icon_element_sized` and `render_menu`, written out: an addition fails too, so a data table or a
///    chart cannot arrive without a decision;
/// 3. **`snora`'s root re-exports from `snora-widgets` exactly** `direction`, `style`, `lucide`, and `Checkbox`,
///    `RadioGroup`, `Select`, `Slider`, `Toggler`, `checkbox`, `radio_group`, `select`, `slider`, `toggler`;
/// 4. **every public name at `snora-widgets`' root is reached by a `pub use` in `snora`** (A1-024: "`snora` re-exports
///    everything"), by a path through it.
///
/// **What it would not catch:** a type `snora-core` declares public in a private module and never re-exports (it is not
/// a public type of `snora-core` either, and the walk does not see it as one only if its name is used elsewhere); (4)
/// counts a module as reached when any path through it is re-exported, not every item in it.
#[test]
fn snora_re_exports_exactly_these() {
    let files = crate_sources();

    // 1. Every public type of snora-core, exposed by snora.
    let report = analyse(&real_workspace());
    let core_types: BTreeSet<String> = files
        .iter()
        .filter(|f| f.krate == "snora_core")
        .flat_map(|f| f.public())
        .filter(|d| {
            matches!(
                d.kind.as_str(),
                "struct" | "enum" | "trait" | "type" | "union"
            )
        })
        .filter(|d| d.owner.is_none())
        .map(|d| d.name.clone())
        .collect();
    assert!(
        core_types.len() >= 25,
        "premise: snora-core's public types were read ({} found; 31 on the day this was written)",
        core_types.len()
    );
    let missing: Vec<&String> = core_types
        .iter()
        .filter(|n| {
            !report.exposed.contains(*n) && !report.exposed.contains(&format!("snora_core::{n}"))
        })
        .collect();
    assert!(
        missing.is_empty(),
        "these public types of snora-core are not exposed by snora, so an application that depends on snora alone \
         cannot name them: {missing:?}"
    );

    // 2. snora::widget, exactly.
    let widget = source(&files, "snora", "widget.rs");
    assert_eq!(
        top_level_names(widget),
        names(&[
            "SideBarLabels",
            "app_breadcrumb",
            "app_footer",
            "app_header",
            "app_side_bar",
            "app_side_bar_with",
            "app_tab_bar",
            "context_menu",
            "icon",
            "icon_element",
            "icon_element_sized",
            "render_menu",
        ]),
        "snora::widget's names: a widget added or dropped here is a change to the documented set (architecture.md; \
         C1-A41: no data-table or chart components)"
    );
    let icon_mod = widget
        .decls
        .iter()
        .find(|d| d.kind == "mod" && d.name == "icon")
        .expect("snora::widget::icon");
    let icon_names: BTreeSet<String> = widget
        .public()
        .filter(|d| d.kind == "use" && icon_mod.span.0 < d.span.0 && d.span.1 <= icon_mod.span.1)
        .flat_map(|d| use_names(after_use(d)).into_iter().map(|(_, n)| n))
        .collect();
    assert_eq!(
        icon_names,
        names(&["icon_element", "icon_element_sized"]),
        "snora::widget::icon's names"
    );

    // 3. snora's root re-exports from snora-widgets, exactly.
    let lib = source(&files, "snora", "lib.rs");
    let from_widgets: BTreeSet<String> = lib
        .public()
        .filter(|d| d.kind == "use" && d.owner.is_none())
        .flat_map(|d| use_names(after_use(d)))
        .filter(|(path, _)| path.first().map(String::as_str) == Some("snora_widgets"))
        .map(|(_, n)| n)
        .collect();
    assert_eq!(
        from_widgets,
        names(&[
            "Checkbox",
            "RadioGroup",
            "Select",
            "Slider",
            "TextInput",
            "Toggler",
            "checkbox",
            "direction",
            "lucide",
            "radio_group",
            "select",
            "slider",
            "style",
            "text_input",
            "toggler",
        ]),
        "the names snora's root re-exports from snora-widgets (architecture.md: direction, style, lucide, the five form \
         controls with their types, and the text input from 0.74)"
    );
    assert!(
        lib.public().any(|d| d.kind == "mod" && d.name == "widget"),
        "snora::widget is a public module of snora"
    );

    // 4. Every public name at snora-widgets' root, reached through snora.
    let widgets_root = top_level_names(source(&files, "snora_widgets", "lib.rs"));
    for premise in ["app_header", "design", "direction", "style"] {
        assert!(
            widgets_root.contains(premise),
            "premise: snora-widgets' root names were read (`{premise}` missing from {widgets_root:?})"
        );
    }
    let reached: BTreeSet<String> = files
        .iter()
        .filter(|f| f.krate == "snora")
        .flat_map(|f| f.public())
        .filter(|d| d.kind == "use")
        .flat_map(|d| use_names(after_use(d)))
        .filter(|(path, _)| path.len() >= 2 && path[0] == "snora_widgets")
        .map(|(path, _)| path[1].clone())
        .collect();
    let unreached: Vec<&String> = widgets_root.difference(&reached).collect();
    assert!(
        unreached.is_empty(),
        "these public names at snora-widgets' root are not re-exported by snora, so an application that depends on \
         snora alone cannot reach them (A1-024: `snora` re-exports everything): {unreached:?}"
    );
}

// ---------------------------------------------------------------------------------------------------------------------
// P64: the two close sinks are AppLayout's; no overlay carries a close message.
// ---------------------------------------------------------------------------------------------------------------------

/// A field or a method name that would carry a close message.
fn names_a_close(n: &str) -> bool {
    n.starts_with("on_") || n.contains("close") || n.contains("dismiss")
}

/// Tokens that would carry a message or a callback to publish.
fn carries_a_message(t: &[String]) -> bool {
    t.iter()
        .any(|x| matches!(x.as_str(), "Message" | "Fn" | "FnMut" | "FnOnce" | "fn"))
}

/// **P64 (A3-087). The page's close sink is one, `AppLayout`'s: no overlay carries its own close message.** The rule
/// (`snora-core/src/overlay.rs`): a dialog and a sheet say how they close in the call that shows them (`Closes`), a menu slot
/// takes its message there too, and a list open in the page is answered by `on_close_menus` or its own. Read from `snora-core`'s
/// source:
///
/// 1. **no public field and no public method of `Dialog`, `Sheet` or `Menu`** is named for a close (`on_*`, `*close*`,
///    `*dismiss*`) or takes a message or a callback (its type names `Message`, `Fn*` or `fn`); premise: the fields and
///    methods read include, written out, `Dialog { content }` with `new`, `Sheet { content, edge, size }` with `new`, `at`
///    and `with_size`, and `Menu { id, label, icon, items }`;
/// 2. **`AppLayout`'s public builders and fields named `on_close*` are exactly `on_close_menus`**, and
///    nothing else of it names a close.
///
/// **What it would not catch:** a close message carried under another name and a type that is not `Message` (a
/// `MenuId` used as one, say); a method added to these types in a trait impl.
#[test]
fn the_close_sink_is_the_layouts_one() {
    let files = crate_sources();
    let core: Vec<&Src> = files.iter().filter(|f| f.krate == "snora_core").collect();
    let fields_of = |ty: &str| -> Vec<(String, Vec<String>)> {
        core.iter()
            .flat_map(|f| f.public())
            .filter(|d| d.kind == "struct" && d.name == ty && d.owner.is_none())
            .flat_map(|d| pub_fields(&d.body))
            .collect()
    };
    let methods_of = |ty: &str| -> Vec<(String, Vec<String>)> {
        core.iter()
            .flat_map(|f| f.public())
            .filter(|d| d.kind == "fn" && d.owner.as_deref() == Some(ty))
            .map(|d| (d.name.clone(), fn_params(&d.header).to_vec()))
            .collect()
    };
    for (ty, want_fields, want_methods) in [
        ("Dialog", &["content"][..], &["new"][..]),
        (
            "Sheet",
            &["content", "edge", "size"][..],
            &["at", "new", "with_size"][..],
        ),
        ("Menu", &["icon", "id", "items", "label"][..], &[][..]),
    ] {
        let fields = fields_of(ty);
        let methods = methods_of(ty);
        let field_names: BTreeSet<String> = fields.iter().map(|(n, _)| n.clone()).collect();
        let method_names: BTreeSet<String> = methods.iter().map(|(n, _)| n.clone()).collect();
        assert!(
            names(want_fields).is_subset(&field_names)
                && names(want_methods).is_subset(&method_names),
            "premise: {ty}'s public fields {field_names:?} and methods {method_names:?} were read"
        );
        for (n, t) in &fields {
            assert!(
                !names_a_close(n) && !carries_a_message(t),
                "{ty} has a public field `{n}: {}`, which would carry a close message of its own; the close sink is \
                 AppLayout's on_close_menus (A3-087)",
                t.join(" ")
            );
        }
        for (n, params) in &methods {
            assert!(
                !names_a_close(n) && !carries_a_message(params),
                "{ty} has a public method `{n}({})`, which would carry a close message of its own; the close sink \
                 is AppLayout's on_close_menus (A3-087)",
                params.join(" ")
            );
        }
    }
    let sinks = names(&["on_close_menus"]);
    let layout_fields: BTreeSet<String> = fields_of("AppLayout")
        .into_iter()
        .map(|(n, _)| n)
        .filter(|n| n.contains("close"))
        .collect();
    let layout_methods: BTreeSet<String> = methods_of("AppLayout")
        .into_iter()
        .map(|(n, _)| n)
        .filter(|n| n.contains("close"))
        .collect();
    assert_eq!(
        layout_fields, sinks,
        "AppLayout's public fields that name a close"
    );
    assert_eq!(
        layout_methods, sinks,
        "AppLayout's public builders that name a close: exactly the one sink"
    );
}

// ---------------------------------------------------------------------------------------------------------------------
// P65: `row_dir` and `row_dir_three` return `LogicalRow`, whose builders are exactly seven.
// ---------------------------------------------------------------------------------------------------------------------

/// **P65 (A3-072). `row_dir` and `row_dir_three` return `LogicalRow`, which offers no `wrap`, `clip` or `extend`.** The
/// source (`snora-widgets/src/direction.rs`): "The returned [`LogicalRow`] can be customised with the builders it offers."
/// Read from `snora-widgets`' source: both functions' return type is `LogicalRow<'a, Message>`, written out, and the
/// public methods of `LogicalRow`, in any file of the crate, are exactly `new`, `push`, `spacing`, `align_y`, `width`,
/// `height` and `padding`. Returning iced's `Row` would offer every builder `Row` has, among them the ones whose reading
/// order the mirror cannot keep.
///
/// **What it would not catch:** a method added through a trait impl (`Deref` to a `Row`, say), or a `pub(crate)` method
/// made public under a name in the list.
#[test]
fn row_dir_returns_logical_row_with_seven_builders() {
    let files = crate_sources();
    let direction = source(&files, "snora_widgets", "direction.rs");
    for f in ["row_dir", "row_dir_three"] {
        let d = direction
            .public()
            .find(|d| d.kind == "fn" && d.name == f && d.owner.is_none())
            .unwrap_or_else(|| panic!("snora_widgets::direction::{f} was not read"));
        assert_eq!(
            fn_return(&d.header).join(" "),
            "LogicalRow < ' a , Message >",
            "{f}'s return type (A3-072: it returns LogicalRow, not iced's Row)"
        );
    }
    let builders: BTreeSet<String> = files
        .iter()
        .filter(|f| f.krate == "snora_widgets")
        .flat_map(|f| f.public())
        .filter(|d| d.kind == "fn" && d.owner.as_deref() == Some("LogicalRow"))
        .map(|d| d.name.clone())
        .collect();
    assert_eq!(
        builders,
        names(&[
            "align_y", "height", "new", "padding", "push", "spacing", "width"
        ]),
        "LogicalRow's public methods (A3-072: no wrap, clip or extend)"
    );
}

// ---------------------------------------------------------------------------------------------------------------------
// P66: the identifier constants are the engine's own.
// ---------------------------------------------------------------------------------------------------------------------

/// **P66 (C3-I-02). An application labels its own content, not the engine's layers: the identifier constants are not
/// exported.** The rule (`snora/src/identifiers.rs`): "An application can label its own header content, its own dialog
/// content, its own buttons — it owns those elements. It cannot label the modal dim, the menu backdrop, or the card
/// snora wraps its dialog content in, because it never sees them." Read from `snora`'s source:
///
/// 1. `mod identifiers` in `lib.rs` is not `pub`;
/// 2. no `pub use` in any file of `snora` names `identifiers`;
/// 3. every constant of `identifiers.rs` outside its tests is `pub(crate)`, and the ten are read: `MENU_BACKDROP`,
///    `MODAL_DIM`, `DIALOG`, `DIALOG_CARD`, `SHEET_PANEL`, `TOAST_STACK`, `HEADER_REGION`, `SIDEBAR_REGION`,
///    `BODY_REGION`, `FOOTER_REGION`, written out as the premise (a new constant needs no edit here, only the rule).
///
/// **What it would not catch:** a constant's value copied into a public item elsewhere (a `pub const` of the same
/// string); the two id functions (`toast_id`, `toast_close_id`) made public (they are functions, and not this row).
#[test]
fn the_identifier_constants_are_not_exported() {
    let files = crate_sources();
    let lib = source(&files, "snora", "lib.rs");
    let module = lib
        .decls
        .iter()
        .find(|d| d.kind == "mod" && d.name == "identifiers")
        .expect("snora's lib.rs declares `mod identifiers`");
    assert_ne!(
        module.vis,
        Vis::Pub,
        "`mod identifiers` is public: an application could name the engine's layer ids"
    );
    let reexports: Vec<String> = files
        .iter()
        .filter(|f| f.krate == "snora")
        .flat_map(|f| {
            f.public()
                .filter(|d| d.kind == "use" && after_use(d).iter().any(|x| x == "identifiers"))
                .map(move |d| format!("src/{}: {}", f.rel, d.header.join(" ")))
        })
        .collect();
    assert!(
        reexports.is_empty(),
        "a `pub use` re-exports from `identifiers`: {reexports:#?}"
    );
    let ids = source(&files, "snora", "identifiers.rs");
    let consts: Vec<&Decl> = ids
        .decls
        .iter()
        .filter(|d| d.kind == "const" && !d.test && d.owner.is_none())
        .collect();
    let read: BTreeSet<String> = consts.iter().map(|d| d.name.clone()).collect();
    let ten = names(&[
        "BODY_REGION",
        "DIALOG",
        "DIALOG_CARD",
        "FOOTER_REGION",
        "HEADER_REGION",
        "MENU_BACKDROP",
        "MODAL_DIM",
        "SHEET_PANEL",
        "SIDEBAR_REGION",
        "TOAST_STACK",
    ]);
    assert!(
        ten.is_subset(&read),
        "premise: the ten identifier constants were read ({read:?})"
    );
    for d in consts {
        let crate_only = d.vis == Vis::Restricted
            && d.header.windows(4).any(|w| w == ["pub", "(", "crate", ")"]);
        assert!(
            crate_only,
            "identifiers::{} is not `pub(crate)` ({:?}); the layer ids are the engine's (C3-I-02)",
            d.name, d.vis
        );
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// P67: no illustrations, no public item marked experimental, and `Notice` is stable.
// ---------------------------------------------------------------------------------------------------------------------

/// The word `api-governance.md`'s rule names.
const EXPERIMENTAL: &str = "experimental";

/// The floor of P67's premise: doc text lines read from the crates' non-test code.
const READ_FLOOR: usize = 6_000;
/// The count on the day the floor was set.
const READ_TODAY: usize = 8_735;

/// The doc text of one source file outside its test code, as (line, text): each doc comment (`///`, `//!`, `/** .. */`,
/// `/*! .. */`) and each attribute that names `doc` (`#[doc = ..]`, `#[doc(alias = ..)]`, a `cfg_attr` carrying one).
///
/// An item under `#[test]`, or under a `cfg` naming `test` other than as `not(test)`, is skipped to the end of its
/// `{ .. }` or to its `;` (a `mod tests;` file is marked as test code by `crate_sources`); an inner `#![cfg(test)]` skips
/// the rest of its module or file. Plain comments and string literals in code are not doc text.
fn doc_text_outside_tests(src: &str) -> Vec<(usize, String)> {
    let b: Vec<char> = src.chars().collect();
    let is_word = |c: char| c.is_alphanumeric() || c == '_';
    let mut out = Vec::new();
    let (mut i, mut line) = (0usize, 1usize);
    let mut depth = 0usize; // braces
    let mut nest = 0usize; // parentheses and brackets, so that a pending item's `;` is its own
    let mut pending = false; // a test attribute was read, its item not yet entered
    let mut skip_at: Option<usize> = None; // inside a test item: the brace depth its `{` opened
    while i < b.len() {
        let c = b[i];
        let n = b.get(i + 1).copied();
        if c == '\n' {
            line += 1;
            i += 1;
            continue;
        }
        if c == '/' && n == Some('/') {
            let start = i;
            while i < b.len() && b[i] != '\n' {
                i += 1;
            }
            let text: String = b[start..i].iter().collect();
            let doc =
                (text.starts_with("///") && !text.starts_with("////")) || text.starts_with("//!");
            if doc && skip_at.is_none() {
                out.push((line, text));
            }
            continue;
        }
        if c == '/' && n == Some('*') {
            let (start, start_line) = (i, line);
            let mut d = 1;
            i += 2;
            while i < b.len() && d > 0 {
                if b[i] == '/' && b.get(i + 1) == Some(&'*') {
                    d += 1;
                    i += 2;
                } else if b[i] == '*' && b.get(i + 1) == Some(&'/') {
                    d -= 1;
                    i += 2;
                } else {
                    if b[i] == '\n' {
                        line += 1;
                    }
                    i += 1;
                }
            }
            let text: String = b[start..i].iter().collect();
            let doc = (text.starts_with("/**") && !text.starts_with("/***") && text != "/**/")
                || text.starts_with("/*!");
            if doc && skip_at.is_none() {
                out.push((start_line, text));
            }
            continue;
        }
        let prev_word = i > 0 && is_word(b[i - 1]);
        if !prev_word && (c == 'r' || (c == 'b' && n == Some('r'))) {
            let mut j = i + if c == 'b' { 2 } else { 1 };
            let mut hashes = 0;
            while b.get(j) == Some(&'#') {
                hashes += 1;
                j += 1;
            }
            if b.get(j) == Some(&'"') {
                j += 1;
                while j < b.len() {
                    if b[j] == '"' && (0..hashes).all(|k| b.get(j + 1 + k) == Some(&'#')) {
                        j += 1 + hashes;
                        break;
                    }
                    if b[j] == '\n' {
                        line += 1;
                    }
                    j += 1;
                }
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
                if b.get(i) == Some(&'\n') {
                    line += 1;
                }
                i += 1;
            }
            i += 1;
            continue;
        }
        if c == '\'' {
            if n == Some('\\') {
                i += 2;
                while i < b.len() && b[i] != '\'' {
                    i += 1;
                }
                i += 1;
                continue;
            }
            if b.get(i + 2) == Some(&'\'') {
                i += 3;
                continue;
            }
        }
        if c == '#' {
            let inner = n == Some('!');
            let open = i + if inner { 2 } else { 1 };
            if b.get(open) == Some(&'[') {
                // The attribute's text, strings included (`full`) and with their contents out (`code`).
                let start_line = line;
                let (mut full, mut code) = (String::new(), String::new());
                let (mut k, mut d) = (open + 1, 1);
                while k < b.len() {
                    let ch = b[k];
                    if ch == '\n' {
                        line += 1;
                    }
                    if ch == '"' {
                        full.push(ch);
                        k += 1;
                        while k < b.len() && b[k] != '"' {
                            if b[k] == '\\' {
                                full.push(b[k]);
                                k += 1;
                            }
                            if b.get(k) == Some(&'\n') {
                                line += 1;
                            }
                            if let Some(&x) = b.get(k) {
                                full.push(x);
                            }
                            k += 1;
                        }
                        full.push('"');
                        code.push_str("\"\"");
                        k += 1;
                        continue;
                    }
                    if ch == '[' {
                        d += 1;
                    } else if ch == ']' {
                        d -= 1;
                        if d == 0 {
                            break;
                        }
                    }
                    full.push(ch);
                    code.push(ch);
                    k += 1;
                }
                i = k + 1;
                let compact: String = code.chars().filter(|c| !c.is_whitespace()).collect();
                let words: Vec<&str> = compact
                    .split(|c: char| !is_word(c))
                    .filter(|w| !w.is_empty())
                    .collect();
                let names_doc = words.first() == Some(&"doc")
                    || (words.first() == Some(&"cfg_attr") && words.contains(&"doc"));
                if names_doc && skip_at.is_none() {
                    out.push((
                        start_line,
                        format!("#{}[{full}]", if inner { "!" } else { "" }),
                    ));
                }
                let names_test = compact == "test"
                    || (words.first() == Some(&"cfg")
                        && compact.match_indices("test").any(|(at, _)| {
                            let before = &compact[..at];
                            let after = &compact[at + 4..];
                            let whole = !before.chars().last().is_some_and(is_word)
                                && !after.chars().next().is_some_and(is_word);
                            whole && !before.ends_with("not(")
                        }));
                if names_test && skip_at.is_none() {
                    if inner {
                        skip_at = Some(depth);
                    } else {
                        pending = true;
                    }
                }
                continue;
            }
        }
        match c {
            '{' => {
                depth += 1;
                if pending && skip_at.is_none() {
                    skip_at = Some(depth);
                }
                pending = false;
            }
            '}' => {
                if skip_at == Some(depth) {
                    skip_at = None;
                }
                depth = depth.saturating_sub(1);
            }
            '(' | '[' => nest += 1,
            ')' | ']' => nest = nest.saturating_sub(1),
            ';' if nest == 0 => pending = false,
            _ => {}
        }
        i += 1;
    }
    out
}

/// The reader P67 relies on, on literal source: it finds each kind of doc text, and skips test code, plain comments and
/// strings. Expected lines written out.
#[test]
fn the_doc_text_reader_finds_doc_comments_and_doc_attributes_and_skips_test_code() {
    let src = r##"//! Crate doc, line 1.
/// Item doc, line 2.
#[doc(alias = "an alias, line 3")]
pub fn a() {
    // a plain comment, line 5
    let _ = "a string, line 6";
}
/** Block doc, line 8. */
pub struct B;
#[doc = "attribute doc, line 10"]
pub struct C;
#[cfg(test)]
mod tests {
    /// Test doc, line 14.
    #[doc(alias = "test alias, line 15")]
    fn t() {}
}
#[cfg(not(test))]
/// Doc under not(test), line 19.
pub fn d() {}
#[cfg(all(test, feature = "x"))]
fn e() {
    /// Skipped, line 23.
    let _ = 1;
}
//// Not a doc comment, line 26.
#[cfg_attr(feature = "x", doc = "cfg_attr doc, line 27")]
pub fn f() {}
#[test]
fn g() {
    /// Skipped, line 31.
    let _ = [0; 3];
}
/// After the tests, line 34.
pub fn h() {}
"##;
    let lines: Vec<usize> = doc_text_outside_tests(src)
        .iter()
        .map(|(l, _)| *l)
        .collect();
    assert_eq!(
        lines,
        [1, 2, 3, 8, 10, 19, 27, 34],
        "the doc text read: {:#?}",
        doc_text_outside_tests(src)
    );
    let inner = "pub fn a() {}\nmod m {\n    #![cfg(test)]\n    /// Skipped, line 4.\n    fn t() {}\n}\n/// Read, line 7.\npub fn b() {}\n";
    let lines: Vec<usize> = doc_text_outside_tests(inner)
        .iter()
        .map(|(l, _)| *l)
        .collect();
    assert_eq!(
        lines,
        [7],
        "an inner `#![cfg(test)]` skips the rest of its module"
    );
}

/// **P67 (B3-024, B3-038). Snora Design provides no illustrations, no public item is marked experimental, and
/// `notice::Notice` is the stable primitive.** The sentences:
/// - "Snora Design does not provide illustrations" (`docs/src/design/recipes/empty-state.md`);
/// - "`notice::Notice` is already the stable primitive" (`recipes/error-recovery.md`);
/// - `docs/src/contributing/api-governance.md` (since `a544eab`): "no public item is marked experimental today (no
///   `#[doc(alias = "experimental")]`, and no doc comment calling it experimental), so every public design item is a
///   stable primitive, a deprecated one, or gone".
///
/// Read from the source:
/// 1. **no public item, and no name a `pub use` makes visible, is `illustration` or `illustrations`** (any case), in any
///    crate (wider than `snora::design`, where the sentence looks);
/// 2. **`Icon` has no variant whose name contains "illustration"** (premise: its `Text` variant is read);
/// 3. **the governance rule: no doc text of non-test code under `crates/*/src` says "experimental"**, in any case. Doc
///    text is every doc comment and every attribute naming `doc` (so `#[doc(alias = "experimental")]` is caught), read by
///    `doc_text_outside_tests`, which has its own test above. Test code (a test file, a `#[cfg(test)]` or `#[test]`
///    item) and the crates' `tests/` are not read, so a test may name the word, as this one does;
/// 4. **`Notice` is public and not `#[deprecated]`**, and none of its public methods is.
///
/// Wider than the sentence in one way: a private item's doc text counts too (the reader does not ask which item a doc
/// belongs to; no private item needs the word today).
///
/// **What it would not catch:** an illustration under another name (a "graphic", a "picture"); an item marked unstable
/// in other words ("preview", "unstable") or by a plain `//` comment, a `#[deprecated]` note, or a name; doc text built by
/// a macro; a book page that calls an item experimental (the book is not read).
#[test]
fn no_illustrations_no_experimental_item_and_notice_is_stable() {
    let files = crate_sources();
    let illustration =
        |n: &str| matches!(n.to_lowercase().as_str(), "illustration" | "illustrations");
    let mut hits = Vec::new();
    for f in &files {
        for d in f.public() {
            let named = if d.kind == "use" {
                use_names(after_use(d)).iter().any(|(_, n)| illustration(n))
            } else {
                illustration(&d.name)
            };
            if named {
                hits.push(format!("{}/src/{}: {} {}", f.krate, f.rel, d.kind, d.name));
            }
        }
    }
    assert!(
        hits.is_empty(),
        "Snora Design does not provide illustrations (B3-024), but these are public: {hits:#?}"
    );

    let icon = files
        .iter()
        .filter(|f| f.krate == "snora_core")
        .flat_map(|f| f.public())
        .find(|d| d.kind == "enum" && d.name == "Icon")
        .expect("snora_core::Icon was read");
    let mut variants = Vec::new();
    let (mut depth, mut expect) = (0i32, true);
    let mut k = 0;
    while k < icon.body.len() {
        let x = icon.body[k].as_str();
        match x {
            "#" if depth == 0 && expect => {
                k = after_group(&icon.body, k + 1);
                continue;
            }
            "(" | "[" | "{" | "<" => depth += 1,
            ")" | "]" | "}" | ">" => depth -= 1,
            "," if depth == 0 => expect = true,
            _ if depth == 0 && expect && is_ident(x) => {
                variants.push(x.to_owned());
                expect = false;
            }
            _ => {}
        }
        k += 1;
    }
    assert!(
        variants.iter().any(|v| v == "Text"),
        "premise: Icon's variants were read ({variants:?})"
    );
    assert!(
        !variants
            .iter()
            .any(|v| v.to_lowercase().contains("illustration")),
        "Icon has an illustration variant ({variants:?}); Snora Design does not provide illustrations (B3-024)"
    );

    let (mut read, mut marked) = (0usize, Vec::new());
    for f in files.iter().filter(|f| !f.test) {
        for (line, doc) in doc_text_outside_tests(&f.text) {
            read += 1;
            if doc.to_lowercase().contains(EXPERIMENTAL) {
                marked.push(format!("{}/src/{}:{line}: {}", f.krate, f.rel, doc.trim()));
            }
        }
    }
    assert!(
        read >= READ_FLOOR,
        "premise: the doc text of the crates' non-test code was read ({read} lines; {READ_TODAY} on the day this was \
         written)"
    );
    assert!(
        marked.is_empty(),
        "api-governance.md: no public item is marked {EXPERIMENTAL} (no `#[doc(alias = \"{EXPERIMENTAL}\")]`, and no doc \
         comment calling it {EXPERIMENTAL}), so every public design item is a stable primitive, a deprecated one, or \
         gone (B3-038); this doc text says it: {marked:#?}"
    );

    let notice: Vec<&Decl> = files
        .iter()
        .filter(|f| f.krate == "snora_widgets")
        .flat_map(|f| f.public())
        .filter(|d| {
            (d.kind == "struct" && d.name == "Notice" && d.owner.is_none())
                || d.owner.as_deref() == Some("Notice")
        })
        .collect();
    assert!(
        notice.iter().any(|d| d.kind == "struct"),
        "premise: snora_widgets' public `Notice` was read"
    );
    let deprecated: Vec<String> = notice
        .iter()
        .filter(|d| d.deprecated)
        .map(|d| format!("{} {}", d.kind, d.name))
        .collect();
    assert!(
        deprecated.is_empty(),
        "`Notice` is the stable primitive (B3-038), but these of it are deprecated: {deprecated:?}"
    );
}

// ---------------------------------------------------------------------------------------------------------------------
// P68: the four entry points, by their types.
// ---------------------------------------------------------------------------------------------------------------------

/// **P68 (C1-A23). There are four entry points, and these are their types.** The page (`docs/src/reference/architecture.md`,
/// corrected 2026-11-30 from "the single entry point"): "`render(layout)` — the engine path's entry point
/// (`design::render(layout, tokens)` is the design path's, and `responsive_render` and `design::responsive_render` are
/// the width-aware forms of each). Consumes `AppLayout<iced::Element<'_, M>, M>` and returns `iced::Element<'_, M>`."
///
/// 1. **Each is bound to an explicit `fn` type**, written out: a change to a parameter, the return or how a lifetime
///    ties them (an `Element` that may not outlive the `&Tokens`, say) stops this file compiling;
/// 2. **and they are the only four:** the public functions of `snora` whose signature names `AppLayout` are exactly
///    `render.rs`' `render`, `responsive.rs`' `responsive_render`, and `design/render.rs`' `render` and
///    `responsive_render`.
///
/// **What it would not catch:** an entry point that takes the layout under another type; a change to a bound that every
/// type here still meets. Every suite that calls `snora::render` already holds part of (1) by compiling; this names all
/// four and their count.
#[cfg(feature = "design")]
#[test]
fn the_four_entry_points_and_their_types() {
    #[derive(Debug, Clone)]
    enum M {}
    type Layout = snora::AppLayout<iced::Element<'static, M>, M>;
    type Out = iced::Element<'static, M>;
    /// What the width-aware forms take: a layout for a width.
    type Build = fn(f32) -> Layout;
    let _: fn(Layout) -> Out = snora::render::<M>;
    let _: for<'t> fn(Layout, &'t snora::design::Tokens) -> Out = snora::design::render::<M>;
    let _: fn(Build) -> Out = snora::responsive_render::<M, Build>;
    let _: fn(Build, &'static snora::design::Tokens) -> Out =
        snora::design::responsive_render::<M, Build>;

    let files = crate_sources();
    let entry: BTreeSet<String> = files
        .iter()
        .filter(|f| f.krate == "snora")
        .flat_map(|f| {
            f.public()
                .filter(|d| d.kind == "fn" && d.header.iter().any(|x| x == "AppLayout"))
                .map(move |d| format!("{}: {}", f.rel, d.name))
        })
        .collect();
    assert_eq!(
        entry,
        names(&[
            "design/render.rs: render",
            "design/render.rs: responsive_render",
            "render.rs: render",
            "responsive.rs: responsive_render",
        ]),
        "the public functions of snora that take a layout: the page names four entry points (architecture.md)"
    );
}

// ---------------------------------------------------------------------------------------------------------------------
// P69: snora never calls `theme()`.
// ---------------------------------------------------------------------------------------------------------------------

/// The calls to a function named `theme` in `f`'s tokens: `theme (` not after `fn` or `.`, with the path before it.
/// `with_tests`: also in test code (the premise reads them there).
fn theme_calls(f: &Src, with_tests: bool) -> Vec<String> {
    if f.test && !with_tests {
        return Vec::new();
    }
    let test_spans: Vec<(usize, usize)> = f
        .decls
        .iter()
        .filter(|d| d.test && !with_tests)
        .map(|d| d.span)
        .collect();
    let t = &f.tokens;
    let mut calls = Vec::new();
    for i in 1..t.len().saturating_sub(1) {
        if t[i] == "theme"
            && t[i + 1] == "("
            && t[i - 1] != "fn"
            && t[i - 1] != "."
            && !test_spans.iter().any(|&(a, b)| a <= i && i < b)
        {
            let from = i.saturating_sub(6);
            calls.push(format!(
                "{}/src/{}: {}",
                f.krate,
                f.rel,
                t[from..=i + 1].join(" ")
            ));
        }
    }
    calls
}

/// **P69 (V1-003). Snora never calls `theme()` for the application.** The book (`docs/src/design/theme.md`): "Snora never
/// calls this function on the application's behalf". Read from every crate's source, comments, strings and test code out
/// (a file declared by a `mod` under a test `cfg`, and every item under `#[cfg(test)]`, `cfg(all(test, ..))` or
/// `#[test]`): **no call to a function named `theme`** (`theme(`, `design::theme(`, `theme::theme(`) outside
/// `snora-style`'s `theme.rs`, which defines it.
///
/// The premise: the same reading **with** test code finds the calls the tests make (at least 20 today: `control.rs`,
/// `toast.rs`, the `contrast_tests` and `theme/tests.rs`), so the search sees a call where there is one.
///
/// **What it would not catch:** the function passed by name and called elsewhere (`.map(theme)`); a call through an alias
/// (`use snora_style::theme::theme as t; t(..)`); a method named `theme` (`x.theme(..)`), which is excluded on purpose.
#[test]
fn snora_never_calls_theme() {
    let files = crate_sources();
    let is_definition =
        |f: &Src| f.krate == "snora_style" && (f.rel == "theme.rs" || f.rel == "theme/mod.rs");
    let in_tests: usize = files
        .iter()
        .filter(|f| !is_definition(f))
        .map(|f| theme_calls(f, true).len())
        .sum();
    assert!(
        in_tests >= 20,
        "premise: with test code, the search finds the tests' calls to theme() ({in_tests} found)"
    );
    let calls: Vec<String> = files
        .iter()
        .filter(|f| !is_definition(f))
        .flat_map(|f| theme_calls(f, false))
        .collect();
    assert!(
        calls.is_empty(),
        "snora calls theme() outside its tests; the application calls it, from its own `theme` function (V1-003): \
         {calls:#?}"
    );
}
