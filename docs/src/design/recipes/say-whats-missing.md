# Recipe: Say what is missing, instead of disabling

**Promotion status:** Recipe — from v0.74

---

## 1. Purpose

Keep a button enabled when something is missing, and **say what is missing when it is pressed**: a "Save" that names the
empty field, rather than a "Save" that is simply unavailable. A reader who meets a disabled button learns that something is
wrong and nothing about what. An enabled one, pressed, can tell them.

## 2. When to use

- The reason a button cannot do its work is something the reader can fix: a field left empty, a choice not made, a value out
  of range.
- The reader gains from being told which.

## 3. When not to use

- The action is **not available at all** to this reader or right now, whatever they do (no network, a document that is
  read-only). A disabled button is honest there. snora offers the disabled state, and draws it legibly (below).
- The control is **an icon alone**. It cannot say why it is unavailable, so leave it enabled and say why, or remove it.

## 4. Data the app owns

- What is missing, as words: **snora cannot know it.** The example keeps the last press's finding in `missing` and clears it
  when the field changes.

## 5. Snora primitives used

- `snora::design::button::primary` (or any variant) with a message, never `primary_maybe(.., None)`.

## 6. Accessibility notes

- **The reason goes after the button, not before it.** iced keeps a widget's state by its place; a reason above the button that
  goes away moves the button, and it loses its focus.
- **A disabled button is drawn to be read, from 0.74:** no fill, the palette's border as its edge (a ghost keeps none), a muted
  label of at least 4.5:1, and **a slash** beside the label that says "unavailable" by shape, so color is not the only cue (WCAG
  1.4.1). It is not a Tab stop, a click does nothing, and the pointer over it is the "not allowed" sign. Every disabled button and
  chip is wider by about 40 px at 100 % text than it was in 0.73, in every state: the slash's room is kept on both sides of the
  label so that nothing moves when the button is enabled or disabled.
- **A screen reader is told none of the reason.** iced 0.14 has no accessibility tree; say it in text beside the control.

## 7. Code example

```rust,ignore
{{#include ../../../../examples/book_snippets/src/recipes_say_whats_missing.rs:recipe_say_whats_missing}}
```

## 8. Customization points

- To take the reader to the field, give it an `id` and focus it in the same `update` that sets `missing`
  (`iced::widget::operation::focus`).
- With several fields, list each missing one in the reason, as the example would with a second field.
- For an option that cannot be chosen yet (a radio option, a switch), see
  [An option that cannot be chosen yet](unavailable-option.md): there the control stays and says it is unavailable.

## 9. Promotion status

**Recipe.** The reason is the application's, and no API is planned for it.
