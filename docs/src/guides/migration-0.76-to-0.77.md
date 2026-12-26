# Migration 0.76 → 0.77

> **Tab works with nothing to wire** (§1). **Check one thing: if you stack a layer of your own over `render`, wrap your view in
> `snora::keyboard::answer_tab`,** or Tab no longer reaches that layer. Nothing warns you. **Toasts** grow with the text, scroll, and
> no longer cover the control the keyboard is on (§2). Your code still compiles; `traverse` is deprecated.

## Who is affected

| You use… | What changes | Do |
|---|---|---|
| **A layer of your own stacked over `render`** (a `stack!` of your own) | **Tab does not reach the layer's controls** (§1) | **Wrap the whole view in `answer_tab`** |
| `traverse`, from `iced::event::listen_with` | **One press of Tab moves focus twice** (§1) | Delete the call |
| `traverse`, from `iced::keyboard::listen()` | It works as before, and is not needed (§1) | Delete the call, its message and its listener, if nothing else uses them |
| Your own controls beside `render`, padding around it, or a window without `render` | Nothing yet: `traverse` still works there (§1) | Wrap the view in `answer_tab`, before 0.80 |
| iced's `focus_next` or `focus_previous`, on a Tab you listen for | As `traverse`, but the compiler does not point at it (§1) | As for `traverse` |
| Tab for something else, heard by a listener | You no longer hear it (§1) | Take the key in the widget that has focus |
| No Tab at all | It now moves focus (§1) | Nothing |
| Toasts | They grow with the text, scroll, and stand aside (§2) | Nothing |
| A short toast message, only so that it was not cut | It is no longer needed (§2) | Your choice |

## 1. Tab

**`render`, `design::render` and `responsive_render` answer Tab and Shift+Tab.** Before, a window whose application had not wired the
key had controls no keyboard could reach (RFC-161). The stops and their order are those of `traverse`.

**If `render` is the whole window,** delete what you wired. This is what goes:

<!-- not compiled: lines to delete -->
```rust,ignore
if let Some(task) = snora::keyboard::traverse(key, modifiers) {
    return task;
}
```

**If the window holds more than `render`,** wrap the whole view, once:

<!-- not compiled: one line of an application's own `view` -->
```rust,ignore
snora::keyboard::answer_tab(stack![snora::render(layout), my_own_layer])
```

A layer over `render` is the one case that gets worse if you do nothing, and the one that snora cannot see. For controls beside
`render`, or padding around it, a debug build says so once. Wrapping a window that needs no wrapper changes nothing.

**`traverse` is deprecated, and removed in 0.80.** F6 and shortcuts are as they were: yours to ask for.
[Keyboard § Tab](keyboard.md#tab) has the whole rule.

## 2. Toasts

- **A toast is wider at larger text,** in proportion, up to the window less its margins. At 100 % text it is the same, to the pixel.
- **A message that still does not fit scrolls** instead of being cut.
- **The toasts stand aside from the control the keyboard is on,** and come back when focus leaves.
  [Three cases](../getting-started/04-toasts.md#a-toast-does-not-cover-what-the-keyboard-is-on) remain where a control can be under a toast.

**Re-check:** screenshot tests that show a toast at larger text, or a toast while a control has focus.

**If you record WCAG 2.4.11 (focus not obscured) for your application:** a toast is no longer the common way to fail it. An open menu,
and the three cases above, still can cover a focused control, so snora does not claim it in full.
