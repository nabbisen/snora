# Handoff — RFC-146, Unit 1 (0.71): one `radio_group` option unavailable

**Ruled.**
- **RFC-146** (`rfcs/accepted/146-a-radio-group-option-cannot-be-disabled-on-its-own.md`): R-1 to R-5, and amendments
  A and B.
- **Unit 0's review** (`.git-exclude/reviewed/rfc146-unit0/review-result.md`), rulings 1, 2 and 4 to 6.
- **The owner, 2026-12-11:** Q-6 as revised (`.git-exclude/tasks/architect/scope-0-71.md` §10). It settles amendment A.

**When.** **Now.** It takes precedence over tranche 4 at the next commit boundary: finish or set aside commit 9, then
start here. **0.71 is cut once this lands.**

---

## 1. Two commits, each reviewed before its push

1. **`Control` (in `snora-interaction`), first:** §3 and §4. It is a change to every `focus_only` control, the slider
   included, so it gets its own review.
2. **`radio_group`:** §2, §5 and §6.

**Send each as `.git-exclude/review-request/rfc146-unit1/README.md`,** the second as an update to the first.

## 2. What the group does (R-1, R-2, R-4, R-5)

- **`RadioGroup::disabled_options(impl IntoIterator<Item = T>)`, by value.**
  - An option listed that is not in the group is ignored.
  - `disabled(true)` still wins.
- **An unavailable option:**
  - It is shown in its place, and a click on it does nothing.
  - **The arrow keys skip it,** in both directions and when wrapping, past several in a row.
  - With nothing selected, an arrow takes the first or last *available* option.
- **A selected option that becomes unavailable stays selected,** and is drawn as both. The arrows move off it to the
  next available option.
- **One state, not two (owner, Q-6):** `disabled(true)` and "every option unavailable" are the same state:
  - **the same look:** every option drawn as unavailable, and the current value drawn "selected and unavailable",
    so it can still be read;
  - **the same behaviour:** no Tab stop, no key, no click;
  - **the docs of both say that they are the same.**
- **Sizes do not move** (R-5): an option's place and target are the same, available or not. Unit 0 measured this in
  40 cases; keep a test of it.

## 3. An arrow with nowhere to go: capture it and send nothing (Unit 0 ruling 4)

- `Control::on_key` can answer only "send this message" or "not my key". **Add a way to answer "mine, and nothing to
  send"**, so the key is captured and no message is published.
- **Additive only:** no existing signature of `Control` changes. **Propose the shape in the request** before you build
  it if more than one shape is possible, and say whether any shape is a second way to do something.
- **The group uses it** when the only available option is the selected one. **A one-option group then sends nothing
  on ↓,** just as a click on the selected option sends nothing (RFC-134 ruling 3). This goes in the CHANGELOG under
  "Changed".

## 4. The pointer: a `focus_only` control shows its content's pointer (Unit 0 ruling 5)

- **Today `Control::mouse_interaction` never asks its content,** so the hand shows over the whole group: over the
  selected option, over the gaps, and over an unavailable option.
- **The rule:** a `focus_only` control shows what its content asks for.
- **The radio group** asks for the hand only over an option that a click would choose.
- **The slider** then shows the grab and grabbing hands that its own code already asks for.
- **Tests:** the pointer over each part of a group (an available option, the selected one, an unavailable one, a gap)
  and over a slider at rest and during a drag, on both paths. **Each must fail first on today's `Control`.**

## 5. The look (Unit 0 rulings 1 and 2)

- **The mark is A, the slash.** Two glyphs go in snora's marks font: the bar, and its page-coloured gap for "selected
  and unavailable".
  - **Draw the glyph at 1/1.3 of the mark's square,** with its outlines scaled to match (Unit 0, §2: a glyph the size
    of the square sits low).
  - The slash is drawn in the **available ring's own colour**.
- **The label is at least 4.5:1 on everything it is drawn on:** the page, and the hovered and pressed tints.
  - **Design path:** the preset's `text_muted`, moved toward `text_primary` only as far as that needs. On today's
    presets, that moves `light`, `dark` and `soft_dark`.
  - **Engine path:** the theme's text, faded toward the page only while 4.5:1 holds on the page and on both tints.
  - **The doc states the floor, not the method:** "an unavailable label is at least 4.5:1 on everything it is drawn
    on".
  - **The test reads it from pixels** on every preset and both stock themes, at rest, hovered and pressed. **It must
    not compute the expected colour the way the code does.**
- **The ink:** keep Unit 0's measure. Every unavailable mark has at least the ink of the available ring, at window
  scales 1.0 and 1.5.
- **Frames that must not change:** a group with no unavailable option and not disabled draws exactly as today, on
  every preset and both paths. Show the hashes.

## 6. The reason, and the book (amendment B; Unit 0 ruling 6)

- **The doc comment on `disabled_options`** points to the recipe, and says the reason goes **after** the group: removed
  from before it, the reason takes the group's focus with it.
- **A compiled snippet** in `examples/book_snippets` with an anchor: orbok's three options, "By meaning" unavailable,
  and the reason after the group. **The prose around it is mine.**
- **Mine after landing:**
  - the CHANGELOG;
  - the form controls' pages and the accessibility guide: **the exception, as the owner accepted it:** "a disabled
    radio group is drawn legibly, with the unavailable mark; the other four disabled controls are dimmed until 0.73";
  - the recipe's prose;
  - the sentence that iced 0.14 has no accessibility tree, so no screen reader reads either order yet;
  - `cargo-semver-checks`.

## 7. Method and gates

- **Every test fails first,** on a plant or on today's tree. Restore with `cp`, then `touch`, then `sha256sum -c`;
  never `cp -p`, and never git.
- **Draw on every preset `par::presets()` gives, and on both stock themes, on both renderers,** at 100 % and 200 %
  text, LTR and RTL, wherever the claim depends on them.
- **CI's fonts** (`scripts/ci-fonts.sh`) for anything that reads text pixels.
- **Every `ci.yaml` command,** with the summary line recorded.
- **Cost:** give each new test's time on wgpu. A test over about 60 s runs on tiny-skia only, with the reason in its
  doc.

## Who can start

**The dev team can start now,** with §1's first commit.
