#!/usr/bin/env bash
set -euo pipefail

# Coverage tranche 4, D:T-9: no public documentation names a path of this repository.
#
# docs.rs shows a crate's rustdoc to someone who has the crate and not the repository. A doc comment
# that says "see `docs/src/design/tokens.md`" or "`scripts/check-x.sh` checks this" or "in
# `crates/snora/tests/`" sends them to a path that is not in the package they downloaded. (A link to
# the book's published address is fine; a repository path is not.)
#
# It reads the **built** HTML, after the Rustdoc gate, not the source: what a reader sees includes
# re-exported docs, `include_str!` text and the text of inherited items, none of which a search of
# `src/` finds. Only the six published crates' own pages (`target/doc/<crate>/`) are read, not the
# `src/` source-view pages (`target/doc/src/`, which show private code and its comments by design),
# and not the examples, which are not published.
#
# Not caught: a path that is not one of the three prefixes below (`rfcs/`, `.git-exclude/` and
# `changelog/` are not named: they are not in anything a public item says today and this does not
# claim to enumerate the repository); the same path in a README rendered on crates.io.
#
# Usage: after `cargo doc --workspace --all-features --no-deps`: scripts/check-doc-paths.sh [<target dir>]

cd "$(git rev-parse --show-toplevel)"
DOC="${1:-${CARGO_TARGET_DIR:-target}}/doc"

readonly CRATES=(snora snora_core snora_design snora_style snora_widgets snora_interaction)
# a path of this repository, not preceded by a name character (so `transcripts/` is not `scripts/`)
readonly PATTERN='(^|[^A-Za-z0-9_./-])(crates/snora|docs/src/|scripts/)'

failures=0
pages=0
for crate in "${CRATES[@]}"; do
  dir="$DOC/$crate"
  if [[ ! -d "$dir" ]]; then
    echo "error: $dir does not exist: run \`cargo doc --workspace --all-features --no-deps\` first" >&2
    exit 1
  fi
  n=$(find "$dir" -name '*.html' | wc -l)
  # A crate's docs have at least its index page; a search that read nothing would pass.
  if ((n < 1)); then
    echo "error: no HTML under $dir" >&2
    exit 1
  fi
  pages=$((pages + n))
  while IFS= read -r hit; do
    echo "error: a repository path in a public page: $hit" >&2
    failures=$((failures + 1))
  done < <(grep -rnoE --include='*.html' ".{0,30}${PATTERN}.{0,40}" "$dir" | sed "s|^$dir/||" | cut -c1-220 || true)
done

if ((failures > 0)); then
  echo "$failures repository path(s) in the public documentation of the six crates." >&2
  exit 1
fi
echo "OK: $pages pages of the six crates name no path of this repository (crates/snora, docs/src/, scripts/)."
