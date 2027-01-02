//! The engine: turn an [`AppLayout`] into an [`iced::Element`].
//!
//! This is the only place in snora where composition of layers, backdrops,
//! and z-order happens. Nothing else in the framework mutates layer state,
//! and application code never touches [`iced::widget::stack()`] directly when
//! using snora.
//!
//! # Layer order (bottom to top)
//!
//! ```text
//! 0. skeleton          — header + (side_bar | body) + footer
//! 1. menu backdrop     — transparent mouse_area, dispatches header_menu's close message
//! 2. header_menu       — the application's own menu content under the header
//!                        (`app_header`'s dropdown is not a layer: it floats over
//!                        the page from its trigger, and covers the page while open)
//! 3. menu backdrop     — the same for context_menu; it covers header_menu
//! 4. context_menu      — floating menu at click point
//! 5. modal backdrop    — 44%-dim mouse_area, dispatches the close message of `Closes::OutsideOrEscape`
//! 6. sheet             — edge-anchored panel, size per SheetSize
//! 7. dialog's own dim  — the same dim again, **only with a sheet open too**:
//!                        it dims the sheet beneath the dialog
//! 8. dialog            — centered; token-styled card via `design::render`
//! 9. toasts            — stacked at the configured ToastPosition (RTL-aware),
//!                        newest toast closest to the anchor edge
//! ```
//!
//! This order is part of the framework contract. See the
//! [overlay interaction semantics](https://nabbisen.github.io/snora/reference/overlay-interaction-semantics.html)
//! reference page for the normative behavioral rules.
//!
//! **The order is page, sheet, dialog, toasts** (RFC-166): a dialog is above a
//! sheet and covers it as it covers the page, so a question asked in a dialog is
//! never under the panel it is about.
//!
//! **Every layer from 1 to 8 is built whether or not its field is populated.**
//! A layer that is not open is an empty element: it draws nothing, takes no press
//! and is no Tab stop. iced keeps a widget's state (focus, scroll, a caret) by its
//! place in the stack, so a layer that was pushed only when open would move every
//! layer above it when one beneath came or went, and the reader would lose their
//! place. Layer 9 is always there, so that the toast stack keeps its state; with an
//! empty queue it draws nothing and has no identifier.
//!
//! # Graceful degradation
//!
//! A menu slot carries the message that closes it, so its backdrop is there
//! whenever the slot is: there is no menu without a click-outside layer.
//! The modal dim is never omitted either. It still paints and still blocks
//! pointer input from reaching content beneath it (RFC-084); with `Closes::EscapeOnly`
//! or `Closes::FromInside` it simply produces no dismiss message when clicked or
//! scrolled, rather than reaching through to whatever is underneath. An
//! application can offer an explicit close button instead of
//! click-outside-to-close without losing the overlay or its pointer
//! containment.

use iced::{
    Color, Element, Length, Theme,
    widget::{column, container, mouse_area, row, space, stack},
};

use iced::keyboard::Modifiers;
use snora_core::{
    AppLayout, Closes, LayoutDirection, Platform, ShortcutAction, Shortcuts, TargetRole,
};
use snora_interaction::{Inert, KeyMatch, OnEscape, Role, Route, Router, Tag};

use crate::identifiers;
use crate::overlay::dialog::DialogCardStyle;
use crate::overlay::{dialog::render_dialog, sheet::render_sheet};
use crate::toast::{ToastStyle, render_toasts};

/// Style parameters [`render_with_style`] composes into the layer stack,
/// letting [`render`] (unstyled) and [`crate::design::render::render`]
/// (`design`-gated) share one implementation (RFC-039) instead of two
/// that could drift.
pub(crate) struct ChromeStyle {
    /// Fill for the modal-backdrop layer (layer 5). Includes alpha.
    pub(crate) dim: DimFill,
    /// Card wrapper for the dialog layer (layer 8). `None` renders
    /// `dialog.content` centered with no card at all.
    pub(crate) dialog_card: Option<DialogCardStyle>,
    /// How the toast layer (layer 9) sizes and colors itself
    /// (RFC-104). The engine renders toasts itself, so without this the
    /// `design` path could not reach them at all: `ChromeStyle` carried
    /// only the dim and the dialog card.
    pub(crate) toast: ToastStyle,
    /// What a sheet's size is measured in (RFC-144 step 2): the body text,
    /// the smallest target and the focus ring's reach.
    pub(crate) sheet: snora_interaction::SheetMeasure,
    /// The ring of a scroll area that has the focus (RFC-169 R-3): width, offset, and the two colors of a control's ring.
    pub(crate) page_ring: (f32, f32, Option<Color>, Option<Color>),
}

