# 4 — Toasts

A toast is a small, auto-stacking notification anchored to one corner
of the window, or to the middle of its top or bottom edge. snora owns the rendering, the stacking and each
toast's time. The application stores `Vec<Toast<Message>>`, and removes a toast
when its dismiss message arrives.

## Two pieces

```rust,ignore
{{#include ../../../examples/book_snippets/src/getting_started_toasts.rs:toasts_state}}
```

### 1. Push a toast, and remove it on its message

```rust,ignore
{{#include ../../../examples/book_snippets/src/getting_started_toasts.rs:toasts_update}}
```

The message is the toast's `on_dismiss`. snora sends it when the reader presses
the toast's × **and when the toast's time runs out**, so one arm does both.

### 2. Pass the queue to the layout

```rust,ignore
{{#include ../../../examples/book_snippets/src/getting_started_toasts.rs:toasts_view}}
```

There is nothing else to wire: no subscription, no tick and no attention message.

## Lifetime policies

| API call | Behavior |
|---|---|
| `Toast::new(...)`, intent `Error` | **Stays until the user dismisses it** |
| `Toast::new(...)`, any other intent | Stays as long as it takes to read (below) |
| `.with_lifetime(ToastLifetime::seconds(10))` | Custom auto-dismiss |
| `.persistent()` | Stays until the user clicks the close button |

**How long "as long as it takes to read" is** (RFC-113), a rule you can
apply by hand: *a toast stays 2 seconds, plus 1 second for every 6
characters of its title and message, rounded up to a whole second, and
never less than 6 seconds.* "Saved" / "Your changes are stored." is 29
characters, so 7 s. It counts characters, not words, so Japanese and
Chinese text, which has no spaces, gets the same margin.
`ToastLifetime::reading_time(title, message)` is the rule as a function.

## While a toast is being read

*(0.70, RFC-148.)* **A toast's time runs only while it is on screen and nobody is
on it.** It stops while

- the pointer rests on it,
- the keyboard is on its ×, or
- the stack has no room for it ([below](#when-the-stack-does-not-fit)).

When none of these is so, **the whole time starts again.** A toast that is read,
left and then not closed stays as long again as a new one. Still, use
`.persistent()` for anything the reader must not miss.

What follows from the stack keeping the time:

- **A toast can stay a moment past its time** while its window is in the
  background: snora ends a toast when the window redraws, and a desktop may hold
  a redraw back for a second or two. It is late, never lost.
- **A toast your layout does not give snora has no time running.** It gets its
  whole time when it is shown.
- **A toast you replace under the same id** by another title, message or lifetime
  gets its whole time ("Saving…", then "Saved"). **One that says the same is the
  same toast to snora** and keeps the time it had; if that time has run out, it
  stays until its × is pressed. Give each toast a new id.
- **A `view` that wraps `snora::render` differently from the last one rebuilds the
  stack,** which gives every toast its whole time again. A `view` that does so
  again and again (an animated wrapper) can keep a toast on screen. Keep the
  wrapping the same.
- **Two windows that show the same toasts** each send `on_dismiss`. Removing by id
  makes the second one do nothing.
- **An overlay of your own** that takes an event for itself and asks for a later
  redraw can delay a toast until that redraw. snora's own menus and covers do not.

**Keyboard focus and toasts** (RFC-120). Closing a toast from the keyboard
moves focus to the next toast's ×, or else the previous one's. With no toast
left, nothing is focused. A toast that expires or is closed elsewhere leaves
your focus where it was, because snora follows toasts by their id.

*Moving from an earlier release:* `on_toast_attention`, `ToastAttention`,
`snora::toast::Holds`, `snora::toast::subscription`, `Toast::with_created_at` and
`Toast::is_expired` were deprecated in 0.70 and are removed in 0.73. See
[Migration 0.69 → 0.70](../guides/migration-0.69-to-0.70.md) for the lines to
delete.

Persistent is for messages the user must acknowledge — completed
exports, failures. Errors are persistent by default.

## Intent → color

`ToastIntent` is one of `Debug`, `Info`, `Success`, `Warning`, `Error`.
The engine resolves intents to theme-aware colors automatically, and from 0.67
each intent also carries a mark that differs by shape, so the intent does not
depend on color (RFC-143; the five marks are in
[Accessibility](../guides/accessibility.md#intent-and-status-by-shape-as-well-as-color-067)). An
application that already shows its own non-color cue turns the marks off with
`AppLayout::toast_marks(false)`.

## Position

Toasts anchor at `ToastPosition::TopEnd` by default (top-right under
LTR, top-left under RTL). Override with
`AppLayout::toast_position(ToastPosition::BottomCenter)` etc. The
position can be changed at runtime — re-rendering with a different
position re-anchors the entire stack on the next frame.

### Stack ordering

The **newest toast is always closest to the anchor edge**. The engine
handles this automatically; your application only needs to push new
toasts to the back of the queue in chronological order.

| Anchor | Column order (top → bottom) | Newest sits at |
|---|---|---|
| `TopStart` / `TopCenter` / `TopEnd` | newest → oldest | top edge |
| `BottomStart` / `BottomCenter` / `BottomEnd` | oldest → newest | bottom edge |

## When the stack does not fit

*(0.69.)* A window holds only so many toasts: seven one-line toasts in a window
600 px high. With more:

- **The newest that fit whole are shown,** counted from the anchor edge. The
  older ones wait, and come back as you or the reader close a shown one: the
  newest of the waiting first.
- **A waiting toast is not on screen at all.** It is not drawn, a click does not
  reach it, and Tab does not stop on it.
- **A toast the reader is on is never pushed out,** whether the keyboard is on
  its × or the pointer rests on it. The oldest toast nobody is on waits instead,
  so the shown ones may skip one. Focus never moves because a toast started
  waiting. If the window shrinks until the toast under the pointer and the one
  with the keyboard no longer fit together, the keyboard's stays.
- **At least one toast is always shown:** the one the reader is on, else the
  newest. **A toast taller than the window is cut at the bottom of its box,** and its end
  cannot be read; its ×, half way down the box, stays whole. At 200 % text in an 800 × 600
  window, that is a message of more than about 20 words: keep a toast's message to a sentence.
- **A waiting toast's time does not run** (0.70). When it is shown, it has its
  whole time.

## Testing

`Toast`'s fields are `pub`, so a test of your `update` reads what you queued: its
intent, its lifetime, and what a dismiss message removes. The time itself is
snora's to keep. See the [testing guide](../guides/testing.md).

## Next

You now know how to build a working snora app. The [next page](05-when-to-use.md)
helps you decide whether snora is the right fit for what you are
building.
