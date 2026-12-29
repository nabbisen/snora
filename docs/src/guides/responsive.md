# Responsive layout width

`snora::responsive_render` exposes the layout's available width to your
application. It does not decide anything about what you do with it —
**thresholds are your decision, not snora's.**

```rust,ignore
{{#include ../../../examples/book_snippets/src/guide_responsive.rs:responsive_view}}
```

`build` is called with the width available to the layout, in logical
pixels, and returns the `AppLayout` to render at that width. It may be
called again whenever the available size changes.

## Why exposure, not behavior

snora does not make decisions like this on your behalf. A `Breakpoint` enum or an
auto-collapsing sidebar would decide *for* you: which threshold, which
element, what "collapsed" means. `responsive_render` prescribes nothing.
You supply the content and the thresholds; snora supplies the number.

If your application converges on thresholds that feel like they should be shared vocabulary, tell us: no breakpoint behavior
is planned without a concrete case to draw thresholds from.

## `f32` width, not the full `Size`

`iced::widget::Responsive` (which this wraps) hands its closure the full
available `Size`; `responsive_render` narrows that to `.width`. If you need height too, use
`iced::widget::Responsive` directly and build your `AppLayout` inside
its closure — the same shared z-stack (`snora::render`) is available to
call from there.

```rust,ignore
{{#include ../../../examples/book_snippets/src/guide_responsive.rs:responsive_height}}
```

## A sibling to `render`, not a replacement

`snora::render` is unchanged; applications that do not call
`responsive_render` are unaffected. It needs no feature.

## Two entry points, one per render path

`snora::responsive_render` renders through `snora::render` — the
engine path, no card, no derived dim. If your application calls
`snora::design::render` elsewhere, use `snora::design::responsive_render`
instead: same shape, `&Tokens` as a second argument, and it keeps the
styled dialog card and token-derived modal dim that the engine-path
function does not have.

## Try it

```text
cargo run -p snora-example-responsive
```

Resize the window narrower than ~600px and back — the example's sidebar
drops and returns. The threshold and what happens at it are the
example's own choice, stated in its own source, not snora's.

`examples/responsive` is for slot-based chrome — an `AppLayout::side_bar`
that collapses. If your chrome is composed into `body` instead (no
`snora::widget::*`, no `side_bar`), see `examples/responsive_body` — the
same width number, varying a tab bar instead of a slot.
