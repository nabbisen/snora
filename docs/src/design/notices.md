# Notices

A notice is a toned, behavior-light banner that communicates status to the
user. It may carry an optional title, an optional action button, and an
optional dismiss button. The application owns visibility state entirely —
whether a notice is shown, dismissed, or acted upon is always app-controlled.

## API

```rust,ignore
{{#include ../../../examples/book_snippets/src/design_pages.rs:notices_builder}}
```

`Notice::new(tokens, tone, body, direction)` returns a builder (the direction since 0.64: the
accent bar at the start edge, the controls at the end, the text aligned to the start). Call `.render()` to
produce the `Element`.

## Tones

| Tone | Semantic use |
|---|---|
| `Tone::Info` | Informational; neutral process state |
| `Tone::Success` | Completed action |
| `Tone::Warning` | Requires attention; non-blocking |
| `Tone::Danger` | Error or destructive action consequence |
| `Tone::Accent` | Primary call-out; default emphasis |
| `Tone::Neutral` | Low-emphasis status |

**The tone colors the notice's bar and border.** Its text is drawn in text colors: the title and
body in `text_primary`, and the action as a ghost action, in `palette.accent`, whatever the tone
(0.62, RFC-128). An action does something where the reader is, so it is drawn as every action is.

## Where the buttons go

**The action and the × are beside the message, or below it.** They go below when a word of the message would be broken
beside them, or when the notice is then shorter (0.76, RFC-158). A wider window never makes a notice taller. The × is always
beside the action.

## Visibility

The notice has no internal visible/hidden state. Conditionally include it in
the view based on application state:

```rust,ignore
{{#include ../../../examples/book_snippets/src/design_pages.rs:notices_conditional}}
```

## Accessibility

- Action and dismiss controls are snora controls (RFC-116): from 0.55, Tab
  reaches them once the application routes it with `snora::keyboard::traverse`,
  Enter and Space press them, and a ring from `Tokens::focus` shows focus.
  Dismissing moves focus to the nearest control after the notice in its
  container, or else before it (RFC-120). The ring is at least 3:1 against what it sits on, in
  every preset ([Buttons](buttons.md#accessibility-notes)).
  *(Corrected 2026-11-07: up to 0.54 they were iced buttons, which take no
  keyboard input; this page had said "keyboard-reachable".)*
- **No role is exposed to assistive technology:** iced 0.14 has no accessibility tree.
- **A status tone carries a mark that differs by shape** (0.67, RFC-143): `Info`, `Success`,
  `Warning` and `Danger` (which takes Error's mark), at the start edge, level with the first
  line, in the notice's text color. `Neutral` and `Accent` take none. `Notice::mark(false)` is
  for an application that already supplies its own cue. The marks are in
  [Accessibility](../guides/accessibility.md#intent-and-status-by-shape-as-well-as-color-067).
- **Every text a notice draws clears its preset's text floor:** 4.5:1, or 7:1 on `light_aaa` and
  `dark_aaa`. The title and body are declared pairs, and the palette's suite tests them. The action's
  label is measured as drawn, in every tone of every preset (`text_floor.rs`, 0.62). The bar and border,
  in the tone color, are non-text, at 3:1. *(Until 0.62 the action's label took the tone color:
  Neutral's read 3.1:1, and on the AAA presets Success, Warning and Danger fell under 7:1. RFC-128.)*
