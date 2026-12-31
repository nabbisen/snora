# Developer handoff — RFC-168 Unit 1: a press is seen apart from a hover

**Governing RFC.** [RFC-168](../../archive/168-a-press-cannot-be-told-from-a-hover.md), R-1 and R-2, accepted by the owner 2026-12-31.
**Scheduled.** 0.79 (ROADMAP, "Now"). It does not hold the cut. **RFC-166 comes first** where the two compete for your time.
**Withdrawn 2027-01-01. Do not start, and do not land.** It said: **You can start now,** on `origin/main`. Send this unit for review before it lands.

## Measure first, and report it in the same send

- Pressed against hovered, drawn, for every control that has the two states, on every preset and on the engine path. The architect's figures are in `.git-exclude/tasks/architect/scope079-evidence/pressed-against-hovered.txt`, with the probe `zz_v079press.rs`.
  **They do not have a header's menu, a radio group's options or a slider.** Add those.
- For each that fails: how far it can move and still hold its label's level.

**Stop and report** if a control cannot hold both its level and the difference. Otherwise go on and build.

## What lands

- **R-1.** Pressed differs from hovered by ΔE76 of at least 3.0, on every neutral surface. It still differs from rest by 3.0, and its label still holds its level (RFC-129).
- **R-2.** For the filled buttons, `primary` and `danger`, pressed differs from hovered by at least 10.
- **One rule in one place:** the search in `crates/snora-style/src/state.rs`. No exception for a preset by name.
- **It stays total.** An application's own colors may leave no room. Then its label's level comes first, then the difference from rest, then the difference from hovered. It never panics.
- **Hovered does not move, and nothing that holds the rule today moves:** the same to the pixel.

## Tests, each shown failing with its rule taken out

- A drawn test over every control and preset, failing on today's code for exactly the ones that you measured.
- What did not need to move has the same colors as before.
- The search with palettes that leave no room: total, and the same result every time.
- A press by key and by touch, which start from rest: RFC-129's tests still pass.

## Text

CHANGELOG, "Fixed", naming the presets and the controls that change. The head of `state.rs`: the rule, the order of the candidates, and the cost. List the lines of the book that change; the book is the architect's.

## Not to do

- No new mark, no edge, no setting, no public API.
- No real windows. **Never touch the owner's settings.** Builds and tests go through `.git-exclude/tools/heat-guard.sh`; report duration and peak.

Send `.git-exclude/review-request/rfc168-unit1/README.md`, with `evidence/`.
