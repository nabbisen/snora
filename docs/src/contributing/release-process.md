# Release process

A release is one version number for all six crates, a tag, and a workflow that publishes. **Pushing the tag publishes:** there is no
publish command to run. The steps before the tag make sure that what it publishes is what was meant.

## When there is a release

The version rules are in the [versioning policy](versioning-policy.md).

**No release without a crate change.** Work on the book, the tests or CI alone ships with no tag, and the version number goes to
the next release that changes a crate. A change only to `#[cfg(test)]` code under `src/` is not a crate change for this rule: it
is compiled for no adopter.

## What the version number touches

| Bump | Edit |
|---|---|
| **Patch** | `[workspace.package].version` in the root `Cargo.toml`. Every member inherits it |
| **Minor** | that, and the six `version = "0.NN"` pins in `[workspace.dependencies]`, and the hand-pinned `snora` version of the examples that set `default-features = false`: they cannot inherit, because a workspace dependency cannot turn default features off |

`grep -l 'default-features = false' examples/*/Cargo.toml` lists those examples (five today). **Missing one fails every `cargo`
command in the workspace** with ``failed to select a version for the requirement `snora = "^0.NN"` ``.

## GitHub Actions workflows

| Workflow | File | Trigger | Responsibility |
|---|---|---|---|
| **CI** | `ci.yaml` | PR, push to `main` | The full matrix. A red run blocks publishing |
| **Docs** | `docs.yaml` | push to `main` | Builds the book and deploys it to GitHub Pages |
| **Workflow lint** | `workflow-lint.yaml` | push to `main`, PR, by hand | Checks the workflow files themselves |
| **Release** | `release.yaml` | push of a bare `X.Y.Z` tag | Publishes the crates to crates.io, then creates the GitHub Release from the CHANGELOG entry |
| **Binary size** | `binary-size.yaml` | PR, push, tags | Measures; appends a CSV row for a release tag |
| **Build cost** | `build-cost.yaml` | push to `main`, tags | Measures; appends a CSV row for a release tag |
| **Unpinned build** | `unpinned-build.yaml` | weekly (Monday) and by hand | Builds against unpinned dependencies |
| **Supply chain** | `supply-chain.yaml` | weekly (Tuesday) and by hand | Scans the dependency graph for advisories |
| **System appearance probe** | `system-appearance-probe.yaml` | by hand only | Reads what the `system-appearance` feature would read on each platform's runner. Run it again when mundy, iced or winit moves |

CI's docs job checks the book; the Docs workflow deploys it. Both install mdBook at `^0.5`: keep them the same.

## Release checklist

In this order. A step that says *why* is one that was once missed.

### 1. Prepare the change

```text
[ ] The version: the edits in "What the version number touches". `cargo metadata` then
    reports the new version for every crate, and `git status --porcelain Cargo.lock` shows
    only what you meant to move.
[ ] scripts/check-version-snippets.sh: fix every snippet it names.
[ ] Remove each "Changed in 0.N" note from the book at the cut of 0.(N+3).
[ ] CHANGELOG.md: move [Unreleased] to the new version and reset it to "Nothing yet." Then
    - for a minor, the navigation line: **Upgrading from 0.X:** read the [migration guide](...)
    - the four-label lead (In short, Code, Appearance, Security), as a blockquote with a
      blank `>` line between labels; "none" and "unchanged" are values
    - only the headings Added, Changed, Deprecated, Removed, Fixed, Security
    - the compare links at the bottom
    - scripts/check-changelog.sh
[ ] If the version is 0.X0.0: move the closed series to changelog/0.(X-1)x.md with its
    compare links, rebase relative links by ../, and add its row to the series table. The
    text of an entry does not change.
[ ] If minor: the migration guide, always, with its entries in guides/migrations.md and
    SUMMARY.md. Then, WITH the version you are about to tag:
        scripts/check-migration-guides.sh X.Y.Z
    # Bare, the script knows only the minors already tagged, and passes.
[ ] Did this release withdraw, narrow or correct anything we told consumers? If so the
    guide names WHAT TO RE-CHECK, not only what changed. No command can answer this.
[ ] A capability that arrived or left, or a policy that answers a consumer's question: apply
    the documentation policy's "Documentation scope" section.
[ ] ROADMAP.md: the release leaves "Now" for one line in "History"; "Now" and "Next" are
    written again. Read "Wanted, not scheduled": has any row's trigger fired?
[ ] The RFCs of this release: rfcs/accepted/ to rfcs/done/, their Status, rfcs/README.md.
[ ] The register pages: feature-gating-criteria.md "Current status" (indicators 3 to 5),
    api-freeze-review.md D-7, and the accessibility-tree trigger in design-decisions.md
        cargo tree -p snora --all-features | grep -i accesskit
```

