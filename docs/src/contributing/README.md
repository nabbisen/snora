# Contributing to Snora

Welcome. This directory contains the maintainer and contributor documentation.
Pages are grouped below by reading purpose — start with the path that matches why
you are here.

## Orientation (read first if new)

| Page | What it covers |
|---|---|
| [Architecture](architecture.md) | Crate layout (six crates), dependency rules, z-stack, why snora-core is iced-free |
| [Design decisions](design-decisions.md) | Why the API looks the way it does; status and reconsideration triggers for each decision |
| [Alternate engine boundary](alternate-engine-boundary.md) | What snora-core's iced-free boundary means in practice |

## Design and safety

| Page | What it covers |
|---|---|
| [Direction checklist (ABDD: logical edges)](abdd-checklist.md) | Direction-sensitivity review gate for any PR touching layout |
| [Accessibility checklist](accessibility-checklist.md) | Required checklist for every Snora Design primitive (contrast, focus, keyboard, semantics) |
| [Semantic accessibility policy](semantic-accessibility.md) | Primitive construction rules; iced 0.14 focus-state limitation documented |
| [Recipes and dogfood process](recipes.md) | Recipe format, contribution guide, dogfood validation requirement, feedback template |
| [API governance — Snora Design](api-governance.md) | API states, promotion criteria, deprecation policy, release review template, design 1.0 gates |
| [Adding a new overlay kind](adding-an-overlay.md) | Step-by-step guide for adding a new layer to the z-stack |
| [Anchored popover design](anchored-popover-design.md) | Design study for a future popover overlay; eight questions answered |
| [Feature-gating criteria](feature-gating-criteria.md) | Five indicators that justify splitting a feature behind a Cargo flag |

## Process and governance

| Page | What it covers |
|---|---|
| [Release process](release-process.md) | Full release checklist including publish order |
| [Versioning policy](versioning-policy.md) | Change-type table, Fixed vs Changed rule, deprecation bridge rules |
| [Documentation policy](documentation-test-policy.md) | Code fence classification rules; no bare `rust` fence policy; what a release must say when a capability arrives, leaves or is withdrawn |
| [Feedback and scope](feedback-and-scope.md) | Feature-request triage; what belongs in Snora vs application code |
| [Consumer requirements](consumer-requirements.md) | The register of one team's written requirements, with status and evidence |

## Pre-1.0 readiness

| Page | What it covers |
|---|---|
| [API freeze review](api-freeze-review.md) | Living 1.0 gate tracker: the core gates and the design-track D-gates, with their evidence |

## Recommended reading order for first-time contributors

1. Architecture — understand the crate split and the z-stack
2. Design decisions — read the rationale before proposing changes
3. ABDD checklist — required before any layout-affecting PR
4. Release process — needed before any release
5. API freeze review — understand where the project stands toward 1.0

## Before you push a test that reads text positions or pixels

A test that reads where text landed, or how many pixels it covers, can pass on your machine and fail on CI, because the two have
different fonts: the renderer's default font is whatever the system's generic sans-serif is, and CI's runner has DejaVu Sans
where a desktop often has Noto Sans or Open Sans. Four reds on `main` in 0.68 were exactly that. Run such a test under CI's fonts
first:

```sh
FONTCONFIG_FILE=$(scripts/ci-fonts.sh target/ci-fonts) \
  cargo test -p snora --all-features --test <your test> -- --test-threads=1
```

`scripts/ci-fonts.sh` downloads the runner's font packages
at the runner's versions (about 17 MB, once; one of them, `fonts-droid-fallback`, a Japanese face, is not the image's own: CI
installs it with `scripts/install-ci-fonts.sh`, so that the Japanese row of a test draws the script and not a missing-glyph box),
checks every file against the runner's hashes, and prints a font configuration the
renderer reads from `FONTCONFIG_FILE`; it needs no root. It reproduces the text layout of the tiny-skia path; the two wgpu jobs read
the same fonts but draw through wgpu (on CI, lavapipe, Mesa's software renderer). CI pins its runner (`ubuntu-26.04`) and checks that the runner still has these fonts, so the
copy stays true until a commit moves it (`scripts/ci-fonts/README.md` says how).
