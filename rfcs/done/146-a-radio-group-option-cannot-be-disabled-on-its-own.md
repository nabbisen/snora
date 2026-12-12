# RFC-146 — A `radio_group` option cannot be disabled on its own

**Status.** Done — shipped v0.71.0. Accepted 2026-12-07 (owner, the 0.70 scope, `.git-exclude/tasks/architect/scope-0-70.md` Q-3): Q-1 and Q-2 as suggested; Q-3 ruled after
Unit 0, with amendment A; Q-4 0.71. Amendments A and B below. **Q-3 and amendment A ruled 2026-12-11** (owner, the
0.71 scope's Q-6, `.git-exclude/tasks/architect/scope-0-71.md` §10): the slash; a disabled group is drawn as every
option unavailable, one state. Unit 1: `rfcs/handoffs/146-radio-option-unavailable/unit1-handoff.md`.
**Raised.** 2026-12-01, from orbok's letter on 0.67.0
(`.git-exclude/upstream/receive/0.67.0/orbok-snora-request-0.67.0-radio-group-options-2026-11-30.md`). The owner asked
for this RFC on 2026-12-01.
**Release target.** 0.71, built after RFC-144 step 2's Unit 1, because both change a radio option's size and look.
**Priority.** Additive and not urgent, by orbok's own words. It does decide whether an application can use
`radio_group`, and its arrow keys, for a common kind of choice.

---

## The finding

- **`RadioGroup::disabled(bool)` covers the whole group** (`snora-widgets/src/form.rs:757`): "no Tab stop, takes no
  key and ignores a click, and draws dimmed". There is no way to disable one option.
- **A choice with one option temporarily unavailable is common.** orbok's search mode has three options: Auto, Keyword
  and By meaning. By meaning is unavailable until a model is set up, which is every first run.
- **So orbok left `radio_group`** for one `control` per option. That gave up the group's single Tab stop and its arrow
  keys (RFC-138), which are the reasons the group exists.
- Hiding the option is not an answer. A reader should see that the option exists and that it is not available yet.

## Proposal

**R-1. A builder that marks some options unavailable,** by value:

```rust,ignore
radio_group([Auto, Keyword, ByMeaning], Some(&mode), Message::Mode, direction)
    .disabled_options([ByMeaning])
```

- **By value, not by index,** so reordering the options cannot disable the wrong one. `T: PartialEq` is already
  required.
- **An option listed that is not in the group is ignored.** That matches how `selected` already treats a value that is
  not an option.
- The group-wide `disabled(true)` is unchanged and still wins.

**R-2. What an unavailable option does:**
- **It is shown,** in its place.
- **A click does nothing,** and the pointer is not the hand.
- **The arrow keys skip it,** in both directions and when wrapping. If every option is unavailable, the group behaves
  as `disabled(true)`: no Tab stop.
- **A selected option that becomes unavailable stays selected and is drawn as both.** snora never changes the
  application's state on its own. The arrow keys move off it to the next available option.

**R-3. How it looks: legible, and different by more than colour.**
- RFC-141 found that disabled tags drawn faded, at under 2:1, could not be read. An unavailable option must still be
  read, since the reader needs to know what it is.
- **The label is held at the preset's muted text level** (at least 4.5:1, like `text_muted`).
- **The mark differs in shape as well as colour,** so the state is not carried by colour alone (WCAG 1.4.1). Unit 0
  draws two or three candidates; the review rules.

**R-4. Keyboard route** (the owner's ruling of 2026-11-04: every new control states its route). Tab reaches the group
once, as now. The arrow keys move among the available options only. An unavailable option cannot be reached or chosen
from the keyboard, as it cannot be with the pointer.

**R-5. Its pointer target meets the floor,** as finding 3 of 0.68 makes every option's do. An unavailable option's
size is unchanged, so the layout does not move when an option becomes available.

**Amendment A, one look for "cannot be chosen"** (owner, 2026-12-07). A disabled group is dimmed by an alpha, exempt
from the floors (`snora-widgets/src/form.rs:88`, `:735`). An unavailable option (R-3) is legible with a shape cue. In one
widget the reader would meet both and could take them for two states. **Unit 0 also measures what `disabled(true)`
draws on all eight presets. If a disabled label reads below the unavailable one, the review proposes one look for
both (the legible one), and the owner rules.** R-2's "behaves as `disabled(true)`" for a group with every option
unavailable then names its look too, so it is not a second way to draw one state.

**Amendment B, the reader is told why** (owner, 2026-12-07). An option shown but not choosable, with no reason given,
leaves the reader guessing, and snora cannot know the reason. **The book's recipe shows the application saying why, in
text beside the group** ("By meaning: set up a model first"), and the doc comment on `disabled_options` points to it.

## Unit 0 (dev team, a measurement, no change promised)

- **Crops** of two or three candidate looks for an unavailable option (R-3), in Light, Dark and both high-contrast
  presets, and on the unstyled path in two stock themes, with an option that is both selected and unavailable.
- **The contrast of each candidate's label and mark** against the page.
- **On all eight presets** (the soft pair exists since 0.69) **and at 200 % text** (RFC-144 step 2), not only the four
  above.
- **What `disabled(true)` draws today** on the same presets: its label's and mark's contrast (amendment A).

## Questions for the owner

- **Q-1. The name and shape of the builder.** **Suggest:** `disabled_options(impl IntoIterator<Item = T>)`, by value.
- **Q-2. A selected option that becomes unavailable.** **Suggest:** it stays selected, and is drawn as both. snora does
  not change the application's selection.
- **Q-3. The look.** **Suggest:** the review rules from Unit 0's crops, under R-3's two conditions: the label at the
  muted text level, and the mark different in shape.
- **Q-4. When.** **Suggest:** alongside 0.70. **Ruled: 0.71** (the 0.70 scope).

## Correspondence

None now. orbok asked for no reply. The release news for the release that ships it says so, and credits them.
