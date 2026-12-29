# scripts/

The checks and tools that CI, the release and a contributor run. **Each script's header says what it does, why, and what it does not
catch;** this page is the index.

## The book and the documentation

Run by `ci.yaml`'s docs job.

| Script | What it checks |
|---|---|
| [`check-book-snippets.py`](check-book-snippets.py) | Every `rust,ignore` snippet of the book is compiled in `examples/book_snippets` or marked with the reason it is not |
| [`check-built-links.py`](check-built-links.py) | Every internal link and `#anchor` of the built book leads somewhere |
| [`check-repo-links.py`](check-repo-links.py) | Every relative Markdown link of the repository that begins with a dot resolves, `rfcs/` included |
| [`check-book-repo-references.py`](check-book-repo-references.py) | Every package and path of this repository that the book names exists |
| [`check-book-defaults.py`](check-book-defaults.py) | The default features the book and the README state are the manifest's |
| [`check-version-snippets.sh`](check-version-snippets.sh) | Every `snora = "…"` snippet names the current minor |
| [`check-quick-start.sh`](check-quick-start.sh) | The README's Quick start is the program the crate's doc-test compiles |
| [`check-icon-matrix.py`](check-icon-matrix.py) | Every feature combination the icons guide offers is a row of CI's feature matrix |
| [`check-budget-prose.py`](check-budget-prose.py) | The numbers in the budget pages' prose are the CSVs' |
| [`check-consumer-requirements.py`](check-consumer-requirements.py) | Each entry of the requirements register has one current status, and it comes first |
| [`check-migration-guides.sh`](check-migration-guides.sh) | Every minor has a migration guide and a row in the index. At a cut, run it with the pending version |
| [`check-migration-guide-content.py`](check-migration-guide-content.py) | A guide names its versions, opens with its summary, and says so when nothing is required |
| [`check-changelog.sh`](check-changelog.sh) | The CHANGELOG's form, and that a released entry still says what it said at its tag |
| [`check-doc-paths.sh`](check-doc-paths.sh) | No public rustdoc names a path of this repository |

## The code and its dependencies

Run by `ci.yaml`, except where noted.

| Script | What it checks |
|---|---|
| [`check-iced-free-leaves.sh`](check-iced-free-leaves.sh) | `snora-core` and `snora-design` depend on no iced crate and on no other snora crate |
| [`check-dependency-edges.sh`](check-dependency-edges.sh) | Each feature combination pulls in exactly the snora crates the docs say |
| [`check-workspace-iced-features.sh`](check-workspace-iced-features.sh) | Every iced feature the workspace turns on is used |
| [`check-engine-only.sh`](check-engine-only.sh) | The install page's engine-only line builds on its own |
| [`check-opt-out-probe.sh`](check-opt-out-probe.sh) | An application that turns iced's defaults off gets only what it names |
| [`check-design-additive.sh`](check-design-additive.sh) | Turning `design` on changes nothing for an application that does not call it |
| [`check-literal-sizes.sh`](check-literal-sizes.sh) | No text size is a literal in snora's own source |
| [`check-wcag-floors.sh`](check-wcag-floors.sh) | The contrast and size floors, repeated once per crate, agree |
| [`check-marks-font.sh`](check-marks-font.sh) | `snora-marks.ttf` is what `make-marks-font.py` makes |
| [`check-renderer-parity.py`](check-renderer-parity.py) | The two renderers drew the same elements |
| [`check-tests-are-run.py`](check-tests-are-run.py) | Every package with tests has a CI command that runs them |
| [`check-docs-only-claim.sh`](check-docs-only-claim.sh), [`check-docs-only.sh`](check-docs-only.sh) | A commit with a `Docs-only: yes` trailer changes no code. The second prints what it found for any revision |
| [`rendered-targets.sh`](rendered-targets.sh) | Splits the rendered tests between CI's jobs, so that each runs in exactly one |
| [`check-advisories.sh`](check-advisories.sh) | The dependency graph against the RustSec database. `supply-chain.yaml`, weekly, and the release checklist |
| [`check-advisory-chains.sh`](check-advisory-chains.sh) | The reasons `deny.toml` gives for each accepted advisory are what `cargo tree` prints |

