#!/usr/bin/env bash
set -euo pipefail

# Scans the resolved dependency graph with cargo-deny, pinned to an exact
# version (RFC-097 Unit 2).
#
# Until this existed, snora gated compilation, clippy, rustdoc warnings,
# feature combinations, iced-freedom, workflow syntax, doc links, version
# snippets, migration-guide coverage, docs-only claims, and whether
# upstream still compiles after a fresh resolve -- and **nothing about
# whether a dependency is known vulnerable**, across 310 packages and
# five published crates. `unpinned-build` is the sharpest version of that
# gap: it exists to watch upstream movement and watches only the compile
# axis.
#
# ## What is fatal here and what is not (Q-1/Q-2 rulings, see deny.toml)
#
#   * advisories                -- FATAL. Exit 1 on any advisory.
#   * licenses, bans, sources   -- reported, never fatal. Their exit
#                                  status is deliberately discarded.
#
# Tightening the second group is a later decision to be taken with
# evidence in hand. Running them now is what produces that evidence.
#
# ## Why this is a script and not inline workflow YAML
#
# So the failing-first demonstration exercises the same code CI runs. A
# gate whose logic is transcribed by hand into a review transcript is a
# gate demonstrated in copy, not in fact.
#
# Usage: scripts/check-advisories.sh
#
# Resolution order. It differs from scripts/check-workflows.sh on purpose:
# that script uses an actionlint or shellcheck already on PATH whatever its
# version, because the lint tools gate no security claim. This script's
# scanner does: the threat model says it "is pinned to an exact version and
# checksum-verified before it runs" (RFC-155 C4, review L-2). So:
#   1. `cargo-deny` already on PATH, **only when its version is exactly
#      CARGO_DENY_VERSION** -- used, and this script says that it was NOT
#      downloaded or checksum-verified by it.
#   2. A `cargo-deny` on PATH of any other version (or one whose version
#      cannot be read) is passed over, with one line naming both versions.
#      That is not a refusal: a stray tool should not stop a gate that can
#      get the right one.
#   3. Otherwise the pinned version's release binary for this machine's
#      OS/arch, verified against a pinned SHA-256 before it is executed,
#      cached under target/cargo-deny-cache/.
#
# If neither is possible -- unsupported OS/arch, no network, checksum
# mismatch -- this script says so on stderr and exits non-zero. It does
# NOT report success with nothing scanned. An unrunnable scanner
# reporting green is the defect this project has now found five times
# (RFC-087 D-1, RFC-086's alpha-blind assertion, RFC-088's silent set -e
# exit, RFC-090's short-SHA gap, RFC-094's untested subscription), and a
# security scanner is the worst place to add a sixth.
#
# Exit codes:
#   0  cargo-deny ran and the advisories check passed
#   1  cargo-deny is unavailable and could not be obtained, OR
#      the advisories check found something

CARGO_DENY_VERSION="0.20.2"

# Pinned SHA-256 sums for this version's release assets, from the
# per-asset .sha256 files at
# https://github.com/EmbarkStudios/cargo-deny/releases/tag/0.20.2
# Only the OS/arch combinations this project's contributors and CI runner
# (ubuntu-latest = linux/amd64) actually use are listed. Add a line here,
# from that same source, before adding support for another platform --
# do not download unverified.
CHECKSUMS="
linux_amd64   9f12ed4c49936e09b48bf862b595cde2fe64fcbd9d74dfacac6131ca824c8d5f
linux_arm64   995c82be0defc7a025cae49a2aa2644ce8245c9a3318fc4103907c6a285e8c7d
darwin_amd64  248da7f581724e470071990c088ffc55c811981715f4cbdb258621fb79f8b7a6
darwin_arm64  fe67d82a10d8597a3549364cb733a3f9cc1bfff9031b7ae46384a9f2a72090c3
"

# Release-asset target triple per platform. cargo-deny ships musl builds
# for Linux, which is what makes the downloaded binary runnable on the
# CI image without matching its glibc.
TRIPLES="
linux_amd64   x86_64-unknown-linux-musl
linux_arm64   aarch64-unknown-linux-musl
darwin_amd64  x86_64-apple-darwin
darwin_arm64  aarch64-apple-darwin
"

cd "$(git rev-parse --show-toplevel)"