/// The ring of a scroll area on the path with no tokens: width, offset, and the theme's own two colors.
pub(crate) const UNSTYLED_PAGE_RING: (f32, f32, Option<Color>, Option<Color>) =
    (2.0, 4.0, None, None);

/// Alpha for the unstyled modal dim.
///
/// The same number as [`snora_design::surfaces::DIM_ALPHA`], which the
/// `design` path uses, and deliberately **not** shared with it:
/// `snora-design` is an optional dependency of this crate, so the
/// unstyled path cannot reach it, and that crate's surface is frozen
/// (RFC-036) so widening it for one constant is the worse trade. This
/// is RFC-106's `CHIP_DISABLED_ALPHA` pattern — reproduce the value
/// with a comment naming its twin, rather than couple two crates for a
/// float.
pub(crate) const UNSTYLED_DIM_ALPHA: f32 = 0.44;

/// How far outside a control the unstyled focus ring is drawn: `snora::control`'s
/// ring offset, which a scrolling sheet keeps free around its content.
const UNSTYLED_RING_REACH: f32 = 4.0;

/// How the modal backdrop decides its color.
///
/// The `design` path knows its color before anything is drawn: it
/// derives it from the token palette. The unstyled path cannot, because
/// it has no tokens — only the `iced::Theme` the application supplies,
/// which it does not see until paint time. The backdrop's style closure
/// already receives that theme, so this enum defers the decision to it
/// rather than adding a parameter to carry a theme that is already
/// there.
#[derive(Debug, Clone, Copy)]
pub(crate) enum DimFill {
    /// A color fixed in advance, as `design` supplies from its tokens.
    ///
    /// **`design`-gated, because only that path can produce one.** The
    /// sole constructor is `design::render::chrome_style`, which is
    /// itself behind the feature; without it the variant has no way to
    /// be built, and saying so in the type is what lets the compiler
    /// agree rather than warning that it is never constructed
    /// (RFC-112 R-5). An `allow(dead_code)` would have silenced a true
    /// statement instead of making it false.
    #[cfg(feature = "design")]
    Fixed(Color),
    /// Derived from the theme at paint time: the pole opposite the
    /// page, at [`UNSTYLED_DIM_ALPHA`].
    FromTheme,
}

impl DimFill {
    /// The color to paint on `theme`.
    pub(crate) fn resolve(&self, theme: &Theme) -> Color {
        match self {
            #[cfg(feature = "design")]
            DimFill::Fixed(color) => *color,
            // The pole opposite the page, which is the only choice
            // that dims both a white page and a near-black one. iced's
            // `is_dark` is the same OKLCH-lightness classification
            // `snora_design::surfaces::is_dark` reimplements, so the
            // two paths agree on every background.
            DimFill::FromTheme => {
                let base = if theme.extended_palette().is_dark {
                    Color::WHITE
                } else {
                    Color::BLACK
                };
                Color {
                    a: UNSTYLED_DIM_ALPHA,
                    ..base
                }
            }
        }
    }
}

impl ChromeStyle {
    /// No card, and a dim that follows the theme (RFC-110).
    ///
    /// **The dim is no longer a literal.** It was `rgba(0, 0, 0, 0.4)`
    /// under a comment saying "the gating invariant depends on this
    /// value never changing", and that comment was false: no test
    /// pinned the value, and on a dark theme black over a nearly-black
    /// page measured 1.02–1.33:1 against the undimmed page — a dim that
    /// did not dim. The unstyled path now picks the pole opposite the
    /// page, the same rule `snora_design::surfaces::modal_dim` has used
    /// since RFC-065.
    ///
    /// The invariant that does still bind is **composition** — which
    /// layer the backdrop occupies, what it blocks, and what dismisses
    /// it — and that is asserted by `tests/render_semantics.rs`, not by
    /// any particular color.
    fn unstyled() -> Self {
        Self {
            dim: DimFill::FromTheme,
            dialog_card: None,
            // Inherit the host's text size; derive colors from the theme.
            toast: ToastStyle::default(),
            // The host's text size, and the unstyled controls' ring.
            sheet: snora_interaction::SheetMeasure {
                body: None,
                min_target: 0.0,
                ring_reach: UNSTYLED_RING_REACH,
            },
            page_ring: UNSTYLED_PAGE_RING,
        }
    }
}

