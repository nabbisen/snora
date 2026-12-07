# Migration 0.69 → 0.70

> **One compile change, a change in where focus lands, and a toast stack that keeps its own time.**
> **`design::button`'s variants and `chip::filter` and `chip::removable` now return a small type that takes an `.id(..)`**
> instead of an `Element` (§5): where you returned, stored or collected one as an `Element`, add `.into()`. **Focus now
> stays on a control with an id that stays the same when rows arrive** (RFC-149), so in an application whose lists
> update, focus lands where the reader chose, not on whatever row took the old place. And **the toast stack keeps each
> toast's time itself** (RFC-148): `Holds::sweep` and `Holds::attend` now do nothing, and upgrading is enough for
> them (§6). Delete them when you like (§7).

## Who is affected

| You use… | What changes | Do |
|---|---|---|
| A `snora::control`, `text_input` or `text_editor` with an id that stays the same, in a list that updates | Focus stays on it when rows arrive above it, leave, or move (§1) | Nothing. Re-check a test that pinned where focus lands |
| A control with **no** id, above all one of several with the same words ("Delete" on every row) | **As before:** focus can stay on another row (§2) | Give it an id that stays the same |
| An id made in `view` (`Id::unique()`, or built from the row's place) | It counts as none, as before (§1) | Make it once, in your state, from the row's own key |
| The same id on two controls | Focus on another control is let go, so nothing is focused (§1) | Give each its own |
| `focus(id)`, a click, Tab | They say where focus is, and win (§1) | Nothing |
| A debug build's standard error | One line per control that has no stable id, when the controls before it changed (§3) | Give it an id; the line is not in a release build |
| A test that pins where focus is after rows arrive | It may now find the chosen control | Update the expectation (§4) |
| `design::button` and chips in a list that updates | They take an `.id(..)` now (§5); focus stays on one that has an id that stays the same | Give them one |
| A `design::button` or chip returned, stored or collected as an `Element` | **Does not compile:** they return `Button`, `Chip` and `Removable` (§5) | Add `.into()` |
| A toast's close mark | It stays on its own toast, because the stack keeps each toast by its id (as before); it is also named from that id (`snora-toast-{id}-close`), so the warning never asks it for one and `focus(id)` can reach it (§3) | Nothing |
| Breadcrumb crumbs, a notice's buttons, menu items | snora's own, with no id to give: **unchanged**, and never warned about (§3) | Nothing |
| Transient toasts, removed on `on_dismiss` | The stack sends `on_dismiss` when a toast's time is up (§6) | Make sure that arm removes the toast: it already does, for the × |
| `snora::toast::subscription`, `Holds`, `on_toast_attention` | Deprecated; `Holds` does nothing (§7) | Delete them |
| Transient toasts removed by `Holds::sweep` alone, with no `on_dismiss` handling | They **stay**: the sweep does nothing, as the × of such a toast already did | Remove the toast on `on_dismiss` |
| `Holds::sweep` for toasts that snora does not draw (your own widgets, or a queue you do not give the layout) | Nothing expires them | Keep your own time for them |
| A test that expires toasts through `Holds::sweep` | **It fails:** the sweep removes nothing (§8) | Test your `update` on the dismiss message |
| `on_dismiss` for something only a reader's click should do | It is also sent when the time is up (§6) | Separate the two: use `persistent()`, or do not treat it as a click |
| A test that expires toasts with `with_created_at` or `is_expired` | Both are deprecated; the stack does not read `created_at` | Test your `update` on the dismiss message ([Testing](testing.md)) |
| Anything else | Nothing | Nothing |

## 1. An id that stays the same is followed

> **Give a control an id that stays the same, and focus stays on it when rows arrive.**

```rust,ignore
snora::control(text(row.title.as_str()))
    .on_press(Message::Open(row.key))
    .id(format!("row:{}", row.key)) // the row's own key, not its place
```

snora notes which control the reader or your application chose (a `focus(id)`, a click, Tab, where a press leaves
focus), and at the next redraw, and before a key or an operation that follows a rebuild, puts focus back on the
control with that id if it is now somewhere else. Nothing scrolls. An input the reader let go of with Escape is not
given focus again. A followed input's caret goes to its end.

- **Only an id you gave counts.** A `snora::control` without one makes a new id on every build, which names nothing.
  An id **made in `view`** is new on every build too, so it counts as none and focus is where iced leaves it: the
  input keeps focus and every key arrives, as before.
- **An id on two controls** cannot say which was chosen. Focus on another control is let go, and nothing is focused.
- **A closing dialog** gives focus back to a control with such an id even where the page now has another number of
  controls.

## 2. Without an id, nothing is different

iced keeps a widget's state, and the focus flag with it, by the widget's place. snora cannot read anything that tells
twins, or an input with no id, from the control that was in the place, and measured six rules that guessed; each broke
something a reader could not predict. So focus is where iced leaves it, as before, and **a control without an id that
stays the same, above all one of several with the same words, can keep focus on another row when rows arrive.**

A `design::button` or chip in a list that updates takes an id like `snora::control` (§5). A list of snora's own that keeps each row's state with its key, so that no id is needed, is planned
(RFC-149 part 2).

## 3. The warning

In a **debug** build, once per control, on standard error:

> snora: focus is on a control without a stable id, and the controls around it changed: snora cannot tell whether it is
> the one the reader chose. Give it an id that stays the same.

It also says when another control shows the same words, and when the control's id is made again at every build. It is
read from the controls before the focused one: a change after it cannot move focus. snora's own tab bars, side bars and
header menus are never named: they follow their own rule. **Nor are the controls an application cannot name**: a
breadcrumb's crumbs, a menu's items and a notice's buttons. (A toast's close mark is named by snora from its toast's id, so it is not asked for one either.) A warning that asks for an id on a
control that cannot take one would be one nobody could answer. **A release build compiles none of it.**

## 4. A test that pinned the old behaviour

A test that rebuilt a list around a focused control and expected focus on the row that took its place now finds the
chosen control, if it has an id that stays the same. Without one, nothing changed. See the
[keyboard guide](keyboard.md#rows-that-arrive).

## 5. Buttons and chips take an id, and return a type that says so

`design::button::{primary, secondary, ghost, link, danger}` and their `*_maybe` variants return `Button`;
`chip::filter` returns `Chip`; `chip::removable` and `removable_with_tooltip` return `Removable`. Each takes
`.id(..)` (a `Removable` also `.remove_id(..)`, for the ×: **two ids, one for each of its two focus targets**) and
**nothing else**: no `.style`, no `.padding`, so what "danger" looks like stays what the variant says. Each converts
with `.into()` and is accepted by `row!`, `column!`, `push` and anything else that takes an `Into<Element>`.

```rust,ignore
// before: the function returned an `Element`
fn delete(t: &Tokens) -> Element<'_, Message> {
    button::danger(t, "Delete", Message::Delete)
}
// after: `.into()`, and an id if the button sits among rows that change
fn delete<'a>(t: &'a Tokens, key: &'static str) -> Element<'a, Message> {
    button::danger(t, "Delete", Message::Delete).id(Id::new(key)).into()
}
```

This is the one place this release asks for a change, and the compiler names every site.

## 6. The stack sends `on_dismiss` when a toast's time is up

A toast's time runs only while it is on screen and nobody is on it, by pointer or by keyboard. When that ends,
the whole time starts again. Then the stack publishes the toast's `on_dismiss`, once: the message its × publishes.

**`on_dismiss` now means "this toast is over", not "the reader pressed ×".** If your arm does more than remove the
toast (marks a notice as read, say), it now does that on expiry too.

A toast waiting for room no longer runs out unseen. A toast your layout is not given has no time running. See
[While a toast is being read](../getting-started/04-toasts.md#while-a-toast-is-being-read).

## 7. The lines to delete

```diff
 struct App {
     toasts: Vec<Toast<Message>>,
-    holds: snora::toast::Holds,
 }

 enum Message {
     Dismiss(u64),
-    ToastTick,
-    ToastAttention(u64, ToastAttention),
 }

 // in update
-    Message::ToastTick => self.holds.sweep(&mut self.toasts, Instant::now()),
-    Message::ToastAttention(id, attention) => {
-        self.holds.attend(id, attention, &mut self.toasts, Instant::now());
-    }

 // in subscription
-    snora::toast::subscription(&self.toasts, || Message::ToastTick)

 // in view
     AppLayout::new(body)
         .toasts(self.toasts.clone())
-        .on_toast_attention(Message::ToastAttention)
```

**Until you delete them, they do no harm.** `Holds::sweep` removes nothing and `Holds::attend` changes
nothing, so the toast being read and the toast waiting for room are kept whatever your code still calls. The
subscription still ticks twice a second while a transient toast is present, and `on_toast_attention` still
reports.

Deprecated in 0.70, and removed in 0.73 (the third minor after it, by the versioning policy): `AppLayout::on_toast_attention`,
`ToastAttention`, `snora::toast::{subscription, Holds}`, `Toast::with_created_at` and `Toast::is_expired`.

## 8. A test that expired toasts through the sweep

Such a test now fails. The time is snora's to keep; what is yours is what your `update` does when it hears
that a toast is over:

```diff
-    let mut holds = snora::toast::Holds::default();
-    holds.sweep(&mut app.toasts, start + Duration::from_secs(60));
+    app.update(Message::Dismiss(1));
     assert!(app.toasts.iter().all(|t| t.id != 1));
```

The [testing guide](testing.md) has a whole example.