### 2. Review it

```text
[ ] Every page an RFC of this release names, the rustdoc of every changed public item, and
    the migration guide say what the code does.
[ ] The four questions of the versioning policy, for every public API change.
[ ] cargo-semver-checks against the previous release, on all six crates:
        cargo-semver-checks --release-type patch --baseline-version <previous X.Y.Z>
    Every finding is named in the CHANGELOG and the guide; an unnamed one stops the cut.
    # `patch` is what lists the breaks in 0.x. It does not see a changed return type or a
    # facade re-export: name those from the CHANGELOG yourself.
[ ] Security. A new data flow, integration or permission (D-Bus, a file read, a network
    call, a build script): update reference/threat-model.md. Otherwise read each control it
    lists and confirm it holds. The CHANGELOG's Security label says which.
[ ] scripts/check-advisories.sh, and a decision by a person on what it found.
    - green includes the advisories accepted in deny.toml: read their reasons
    - a new advisory: clear it, or accept it with its reachability, reason and retirement
      condition, or hold the release
    - `advisory-not-detected`: an accepted one is fixed upstream. Delete its entry
    # Before calling one blocked upstream, try `cargo update -p <parent>`: the vulnerable
    # crate itself reports "Locking 0 packages" when its parent's range holds it back.
[ ] No resolved dependency declares a higher rust-version than ours:
        cargo metadata --format-version 1 --all-features
[ ] cargo package --workspace. Never one crate at a time.
[ ] The tests that read a page, a manifest or a script, after the bump, with
    --no-fail-fast: a release number written into one of them breaks here.
```

### 3. Commit, push, and wait for CI

```text
[ ] Stage explicitly, chained with the commit (`&&`), and read `git diff --cached --stat`:
    the version and the CHANGELOG must be in it.
    # A `git add` with one bad path stages NOTHING, and the commit runs all the same.
[ ] git commit, then git pull --rebase, then git push origin main. No tag yet.
    # The measurement bots push to main, so a rebase is normal.
[ ] Every workflow is green on that commit, not only CI:
        scripts/check-commit-ci-green.sh HEAD
    # Not `gh run list --limit 1`: right after a push that is the PREVIOUS commit's run.
    # CI is the full matrix, the MSRV job and the workbench's tests included. Do not
    # repeat it by hand.
[ ] Dispatch `unpinned-build` on main and wait for green.
    # Red for an upstream reason still holds the release: the question is not whose bug it
    # is, but whether tagging makes anything better while a fresh `cargo add` fails.
[ ] A crate's first release only: publish it by hand now (see "Publishing").
```

### 4. Tag

```text
[ ] git tag -s X.Y.Z -m "X.Y.Z", on the commit CI passed. No `v`.
[ ] It is on main, BEFORE you push it:
        git merge-base --is-ancestor X.Y.Z^{commit} origin/main && echo on-main
[ ] git push origin X.Y.Z. This publishes.
    # NEVER push a scratch tag: any tag appends a row to both budget CSVs.
```

### 5. After the tag

```text
[ ] The Release workflow is green, crates.io shows the new version for all six crates, and
    the GitHub Release holds the CHANGELOG entry.
[ ] Both budget workflows are finished. On an up-to-date main:
        git fetch --tags && scripts/check-budget-rows.sh X.Y.Z
    Each CSV holds exactly one row for the tag. A missing row blocks the next release.
[ ] The rows' contents, not only their existence:
    - `runner_os` is `ubuntu-latest` in both (field 8 of binary-size.csv, 9 of
      compile-time.csv); `Linux` means the override did not reach the script
    - `widgets_diff_bytes` (field 4) is not 0, and at most 153,600
    - `check_workspace_ms` (field 2) is at least 10 000; less means a warm cache
[ ] In the FIRST push after the bots' rows: indicator 2 in feature-gating-criteria.md, and
    the newest ratio in build-cost-budget.md. scripts/check-budget-prose.py is red until
    they match. Read the ratio against that page's watch points.
[ ] The doc-test counts in the documentation policy, if a doc-test was added or removed.
[ ] Correspondence: does a team have something SPECIFIC TO IT that the guide does not say?
    Write only that, only to that team. A withdrawn claim: see "Who cites what". Otherwise
    send nothing.
```