/// Compile an [`AppLayout`] into an iced [`Element`].
///
/// The layout is consumed by value. All references inside `layout`
/// (including inside toasts and overlay content) are preserved through
/// the output element's lifetime `'a`.
///
/// # What the window's keys do
///
/// Where `render` is the whole window it answers **Tab and Shift+Tab** (the next and the previous control) and, with them, **Page Up, Page
/// Down, Home and End** for text that scrolls (RFC-169):
///
/// - They scroll the **innermost `scrollable` around the control that has focus**; with none, the **only** `scrollable` that has more to show;
///   with several and none chosen, nothing, and the key is yours. Not the arrows, and not Space.
/// - A `scrollable` with more to show and **no control in it** is a **Tab stop**, drawn with the ring of a control, in the order of the page
///   and going round. One with a control in it is not: Tab is in it already.
/// - A click or a touch in such a `scrollable`, on no control, chooses it: the four keys move it and Tab goes on from it. The press draws no
///   ring; the first key does.
/// - Only what the pointer can reach: nothing beneath a dialog, a sheet or a menu scrolls.
/// - **A dialog or a sheet that scrolls is an area like the others:** it is read by the keys, and it is a Tab stop when it holds no control.
///   A menu, a select's list, a side bar and a toast scroll as they did.
/// - **A key that an area takes is not yours:** an application that answers these four keys itself, from `iced::keyboard::listen()`, hears
///   them only where no area takes them.
pub fn render<'a, Message>(layout: AppLayout<Element<'a, Message>, Message>) -> Element<'a, Message>
where
    Message: Clone + 'a,
{
    render_with_style(layout, &ChromeStyle::unstyled())
}

