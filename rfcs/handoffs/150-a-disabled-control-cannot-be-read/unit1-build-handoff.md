# RFC-150, Unit 1: legible disabled controls (the build)

**RFC.** [RFC-150](../../done/150-a-disabled-control-cannot-be-read.md), with the look the owner ruled on 2026-12-14. **R-1's
table is the specification.**

**Release.** 0.73.

**Start:** now, in a worktree of your own, alongside the list build
(`../149-rows-that-arrive-leave-focus-on-another-control/list-build-handoff.md`). If one has to wait, the list build goes
first.

**Land only after 0.72 is tagged:** this is 0.73's work.

## What to build

**The five form controls, when disabled,** on the design path and wherever else snora draws them:

| Control | Off, or not chosen | On, or chosen |
|---|---|---|
| Radio option | the ring, the slash across it | the whole disc filled, the slash cut out of it |
| Checkbox | the box, the slash across it | the box filled, the slash cut out of it, no tick |
| Toggle | the knob at the start, the slash in the empty end | the track filled, the knob at the end, the slash cut out of the fill in the empty start end |
| Select | the card, the slash in place of the chevron (still laid out, not drawn) | |
| Slider | the slash on the knob | |

**In every control:**
- **No accent.** Marks are in the neutral outline color, at 3:1 or more; round 3 measured 7.43 or more.
- **The label is drawn at the preset's muted text level,** at 4.5:1 or more; round 3 measured 6.06 or more.
- **The slash is RFC-145's glyph, one size (1.25 em), always whole.** It is clipped only by a round edge of the part it
  sits in.
- **A slash crossing a fill is cut out of it,** in the page's color.

**R-4: the alpha goes from the form controls.**
- `Colors::dimmed` in `snora-widgets/src/form.rs` is removed, not kept beside the new look.
- **`snora-style/src/form.rs`, `row`,** also dims its disabled branch with `disabled_alpha`. Find which control draws
  it:
  - if it is one of the five, it follows;
  - if not, it stays for Q-3's RFC (0.74).

  Say which in the request.
- **Buttons and chips do not change** (Q-3: RFC in 0.73, built in 0.74).

**R-5: the radio's 0.71 look is replaced.** The slash over the ring and the accent dot go. There is one look, not two.

**R-9: the pointer.** Over a disabled control of the five, the pointer is `mouse::Interaction::NotAllowed`.
- **Show it is actually set,** and not only that nothing else happens. A probe must be able to see `None` today.
- Nothing else changes: no Tab stop, no key and no click (R-6).

**Right to left:** the toggle's slash stays in the end the knob is not at. Check the slash's direction on every control
against round 1's RTL frames.

## Tests: each must be able to fail

Before each test is final, show it failing against today's drawing, then restore from a named backup with
`sha256sum -c`. Never use `git checkout` to undo scratch work.

1. **R-8, the sweeps.** The disabled form controls leave the exemption list:
   - labels 4.5:1;
   - marks, the fill and the cut-out slash against the fill 3:1.

   They run on every preset and both stock themes, at 100 and 200 % text.
2. **The value is drawn, by behaviour:** on against off, for each control, in its disabled frame. Use round 3's
   measure, in grey, at 3:1 or more.
3. **The slash never covers the value:** the chosen radio's disc and the ticked box are filled outside the slash. The
   toggle's knob has no slash pixels in it.
4. **Nothing moves:**
   - the label, the size and the wrap are the same enabled and disabled;
   - round 2's five-option wrapping group, and a slider that fills its width.
5. **The pointer** (R-9).
6. **A drawn guard asserts which glyph is drawn,** in the adopter's starting state (no Lucide font). A sweep proves
   something is visible, not that it is the slash.

## The book

- **The pages for the five controls:** the disabled look, the rule ("filled means on; the slash means unavailable"),
  and the pointer.
- **Remove the statement of the difference** between the radio and the other four. State the one between the form
  controls and buttons, chips and text inputs until 0.74.
- **Widen the recipe *An option that cannot be chosen yet* to all five** (R-7): the application says why.
- **`design/theme.md`:** the disabled form controls are no longer "exempt".
- **The CHANGELOG, under Unreleased/Changed:**
  - the look;
  - "screenshots of disabled controls change";
  - the 0.71 radio replaced.

## Bounds

- **Headless where possible.** For anything windowed, use a private X server (`Xwayland :97`), started and stopped by its
  process id.
- **Never touch the owner's desktop settings,** the session bus, dconf or `~/.config`.
- One target directory per worktree. Run wgpu one thread at a time, under the lock.
- **Run every gate command CI runs, taken from `ci.yaml`,** including the font-set step and the default-features step.

## Send back

`.git-exclude/review-request/rfc150-unit1/README.md`:
1. **First, the mixed panel:** before and after, on the four presets, in color, grey and σ2.3.
2. The tests, each with its failing-first evidence.
3. The book pages.
4. `row`'s answer.
5. The wgpu job times.

**Do not land until the review accepts it and 0.72 is tagged.**
