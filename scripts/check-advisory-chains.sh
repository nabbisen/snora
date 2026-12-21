#!/usr/bin/env bash
set -euo pipefail

# RFC-155 C3 (C3-T-37, C3-T-47, C3-T-50): the reachability chains that `deny.toml` and the threat model give as the reasons for accepting
# an advisory, or for not having to, are the chains Cargo resolves.
#
# Each `ignore` entry in `deny.toml` says *why* an advisory is accepted, and the reason is a claim about the dependency graph: "reached via
# lru -> cryoglyph -> iced_wgpu -> iced_renderer -> iced", "Runtime on LINUX ONLY: zbus 5 -> mundy", "quick-xml ... reached only through
# wayland-scanner, a build-time proc-macro". `cargo deny --deny advisory-not-detected` watches that the advisory is still *found*, and says
# nothing of whether the graph still has the shape the reason describes: a reason that stopped being true leaves an accepted advisory
# on a path nobody re-read. Read here with `cargo tree`.
#
# **The output is read, never the exit code.** `cargo tree -i` exits 0 when it has nothing to print, and 101 only when no package of the
# name exists (the lesson of `check-opt-out-probe.sh`). A target is pinned wherever the claim is about one, because `cargo tree` without
# `--target` answers for the host.
#
# Usage: scripts/check-advisory-chains.sh

cd "$(git rev-parse --show-toplevel)"

readonly LINUX="x86_64-unknown-linux-gnu"
readonly WINDOWS="x86_64-pc-windows-msvc"
readonly MACOS="aarch64-apple-darwin"

failures=()
note() { printf '  %s\n' "$1"; }
fail() { failures+=("$1"); note "FAIL: $1"; }

# Does the inverted tree of `cargo tree <args>` print `crate v...`? (the first line of a tree that has something to print)
present() { local crate="$1"; shift; cargo tree "$@" -i "$crate" 2>/dev/null | grep -q "^$crate v"; }

# Is `<name> <name> ...` a path of the inverted tree: each crate a direct dependent of the one before, anywhere in it?
has_chain() {
  local want="$1"; shift
  cargo tree "$@" --prefix depth 2>/dev/null | awk -v want="$want" '
    BEGIN { n = split(want, w, " ") }
    {
      d = $0; sub(/[^0-9].*$/, "", d); d += 0
      name = $0; sub(/^[0-9]+/, "", name); split(name, a, " ")
      path[d] = a[1]
      if (d + 1 >= n) {
        ok = 1
        for (i = 1; i <= n; i++) if (path[d - n + i] != w[i]) { ok = 0; break }
        if (ok) found = 1
      }
    }
    END { exit found ? 0 : 1 }'
}

# The names of the direct dependents of `crate` in `cargo tree <args>`.
dependents() { local crate="$1"; shift; { cargo tree "$@" -i "$crate" --depth 1 --prefix depth 2>/dev/null || true; } | sed -nE 's/^1([^ ]+) .*/\1/p' | sort -u; }

# Every version `Cargo.lock` has of `crate`.
lock_versions() { awk -v n="$1" '$0 == "name = \"" n "\"" { getline v; gsub(/version = |"/, "", v); print v }' Cargo.lock; }

# The version `deny.toml`'s `ignore` entry for `id` gives for `crate` ("lru 0.16.4, ...").
ignore_version() { grep -E "id = \"$1\"" deny.toml | grep -oE "reason = \"$2 [0-9]+\.[0-9]+\.[0-9]+" | grep -oE '[0-9]+\.[0-9]+\.[0-9]+$' || true; }

at_least() { [[ "$(printf '%s\n%s\n' "$1" "$2" | sort -V | head -1)" == "$1" ]]; }

echo "== RUSTSEC-2026-0253: lru reaches an application through cryoglyph, iced_wgpu, iced_renderer and iced (C3-T-37) =="
if has_chain "lru cryoglyph iced_wgpu iced_renderer iced" -p snora --all-features -e normal -i lru; then
  note "OK: lru <- cryoglyph <- iced_wgpu <- iced_renderer <- iced"
else
  fail "lru is no longer reached through cryoglyph <- iced_wgpu <- iced_renderer <- iced: deny.toml's reason for RUSTSEC-2026-0253 describes another graph"
fi
lru_dependents=$(dependents lru -p snora --all-features -e normal | tr '\n' ' ')
if [[ "$lru_dependents" == "cryoglyph " ]]; then
  note "OK: cryoglyph is lru's only dependent"
else
  fail "lru has dependents other than cryoglyph (${lru_dependents:-none}): deny.toml says it is reached through cryoglyph"
fi
named=$(ignore_version RUSTSEC-2026-0253 lru)
locked=$(lock_versions lru | tr '\n' ' ')
if [[ -n "$named" && "$locked" == "$named " ]]; then
  note "OK: Cargo.lock has lru $named, as the ignore entry names it"
else
  fail "deny.toml's entry for RUSTSEC-2026-0253 names lru '${named:-nothing}' and Cargo.lock has '${locked:-none}'"