/// The shared implementation behind [`render`] and
/// [`crate::design::render::render`]. `style` carries every value that
/// differs between the unstyled and `design`-gated paths; the z-stack
/// composition itself — layer order, conditions, and backdrop wiring —
/// is written exactly once.
pub(crate) fn render_with_style<'a, Message>(
    layout: AppLayout<Element<'a, Message>, Message>,
    style: &ChromeStyle,
) -> Element<'a, Message>
where
    Message: Clone + 'a,
{
    // -----------------------------------------------------------------
    // Layer 0 — skeleton.
    // -----------------------------------------------------------------
    // Every layer is told which way it reads, for what it scrolls into view (RFC-147).
    let rtl = layout.direction == LayoutDirection::Rtl;
    let context_up = layout.context_menu.is_some();
    let slot_up = layout.header_menu.is_some() || context_up;
    let has_modal = layout.dialog.is_some() || layout.sheet.is_some();

    // The keyboard does what the pointer can (RFC-119): a layer the pointer
    // cannot reach is out of the keyboard's reach too.
    //
    // - The skeleton is covered by a menu slot's outside-click backdrop (a click
    //   there closes the menu and presses nothing) and by a modal.
    // - A menu, and its backdrop, are covered by a modal. **The header's slot is
    //   covered by the context menu's too:** the context menu is the upper one
    //   (Law 1), and what it covers the pointer and the keyboard do not reach.
    // - Toasts are never covered: the pointer reaches them (Law 6).
    //
    // **Every `Inert` is built whether or not it is on**, so that opening a
    // modal does not reshape the tree and reset the page (R-5).
    let skeleton_inert = slot_up || has_modal;
    let context_inert = has_modal;
    let header_inert = has_modal || context_up;

    let skeleton = build_skeleton(
        layout.direction,
        layout.header,
        layout.side_bar,
        layout.body,
        layout.footer,
    );

    // The shortcuts router (RFC-116 R-2) wraps the whole skeleton, **inside** its
    // `Inert`: a router in the page is silent under every overlay that blocks the
    // pointer, through the mechanism the page already has. It is built whether or
    // not the application asked for routes (an empty router answers nothing), so
    // setting or clearing `shortcuts` does not reshape the tree and reset the page.
    let routes = layout
        .shortcuts
        .as_ref()
        .map(router_routes)
        .unwrap_or_default();
    let skeleton = Router::new(skeleton, routes);

    // A menu open in the page (found in the tree, not told by a slot) covers it too,
    // unless a modal does (RFC-124). Escape closes it with the close message (Law 7).
    #[allow(deprecated)] // still honoured for a list in the page until it is removed
    let menu_cover = layout.on_close_menus.clone();
    // A list that has a message of its own (a select's, a header menu's) asks with that where the application set none (RFC-164).
    // **A modal or a menu slot switches the page's menu cover off** (nothing of a covered layer floats above the dim or the slot); the
    // page is inert then.
    let skeleton = Inert::new(skeleton, skeleton_inert).right_to_left(rtl);
    let skeleton = if has_modal || slot_up {
        // A list left open in the page is not offered above a dim or a menu slot (a covered layer's overlays are hidden), so it asks
        // nothing, takes no key and is not drawn: Escape and a press are the cover's. It is still open for the application, and
        // drawn again when the cover goes (RFC-165).
        skeleton
    } else {
        skeleton.beneath_menus(menu_cover)
    };
    let layers = stack![skeleton];

    // -----------------------------------------------------------------
    // Layers 1-4 — light overlays (menus), each slot with a backdrop of its own.
    // -----------------------------------------------------------------
    // A press outside a slot's menu publishes the slot's message, and Escape does (the backdrop's own answer), inside the `Inert`, so it is
    // silent while a modal covers the menu.
    //
    // **Every layer from here to the dialog is built whether or not it is open** (RFC-166 R-2): iced keeps a widget's state (its focus, its
    // scroll, a caret) by its place in the stack, so a layer that is pushed only when present moves every layer above it when one below comes
    // or goes. An absent layer is an empty element, which draws nothing, takes no press and is no Tab stop.
    let (header_backdrop, header_content) = match layout.header_menu {
        Some((header_menu, on_close)) => {
            let content = Inert::new(header_menu, header_inert).right_to_left(rtl);
            // A list of the application's own inside the slot closes first (RFC-165): a press elsewhere and Escape are the list's ask, and the
            // next is the slot's. A slot that is itself covered (by a modal, or the header's by the context menu) is not offered a list.
            (
                Inert::new(transparent_backdrop(on_close), header_inert).into(),
                if header_inert {
                    content.into()
                } else {
                    content.beneath_menus(None).into()
                },
            )
        }
        None => (absent(), absent()),
    };
    let (context_backdrop, context_content) = match layout.context_menu {
        Some((context_menu, on_close)) => {
            let content = Inert::new(context_menu, context_inert).right_to_left(rtl);
            (
                Inert::new(transparent_backdrop(on_close), context_inert).into(),
                if context_inert {
                    content.into()
                } else {
                    content.beneath_menus(None).into()
                },
            )
        }
        None => (absent(), absent()),
    };
    let mut layers = layers
        .push(header_backdrop)
        .push(header_content)
        .push(context_backdrop)
        .push(context_content);

    // -----------------------------------------------------------------
    // Layers 5-8 — modals: a dim, the sheet, the dialog's own dim, the dialog.
    // -----------------------------------------------------------------
    // **The order is page, sheet, dialog** (RFC-166 R-1): a question asked in a dialog while a sheet is open is above the sheet, and covers
    // it as it covers the page (pointer, hover, wheel, keyboard and its open lists), so that nobody answers a question they cannot see. Each
    // has a dim of its own, so that what is on top is seen.
    //
    // **Each says how it closes** (`Closes`, RFC-166 R-3), and **the upper one answers alone**: with both open, the dialog's dim and the
    // dialog's layer answer a press and Escape, and the sheet's, covered, is silent whatever it says: its layer is inert, and the dim
    // beneath it takes no press and has no Escape. So `FromInside` on the dialog closes nothing, and a stray press cannot reach the sheet.
    //
    // A dialog and a sheet are layers of their own for where focus goes after a removal (RFC-120): the group is never wider than the layer,
    // so a control removed in a dialog never hands focus to the page. A press on a dim publishes the message of `OutsideOrEscape`, and the
    // dim answers Escape with it as well; `EscapeOnly` is answered by the overlay's own layer (RFC-116 R-2), with a dim that takes no press.
    let both = layout.dialog.is_some() && layout.sheet.is_some();
    let dim_of = |on_close: Option<Message>| -> Element<'a, Message> {
        match on_close {
            Some(on_close) => dim_backdrop(on_close, style.dim),
            // No click-to-close requested: still paint the dim to signal "this is modal", but don't capture clicks.
            None => dim_without_capture(style.dim),
        }
    };
    // What a press on a dim publishes, and what the overlay's own layer answers Escape with, by the name given.
    let outside_of = |closes: &Closes<Message>| match closes {
        Closes::OutsideOrEscape(message) => Some(message.clone()),
        Closes::EscapeOnly(_) | Closes::FromInside => None,
    };
    let escape_of = |closes: &Closes<Message>| match closes {
        Closes::EscapeOnly(message) => Some(message.clone()),
        Closes::OutsideOrEscape(_) | Closes::FromInside => None,
    };
    // The dim beneath the sheet is the dialog's when there is no sheet, and is covered, so it answers nothing, when there are both.
    let first_dim = if both {
        dim_without_capture(style.dim)
    } else if let Some((_, closes)) = &layout.sheet {
        dim_of(outside_of(closes))
    } else if let Some((_, closes)) = &layout.dialog {
        dim_of(outside_of(closes))
    } else {
        absent()
    };
    let sheet_layer: Element<'a, Message> = match layout.sheet {
        Some((sheet, closes)) => {
            let content = Inert::new(
                OnEscape::maybe(
                    render_sheet(sheet, layout.direction, style.sheet),
                    escape_of(&closes),
                ),
                both,
            )
            .right_to_left(rtl);
            // Under the dialog the sheet is covered, and a list left open in it is not drawn, takes no key and asks nothing (RFC-165's rule for
            // a slot under a modal); it is drawn again when the dialog goes.
            if both {
                content.into()
            } else {
                content.beneath_menus(None).into()
            }
        }
        None => absent(),
    };
    let second_dim = match (&layout.dialog, both) {
        (Some((_, closes)), true) => dim_of(outside_of(closes)),
        _ => absent(),
    };
    let dialog_layer: Element<'a, Message> = match layout.dialog {
        Some((dialog, closes)) => Inert::new(
            OnEscape::maybe(
                render_dialog(dialog, style.dialog_card.as_ref(), style.sheet),
                escape_of(&closes),
            ),
            false,
        )
        .right_to_left(rtl)
        // A list in the card asks with its own message, and a press on the dim is the list's before it is the dialog's
        // (RFC-164 F-1): `on_close_menus` does not reach under a dialog.
        .beneath_menus(None)
        .into(),
        None => absent(),
    };
    layers = layers
        .push(first_dim)
        .push(sheet_layer)
        .push(second_dim)
        .push(dialog_layer);

    // -----------------------------------------------------------------
    // Layer 9 — toasts.
    // -----------------------------------------------------------------
    // **Above a stack of their own, not the last of the stack above** (0.69):
    // iced keeps a widget's state by its place, and the layers beneath come and
    // go with menus and modals. As a later layer of the same stack, the toasts
    // would be built anew whenever one did, losing their focus and their
    // times. Here they are always the second layer.
    //
    // **Watched** (RFC-160 R-3): the toasts stand aside from the control the keyboard is on, and the watch beneath them tells them where it
    // is, as a reader sees it.
    let focus = snora_interaction::ControlSeen::default();
    let layers = stack![
        snora_interaction::Watch::new(layers, focus.clone()),
        render_toasts(
            layout.toasts,
            layout.toast_position,
            layout.direction,
            style.toast,
            layout.toast_marks,
            focus,
        )
    ];

    // ↓ ↑ Home End in an open menu (RFC-123): answered here, around the whole stack, so an
    // application that renders through `snora::render` gets them with no wiring, as it gets
    // Escape. **Outermost: a command chord never types** (`ChordText`), in every layer and in
    // any overlay of theirs.
    //
    // Tab and Shift+Tab (RFC-161) are answered here too, **inside** the menu keys: the content is offered the key first, so a widget that
    // takes Tab keeps it, and the move is over the page and then the overlay, so a header menu's items and a select's list
    // are reached. A `render` answers only when it is the whole window; `keyboard::answer_tab` is for a window that holds more.
    snora_interaction::ChordText::new(snora_interaction::MenuKeys::new(
        snora_interaction::TabKeys::new(layers)
            .ring(crate::control::page_ring(
                style.page_ring.0,
                style.page_ring.1,
                style.page_ring.2,
                style.page_ring.3,
            ))
            .measure(style.sheet),
    ))
    .into()
}

