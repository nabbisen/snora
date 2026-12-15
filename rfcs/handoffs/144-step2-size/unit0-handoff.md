# Unit 0 handoff — RFC-144 step 2 (0.71): size

**Status.** Inherited from [RFC-144](../../done/144-selectable-and-customizable-appearance.md). *Earlier note:* Approved by the owner: RFC-144 accepted 2026-11-28, and its rulings say a handoff is written per step before
the step's cycle. The owner's 0.70 scope (2026-12-07, `.git-exclude/tasks/architect/scope-0-70.md`, accepted) moved this
step to 0.71 and asked for this handoff.
**RFC.** `rfcs/done/144-selectable-and-customizable-appearance.md`, "Step 2 (0.71): size", R-6, and Q-2 (the text
scale is in steps: 100, 125, 150, 175 and 200 %).
**Kind.** A measurement. **Nothing is pushed:** use a throwaway worktree off `origin/main` (local `main` is stale), with
its own target directory.
**Release target.** 0.71. Unit 1 (the build) follows this unit's review. **0.71 is cut only once every clip this unit
finds is fixed** (the scope). If there are more than one release can fix, §2's count is what the owner rules a split on.
**Send it as** `.git-exclude/review-request/rfc144-step2-unit0/README.md`, with `evidence/`.

---

## What the unit must answer

**What clips at large text, how many fixes that is, what public shape the text scale and target size take, and what the
fractional window scales do to snora's marks, so that Unit 1 can be built and 0.71's size can be known before it is
promised.**

## 1. The public shapes (R-6), and two ways to one value

- **`with_text_scale(TextScale)` must not compound.** `Tokens` does not remember a base size, so a second call would
  scale an already scaled size, and 150 % twice is 225 %. A reader of the API would take the name to mean "set the
  scale". Propose a shape in which it does:
  - for example, `TextScale` applied to a role's base value that the tokens keep, or a scale stored in `Tokens` and
    applied where the size is read;
  - and say what an application's own `typography` (set field by field, as `Tokens` allows today) then means under a
    scale.
- **What follows the scale, by drawing, not by reading the source:** the six roles' sizes (R-6), their line height
  (`TextRole::line_height` is a ratio, so it follows by itself; confirm it), the target floors (`max(24, 1.5 × text,
  targets.min)`), a pictogram (1 em) and the × (1.125 em). Then **what does not follow and should:** spacing, radius,
  the focus ring's width and offset, a dialog's or sheet's width. List each one with what a frame at 200 % shows.
- **`TargetSize::Large` is a second way to an existing value.** `targets.rs` documents `tokens.targets.min = 44.0` as
  the way to larger targets today. List every public way to reach `targets.min` 44, and propose one that the book
  teaches. The ruling is mine; your reasons help.
- **`Appearance`.** Say whether the text scale and target size belong in `Appearance` (one value a settings screen
  stores) or beside it. R-6 shows them applied after `appearance.tokens()`. Weigh "one value to store" against "size
  never replaces colors, and works on an application's own palette" (R-6).

## 2. Clips at large text, by drawing (R-6)

- **Every surface snora draws,** on both paths, at all five steps, in both directions. On the design path the scale
  is R-6's. On the engine path it is the host's `default_text_size` at 16 × the same five steps (snora's chrome inherits
  it, RFC-104).
  - Two window sizes: 800×600 and a narrow one (say 480×640). A clip that appears only when the window is narrow is
    still a clip.
  - tiny-skia for every cell. wgpu for the cells Q-5's step 1 subset holds; say which.
  - CI's fonts (`scripts/ci-fonts.sh`, `FONTCONFIG_FILE`) for every figure.
- **What counts as a clip:** text whose ink is cut by its container's edge; text that overflows into another element;
  a target that falls under its floor; a control pushed out of reach (no scroll reaches it); a mark cut. **Validate
  the probe first:** plant one clip of each kind and show the probe sees it.
- **The inventory is built by drawing, not by searching.** Its lead says how it was driven, and does not say "every"
  unless the walk covers it mechanically.
- **The count:** for each clip, the surface, the step and direction it begins at, and a one-line cause. Group the clips
  that one fix closes. **End with the number of fixes** and your estimate of each one's size. This number decides
  whether 0.71 is one release.

## 3. Fractional window scales (carried in from RFC-143)

- RFC-143 found a ring side of 1.33 px at a scale factor of 1.5 on tiny-skia. **Measure every mark snora draws** (the
  ring, the tick, the chevron, the ×, the status marks, the breadcrumb separator, the radio dot) at scale factors 1.25,
  1.5, 1.75 and 2.0, on both renderers.
- For each mark, say whether a side, a stroke or a gap becomes uneven, and by how much. "Kind to the elder" is the
  measure: a mark that reads thinner on one side is a finding.

## 4. The engine-path floor's trigger, re-examined

The ROADMAP defers a target floor on the engine path above `max(24, 1.5 × text)` until a second adopter asks, or iced
gains a way to carry a page-wide value to a widget's layout. Large targets on the engine path need exactly that value.
- **Say whether iced 0.14 can carry it now,** with the code that shows it, or that it cannot.
- **If it cannot:** what large targets on the engine path would cost an application (a value passed to each widget?),
  and whether `1.5 × text` alone, with the host's text at 200 %, already gives targets of 48.

## 5. Interactions

- **RFC-146** (one `radio_group` option unavailable) is built after this step's Unit 1, because both change a radio
  option's size. Report a radio group's option at each step (its target, its label's wrap), so RFC-146's Unit 0 starts
  from it.
- **CI cost:** time the sweeps with the five steps on tiny-skia, and propose which steps CI draws on which renderer.
  Quote ranges from several runs, interleaved.

## 6. The recipe, scoped

Not built here. The starter's Settings tab (0.69) gains a text size and a target size. **Say the control for each and
its keyboard route** (the owner's ruling of 2026-11-04): a `radio_group` of five steps reaches by Tab and the arrows.
Say how its labels read ("100 %", or words), as a suggestion.

## Rules of the unit

- Validate every negative finding: show the probe can see the thing first.
- Inventories by drawing, not by searching. Vary the layout before stating a rule (several surfaces, both paths).
- One target directory per source tree. The wgpu phase runs on one thread.
- Your suggestion is welcome, with reasons. The suggestion to the owner, where one is needed, is the architect's.

## Who can start

**After RFC-148 and RFC-149 part 1 have landed,** so this unit measures the tree 0.70 ships (RFC-149 changes
`design::button`'s and the chips' builders). It does not wait for the 0.70 cut itself. **Order for the dev team:**
tranche 3's G, then RFC-148 and RFC-149 part 1 landed, then this unit, because it gates 0.71 and its count decides 0.71's
size. Audit request A then runs on the same tree, and its corrections gate nothing.