## The workflows and the release

| Script | What it does | Run by |
|---|---|---|
| [`check-workflows.sh`](check-workflows.sh) | Validates every workflow file with a pinned `actionlint` | `workflow-lint.yaml`; run it before pushing one |
| [`check-action-pins.sh`](check-action-pins.sh) | Every action is pinned to a commit SHA, and every workflow declares its permissions | `workflow-lint.yaml` |
| [`install-rust-toolchain.sh`](install-rust-toolchain.sh) | Installs Rust on a runner, with no third-party action | every job that builds |
| [`check-tag-matches-version.sh`](check-tag-matches-version.sh) | Refuses a tag that is not the workspace's version | `release.yaml`, before the upload |
| [`check-commit-ci-green.sh`](check-commit-ci-green.sh) | Refuses a commit with no successful CI run | `release.yaml`; the release checklist |
| [`check-tag-signature.sh`](check-tag-signature.sh) | Refuses a tag the release key did not sign | `release.yaml` |
| [`publish-plan.sh`](publish-plan.sh) | Names the crates crates.io does not have at this version yet | `release.yaml` |
| [`extract-release-notes.sh`](extract-release-notes.sh) | Prints one CHANGELOG entry as a GitHub Release body | `release.yaml` |
| [`test-check-tag-signature.sh`](test-check-tag-signature.sh), [`test-install-rust-toolchain.sh`](test-install-rust-toolchain.sh) | Test the two scripts they name | `workflow-lint.yaml` |

## The budgets

| Script | What it does | Run by |
|---|---|---|
| [`measure-binary-size.sh`](measure-binary-size.sh) | Prints one CSV row of stripped probe sizes | `binary-size.yaml` |
| [`measure-compile-time.sh`](measure-compile-time.sh) | Prints one CSV row of cold-build times | `build-cost.yaml` |
| [`append-binary-size-row.sh`](append-binary-size-row.sh), [`append-compile-time-row.sh`](append-compile-time-row.sh) | Append that row to its CSV, once per release tag | the same workflows |
| [`check-budget-rows.sh`](check-budget-rows.sh) | A release has exactly one row in each CSV | the release checklist |
| [`check-budget-csv-commits.sh`](check-budget-csv-commits.sh) | Only the release bot edits the CSVs. Exceptions: `budget-csv-exemptions.txt` | `ci.yaml` |
| [`measure-render-cost.sh`](measure-render-cost.sh) | The local measurement behind the performance envelope | by hand |

What they measure is in the [binary-size budget](../docs/src/reference/binary-size-budget.md) and the
[build-cost budget](../docs/src/reference/build-cost-budget.md).

## Fonts and the test environment

| Script | What it does | Run by |
|---|---|---|
| [`ci-fonts.sh`](ci-fonts.sh) | Recreates CI's fonts in a directory, with no root, and prints the `FONTCONFIG_FILE` for it | by hand, before pushing a test that reads text positions |
| [`install-ci-fonts.sh`](install-ci-fonts.sh) | Installs the font packages the runner's image lacks | every rendered job |
| [`check-ci-fonts-premise.sh`](check-ci-fonts-premise.sh) | The runner still has the fonts `ci-fonts.sh` copies | `ci.yaml` |
| [`install-lavapipe.sh`](install-lavapipe.sh) | Installs a pinned software Vulkan driver for the wgpu jobs | `ci.yaml` |
| [`make-marks-font.py`](make-marks-font.py) | Writes snora's marks font | by hand, when a mark's shape changes |

[`clippy-claims/clippy.toml`](clippy-claims/clippy.toml) is not a script. It is the clippy configuration of the CI step that refuses iced
buttons, subscriptions and background work in snora's own code.
[`system-appearance-probe/`](system-appearance-probe/) is a separate Cargo project, in no workspace build, which
`system-appearance-probe.yaml` runs by hand on the three platforms' runners.

## Conventions

- A check is `bash` with `set -euo pipefail`, or Python 3 with the standard library only.
- Paths are resolved from the workspace root.
- Data goes to stdout and messages to stderr.
- A script writes only under `target/` and to the data files it owns.