// -----------------------------------------------------------------------
// The shortcuts router's keys (RFC-116 R-2).
// -----------------------------------------------------------------------

/// The keys of an action on a platform. **Every binding has a modifier**, so
/// WCAG 2.1.4 (single-character shortcuts) does not apply.
///
/// Digits and punctuation are matched on the physical key, named keys on the
/// logical one (`snora_interaction::KeyMatch`).
fn bindings(action: ShortcutAction, platform: Platform) -> Vec<(KeyMatch, Modifiers)> {
    use iced::keyboard::key::{Code, Named};
    let mac = platform == Platform::MacOs;
    // The key that "commands": Cmd on macOS, Ctrl elsewhere.
    let command = if mac {
        Modifiers::LOGO
    } else {
        Modifiers::CTRL
    };
    match action {
        ShortcutAction::NextTab if mac => vec![
            (KeyMatch::Named(Named::Tab), Modifiers::CTRL),
            (
                KeyMatch::Physical(Code::BracketRight),
                Modifiers::LOGO | Modifiers::SHIFT,
            ),
        ],
        ShortcutAction::PreviousTab if mac => vec![
            (
                KeyMatch::Named(Named::Tab),
                Modifiers::CTRL | Modifiers::SHIFT,
            ),
            (
                KeyMatch::Physical(Code::BracketLeft),
                Modifiers::LOGO | Modifiers::SHIFT,
            ),
        ],
        ShortcutAction::NextTab => vec![
            (KeyMatch::Named(Named::Tab), Modifiers::CTRL),
            (KeyMatch::Named(Named::PageDown), Modifiers::CTRL),
        ],
        ShortcutAction::PreviousTab => vec![
            (
                KeyMatch::Named(Named::Tab),
                Modifiers::CTRL | Modifiers::SHIFT,
            ),
            (KeyMatch::Named(Named::PageUp), Modifiers::CTRL),
        ],
        ShortcutAction::Parent => vec![(
            KeyMatch::Named(Named::ArrowUp),
            if mac { Modifiers::LOGO } else { Modifiers::ALT },
        )],
        ShortcutAction::Digit(n) => vec![(KeyMatch::Digit(n), command)],
        // An action this version does not know has no keys.
        _ => Vec::new(),
    }
}

