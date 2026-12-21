#!/usr/bin/env bash
set -euo pipefail

# RFC-079: for every consecutive minor release, confirms a migration guide
# exists. `docs/src/guides/migrations.md` promises "each minor release
# ships a focused migration guide" — unconditionally, even to say nothing
# is required. This derives every consecutive minor pair from `git tag`
# and the filesystem rather than a hand-maintained list, and reports every
# gap it finds.
#
# ADOPTION_MINOR is the one boundary constant (RFC-079 Q-3): gaps at or
# after this minor fail the check; earlier gaps are reported as known
# historical and do not fail it. RFC-079 named five explicitly as
# deferred by the owner (0.29->0.30, 0.30->0.31, 0.31->0.32, 0.34->0.35,
# 0.37->0.38) — not backfilled, on purpose. A check that fails on the day
# it ships, for gaps everyone already knows about and has decided not to
# close yet, is a check people learn to ignore — and there is no way to
# notice a check that someone quietly stopped running.
#
# THE PAGE'S LIST OF GAPS (RFC-155 C2, A3-075, A3-076, A3-083). `migrations.md` names the pairs that have no guide in its per-version
# list ("**0.37 -> 0.38: no guide.**", a range "**0.1 -> 0.4**" covering every tagged pair from 0.1 to 0.4). The two lists are compared:
# every pair this check finds without a guide file must be named there, and every pair the page names must be a tagged pair with no
# guide file. So the page cannot promise a guide that does not exist, a written guide cannot stay listed as missing, and a gap cannot
# lose its entry. The sentence "if you are jumping more than one minor, apply each guide in order" is only as true as that list.
#
# Wired into CI's docs job (RFC-087), alongside
# scripts/check-version-snippets.sh (RFC-074) and
# scripts/check-built-links.py (RFC-073).
#
# REQUIRES TAGS. Those two read the working tree; this one derives its
# entire input from `git tag`. `actions/checkout` fetches no tags by
# default, so the docs job pins `fetch-depth: 0` — see the D-1 note
# below and .github/workflows/ci.yaml.
#
# Usage: scripts/check-migration-guides.sh [X.Y.Z]
#
# With no argument it checks the minors that are already tagged. Pass the
# version you are ABOUT to tag and it checks that pair too.
#
# Why that argument exists (2026-09-12). This gate derives its input from
# `git tag`, so the pair `A -> B` does not exist until `B` is tagged --
# which means the gate fires on the push AFTER the cut, never during it.
# 0.46.0 shipped with no 0.45->0.46 guide; the gate went red on the next
# commit and main stayed red for four commits across six days. The guide
# for 0.42->0.43 carries a note predicting exactly this, written by the
# same person who then did it. A gate that can only fail after the
# mistake is shipped is half a gate; passing the pending version is the
# other half, and the release checklist calls it before tagging.

cd "$(git rev-parse --show-toplevel)"

ADOPTION_MINOR=39