**The migration guide is the canonical statement of what a release means for a consumer.** A letter reaches the teams we chose to
write to; the guide reaches everyone, including a future adopter who jumps through that version. A letter may point at the guide,
and does not restate it.

## Publishing

`release.yaml` triggers on a bare `X.Y.Z` tag, checks out that tag, and runs `cargo publish --workspace` through crates.io's
**Trusted Publishing** (OIDC). There is no long-lived token anywhere in this repository. Before any upload it refuses if:

1. the tag does not match `[workspace.package].version`; or
2. the tagged commit has no completed, successful CI run (no run at all is a refusal, not a pass); or
3. the tag is not an annotated tag that the release key, kept in this repository, signed.

If it refuses, the message names what disagreed. **If you tagged too early,** wait for that commit's CI and re-run the failed
Release run; the tag does not need moving.

### A crate's first version

Trusted Publishing is configured per
crate, on crates.io, and cannot be set up for a crate that does not exist yet. When a
release introduces a new workspace crate:
1. **Before pushing the tag,** from a clean worktree at the release commit, publish
   that crate alone with the owner's local token: `cargo publish -p <crate>`.
2. **The owner adds its trusted publisher** on crates.io: this repository,
   `release.yaml`.
3. **Push the tag.** `release.yaml` skips every crate whose exact version is already
   on crates.io, and publishes the rest (`scripts/publish-plan.sh`).

**What the plan checks, and what it does not.** `publish-plan.sh` asks crates.io, per
crate, whether the exact `name@version` exists. Anything but "yes" or "no" stops
the run before it asks for a credential. It logs each decision. **It checks that a
version exists, not what it contains:** a crate published locally from the wrong
commit is skipped like any other. Step 1's "clean worktree at the release commit" is
what guards that. A yanked version counts as existing, since it cannot be republished.
The same skip makes a re-run after a partly failed publish safe.

### Break-glass: publishing by hand

**Only** when `release.yaml` itself is broken **and** the owner says so for that release:

```bash
git worktree add --detach <a throwaway directory> X.Y.Z
cd <that directory> && cargo publish --workspace
```

`cargo publish` packages the **working directory**, not the tagged commit, so publish from a fresh worktree at the tag. Cargo
refuses a dirty tree; **never pass `--allow-dirty`.**

### Why not one `cargo publish` per crate

- **A restated order can disagree with the manifests.** Cargo derives the order from them and waits for each crate to appear on
  crates.io before the next.
- **An interrupted sequence leaves a half-published release:** a public tag with `snora` itself missing, and a resolution failure for
  everyone who depends on the new minor.
- **`cargo package -p snora-widgets` fails on every minor bump** with

  ```text
  error: failed to select a version for the requirement `snora-core = "^0.27"`
  ```

  because that version is not on crates.io yet. It is not a fault, and `--workspace` does not meet it.

### Examples are not published

The `examples/*` crates set `publish = false`. They are workspace members for `cargo check` and `cargo run -p`.
`cargo package --workspace` still packages them, each with a warning about its missing description.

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