/// The router's routes for a layout: each action's keys on the platform, each
/// key carrying the message a click on the target publishes and the target's tag.
fn router_routes<Message: Clone>(shortcuts: &Shortcuts<Message>) -> Vec<Route<Message>> {
    let platform = shortcuts.platform_in_use();
    let mut routes = Vec::new();
    for route in shortcuts.routes() {
        let role = match route.role {
            TargetRole::SideBarItem => Role::SideBarItem,
            TargetRole::Tab => Role::Tab,
            TargetRole::Crumb => Role::Crumb,
            // A role this version does not know has no control to find.
            _ => continue,
        };
        for (key, modifiers) in bindings(route.action, platform) {
            routes.push(Route {
                key,
                modifiers,
                message: route.message.clone(),
                target: Tag::new(role, route.index),
            });
        }
    }
    routes
}

// -----------------------------------------------------------------------
// Skeleton composition.
// -----------------------------------------------------------------------

fn build_skeleton<'a, Message>(
    direction: LayoutDirection,
    header: Option<Element<'a, Message>>,
    side_bar: Option<Element<'a, Message>>,
    body: Element<'a, Message>,
    footer: Option<Element<'a, Message>>,
) -> Element<'a, Message>
where
    Message: Clone + 'a,
{
    let mut main_col = column![];

    if let Some(header) = header {
        main_col = main_col.push(
            container(header)
                .width(Length::Fill)
                .id(identifiers::HEADER_REGION),
        );
    }

    // Body row: sidebar on the logical start side. **The children are in logical
    // order under both directions and the row places them from the start edge**
    // (RFC-132): reversing them for RTL would change the tree, so a direction
    // flip would lose every widget's state, and Tab would run the other way.
    let body_container = container(body)
        .width(Length::Fill)
        .height(Length::Fill)
        .id(identifiers::BODY_REGION);

    let sidebar_region = |sb: Element<'a, Message>| {
        container(sb)
            .height(Length::Fill)
            .id(identifiers::SIDEBAR_REGION)
    };

    let body_row = match side_bar {
        Some(sb) => row![sidebar_region(sb), body_container],
        None => row![body_container],
    }
    .width(Length::Fill)
    .height(Length::Fill);
    let body_row = snora_interaction::MirroredRow::new(body_row, direction == LayoutDirection::Rtl);

    main_col = main_col.push(body_row);

    if let Some(footer) = footer {
        main_col = main_col.push(
            container(footer)
                .width(Length::Fill)
                .id(identifiers::FOOTER_REGION),
        );
    }

    container(main_col)
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