# Every distinct X.Y that has at least one git tag X.Y.Z, oldest first.
#
# D-1 (2026-09-02): this pipeline used to run unguarded. With no tags
# visible, `grep` matches nothing and exits 1, `pipefail` makes the
# pipeline 1, and `set -e` killed the script before its first `echo` —
# a silent, instant, output-free exit 1. That is how it failed on every
# CI run from c651e93 to f153a2b without anyone reading it as a gate
# failure.
#
# `|| true` keeps the pipeline from aborting, so the emptiness check
# below can speak. **An empty tag list is a broken environment, not a
# clean bill of health**: with no tags this script sees zero minors,
# finds zero gaps, and would otherwise exit 0 — a green check that
# verified nothing, which is worse than the crash it replaced.
PENDING="${1:-}"
if [[ -n "$PENDING" ]] && ! [[ "$PENDING" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]; then
  echo "usage: $(basename "$0") [X.Y.Z]   (got '$PENDING')" >&2
  exit 1
fi

# The "Jumping several minors" table of docs/src/guides/migrations.md (0.67 follow-up, Unit 3): every row names a release, links
# the guide for it, and that guide's file exists. A row whose link points at no file, or at the wrong release's guide, sends a
# reader who is jumping several minors to a 404 on exactly the page that says which guides matter. Read from the page, not from
# a list here: a new row is checked the day it is written. Independent of the tags, so it runs before them.
JUMP_PAGE="docs/src/guides/migrations.md"
table_bad=0
check_jump_table() {
  local rows row ver link minor expected n=0
  if [[ ! -f "$JUMP_PAGE" ]]; then
    echo "FAIL: $JUMP_PAGE not found" >&2; table_bad=1; return
  fi
  # the rows of the table under the heading, up to the next heading
  rows=$(awk '/^## Jumping several minors/{on=1; next} on && /^## /{on=0} on && /^\| \[[0-9]+\.[0-9]+\]\(/{print}' "$JUMP_PAGE")
  while IFS= read -r row; do
    [[ -z "$row" ]] && continue
    n=$((n + 1))
    ver=$(sed -E 's/^\| \[([0-9]+\.[0-9]+)\]\(([^)]*)\).*/\1/' <<<"$row")
    link=$(sed -E 's/^\| \[([0-9]+\.[0-9]+)\]\(([^)]*)\).*/\2/' <<<"$row")
    minor="${ver#*.}"
    expected="migration-${ver%%.*}.$((minor - 1))-to-${ver}.md"
    if [[ "$link" != "$expected" ]]; then
      echo "FAIL (jump table): row $ver links '$link', expected '$expected'" >&2; table_bad=1
    fi
    if [[ ! -f "docs/src/guides/$link" ]]; then
      echo "FAIL (jump table): row $ver links docs/src/guides/$link, which does not exist" >&2; table_bad=1
    fi
  done <<<"$rows"
  # the premise: the table was found. Nine rows on main when this was written; a table that parses to none checks nothing.
  if [[ $n -lt 9 ]]; then
    echo "FAIL (jump table): found $n row(s) under '## Jumping several minors' in $JUMP_PAGE; expected at least 9" >&2
    table_bad=1
  else
    echo "Jump table: $n row(s), each links its guide and the file exists."
  fi
}
check_jump_table

minors=$( { git tag --list | grep -E '^[0-9]+\.[0-9]+\.[0-9]+$' || true; \
            [[ -n "$PENDING" ]] && echo "$PENDING"; } \
  | awk -F. '{print $1"."$2}' | sort -t. -k1,1n -k2,2n -u || true)

if [[ -n "$PENDING" ]]; then
  echo "Including the pending, untagged version: $PENDING"
fi

if [[ -z "$minors" ]]; then
  echo "FAIL: no release tags visible — this check cannot run." >&2
  echo >&2
  echo "  Tags present in this checkout: $(git tag --list | wc -l)" >&2
  echo "  Expected: tags named X.Y.Z (bare, no 'v' prefix)." >&2
  echo >&2
  echo "In CI this means the checkout fetched no tags; the docs job needs" >&2
  echo "  - uses: actions/checkout@v6" >&2
  echo "    with:" >&2
  echo "      fetch-depth: 0" >&2
  echo >&2
  echo "Locally, run 'git fetch --tags' first." >&2
  exit 1
fi

prev=""
missing_pairs=()
gaps_total=0
gaps_post_adoption=0

while IFS= read -r minor; do
  if [[ -n "$prev" ]]; then
    guide="docs/src/guides/migration-${prev}-to-${minor}.md"
    if [[ ! -f "$guide" ]]; then
      gaps_total=$((gaps_total + 1))
      missing_pairs+=("${prev}>${minor}")
      curr_minor_num="${minor#*.}"
      if [[ "$curr_minor_num" -ge "$ADOPTION_MINOR" ]]; then
        echo "GAP (post-adoption, fails)   ${prev} -> ${minor}   missing: $guide"
        gaps_post_adoption=$((gaps_post_adoption + 1))
      else
        echo "gap (known historical)       ${prev} -> ${minor}   missing: $guide"
      fi
    fi
  fi
  prev="$minor"
done <<<"$minors"

# The page's own list of the pairs it says have no guide, against the pairs found without one.
list_bad=0
check_gap_list() {
  local line text token a b i from to in_range pair n=0
  local -A named=()
  local -a mv=()
  mapfile -t mv <<<"$minors"
  while IFS= read -r line; do
    [[ -z "$line" ]] && continue
    if [[ ! "$line" =~ ^-\ \*\*([^*]*):\ no\ guide\.\*\* ]]; then
      echo "FAIL (gap list): $JUMP_PAGE has a gap entry this check cannot read: '$line'" >&2; list_bad=1; continue
    fi
    text="${BASH_REMATCH[1]// and /, }"
    while IFS= read -r token; do
      [[ -z "$token" ]] && continue
      if [[ ! "$token" =~ ^([0-9]+\.[0-9]+)\ →\ ([0-9]+\.[0-9]+)$ ]]; then
        echo "FAIL (gap list): '$token' in '$line' is not 'X.Y → X.Z'" >&2; list_bad=1; continue
      fi
      a="${BASH_REMATCH[1]}"; b="${BASH_REMATCH[2]}"; from=-1; to=-1
      for i in "${!mv[@]}"; do
        [[ "${mv[$i]}" == "$a" ]] && from=$i
        [[ "${mv[$i]}" == "$b" ]] && to=$i
      done
      if [[ $from -lt 0 || $to -le $from ]]; then
        echo "FAIL (gap list): '$token' names a minor that is not tagged, or runs backwards (tagged minors: ${mv[0]} to ${mv[${#mv[@]} - 1]})" >&2; list_bad=1; continue
      fi
      for ((i = from; i < to; i++)); do named["${mv[$i]}>${mv[$((i + 1))]}"]=1; done
    done < <(sed 's/, /\n/g' <<<"$text")
  done < <(grep -E '^- \*\*.*no guide' "$JUMP_PAGE" || true)
  for pair in "${missing_pairs[@]}"; do
    if [[ -z "${named[$pair]+x}" ]]; then
      echo "FAIL (gap list): ${pair/>/ -> } has no guide and $JUMP_PAGE does not name it as a gap" >&2; list_bad=1
    fi
  done
  for pair in "${!named[@]}"; do
    n=$((n + 1))
    a="${pair%%>*}"; b="${pair##*>}"
    if [[ -f "docs/src/guides/migration-${a}-to-${b}.md" ]]; then
      echo "FAIL (gap list): $JUMP_PAGE names ${a} -> ${b} as having no guide, and docs/src/guides/migration-${a}-to-${b}.md exists" >&2; list_bad=1
    fi
  done
  echo "Gap list: $n pair(s) named on the page, ${#missing_pairs[@]} found without a guide file."
}
check_gap_list

echo
echo "$gaps_total total gap(s) found; $gaps_post_adoption at or after 0.$ADOPTION_MINOR."
if [[ $gaps_post_adoption -gt 0 ]]; then
  echo "FAIL: post-adoption gap(s) — every minor from 0.$ADOPTION_MINOR onward must ship a guide." >&2
  exit 1
fi
if [[ $table_bad -ne 0 ]]; then
  echo "FAIL: the 'Jumping several minors' table of $JUMP_PAGE has a row without its guide." >&2
  exit 1
fi
if [[ $list_bad -ne 0 ]]; then
  echo "FAIL: the page's list of known gaps and the guide files disagree (see 'gap list' above)." >&2
  exit 1
fi
echo "OK — no gaps at or after 0.$ADOPTION_MINOR (the rule's adoption version), every row of the jump table has its guide, and the page's list of gaps is the pairs without one."