Each control has an incident behind it, in the [Record](#record).

**A consequence, and it is intended:** if implementation work is still
uncommitted at cut time, the release is *blocked* until its author commits it.
That forces the handover to be explicit instead of implicit, and means a release
can no longer quietly contain work nobody signed for.

**The one exception, on the record rather than silent.** If an author is
genuinely unavailable and their work must land, whoever commits it **says so in
the message** — whose work it is, and why they are committing it.

## Who cites what

Which teams rest a claim of their own on ours, so that a withdrawal reaches first the team it costs most. Each entry is a team's
answer to a direct question, asked on 2026-09-02.

| Team | Cites snora for | Consequence of a withdrawal |
|---|---|---|
| **orbok** | A WCAG 2.1 AA conformance record naming snora **19 times**; the *status* of **1.4.3**, **1.4.11**, **2.4.7** and **2.5.8** rests on our documentation | **Highest. Tell them first.** Has already absorbed three withdrawals: `text_muted` (0.34.0), the dialog-card border (0.39.0), and 1.4.1 (0.41.1) |
| **arama** | **AA contrast**, in RFC 010, RFC 011 and `docs/src/dev/workspace.md` | They asked explicitly: *"the AA contrast claim is a live citation of ours — that is the one to tell us about directly if it ever moves"* |
| **knotra** | Typography and the six type roles (RFC-056); readability and the **RFC-072 contrast covenant** (RFC-058), quoted as a binding rule in their review process | A covenant change reaches their review process, not just their docs |
| **tekstide** | Focus-ring documentation only. **Not a snora consumer** — no dependency, none planned | Asked to be dropped from *compatibility* letters; the design correspondence is a separate list and worth keeping |
| **aaai** | Nothing. No conformance record, no VPAT | None |
| **apimokka** | Nothing. No conformance record | None |
| **stikk** | Not yet asked (corresponded with since 0.72) | Not known |

**Keep this current by asking, not by inferring.** None of it was derivable from our side.

**A withdrawal still reaches a team that cites nothing.** aaai cite us nowhere, and the withdrawn 1.4.1 claim still found a real hole
on their side. **Send a withdrawal to everyone; use this table to decide who to tell first and who needs a direct answer.**

## Claims are checked, not trusted

**A claim about what changed or what was measured is either produced by a
command, or labelled as an inference.** Not "verify everything" — say which kind
of thing you are saying.

No gate reads sentences, and **verifying a summary costs as much as producing it:** "no behavior change" over 29 files is only
checkable by reading 29 files. The rule binds review results and release commits exactly as it binds implementation.

What that means in practice:

- **"Documentation only" / "no behaviour change"** is `scripts/check-docs-only.sh
  <rev>`, not a judgement. Add a `Docs-only: yes` trailer and CI checks it for
  you; no trailer, no check.
- **Any count** — fences, findings, re-exports, packages — comes from a command
  quoted alongside it.
- **A measurement names the tree it was measured on.** RFC-086's numbers were
  right, and it cited a *pre-fix* table to support a *post-fix* claim.
- **Everything else gets its provenance stated:** what was confirmed, and what was inferred.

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

### Deferrals that ended

Open deferrals are the ROADMAP's ["Wanted, not scheduled"](https://github.com/nabbisen/snora/blob/main/ROADMAP.md#wanted-not-scheduled).
These were closed or discharged, with the reasoning that closed them.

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

**Workflow hygiene: action pinning and `permissions:`** (opened 2026-09-12) was discharged in 0.67 by RFC-140: every action is
pinned to a commit SHA, every workflow declares its permissions, and `scripts/check-action-pins.sh` holds both on every push.

### Why the release is a workflow and not a checklist item

Until 0.42.0 this page asked three things of whoever was cutting: confirm CI is green, publish from a clean tree at the tag, and
name the tag `X.Y.Z`. **All three were broken during the 0.41.1 cut by the person who wrote them:** published on a red `main`,
from a laptop, under a tag first named `v0.41.1`. They are now properties of the mechanism (RFC-090). The one rule that had never
failed was the dirty-tree rule, because cargo refused, not because it was written down well.

### What the checklist's warnings come from

| Release | What happened |
|---|---|
| 0.26.0 | A hand-pinned example version was missed, and every `cargo` command failed |
| 0.27.1 | It was cut while 0.28.0's work sat uncommitted; cargo's dirty-tree refusal kept that work out of the patch |
| 0.41.1 | A `9.9.9` test tag appended a row to both budget CSVs, and the rows were removed by hand |
| 0.44.0 | `unpinned-build` caught `tinyvec` 1.13.0, which did not compile, while the pinned build was green. The release waited a day. Its tag was pushed while its own CI was still running, after `gh run list --limit 1` had shown the previous commit's green run |
| 0.46.0 | It shipped with no migration guide: the check had been run without the pending version |
| 0.48.0 | Two real vulnerabilities were called unfixable for half a day; updating the parent crate fixed both |
| 0.50.0 | Its first commit held only a file move: a bad path had stopped `git add`, and the commit ran |
| 0.70.0 | `cargo-semver-checks` reported nothing for `snora-widgets` while `design::button`'s return type had changed |
| 0.74.0 | Three self-tests had 0.73 written in them; one turned the release commit red |
