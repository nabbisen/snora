# Release process

The workspace uses inheritance for the version number, so a release
is fundamentally one edit. The supporting steps make sure the
release is consistent across crates, examples, and the published
artifact.

## Versioning policy

The rules are in the [versioning policy](versioning-policy.md), including that all member crates share one version.

**No release without a crate change** (owner, 2026-11-18): work on the book, the tests or CI alone ships with no tag
and no publish, and the version number goes to the next release that changes a crate. A change only to
`#[cfg(test)]` code under `src/` is not a crate change for this rule: it is compiled for no adopter.

## One-edit release

```toml
# Cargo.toml at workspace root
[workspace.package]
version = "0.5.1"        # bump
```

This change propagates to every member crate's own version via
`version.workspace = true`. No per-crate *package*-version edit is
needed for that part — internal dependencies between workspace crates
declare `{ workspace = true }` too (e.g. `crates/snora/Cargo.toml`'s
`snora-core = { workspace = true }`) rather than a hand-pinned path and
version.

That covers a **patch** bump completely: the one-edit
`[workspace.package].version` change is the whole release. A **minor**
bump is not one edit, though — `[workspace.dependencies]` at the
workspace root carries its own six `version = "0.NN"` pins (one per
internal crate), centralised rather than absent, and a minor must move
all of them, plus five example manifests that can't use workspace
inheritance at all. See the release checklist below for the specific
files and the exact failure mode of missing one.

## GitHub Actions workflows

Eight workflows run automatically; they have distinct responsibilities:

| Workflow | File | Trigger | Responsibility |
|---|---|---|---|
| **CI** | `ci.yaml` | PR, push to `main` | The full matrix: the jobs of `ci.yaml` (this page does not copy the list). A red run **blocks publishing mechanically** — see Release below. |
| **Release** | `release.yaml` | push of a bare `X.Y.Z` tag | Publishes the workspace to crates.io over Trusted Publishing (OIDC). Refuses before any upload if the tag disagrees with `[workspace.package].version`, if the tagged commit has no completed, successful CI run (RFC-090), or if the tag is not signed by the release key (RFC-140 R-7). |
| **Unpinned build** | `unpinned-build.yaml` | weekly (Monday) and by hand | Builds against unpinned dependencies; run on `main` before tagging (RFC-041). |
| **Docs** | `docs.yaml` | Push to `main` | Build and deploy mdBook to GitHub Pages. |
| **Binary size** | `binary-size.yaml` | PR, push, tags | Measure stripped binary size; append a row to the CSV on release tags. |
| **Build cost** | `build-cost.yaml` | Push to `main`, tags | Measure compile time; append a row to the CSV on release tags. |
| **Supply chain** | `supply-chain.yaml` | weekly (Tuesday) and by hand | Scans the resolved dependency graph against the RustSec advisory database (RFC-097). |
| **Workflow lint** | `workflow-lint.yaml` | push to `main`, PR, by hand | Checks the workflow files themselves. |

One more runs only by hand and is not part of any release: **System appearance probe** (`system-appearance-probe.yaml`, `workflow_dispatch`). It sets the color scheme and the contrast on an Ubuntu, a macOS and a Windows runner and reads what snora's `system-appearance` feature would read, so that the accessibility guide's per-platform table says only what ran. Run it again when mundy, iced or winit moves.

Do not confuse the **CI docs job** (PR gate) with the **Docs workflow**
(deployment). They run mdBook with the same `^0.5` locked version; keeping
them in sync is a release-process invariant.

## Who commits what

**Nobody commits changes they did not make.** The rule binds every role
symmetrically — the architect as much as the dev team.

- **Implementation work is committed by whoever implemented it**, in commits that
  each compile, when the submission is accepted. They wrote it; they can describe it.
- **The architect commits** review results, RFCs, handoffs, and the release
  mechanics — version bump, CHANGELOG roll, RFC folder moves, tag.

**Review the diff, not the path.** Two controls, and the first one alone is not
enough:

1. **`git add -A` is the instrument that makes the coarse violation possible.**
   Stage explicitly. **If `git status` shows paths you did not touch, stop and
   say so** rather than including them.
2. **A file you *did* touch can still contain work you did not.** Explicit
   staging does not help when someone else's uncommitted change sits in the same
   file. **Read `git diff <path>` before staging it**, or stage by hunk with
   `git add -p`.

