# Unit 0 handoff — RFC-146: one `radio_group` option unavailable

**Status.** Inherited from [RFC-146](../../done/146-a-radio-group-option-cannot-be-disabled-on-its-own.md). *Earlier note:* Approved by the owner: RFC-146 was accepted on 2026-12-07 (the 0.70 scope, Q-3), with amendments A and B.
The 0.71 scope (accepted 2026-12-08) places its Unit 0 after RFC-144 step 2's Unit 1, measured with the real text
scale.
**RFC.** `rfcs/done/146-a-radio-group-option-cannot-be-disabled-on-its-own.md`: R-1 to R-5, amendments A and B,
and its "Unit 0" section.
**Kind.** A measurement. **Nothing is pushed:** use a throwaway worktree off `origin/main`, with its own target
directory.
**Release target.** 0.71. **0.71 is cut only once RFC-146 is built**, so this unit comes before the bad-numbers change
and before audit request C.
**Send it as** `.git-exclude/review-request/rfc146-unit0/README.md`, with `evidence/`.
**Who can start: the dev team, once RFC-144 step 2's Unit 1 is on `main`.** It needs `with_text_scale`.

---

## What the unit must answer

**What an unavailable option should look like, and whether a disabled group should then share that look.** The review
rules the look from your crops (Q-3), and the owner rules amendment A's "one look", so the crops are the deliverable.

## 1. Two or three candidate looks for an unavailable option (R-3)

**Each candidate must meet both of R-3's conditions:**
- **the label is at the preset's muted text level**, at least 4.5:1 against what it sits on;
- **the mark differs in shape, not only in color** (WCAG 1.4.1).

**And the owner's universal-design rule:**
- **the mark keeps at least the ink of the available one.** A mark's ink never shrinks in any dimension to look
  neater.
- **A shape cue made of a thin line is not enough.** Show it at window scale 1.5 as well as 1.0, where a 1 px stroke
  can blur.

**Draw each candidate in four states:**
1. an available option;
2. an unavailable option;
3. a selected option;
4. **an option that is both selected and unavailable** (R-2: it stays selected, drawn as both).

All four sit side by side in one group, so that the crops show what a reader meets.

## 2. Where to draw them

- **All eight presets on the design path**, and the engine path in iced's Light and Dark themes.
- **100 % and 200 % text:** `with_text_scale(TextScale::Percent200)` on the design path, and host text 32 on the
  engine path.
- **Both directions,** and window scales 1.0 and 1.5.
- **Crops at 4x, nearest-neighbour,** of the options, not of the whole page.

## 3. What to measure

1. **For each candidate:** the label's contrast and the mark's contrast, against the group's background, for each state
   and preset. Measure from the pixels, not from the tokens. Then say which pass 4.5:1 for the label and 3:1 for the
   mark.
2. **What `disabled(true)` draws today, on the same presets and text sizes:** its label's and its mark's contrast
   (amendment A).
3. **The comparison amendment A asks for:**
   - Does a disabled group's label read below an unavailable option's?
   - If it does, propose one look for both: the legible one.
   - Say what changes for a disabled group, and what it costs the other disabled controls (checkbox, toggler, select,
     slider). A disabled radio group that looked unlike a disabled checkbox would be a third look.
4. **Size (R-5):** each state's pointer target at both text sizes. An unavailable option is the same size as an
   available one, so nothing moves when it becomes available.

## 4. What not to build

- No `disabled_options` and no key handling yet; Unit 1 builds them.
- **Do say whether the arrow keys' skip (R-2, R-4) needs anything that `radio_group`'s key handling lacks today,** such
  as wrapping past several unavailable options in a row, or every option unavailable.

## 5. The recipe (amendment B): one frame, not built

Draw the starter's Settings-style group with one option unavailable and the reason in text beside it ("By meaning: set
up a model first"), at 100 % and 200 %, in both directions. Say where the reason sits so that a screen reader reaches
it with the group: before it, or after it.

## Before you send

- Probes are throwaway, and none of their code lands.
- **Validate the contrast reader first:** a planted label at a known color must read back as its known ratio.
- Measure on CI's fonts (`scripts/ci-fonts.sh` and `FONTCONFIG_FILE`). On this machine, wgpu runs on one thread.