// -----------------------------------------------------------------------
// Backdrops.
// -----------------------------------------------------------------------

/// A layer that is not open: nothing is drawn, nothing takes a press, and it is no Tab stop. It stands in the layer's place so that the layers
/// above it keep theirs (RFC-166 R-2).
fn absent<'a, Message: 'a>() -> Element<'a, Message> {
    space().into()
}

/// A full-window, fully transparent click target. Used above the skeleton
/// and below menus so that any click outside an open menu dismisses it.
/// **A press and Escape publish `on_press`; a wheel over it does not** (RFC-125
/// R-2): the covered layer beneath captures the wheel, without publishing.
fn transparent_backdrop<'a, Message>(on_press: Message) -> Element<'a, Message>
where
    Message: Clone + 'a,
{
    let surface = container(space())
        .width(Length::Fill)
        .height(Length::Fill)
        .id(identifiers::MENU_BACKDROP);
    // Escape closes the menu as a click outside does (RFC-119 R-4): the
    // keyboard cannot reach "outside", so without this a keyboard user is
    // trapped in the menu.
    OnEscape::new(mouse_area(surface).on_press(on_press.clone()), on_press).into()
}

/// A full-window dim click target, filled with `dim_color`. Used above
/// menus and below modals so that clicking outside a dialog / sheet
/// dismisses it and signals "this is modal" by dimming the background
/// content.
///
/// **A press on it, and Escape, publish `on_press`; a wheel over it does not**
/// (RFC-125 R-2). RFC-084 F-03 asked that the dim block the wheel, and it was
/// built by publishing the close message on every wheel event, so a stray scroll
/// closed a dialog, once per event, with whatever the reader had typed. It is now
/// the covered layer beneath that captures the wheel (`Inert`), without
/// publishing: the dim has no `on_scroll`.
fn dim_backdrop<'a, Message>(on_press: Message, fill: DimFill) -> Element<'a, Message>
where
    Message: Clone + 'a,
{
    use iced::{Background, widget::container::Style};

    let dim = container(space())
        .width(Length::Fill)
        .height(Length::Fill)
        .id(identifiers::MODAL_DIM)
        .style(move |theme| Style {
            background: Some(Background::Color(fill.resolve(theme))),
            ..Default::default()
        });
    // Escape closes the modal as a click on the dim does (RFC-119 R-4).
    OnEscape::new(mouse_area(dim).on_press(on_press.clone()), on_press).into()
}

/// Same visual as [`dim_backdrop`] but without the click sink — used when
/// the overlay's `Closes` has no press to answer (`EscapeOnly`, `FromInside`), or a covered sheet's dim.
///
/// **This dim has no pointer role of its own.** What keeps the pointer and the wheel from the
/// page beneath any dim, with a close message or without one, is the cover: the skeleton sits
/// inside an `Inert` that is on while a modal is open, and a covered layer gets no cursor and
/// swallows the wheel (RFC-125). Blocking therefore does not depend on whether a dismiss message
/// was provided (Law 8's unconditional "Pointer blocking — yes").
///
/// It used to be wrapped in `iced::widget::opaque` (RFC-084 F-02), on a measurement made before
/// the cover existed. Removed in the 0.62 audit: with the wrapper gone no test fails, so it was
/// a second mechanism no test could see working. The tests that hold the outcome are
/// `render_semantics.rs::modal_with_no_close_sink_also_blocks_wheel_scroll` and
/// `modal_with_no_close_sink_still_blocks_pointer_at_dim`, and `a_sheet_with_no_close_message_blocks_the_pointer_the_wheel_and_tab` in
/// `covered_pointer.rs`; with the page left uncovered they fail.
fn dim_without_capture<'a, Message>(fill: DimFill) -> Element<'a, Message>
where
    Message: 'a,
{
    use iced::{Background, widget::container::Style};

    container(space())
        .width(Length::Fill)
        .height(Length::Fill)
        .id(identifiers::MODAL_DIM)
        .style(move |theme| Style {
            background: Some(Background::Color(fill.resolve(theme))),
            ..Default::default()
        })
        .into()
}

#[cfg(test)]
mod tests;
