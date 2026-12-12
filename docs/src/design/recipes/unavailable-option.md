# Recipe: An option that cannot be chosen yet

**Promotion status:** Recipe — v0.71

---

## 1. Purpose

Show every option of a choice, mark the ones that cannot be chosen now, and say
why, using `radio_group` and its `disabled_options` (RFC-146).

## 2. When to use

- An option exists but needs something first: a model to set up, a file to open,
  a permission to grant.
- The reader gains from knowing that the option exists.

## 3. When not to use

- The option will never be available to this reader. Leave it out of the list.
- The whole choice does not apply now. Use `disabled(true)` on the group. With every
  option unavailable the group is the same as a disabled one: no Tab stop, and every
  option drawn as unavailable.

## 4. Data the app owns

- Which option is selected. **snora never changes it:** a selected option that becomes
  unavailable stays selected, and is drawn as both.
- Which options are unavailable, by value.
- **The reason, in words.** snora cannot know it.

## 5. Snora primitives used

- `snora::design::radio_group`, or `snora::radio_group` on the engine path, with
  `disabled_options`.

## 6. Accessibility notes

- **Say the reason.** A reader shown an option they cannot choose should not have to
  guess why.
- **Put the reason after the group, not before it.** iced keeps a widget's state by its
  place. A reason above the group that goes away when the option becomes available
  moves the group, and the group loses its focus.
- The mark is a slash across the ring, so the state is told by shape and not only by
  colour. The label is at least 4.5:1 on everything it is drawn on.
- The arrow keys skip an unavailable option, a click on it does nothing, and the
  pointer over it is not the hand.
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

## 9. Promotion status

**Recipe.** `disabled_options` is the primitive. The reason is the application's, and no
API is planned for it.