resolve_cargo_deny() {
  if command -v cargo-deny >/dev/null 2>&1; then
    local on_path path_version
    on_path=$(command -v cargo-deny)
    path_version=$("$on_path" --version 2>&1 | head -1 | awk '{ print $2 }' || true)
    if [[ "$path_version" == "$CARGO_DENY_VERSION" ]]; then
      echo "using the cargo-deny on PATH, $on_path: its version equals the pinned ${CARGO_DENY_VERSION}, but it was NOT downloaded or checksum-verified by this script" >&2
      echo "$on_path"
      return 0
    fi
    echo "passing over the cargo-deny on PATH, $on_path: its version is '${path_version:-unreadable}', the pinned version is ${CARGO_DENY_VERSION}; using the pinned download" >&2
  fi

  local os arch platform
  case "$(uname -s)" in
    Linux) os="linux" ;;
    Darwin) os="darwin" ;;
    *)
      echo "error: no cargo-deny on PATH, and this OS ($(uname -s)) has no pinned download entry" >&2
      return 1
      ;;
  esac
  case "$(uname -m)" in
    x86_64|amd64) arch="amd64" ;;
    arm64|aarch64) arch="arm64" ;;
    *)
      echo "error: no cargo-deny on PATH, and this architecture ($(uname -m)) has no pinned download entry" >&2
      return 1
      ;;
  esac
  platform="${os}_${arch}"

  local expected_sha triple
  expected_sha=$(echo "$CHECKSUMS" | awk -v p="$platform" '$1 == p { print $2 }')
  triple=$(echo "$TRIPLES" | awk -v p="$platform" '$1 == p { print $2 }')
  if [[ -z "$expected_sha" || -z "$triple" ]]; then
    echo "error: no cargo-deny on PATH, and no pinned checksum/triple for $platform" >&2
    return 1
  fi

  local cache_dir="target/cargo-deny-cache/${CARGO_DENY_VERSION}"
  local bin_path="${cache_dir}/cargo-deny"
  if [[ -x "$bin_path" ]]; then
    bin_path="$(cd "$(dirname "$bin_path")" && pwd)/$(basename "$bin_path")"
    echo "$bin_path"
    return 0
  fi

  mkdir -p "$cache_dir"
  local stem="cargo-deny-${CARGO_DENY_VERSION}-${triple}"
  local archive="${cache_dir}/${stem}.tar.gz"
  local url="https://github.com/EmbarkStudios/cargo-deny/releases/download/${CARGO_DENY_VERSION}/${stem}.tar.gz"

  echo "no cargo-deny on PATH; downloading pinned v${CARGO_DENY_VERSION} for ${platform}..." >&2
  if ! curl -fsSL -o "$archive" "$url"; then
    echo "error: failed to download cargo-deny from $url" >&2
    return 1
  fi

  local actual_sha
  actual_sha=$(sha256sum "$archive" | cut -d' ' -f1)
  if [[ "$actual_sha" != "$expected_sha" ]]; then
    echo "error: cargo-deny download checksum mismatch -- expected $expected_sha, got $actual_sha" >&2
    echo "refusing to run an unverified binary" >&2
    rm -f "$archive"
    return 1
  fi

  # The archive contains <stem>/cargo-deny alongside its licence files.
  # Tested, not left to `set -e`: this function runs as the left side of
  # `CARGO_DENY_BIN=$(resolve_cargo_deny) || { ... }`, where errexit is off, so
  # a failed extraction used to surface only as "No such file or directory"
  # at the first call of a binary that was never made.
  if ! tar -xzf "$archive" -C "$cache_dir" --strip-components=1 "${stem}/cargo-deny" || [[ ! -f "$bin_path" ]]; then
    echo "error: the checksum-verified archive $archive did not yield ${stem}/cargo-deny (extraction failed)" >&2
    rm -f "$archive" "$bin_path"
    return 1
  fi
  rm -f "$archive"
  chmod +x "$bin_path"
  bin_path="$(cd "$(dirname "$bin_path")" && pwd)/$(basename "$bin_path")"
  echo "$bin_path"
}

CARGO_DENY_BIN=$(resolve_cargo_deny) || {
  echo "REFUSED: cargo-deny is unavailable and could not be obtained -- this graph is unscanned, not clean." >&2
  exit 1
}

echo "Using cargo-deny: $CARGO_DENY_BIN ($("$CARGO_DENY_BIN" --version 2>&1 | head -1))"
echo

