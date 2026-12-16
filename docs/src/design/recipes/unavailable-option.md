# Recipe: An option that cannot be chosen yet

**Promotion status:** Recipe — v0.71

---

## 1. Purpose

Show a control or an option that cannot be used now, mark it so a reader can still read it, and say
why. Four of the five form controls (checkbox, toggle, select, slider) are disabled as a whole; a radio group
can be disabled as a whole, or have **one option** unavailable with `disabled_options` (RFC-146). All five draw the
same state: no accent, a label of at least 4.5:1, and the slash (RFC-150).

## 2. When to use

- An option or a control exists but needs something first: a model to set up, a file to open,
  a permission to grant, a switch that has to be on.
- The reader gains from knowing that it exists.

## 3. When not to use

- The option or the control will never be available to this reader. Leave it out.
- The whole choice does not apply now. Use `disabled(true)` on the group. With every
  option unavailable the group is the same as a disabled one: no Tab stop, and every
  option drawn as unavailable.

## 4. Data the app owns

- Which option is selected. **snora never changes it:** a selected option that becomes
  unavailable stays selected, and is drawn as both.
- Which options are unavailable, by value; or which control is disabled (no handler for a checkbox, a toggle or a
  select; `.disabled(true)` on a radio group or a slider).
- **The reason, in words.** snora cannot know it, and the slash says "unavailable", not why.

## 5. Snora primitives used

- `snora::design::radio_group`, or `snora::radio_group` on the engine path, with
  `disabled_options`; or any of `checkbox`, `toggler`, `select` and `slider` of the same two paths, disabled.

## 6. Accessibility notes

- **Say the reason.** A reader shown an option they cannot choose should not have to
  guess why.
- **Put the reason after the control, not before it.** iced keeps a widget's state, and so which
  control has focus, by its place in the tree ([Keyboard](../../guides/keyboard.md)). A reason above the
  control that goes away when it becomes available changes the control's place, and the control can lose its focus.
- **Filled means on, empty means off, the slash means unavailable.** The state is told by shape and not
  only by color: a slash across an empty box or ring, cut out of a filled one, in the empty end of a toggle,
  where a select's chevron was, on a slider's thumb. The label is at least 4.5:1 on everything it is drawn on,
  and the marks at least 3:1.
- The arrow keys skip an unavailable option, a click on it does nothing, and the
  pointer over it, and over any disabled control of the five, is the "not allowed" sign.
- **A screen reader is told none of this.** iced 0.14 has no accessibility tree, so no
  order of group and reason reaches a screen reader yet.

## 7. Code example

```rust,ignore
{{#include ../../../../examples/book_snippets/src/recipes_unavailable_option.rs:recipe_unavailable_option}}
```

## 8. Customization points

- To help the reader get there, put a `button::secondary` after the reason ("Set up a
  model"). Put it after the group too, for the same reason.
- With several unavailable options, give one reason for each, and name the option in
  it, as the example does.
- A disabled checkbox, toggle, select or slider needs its reason as much as an option does: a line after it,
  "Turn Notifications on to change these", is enough.

- **For a button, say what is missing instead** (from 0.74): a "Save" that stays enabled and names the empty field when
  pressed tells the reader more than a disabled one. See [Say what is missing, instead of disabling](say-whats-missing.md).

## 9. Promotion status

**Recipe.** `disabled_options` and the disabled state of the five controls are the primitives. The reason
is the application's, and no API is planned for it.