The second control exists because the first one was not sufficient — see the
second instance in the [Record](#record).

**A consequence, and it is intended:** if implementation work is still
uncommitted at cut time, the release is *blocked* until its author commits it.
That forces the handover to be explicit instead of implicit, and means a release
can no longer quietly contain work nobody signed for.

**The one exception, on the record rather than silent.** If an author is
genuinely unavailable and their work must land, whoever commits it **says so in
the message** — whose work it is, and why they are committing it.

## Who cites what

**Built 2026-09-02 from all six teams' answers to a direct question.** Before
this, "which teams acted on the claim we just withdrew" was guesswork, so
withdrawals went to everyone or to nobody. orbok asked to be on a list; this is
the list.

| Team | Cites snora for | Consequence of a withdrawal |
|---|---|---|
| **orbok** | A WCAG 2.1 AA conformance record naming snora **19 times**; the *status* of **1.4.3**, **1.4.11**, **2.4.7** and **2.5.8** rests on our documentation | **Highest. Tell them first.** Has already absorbed three withdrawals: `text_muted` (0.34.0), the dialog-card border (0.39.0), and 1.4.1 (0.41.1) |
| **arama** | **AA contrast**, in RFC 010, RFC 011 and `docs/src/dev/workspace.md` | They asked explicitly: *"the AA contrast claim is a live citation of ours — that is the one to tell us about directly if it ever moves"* |
| **knotra** | Typography and the six type roles (RFC-056); readability and the **RFC-072 contrast covenant** (RFC-058), quoted as a binding rule in their review process | A covenant change reaches their review process, not just their docs |
| **tekstide** | Focus-ring documentation only. **Not a snora consumer** — no dependency, none planned | Asked to be dropped from *compatibility* letters; the design correspondence is a separate list and worth keeping |
| **aaai** | Nothing. No conformance record, no VPAT | None |
| **apimokka** | Nothing. No conformance record | None |
| **stikk** | Not yet asked (corresponded with since 0.72) | Not known |

**Keep this current by asking, not by inferring.** Every entry above came from a
team answering a direct question; none of it was derivable from our side. Three
of the six turned out to cite us and three did not, and the split was not the one
we would have guessed.

**A withdrawal still reaches a team that cites nothing.** aaai cite us nowhere,
and the 1.4.1 correction still found a real hole on their side — their own
accessibility audit listed four surfaces as color-independent and omitted
toasts, which they raise at ten call sites. knotra and orbok each found an
untested comment in their own code asserting what ours had asserted. **Send the
withdrawal to everyone; use this table to decide who to tell first and who needs
a direct answer.**

## Claims are checked, not trusted

Sitting beside "Who commits what" because it is the same kind of rule: about how
work gets recorded, not about the code itself.

**A claim about what changed or what was measured is either produced by a
command, or labelled as an inference.** Not "verify everything" — say which kind
of thing you are saying.

This exists because six such claims shipped wrong in one cycle (RFC-092), none
caught by a gate, because no gate reads sentences. *"No behaviour change"* over a
diff with two code changes in it. *"The fade drops four of five intents under the
floor"* when the measured answer was zero of ten. *"Confirmed passing on a clean
tree"* for a gate that could not run in CI at all. Three miscounts. **Four were
the architect's**, and the rule binds review results and release commits exactly
as it binds implementation.

The reason is cost, not care. **Verifying a summary costs as much as producing
it** — "no behaviour change" over 29 files is only checkable by reading 29 files
— so a rule demanding that every time gets skipped precisely when the diff is
large, which is when it matters.

What that means in practice:

- **"Documentation only" / "no behaviour change"** is `scripts/check-docs-only.sh
  <rev>`, not a judgement. Add a `Docs-only: yes` trailer and CI checks it for
  you; no trailer, no check.
- **Any count** — fences, findings, re-exports, packages — comes from a command
  quoted alongside it. Three of the six failures were counts made by eye.
- **A measurement names the tree it was measured on.** RFC-086's numbers were
  right; it cited a *pre-fix* table to support a *post-fix* claim.
- **Everything else gets its provenance stated.** The Q-2 research on Trusted
  Publishing separated what was confirmed from what was inferred, unprompted, and
  that is why the ruling took one pass instead of three.

## Release checklist

**The migration guide is the canonical statement of what a release
means for a consumer; a letter to a downstream team carries only what
is specific to that team (RFC-080).** Not because a letter costs more
than the guide — because of *reach*. The RFC-067 re-check obligation
below currently depended on us choosing to write to a team, so it
reached only the teams we decided to write to, and nobody else —
including no future adopter jumping through that version, who is
exactly the person most likely to be carrying a withdrawn claim
without knowing it. Put the re-check in the guide and it reaches
everyone who reads the guide, on their own schedule, whether or not we
ever wrote to them. A letter may still point at the guide; it does not
restate the guide's content.

```text
[ ] Bump [workspace.package].version
[ ] Remove a "Changed in 0.N" note from the book at the cut of 0.(N+3); keep any reason it
    gives, in the present tense (a note is for the person who upgrades, and the migration
    guide of that release holds it).
[ ] If minor: bump snora-core / snora-widgets dep versions across crates
[ ] If minor: bump the hand-pinned `snora` version in
    examples/size_probe_engine/Cargo.toml AND
    examples/responsive_body/Cargo.toml AND
    examples/size_probe_design_engine/Cargo.toml AND
    examples/opt_out_probe/Cargo.toml AND
    examples/gpu_free_probe/Cargo.toml. All five use an
    explicit `default-features = false` path dependency instead of
    `snora = { workspace = true }` (workspace inheritance cannot
    override `default-features`), so none follows the workspace
    version table and each must be hand-edited on every minor bump —
    missing any fails EVERY `cargo` command in the workspace with
    "failed to select a version for the requirement `snora = "^0.NN"`"
    (this has already happened once, on the 0.26.0 bump). Grep for the
    old minor across all `Cargo.toml` files before assuming the
    workspace table alone is sufficient.
[ ] After the version bump and before the push, run every test that reads a
    page, a manifest or a script, without stopping at a failure:
    cargo test -p snora --all-features --no-fail-fast --test <each file under
    crates/snora/tests that has read_to_string, include_str or read_dir>
    # At the 0.74 cut three self-tests had 0.73 written in them. Two were
    # found before the push; the third turned the release commit red, because
    # only four of these files had been run after the bump.
    # A fourth reads the budget CSVs' last row, so only the bots' rows broke
    # it: run project_checks again in the budget commit after the tag.
[ ] Before committing the release, confirm the INDEX holds the release:
    `git diff --cached --stat` must show Cargo.toml's version bump and
    the CHANGELOG roll. Chain the staging and the commit so a failed
    step stops the script (`set -euo pipefail`, or `&&`).
    # 0.50.0's first commit, d524406, carried only an RFC file move and was
    # pushed titled "0.50.0". `git add` had failed with a pathspec error --
    # it named a path `git mv` had already staged away -- and a pathspec
    # error stages NOTHING. The status printed straight afterwards showed
    # every file unstaged, and the next command committed anyway. No tag,
    # so nothing published; f7d6870 carries the release. The tag check
    # would have caught a tag on the wrong commit. Nothing caught the
    # commit.
[ ] Move the [Unreleased] section in CHANGELOG.md to the new version,
    and reset [Unreleased] to "Nothing yet." Then, per RFC-107:
    - under the header, the navigation line (minors only):
      **Upgrading from 0.X:** read the [0.X → 0.Y migration guide](...)
    - the four-label lead: **In short:** / **Code:** / **Appearance:** /
      **Security:**, each filled in ("none" and "unchanged" are values);
      write it as a blockquote with a blank `>` line between labels,
      or Markdown merges the four into one paragraph (0.53.0's first draft did);
    - headings only from Added, Changed, Deprecated, Removed, Fixed,
      Security, with measurement left to the RFC each bullet names;
    - the version's compare link at the bottom, and [Unreleased]
      repointed to compare the new tag ...HEAD;
    - run scripts/check-changelog.sh.
[ ] If the version is 0.X0.0 (a new series): move the closed series
    (0.(X-1)0 – 0.(X-1)9) out of CHANGELOG.md into
    changelog/0.(X-1)x.md, with its compare links, rebasing relative
    links by ../, and add its row to CHANGELOG.md's series table. Copy
    the header of an existing changelog/*.md file. Entry text does not
    change; verify it entry by entry against the tag.
    # RFC-107: series, not size. A reader on 0.27 knows the entry is in
    # changelog/0.2x.md without looking, and a closed file never moves.
[ ] If minor: write docs/src/guides/migration-X.Y-to-X.Z.md, AND its entry in
    docs/src/guides/migrations.md and SUMMARY.md (the index missed 0.62 and
    0.63 until the 0.64 book work). **Unconditional
    — no exceptions for "nothing broke."** A guide for a minor that
    changed nothing required says so in a sentence (RFC-079); it is
    never skipped.
    # CHECK IT WITH THE VERSION YOU ARE ABOUT TO TAG, not bare:
    #     scripts/check-migration-guides.sh X.Y.Z
    # Bare, the script only knows the minors that are ALREADY tagged, so
    # the pair you are cutting does not exist yet and it passes. That is
    # how 0.46.0 shipped with no 0.45->0.46 guide: the gate went red on
    # the next commit instead, and main stayed red for four commits over
    # six days before anyone looked. Passing the pending version is what
    # makes this catch the omission during the cut rather than after it.
[ ] After the guide is written, decide correspondence (RFC-080): which
    teams have something **specific to them** that the guide does not
    already cover for everyone? Write only to those teams, and write
    only the team-specific part — the guide is canonical, the letter
    is specific. **If no team has anything specific, send nothing.** A
    bare "0.X.0 is out, here is the guide" letter is exactly the note
    tekstide asked us to stop sending, and the guide is on the
    published site whether or not anyone gets a letter. The
    correspondence bar itself is unchanged: broken-now, a withdrawn
    claim a team acted on, or they asked.
    # "A withdrawn claim a team acted on" is answerable now rather than
    # guessable — see "Who cites what" below.
[ ] For any capability that arrived, left, or any governance/policy
    decision that answers a question a consumer would ask: apply
    documentation-test-policy.md § "Documentation scope when a capability
    arrives, leaves, a standing answer is invisible, or a claim is
    withdrawn" — grep the default-path docs for the claim it
    contradicts, or add a consumer-facing statement. Five misses reached
    this checklist before the rule did; this line is why it won't be a
    sixth.
[ ] Did this release withdraw, narrow, or correct anything we
    previously told consumers (RFC-067)? There is no grep for this —
    answer it yourself, since you are the person writing the note. If
    yes, the note names **what to re-check**, not only what changed —
    the same distinction a rendered-appearance change's "re-check any
    screenshot tests…" line already makes, now required of a withdrawn
    or narrowed *claim* too. A correction that does not say what to do
    about it reaches nobody who already acted on the old claim — five
    instances across four consumers (`documentation-test-policy.md`'s
    documentation-scope table) is why this line exists. **The note
    lands in the migration guide, not (only) a letter (RFC-080)** — a
    letter to a team with a known stake may point at it in one line,
    but the guide is what reaches a future adopter who was never
    written to.
[ ] Has any recorded conditional deferral's ending condition been met
    (RFC-087)? **The open ones are the ROADMAP's "Wanted, not scheduled"
    table — read it, do not rely on recalling them.**
    A deferral must name the condition that ends it; this line is what
    re-checks it, so it stops being renewed by habit instead. The `check-*` scripts' own manual-to-gate deferral was
    renewed three times (RFC-073, RFC-074, RFC-079) with its condition
    ("all three pass on a clean tree") true the whole time, before
    RFC-087 finally re-checked it.
[ ] Re-evaluate feature-gating-criteria.md's "Current status" table
    (RFC-062) — the table itself says to do this and nothing pointed at
    it for ten minors, which is why it went stale in the first place.
    Re-derive indicator 2 (`widgets_diff_bytes`) against the latest
    binary-size.csv row; re-check indicators 3 and 4 against the current
    manifests rather than inheriting the prior row's answer; note any
    new field requests for indicator 5. Also re-run the accessibility-
    tree trigger's check —
    `cargo tree -p snora --all-features | grep -i accesskit` — and update
    design-decisions.md's register with the result and this release's
    date if it changed.
[ ] Read the new `design_overhead_ratio` row against
    build-cost-budget.md's watch points. Gate 9b closed at 0.37.0 on four
    rows, so this is ongoing monitoring, not a closure check — and it is
    monitoring with a stated floor: zero-code releases have moved the ratio
    by up to 6.35%, so treat a move under ~10% as noise and investigate
    above it, by first re-measuring the two tags locally, interleaved and
    cold (build-cost-budget.md § Watch points). The absolute millisecond
    columns are raw record, never a trend (RFC-050).
    # Corrected 2026-11-29: this cited a -4.44% move "across a release that
    # changed no executable code"; that release changed 16 files under
    # crates/ (the 0.67 audit, request C).
[ ] Update the budget numbers in the FIRST commit after the bot's two
    rows, before any other push: indicator 2's cell in
    feature-gating-criteria.md, and the newest ratio in
    build-cost-budget.md's "The next row" paragraph.
    # scripts/check-budget-prose.py (the Docs job, 0.67) compares them
    # with the CSVs' last rows, so the next push is red until they match.
    # The bot's own commits carry [skip ci], so that next push is this one.
[ ] Restate ROADMAP.md: the release just cut leaves "Now" for one line in
    "History" (its patch releases join that line); "Now" and "Next" are
    written again from what is accepted and scheduled. The sections keep
    their order: Now, Next, Wanted (each with its trigger), Toward 1.0,
    Off the roadmap, History. No link into .git-exclude/.
    # Owner, 2026-12-16 (H-1): "Recently shipped" had grown to 606 lines
    # by moving items, never restating; this line keeps it from recurring.
[ ] Move v0.NN RFCs from rfcs/accepted/ to rfcs/done/ (five-folder
    variant — an accepted RFC lives in accepted/, not proposed/); update their
    Status fields and the rfcs/README.md index
[ ] Run cargo-semver-checks against the previous release, on all six crates:
    # A heavy local step: run it under the owner's Local Machine Resource
    # Rules -- `nice -n 19 ionice -c 3`, at most half the cores
    # (CARGO_BUILD_JOBS), only when the load average is under half the cores
    # and the CPU is under 85 °C (pause until under 70), and report its
    # duration and peak temperature.
    cargo-semver-checks --release-type patch --baseline-version <previous X.Y.Z>
    installed --locked at 0.51.0 into an isolated root (not ~/.cargo).
    EVERY finding must be named in this release's CHANGELOG (Changed,
    breaking) and its migration guide; an unnamed finding stops the cut.
    # Ruled 2026-11-30 (0.68 coverage, Unit 1): at the cut, not in CI. In
    # 0.x a minor may break, so `--release-type patch` is what lists the
    # breaks; it cannot see a facade re-export change, which
    # public_signature_guard.rs covers. NOR A CHANGED RETURN TYPE: at the
    # 0.70.0 cut it reported snora-widgets as needing nothing while
    # design::button's variants had gone from Element to Button. Name every
    # signature change from the CHANGELOG and the guide yourself; the tool's
    # silence is not a clean bill. 0.67.0's one finding, Icon's
    # #[non_exhaustive], was declared: a true positive.
[ ] Answer the four versioning-policy questions for any public API change
    (see docs/src/contributing/versioning-policy.md)
[ ] Confirm the migration guide required above was actually written —
    not conditional on whether anything broke or renamed (RFC-079; this
    line previously said "if any public API broke or renamed," which
    disagreed with the unconditional rule above and was the second copy
    of the same requirement drifting on its own)
[ ] Run scripts/check-version-snippets.sh and fix every snippet it names
    (RFC-074 — derives the expected minor from Cargo.toml itself, so this
    replaces enumerating files by hand; iced version stays unchanged)
[ ] Re-run cargo metadata; confirm every crate reports new version
[ ] Confirm Cargo.lock is current and its diff (if any) is intentional —
    `git status --porcelain Cargo.lock`; if it shows a diff, review what
    moved and why before committing. A lockfile that drifts unreviewed is
    worse than none: it carries the implied assertion that someone looked.
[ ] The MSRV holds against the committed Cargo.lock: read CI's "MSRV holds
    against the committed lockfile" job on the release commit (below)
    # an MSRV not re-checked at release time is a claim, not a fact
[ ] Confirm no resolved dependency declares a higher rust-version than the
    declared MSRV: cargo metadata --format-version 1 --all-features
[ ] Run the advisory gate and decide, in person, what it found:
    scripts/check-advisories.sh   (or the supply-chain workflow via
    workflow_dispatch — same code either way)
    # This step is a human decision, deliberately. It is NOT a refusal in
    # release.yaml: an advisory sometimes has no fixed version, and a
    # workflow step cannot weigh severity, reachability, or whether a fix
    # exists. A hard refusal that cannot would make snora unreleasable
    # through no fault of ours, and would be routed around the first time
    # it was wrong. So the gate reports and a person rules.
    #
    # GREEN is not "nothing to do": green includes the advisories accepted
    # in deny.toml's `ignore` list. Read their reasons at least once per
    # minor and confirm each still describes the graph.
    #
    # RED means one of two things. A NEW advisory: clear it if a fix
    # exists, otherwise weigh it and either add an `ignore` entry with
    # reachability, reasoning and a retirement condition, or hold the
    # release. An `advisory-not-detected` ERROR: an accepted advisory has
    # stopped matching the graph — upstream fixed it. Delete that entry;
    # that error is the mechanism working, not a problem.
    #
    # BEFORE recording anything as upstream-blocked, CHECK THE PARENT.
    # `cargo update -p <vulnerable-crate>` reporting "Locking 0 packages"
    # does NOT mean there is no fix — it means the fix is outside the
    # range the crate's *parent* declares. Try `cargo update -p <parent>`.
    # This is not hypothetical: on 2026-09-12 the implementer, the
    # reviewer, and the advisory's own Solution: line all named the
    # command that locks 0 packages, and two real vulnerabilities were
    # written off as unfixable for half a day. Updating the parent fixed
    # both inside MSRV. A remedy suggestion is not a reachability finding.
[ ] Audit for security flaws (owner's release rule, 2026-12-16).
    If this release adds a new data flow, an external integration, or
    permission logic (for snora: reading a system setting over D-Bus or a
    portal, a file read, a network call, a dependency with a build script),
    update docs/src/reference/threat-model.md. Otherwise read each control
    the threat model lists and confirm it still holds. Either way, the
    CHANGELOG's **Security:** label says which ("unchanged" is a value).
[ ] Verify every doc matches what changed: the book pages each RFC in this
    release names, the rustdoc of every changed public item, and the
    migration guide.
[ ] Read CI's result for the release commit: EVERY workflow green, not only
    ci.yaml's (Docs, Workflow lint, Binary size and Build cost are separate
    workflows). CI is the full matrix (owner's Local Machine Resource Rules,
    2026-12-16): fmt with --all, clippy in all three forms, every crate's
    tests, the feature matrix, the MSRV job, the docs build and test, the
    workflow lint, both renderers. Do not repeat them locally on the same
    commit; release.yaml refuses a tag whose commit is not green
    (scripts/check-commit-ci-green.sh), so a gate cannot be skipped.
    # Before 2026-12-16 this checklist ran fmt, check, clippy and the tests
    # by hand, and noted that `cargo fmt --check` had once silently stopped
    # passing while still listed here. The lesson stands in another form:
    # do not tick a gate you have not seen pass. Seeing it pass is reading
    # CI's run for this SHA (by its full SHA: `gh run list --commit`).
[ ] From the Rust quality gate's log on that run: the Doc-tests counts per
    crate match documentation-test-policy.md's "Current counts" table;
    update that table if a doctest was added, removed, promoted, or newly
    ignored. Every fence left at `ignore` carries a stated reason (RFC-064):
    `grep -B1 '```rust,ignore\|```ignore' crates/ -r --include="*.rs"`.
[ ] No example in examples/README.md's acceptance matrix was removed
    (CI's workspace check compiles them).
[ ] The workbench's checklist (docs/src/getting-started/06-workbench.md) is held by
    tests, not by a person (owner, 2026-12-16): read CI's drawn tests for its
    items on the release commit. Nobody does a hand pass. The tests are
    crates/snora/tests/workbench.rs, which drives the example's own `update`
    and `view` through the rig (RFC-155 Unit 2); the page says what they do not
    hold (the key subscription, each intent's own colors, a real window).
    # On this machine every window, a nested X server included, joins the owner's
    # desktop (the 0.73 cut). The 0.73 map (11 items guarded, 6 in part, 1 not) is
    # retired: RFC-155's request B could not reproduce it, and counted by the
    # library's behaviour 14 of the 18 items had a named test, 3 in part and 1 none,
    # and by the example's own wiring none of 18. The file above is what closes it.
[ ] cargo package --workspace
    # A heavy local step: run it under the owner's Local Machine Resource
    # Rules -- `nice -n 19 ionice -c 3`, at most half the cores
    # (CARGO_BUILD_JOBS), only when the load average is under half the cores
    # and the CPU is under 85 °C (pause until under 70), and report its
    # duration and peak temperature.
    # Inspects all six .crate archives (snora-core, snora-design,
    # snora-style, snora-interaction, snora-widgets, snora — snora-style added
    # in RFC-055, 0.32.0; snora-interaction in RFC-116, named snora-control
    # until 0.57.0, whose last release is a notice crate packaged with them). Examples are ALSO packaged (each emits "manifest has no
    # description"); `publish = false` stops them being *published*, not
    # packaged, so no exclusion flag is needed but the output is noisier
    # than "six archives". Corrected at 0.38.0 — the previous wording
    # said they were skipped, and they are not.
    # Do NOT package the six crates individually (see "Publishing").
[ ] Merge to main, then dispatch the `unpinned-build` workflow on main and
    confirm a green run BEFORE tagging.
    # WHEN IT IS RED FOR SOMEONE ELSE'S REASON: still hold. 2026-09-03,
    # cutting 0.44.0, this fired for the first time and caught an
    # upstream break, not ours — tinyvec 1.13.0, published that day and
    # not yanked, does not compile (`cannot find macro 'vec'`).
    # Our lockfile pinned 1.11.0, so CI was green and the tagged tree
    # was sound.
    # "It is not our bug" is the argument that would tag past this
    # check every time it ever fires, since a pinned-green/unpinned-red
    # split is almost always upstream. It is not the right question.
    # The right question is whether tagging makes anything better:
    # 0.44.0 had no consumer-visible change, so waiting cost nobody
    # anything and the check went green on its own once upstream moved.
    # If a release DOES carry something consumers need, weigh that
    # against shipping into a window where a fresh `cargo add` fails —
    # and record which way you went and why.
    # `workflow_dispatch` only works for workflows already on the default
    # branch, so this cannot be verified from a feature branch. A workflow
    # that has never executed is exactly the failure RFC-041 was raised to
    # fix — do not skip this.
[ ] git commit, THEN pull --rebase, THEN tag — in that order
    git tag -s X.Y.Z -m "X.Y.Z"
    # -s is REQUIRED: this repo sets `tag.gpgsign true`, so a bare
    # `git tag X.Y.Z` fails with "fatal: no tag message?" — which reads
    # like a message problem and is actually a signing one. Signed tags
    # are annotated, so -m is mandatory too.
    # Tagging before rebasing leaves the tag on a commit the rebase
    # orphans: `git merge-base --is-ancestor X.Y.Z^{commit} main` fails,
    # and the release tag is not in main's history. The measurement bots
    # append to main between your commit and your push, so a rebase is
    # NORMAL on this repo, not an exception.
[ ] Verify the tag is on main BEFORE pushing it:
    git merge-base --is-ancestor X.Y.Z^{commit} main && echo on-main
    # If it is not, delete the local tag and re-tag. If you already pushed
    # it, cancel any tag-triggered measurement runs first — otherwise
    # re-pushing the tag appends a SECOND row for the same version.
    # SAME TRAP FOR TEST TAGS: binary-size.yaml and build-cost.yaml
    # trigger on ANY tag, so a scratch tag pushed to exercise
    # release.yaml appends a row named after it to both CSVs. This
    # happened on 2026-09-02 with a `9.9.9` test tag (RFC-090 Unit 2)
    # and had to be reverted by hand. Delete the rows AND the tag after
    # any such test, and check both CSVs, not just the tag list.
[ ] git push origin main && git push origin X.Y.Z
    # Tags carry no `v` prefix, matching Rust crate convention. This is
    # now ENFORCED, not remembered: release.yaml triggers on
    # ['[0-9]+.[0-9]+.[0-9]+'], so a `v`-prefixed tag does not publish
    # at all. 0.41.1 was first tagged `v0.41.1` against 67 bare tags,
    # which is why the pattern exists (RFC-090).
    # Pushing the tag IS the publish. See "Publishing" below.
[ ] Confirm CI is green ON THE COMMIT YOU ARE ABOUT TO TAG, matched by SHA:
    bash scripts/check-commit-ci-green.sh HEAD
    # Do NOT use `gh run list --workflow CI --limit 1` for this. Right
    # after a push, the newest registered run is still the PREVIOUS
    # commit's, so `--limit 1` returns a green result for the wrong
    # commit and `gh run watch` exits 0 immediately on it.
    # That happened cutting 0.44.0 (2026-09-04): the tag was pushed on a
    # commit whose own CI was still in_progress, and release.yaml
    # refused at its second gate — correctly, and against a reviewer who
    # believed he had checked. The script above queries by head_sha and
    # cannot make that mistake.
    # Recovery if you tag early: wait for that commit's CI, then re-run
    # the failed Release run. The tag does not need deleting or moving.
[ ] After tag push: confirm a NEW ROW EXISTS for this version in
    docs/src/reference/binary-size-budget/binary-size.csv on main —
    `git show main:docs/src/reference/binary-size-budget/binary-size.csv | tail -1`
    and check its `version` column equals the tag just pushed. This is the
    falsifiable check; "the workflow run is green" is not, because a
    workflow that never triggers reports nothing rather than failing (the
    exact failure mode RFC-041 exists to fix — the tag-pattern mismatch
    that caused it went unnoticed for six releases specifically because
    only the run's status, not the row's existence, was ever checked). If
    no new row exists, treat it as a release blocker: check the Actions
    tab for whether the `binary-size` workflow triggered at all on the
    tag, not just whether a triggered run went green. If the diff column
    exceeds 150 KiB (153,600 B), follow up per feature-gating-criteria.md indicator 2.
[ ] CONTENT-check that same binary-size row (RFC-044 — a row existing says
    nothing about whether its fields are right; this is the check that
    would have caught RFC-043's `widgets_diff_bytes = 0` at release time
    instead of a release later):
    `git show main:docs/src/reference/binary-size-budget/binary-size.csv | tail -1 | cut -d, -f8`
    must print `ubuntu-latest` — field 8, `runner_os`. If it prints
    `Linux`, the `SNORA_RUNNER_OS` override did not reach the script;
    treat it as a release blocker and investigate before publishing, do
    not just note it and move on.
    `... | cut -d, -f4` (`widgets_diff_bytes`) must be **non-zero**. A `0`
    means the probes are byte-identical again and are measuring nothing —
    treat it as a release blocker.
[ ] After tag push: confirm a NEW ROW EXISTS for this version in
    docs/src/reference/build-cost-budget/compile-time.csv on main —
    `git show main:docs/src/reference/build-cost-budget/compile-time.csv | tail -1`
    and check its `version` column equals the tag just pushed. Same
    failure-mode note as above: verify the row, not just workflow status.
    If no new row exists, treat it as a release blocker. (No ceiling
    applies to build_widgets_ms: the 30 000 ms one was retired in 0.67,
    since a cold build exceeds it on every row; build-cost-budget.md,
    "No absolute ceiling". Read design_overhead_ratio instead, below.)
[ ] CONTENT-check that same compile-time row (RFC-044, same rationale as
    the binary-size content-check above):
    `git show main:docs/src/reference/build-cost-budget/compile-time.csv | tail -1 | cut -d, -f9`
    must print `ubuntu-latest` — field 9, `runner_os`. This field number
    does NOT move when a column is added (RFC-050 appends
    `design_overhead_ratio` as the LAST field, field 11, specifically so
    this check and every other positional read of an existing field
    keeps working unchanged — see build-cost-budget.md's append-only
    column note). If it prints `Linux`, treat it as a release blocker,
    same as above.
    `... | cut -d, -f2` (`check_workspace_ms`) must be **at least 10 000**
    (plausibly cold — tens of seconds, not milliseconds). A value in the
    hundreds or low thousands means a dependency cache was restored and
    the "cold" build is warm — the exact defect RFC-043 fixed once
    already; treat it as a release blocker and check that
    `build-cost.yaml` still has no `Swatinem/rust-cache` step.
[ ] After both budget workflows have finished for the tag:
    `git fetch --tags && scripts/check-budget-rows.sh X.Y.Z`, on an up-to-date main.
    Both CSVs hold exactly one row for the tag (RFC-155).
[ ] cargo publish --workspace   — FROM A CLEAN TREE AT THE TAG
    # cargo packages the WORKING DIRECTORY, not the tagged commit. If other
    # work is in flight, publish from a throwaway worktree:
    #   git worktree add --detach /tmp/pub X.Y.Z && cd /tmp/pub && cargo publish --workspace
    # Cargo refuses a dirty tree by default. NEVER pass --allow-dirty.
    # ONE command — cargo resolves member order itself. Do not publish the
    # six crates individually; an interrupted per-crate sequence leaves a
    # public tag with `snora` itself missing from crates.io, and anyone
    # depending on the new minor gets a resolution failure until it is
    # finished. See "Publishing" below.
[ ] Confirm all six crates report the new version on crates.io
```

### Publishing

**A crate's first version (RFC-116, 2026-11-07).** Trusted Publishing is configured per
crate, on crates.io, and cannot be set up for a crate that does not exist yet. When a
release introduces a new workspace crate:
1. **Before pushing the tag,** from a clean worktree at the release commit, publish
   that crate alone with the owner's local token: `cargo publish -p <crate>`.
2. **The owner adds its trusted publisher** on crates.io: this repository,
   `release.yaml`.
3. **Push the tag.** `release.yaml` skips every crate whose exact version is already
   on crates.io, and publishes the rest (`scripts/publish-plan.sh`, RFC-116 Unit 2b).

The first instances are `snora-control`, at 0.55.0, and `snora-interaction`, at
0.57.0 (the rename).

**What the plan checks, and what it does not.** `publish-plan.sh` asks crates.io, per
crate, whether the exact `name@version` exists. Anything but "yes" or "no" stops
the run before it asks for a credential. It logs each decision. **It checks that a
version exists, not what it contains:** a crate published locally from the wrong
commit is skipped like any other. Step 1's "clean worktree at the release commit" is
what guards that. A yanked version counts as existing, since it cannot be republished.
The same skip makes a re-run after a partly failed publish safe.

**Pushing the tag publishes. There is no command to run here.**

`release.yaml` triggers on a bare `X.Y.Z` tag, checks out that tag, and runs
`cargo publish --workspace` — one command, six crates. It
authenticates with crates.io **Trusted Publishing** (OIDC); there is no
long-lived token anywhere in this repository.

Before any upload it refuses if:

1. the tag does not match `[workspace.package].version` in `Cargo.toml`, or
2. the tagged commit has no **completed, successful** CI run — including when
   it has no run at all, which is a refusal and not a pass, or
3. the tag is not an annotated tag whose signature verifies against the release key kept in this repository
   (RFC-140 R-7).

Watch the run. If it refuses, the message names what disagreed.

#### Why this is not a checklist item any more

This section used to ask three things of whoever was cutting: confirm CI is
green, publish from a clean tree at the tag, and name the tag `X.Y.Z`. All three
were rules a person had to remember, and **all three were broken during the
0.41.1 cut by the person who wrote them** — published on a red `main`, from a
laptop, under a tag first named `v0.41.1`.

They are now properties of the mechanism instead (RFC-090):

| Was | Is |
|---|---|
| Remember to check CI is green | `release.yaml` refuses a commit without a green run |
| Publish from a clean tree at the tag | The workflow's checkout of the tag *is* the clean tree |
| Tag `X.Y.Z`, not `vX.Y.Z` | The trigger pattern does not fire on anything else |

The one rule in this section that never failed was the dirty-tree rule, and it
never failed because **cargo refused** — not because it was written down well.
That is the whole argument, and it is why the list above is short.

#### Break-glass: publishing by hand

Permitted **only** when `release.yaml` itself is broken, **and** the owner says
so for that specific release. Not an equal alternative — an exception with a
named condition, because an exception without one becomes the default:

```bash
git worktree add --detach /tmp/publish-X.Y.Z X.Y.Z
cd /tmp/publish-X.Y.Z && cargo publish --workspace
```

Publish from a throwaway worktree at the tag, never from a working directory
with other work in flight: `cargo publish` packages the **working directory**,
not the tagged commit. Cargo refuses a dirty tree by default, which is the
guard; **never pass `--allow-dirty` to get past it.**

This is not hypothetical: 0.27.1 was cut while the 0.28.0 work sat uncommitted,
and cargo's dirty-tree refusal is what stopped a docs-only patch from shipping
two unreleased features' source.

Cargo computes the dependency order from the manifests
(`snora-core` and `snora-design` have no internal dependencies;
`snora-style` depends on `snora-design`; `snora-interaction` depends on
nothing of snora's; `snora-widgets` depends on `snora-core`,
`snora-interaction`, `snora-design` and `snora-style`; `snora` depends on all
five) and waits
for each to become available on crates.io before publishing the next. The
order cannot drift from the manifests, because nothing restates it.

#### Why not one `cargo publish` per crate

That was this project's process until v0.27.0, and it predates
`cargo publish --workspace`. It had two costs:

- **A hand-maintained order.** A restated dependency order is a second
  source of truth that can disagree with the manifests.
- **Packaging appeared broken on every minor bump.** Once
  `[workspace.dependencies]` moves from `0.26` to `0.27`,
  `cargo package -p snora-widgets` fails with

  ```text
  error: failed to select a version for the requirement `snora-core = "^0.27"`
  ```

  because that version is not on crates.io yet. This is not a fault, and
  earlier revisions of this page carried a long explanation of why it was
  expected. `cargo publish --workspace` removes the condition rather than
  explaining it.

A half-published release is the failure this avoids: if the sequence is
interrupted partway, the tag is public while `snora` itself is missing, and
anyone depending on the new minor gets a resolution failure until it is
finished.

#### `--no-verify`

`cargo package --no-verify` skips the *build* verification step; it does
**not** skip dependency resolution. It is occasionally useful for
inspecting a `.crate` archive's contents in isolation, but it is not part
of the normal release path.

## Examples are not published

The `examples/*` crates set `publish = false` in their
`Cargo.toml`. They are part of the workspace for `cargo check` and
`cargo run -p` convenience but never go to crates.io.

## Record

What happened, kept as it was written. The rules above are the current ones.

### Authorship incidents (2026-09-01 and 2026-09-02)

#### The instance this rule exists for

Commit **`df1752d`** (2026-09-01, since split) was titled *"RFC-085 header:
correct the release target to 0.42.0"* and contained **700 lines implementing
two Critical RFCs** — `contrast_tests.rs`, the dialog fix, `render.rs`, four
widget files. The architect ran `git add -A` for a one-line header edit while
the dev team's accepted-but-uncommitted work sat in the tree.

Nothing was lost and CI stayed green. **The history said something untrue**, and
it said it because implementation work was waiting in the working tree for
somebody else to commit it. It was split into three honest commits and
force-pushed the same day.

Raised as a clarification request by the dev team, who noticed that nothing
assigned commit responsibility in writing and declined to keep calling the
observed pattern a rule.

#### The second instance — the commit that wrote this rule broke it

Commit **`302a83d`**, which added the section you are reading, contains the
dev team's RFC-087 checklist line (*"Has any recorded conditional deferral's
ending condition been met"*). The architect staged
`docs/src/contributing/release-process.md` **explicitly**, not with `-A`,
believing the file held only his own new section. Their accepted-but-uncommitted
line was already in it.

**Explicit staging was not enough, and that is the whole point of control 2.**
The rule as first written caught unexpected *files*; this was an unexpected
*hunk* inside a file the architect legitimately owned. Found minutes later when
the dev team's own commit (`c651e93`) turned out not to contain a line that
should have been theirs.

Left in place rather than re-split: the line is correct, it names RFC-087 in its
own text, and both commits describe their subject honestly. **Splitting history
twice in one day for one checklist line would cost more than the tidiness is
worth** — but the rule gained control 2 the same hour.

#### The third authorship incident, and the first with a technical cause

`914fe92` through `3efb548` were pushed authored *and* committed as
`RFC-092 Test <test@example.com>`. The cause was not carelessness about identity:
a `git config user.email` run inside a **linked worktree** wrote to the shared
repo-level `.git/config`, because a linked worktree does **not** get its own
config unless `extensions.worktreeConfig` is enabled. It is not, here.

The worktree was removed; the identity override outlived it, and every commit in
that checkout for the next twelve minutes carried the fake identity — two the
implementer's, three the architect's, including the commit fixing an unrelated CI
break.

**If you need a throwaway identity, use `git -c user.name=… -c user.email=…
commit`, or a separate clone.** A bare `git config user.*` in a worktree is
repo-global, and it is silent about that.

Rewritten and force-pushed 2026-09-02 after the owner ruled: five tip commits, no
tag inside the range, one worktree, no PRs, and the tree hash identical before and
after. The two documents citing the old SHAs were updated in the same pass —
rewriting history invalidates every reference to it, which is its real cost.

### The deferral register, as it stood until 0.74

Until 0.74 the open deferrals were listed on this page. They are now the ROADMAP's
["Wanted, not scheduled"](https://github.com/nabbisen/snora/blob/main/ROADMAP.md#wanted-not-scheduled) (RFC-152 R-5), one list of everything that waits on a trigger. The section, as it was:

#### Deferrals waiting on a condition

The checklist step *"Has any recorded conditional deferral's ending condition
been met"* has existed since RFC-087 and had **nothing to read**. Answering it
meant recalling which deferrals were open, which is the memory-based control this
project keeps proving does not hold. This is the list it points at.

**Add a row whenever a deferral is made.** A deferral with no row here is one
nobody will re-check, which is the failure RFC-087 documented across three
releases. When a row ends, move it to [the Record](#deferrals-that-ended).

| Deferral | What is deferred | Ends when | Blocked on us first? |
|---|---|---|---|
| **Repository settings for the release path** (owner, 2026-11-28) | GitHub's "require SHA pinning" for Actions, and "Immutable releases" (a published release's tag cannot be moved or deleted) | **Any one of:** a second account gets write access to the repository; a release tag is moved or deleted, by anyone, for any reason; a release starts attaching files (binaries, archives) to its GitHub release. Not required now: the owner is the only account with write access, CI's `check-action-pins.sh` refuses an unpinned action on every push (RFC-140), and crates.io already makes each published version permanent | **No.** Each is one switch in the repository's settings, the owner's |

**The last column is the part worth copying.** A condition that depends on someone
else knowing something is unreachable until we tell them — so a deferral whose
trigger is "a consumer asks" carries an obligation on *us*, and it belongs in the
row rather than in whoever wrote it.


### Deferrals that ended

Rows of the table above that were closed or discharged, with the reasoning that closed them.

| Deferral | What is deferred | Ends when | Blocked on us first? |
|---|---|---|---|
| ~~**RFC-093 Q-1**~~ **— closed 2026-09-12, ruled no** | Adding a non-color cue to toast intents and notice tones | **The condition was withdrawn as unfireable, and the question ruled on its merits instead.** *"A consumer asks for it"* could not see the case that mattered: **orbok had already built one** (`67c4378`, 2026-06-17, three months before our withdrawal, so independent of it), and a consumer who builds the channel themselves is stronger evidence than one who asks — the condition counted it as silence. Two more of the six were **absent, not "no"**. Ruled rather than re-deferred, because renewing a deferral whose condition was poorly drawn is how the `check-*` manual-to-gate row survived three renewals with its condition true throughout. **Merits:** the gap is already closed by division of labour — `accessibility.md` states it and the channel register's test fails if claim and code diverge — the beneficiary is a future adopter who has not arrived, and three plausible cue designs exist with no requirement to choose between them. Full reasoning in RFC-093 | **No.** Reopens on a different tell: somebody reporting they *expected* the prefab to carry the channel — a documentation failure, not an API gap. Adding a cue stays additive under RFC-036, so waiting costs nothing |
| ~~**Feature-gating indicator 1**~~ **— discharged 2026-09-12** | Assessing compile time at all | **Fired: the measurement exists.** Taken on a developer machine and recorded in `feature-gating-criteria.md`. **~0.2 s marginal, ~150× under the 30 000 ms bar**, so the indicator is **not met** — and the assessment found two things worth more than the number. **The procedure printed on that page measured a no-op** (`cargo clean -p <pkg>` does not reach the release profile, so the timed release build returned in 393 ms with nothing rebuilt) — RFC-052's own defect, in the procedure for assessing an indicator, six minors after RFC-052 fixed it in the script. And the **threshold's magnitude fits the cold-closure quantity (29 523 ms measured) rather than the marginal one**, which per-widget gating cannot reduce at all | **No.** One thing left, and it is the owner's: restate the threshold against the quantity the command measures, or change the command to match. Recording both numbers was the measurement's job; rewriting a threshold is a design decision |
| ~~**0.44.0's tag**~~ **— discharged 2026-09-04** | Tagging and publishing 0.44.0 | **Fired.** `tinyvec` shipped 1.13.1 and then 1.13.2; a fresh resolution now builds. Verified locally (`cargo update -p tinyvec` → 1.13.2, workspace checks clean) and by re-dispatching `unpinned-build` on `main`, green. **Note 1.13.0 was never yanked**, so a consumer whose own lockfile pinned it stays broken until they update — the fix was a new version, not a withdrawal | No — held one day, cost nobody anything, and the check went green on its own exactly as the hold assumed |
| ~~**Multi-platform CI**~~ **— closed 2026-09-06, not warranted** | Extending CI beyond `ubuntu-latest` | **Fired at the 0.46.0 cut and answered no.** The owner asked what was actually left to do given snora has no OS-dependent code, and checking settled it: `cargo update --dry-run` on our own workspace **does not move `windows` or `gpu-allocator` at all** — our graph holds `windows` at 0.58.0/0.62.2 and a full re-resolution leaves both untouched. **A Windows `unpinned-build` would not have caught arama's bug.** | **Nothing.** The mitigation already shipped: the 0.41→0.42 guide tells consumers to re-resolve and says their own CI is the only thing that sees this class |
| ~~**The other 32 unswept gate rows**~~ **— discharged 2026-09-12, condition fired** | Re-deriving the rows of `api-freeze-review.md` that RFC-094 left alone | **Fired exactly as written.** The condition was *one more found stale by other work*; **D-7** was the second — its row claimed a per-minor scope review and named v0.24 as its last clean point, 23 minors during which `snora-widgets/src` moved +1,897/−788 across 28 files. Sweep performed: 19 rows dated, four gates moved (D-3, D-4, D-7 closed; the feature-flag row re-ticked), two release-hygiene rows closed on measurements that accumulated after they were opened, and one real defect found and fixed — `reference/vocabulary.md` claimed to list *every public enum in snora-core* and had omitted two since 0.39.0. See the register's own **Sweep record** | **No.** Judgement-only rows were left undated deliberately: under RFC-094's Q-2 convention an undated row already says nobody has re-derived it, and dating them to look complete would destroy the register's only signal |

**Why it was closed, since the reasoning is worth more than the row.** The
recommendation to add Windows and macOS to `unpinned-build` was mine, and it did
not survive being checked.

1. **`ci.yaml` on Windows was never the answer** — our CI builds from the
   committed `Cargo.lock`, and arama's failure was a *re-resolution*.
   `unpinned-build` is the only job that runs `cargo update`.
2. **`unpinned-build` on Windows is not the answer either.** Checked
   2026-09-06: `cargo update --dry-run` on this workspace leaves `windows` and
   `gpu-allocator` untouched. Our requirement set still holds `windows` at 0.58;
   arama's had lost the requirements doing that. **We cannot reproduce the bug
   because we are not the consumer.**
3. **snora has no OS-dependent code** — zero `cfg(target_os)`, `cfg(windows)`,
   `cfg(unix)`, `cfg(target_family)` in `crates/`.

**The failure class is consumer-graph-shaped, not framework-graph-shaped.** It
depends on what *else* a consumer depends on, so no amount of platform CI on our
side reaches it. The correct mitigation is telling consumers, which the
0.41→0.42 guide already does.

Recorded because the wrong version of this change is plausible enough that
someone will propose it again.




**When the letter goes.** Both open questions above wait on the same letter, and
the owner ruled 2026-09-03 that it goes **after RFC-094 and RFC-095's work is
complete**, not before — so it ships with a release that has its own reason to
exist rather than as a note about pending questions. Concretely: RFC-094 lands →
0.44.0 is cut → the letter carries the color-alone division of labour (RFC-093
Q-1) *and* the `Emphasis`/`Size` question (RFC-095 Q-1) → answers rule RFC-095's
Q-1 → 0.45.0 acts on it.


### Workflow hygiene: action pinning and `permissions:` — deferred together

**Opened 2026-09-12. Condition: either item needing a change for its own sake,
or a third joining them.**

Two small findings surfaced in the same week, from two different reviews, and
neither is worth a unit alone:

| Finding | State today | Why deferred |
|---|---|---|
| Third-party actions resolve by **moving ref** — `dtolnay/rust-toolchain@master` (×2) and `@stable` (×9), plus `actions/*@vN` | Consistent across all workflows; no exceptions to sweep | A tag or branch can be repointed at new code. SHA-pinning is the fix, but it is all-or-nothing to be worth anything, and it adds an upgrade chore to every action bump |
| Four workflows declare no `permissions:` block — `ci`, `unpinned-build`, `workflow-lint`, `supply-chain` | Also consistent: every one is a read-only job on the default token | Adding it to one is cosmetic; the value is in the sweep, and in writing down that read-only jobs get `contents: read` |

**They are recorded as one row on purpose.** Each is individually below the bar
for a release unit, and each would stay below it indefinitely — the shape where
a small thing is never wrong enough to fix and never small enough to ignore.
Bundled, they clear the bar together.

**What would move this:** a workflow needing elevated permissions for its own
reasons (write the `permissions:` block then, and sweep the rest in the same
change), an action publishing a breaking change under a moving ref (pin
everything then), or a third hygiene item arriving.

**What does not move it:** noticing it again. It has been noticed; that is what
this row is.