# ---------------------------------------------------------------------
# Configuration check: every advisory class must be set explicitly.
#
# This exists because the gate spent two releases reporting `advisories
# ok` while blind to an entire class. `[advisories] unsound` takes a
# SCOPE, not a lint level, and its default excludes transitive
# dependencies -- which is every package snora has. Three advisories
# went unreported, one of them memory corruption on the default runtime
# path, and a downstream team found it rather than us (RFC-098).
#
# The failure mode was not a wrong value. It was an ABSENT key behaving
# as a permissive default. So checking values would not have caught it;
# only checking presence does.
#
# Q-2 ruled: hardcode the class list rather than discovering it from
# vendor output, which would make this gate depend on output
# formatting. A dated duplicate beats an undated blind spot, and the
# version pin below is what makes the duplicate checkable.
#
# CLASS LIST READ FROM cargo-deny 0.20.2. If CARGO_DENY_VERSION above
# changes, re-read the [advisories] table's keys and update this list in
# the same change. `notice` is deliberately absent: it was removed
# upstream (cargo-deny PR 611) and setting it is now an error.
#
# Presence only, not value: what each class is set to is a policy
# decision recorded in deny.toml, and asserting values here would make
# this script the policy instead of the guard.
# ---------------------------------------------------------------------
REQUIRED_ADVISORY_CLASSES=(unsound unmaintained yanked)

# Scoped to the [advisories] table rather than the whole file. A key of
# the same name under another table would otherwise satisfy this check
# without configuring anything -- a check that cannot fail, which is the
# defect class this whole unit exists to close.
advisories_section=$(awk '/^\[advisories\]/{f=1;next} /^\[/{f=0} f' deny.toml || true)
if [[ -z "$advisories_section" ]]; then
  echo "REFUSED: deny.toml has no [advisories] table to check." >&2
  exit 1
fi

missing_classes=()
for class in "${REQUIRED_ADVISORY_CLASSES[@]}"; do
  # `|| true` is load-bearing: a grep that legitimately matches nothing
  # exits 1, and under `set -e` that kills the script before the
  # emptiness check below can report anything. This project has hit that
  # trap six times, twice in this script's own family
  # (check-workspace-iced-features.sh, check-commit-ci-green.sh) and
  # once in the MSRV extraction in ci.yaml/unpinned-build.yaml. Assign
  # with `|| true`, then test emptiness yourself -- the shape
  # check-wcag-floors.sh already uses.
  found=$(echo "$advisories_section" | grep -E "^[[:space:]]*${class}[[:space:]]*=" || true)
  if [[ -z "$found" ]]; then
    missing_classes+=("$class")
  fi
done

if [[ ${#missing_classes[@]} -gt 0 ]]; then
  echo "REFUSED: deny.toml does not set these advisory class(es): ${missing_classes[*]}" >&2
  echo "" >&2
  echo "An unset advisory class is not 'off' -- it is that class's own default," >&2
  echo "and at least one of those defaults (unsound) excludes transitive" >&2
  echo "dependencies, i.e. every package snora has. That is how this gate" >&2
  echo "reported 'advisories ok' for two releases while three advisories went" >&2
  echo "unreported (RFC-098). Set each class explicitly in deny.toml's" >&2
  echo "[advisories] table, even where the value you want is the default." >&2
  exit 1
fi
echo "Advisory classes set explicitly in deny.toml: ${REQUIRED_ADVISORY_CLASSES[*]}"
echo

# ---------------------------------------------------------------------
# Non-fatal group first, so its output is visible even when the fatal
# group below fails the job. `|| true` is load-bearing under `set -e`:
# without it these checks would abort the script and the advisories
# result -- the one that matters -- would never run.
# ---------------------------------------------------------------------
echo "== licenses, bans, sources (reported, not enforced) =="
"$CARGO_DENY_BIN" check licenses bans sources || true

echo
echo "== advisories (fatal) =="
# `--deny advisory-not-detected` is the load-bearing half of the ruling
# that permits `deny.toml` to carry any `ignore` entry at all (RFC-097
# Unit 2, R-1).
#
# cargo-deny emits `advisory-not-detected` when an ignored advisory no
# longer matches anything in the graph -- i.e. when the reason for
# accepting it has expired. By default that is a warning and the job
# stays green, which would let an accepted risk outlive its own
# justification indefinitely: a rule with nothing to fire it, this
# project's most-repeated defect. Promoted to an error, the gate goes
# red the moment upstream fixes one of the accepted advisories, and
# names the entry to delete.
#
# There is no dated-expiry alternative at this pin: cargo-deny 0.20.2's
# ignore schema is exactly ["id", "reason"], and an `expiration` key
# fails to deserialise.
"$CARGO_DENY_BIN" check advisories --deny advisory-not-detected