fi

echo
echo "== quick-xml: reached only through wayland-scanner, a build-time proc-macro, and not at run time (C3-T-47) =="
qx_dependents=$(dependents quick-xml -p snora --all-features --target all | tr '\n' ' ')
if [[ "$qx_dependents" == "wayland-scanner " ]]; then
  note "OK: wayland-scanner is quick-xml's only dependent"
else
  fail "quick-xml has dependents other than wayland-scanner (${qx_dependents:-none})"
fi
# `--prefix depth`, as the other reads here: a tree's own drawing characters (`└──`) are multibyte, and a `grep` bracket expression over them
# matches one byte in a runner whose locale is not UTF-8 (the CI of 6d7f027 failed on this line, and this machine's UTF-8 passed it).
if cargo tree -p snora --all-features --target all -e normal -i quick-xml --depth 1 --prefix depth 2>/dev/null | grep -qE '^1wayland-scanner v.* \(proc-macro\)'; then
  note "OK: wayland-scanner is a proc-macro"
else
  fail "wayland-scanner is not a proc-macro dependent of quick-xml any more"
fi
# The negative must be able to see the positive: `-e normal` includes proc-macros and shows quick-xml (above); `no-proc-macro` leaves it out.
# And `no-proc-macro` must be a tree Cargo can print: iced, which an application's run time does contain, is in it.
if ! present iced -p snora --all-features --target all -e normal,no-proc-macro; then
  fail "cargo tree -e normal,no-proc-macro prints no tree with iced in it: the edge kind is not understood, and 'absent' would mean nothing"
elif present quick-xml -p snora --all-features --target all -e normal,no-proc-macro; then
  fail "quick-xml is in the tree without its proc-macro edges: it is reached at run time"
elif present quick-xml -p snora --all-features --target all -e normal; then
  note "OK: absent once proc-macros are hidden, present with them: build-time only"
else
  fail "quick-xml is in no tree at all: this check cannot see it, so it proves nothing"
fi
for pair in quick-xml:0.41.0 wayland-scanner:0.31.11; do
  crate=${pair%%:*}; floor=${pair##*:}
  for v in $(lock_versions "$crate"); do
    if at_least "$floor" "$v"; then note "OK: Cargo.lock has $crate $v (the patched $floor or later)"; else fail "Cargo.lock has $crate $v, below the patched $floor"; fi
  done
  [[ -n "$(lock_versions "$crate")" ]] || fail "Cargo.lock has no $crate: this check cannot see it"
done

echo
echo "== zvariant, zbus_names, zvariant_derive: on Linux only, through iced's linux-theme-detection (C3-T-50) =="
for crate in zvariant zbus_names zvariant_derive; do
  if present "$crate" -p snora --target "$LINUX" -e normal; then note "OK: $crate is in a default build on Linux"; else fail "$crate is not in a default build on $LINUX: deny.toml says it is"; fi
  for other in "$WINDOWS" "$MACOS"; do
    if present "$crate" -p snora --target "$other" -e normal; then fail "$crate is in a default build on $other: deny.toml says Linux only"; else note "OK: $crate absent on $other"; fi
  done
  if present "$crate" -p snora-opt-out-probe --target "$LINUX" -e normal; then
    fail "$crate is in the opt-out probe's tree: iced's defaults are off there, so linux-theme-detection should be"
  else
    note "OK: $crate absent from the opt-out probe (iced's defaults off)"
  fi
done
if has_chain "zbus mundy iced_winit iced" -p snora --target "$LINUX" -e normal -i zbus; then
  note "OK: zbus <- mundy <- iced_winit <- iced"
else
  fail "zbus is no longer reached through mundy <- iced_winit <- iced on $LINUX"
fi
if cargo tree -p snora --target "$LINUX" -e normal -i zbus 2>/dev/null | grep -q '^zbus v5\.'; then
  note "OK: it is zbus 5"
else
  fail "the zbus in a default Linux build is not 5.x: deny.toml's reasons say 'zbus 5 -> mundy'"
fi
for pair in RUSTSEC-2026-0370:zvariant RUSTSEC-2026-0371:zbus_names RUSTSEC-2026-0372:zvariant_derive; do
  id=${pair%%:*}; crate=${pair##*:}
  named=$(ignore_version "$id" "$crate"); locked=$(lock_versions "$crate" | tr '\n' ' ')
  if [[ -n "$named" && "$locked" == "$named " ]]; then note "OK: Cargo.lock has $crate $named, as the ignore entry for $id names it"; else fail "deny.toml's entry for $id names $crate '${named:-nothing}' and Cargo.lock has '${locked:-none}'"; fi
done

echo
if ((${#failures[@]} > 0)); then
  printf '%s\n' "${#failures[@]} failure(s):" >&2
  printf '  - %s\n' "${failures[@]}" >&2
  exit 1
fi
echo "OK: the advisories' reachability chains are the ones deny.toml and the threat model give."
