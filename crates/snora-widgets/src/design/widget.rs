//! Token-derived chrome geometry for Snora Design (RFC-040).
//!
//! RFC-038 made chrome *colors* follow the emitted theme, because the
//! prefab widgets already read `theme.extended_palette()`. Geometry does
//! not follow, and cannot — an `iced::Theme` carries no spacing or
//! radius. This module adds a styled variant of each chrome widget that
//! takes `&Tokens` and maps its numeric literals (padding, inter-element
//! gaps, corner radii) to the [`Spacing`]/[`Radius`] scales, leaving the
//! unstyled `snora::widget::*` set exactly as it renders today.
//!
//! # One implementation, two geometry sources
//!
//! Every widget's body is written exactly once, in its own (private) module
//! for the header, footer, side bar, tab bar and breadcrumb, as one builder
//! taking a small geometry struct. The unstyled `snora::widget::*` function passes that struct's
//! `::unstyled()` constructor (today's literals, unchanged); the styled
//! functions here pass a token-derived one instead. Drift between the two
//! is structurally impossible, not merely discouraged: there is nowhere
//! for a second copy of a widget body to live.
//!
//! # The mapping (Step 3 — deliberate, not reverse-engineered)
//!
//! `Spacing::comfortable()` is `{xs: 4, sm: 8, md: 12, lg: 16, xl: 24,
//! xxl: 32}`; `Radius::default_roles()` is `{sm: 4, md: 6, lg: 10, pill:
//! 999}`. Each geometry value below is mapped to the token whose own
//! documented semantic fits it, not to whichever token happens to equal
//! today's number — several *do* land on today's exact literal, because
//! the original hardcoded numbers already followed something close to
//! this scale; that is stated per-value below, not hidden.
//!
//! | Widget | Value | Today | Token | Exact? | Why |
//! |---|---|---|---|---|---|
//! | header | `pad_y` | 8 | `Spacing::sm` | yes | "compact internal gap" fits a shallow bar inset |
//! | header | `pad_x` | 16 | `Spacing::lg` | yes | "section spacing" fits outer chrome padding |
//! | header | `gap` | 12 | `Spacing::md` | yes | "ordinary component gap" between sibling controls |
//! | header | `radius` | 0 | `Radius::sm` | **no** | RFC-040's stated target — see "Chrome radius" below |
//! | footer | `pad_x` | 16 | `Spacing::lg` | yes | same role as header's `pad_x` |
//! | footer | `pad_y` | 6 | `Spacing::sm` | **no** | 6 has no clean token; `sm` chosen for cross-bar rhythm with header |
//! | footer | `radius` | 0 | `Radius::sm` | **no** | same as header |
//! | sidebar | `gap` | 16 | `Spacing::md` | **no** | reclassified: sibling icon buttons in one list read as "ordinary component gap", not "section spacing" — deliberately not reproducing 16 |
//! | sidebar | `vertical_padding` | 16 | `Spacing::lg` | yes | rail's padding above the first and below the last button. Horizontal padding is **not** token-mapped — see below |
//! | sidebar | `button_radius` | 6 | `Radius::md` | yes | `Radius::md` is documented "buttons, chips, notices" |
//! | sidebar | `label_size` (the names, and the tooltip's text) | host's default (RFC-104: no literal) | `Typography::label` (14) | — | same role as the tab's: a control's own text |
//! | sidebar | tooltip padding | `[4, 8]` | `[Spacing::xs, Spacing::sm]` | yes | the unstyled body is derived to the same shape (RFC-102 Q-2) |
//! | sidebar | tooltip gap from the rail | 4 | `Spacing::xs` | yes | as above |
//! | tab | `bar_gap` | 2 | `Spacing::xs` | **no** | no clean equivalent; `xs` is the smallest available |
//! | tab | `bar_pad_x` | 12 | `Spacing::md` | yes | ordinary component padding |
//! | tab | `content_gap` | 6 | `Spacing::sm` | **no** | shared "icon-label inline gap" rhythm with menu/crumb, below |
//! | tab | `tab_pad_x` | 12 | `Spacing::md` | yes | button horizontal padding |
//! | tab | `tab_pad_y` | 8 | `Spacing::sm` | yes | button vertical padding, smaller than horizontal |
//! | tab | `label_size` | host's default (RFC-104: no literal) | `Typography::label` (14) | — | `label` is the role for a control's own text; the unstyled path draws at the host's `default_text_size` |
//! | crumb | `gap` | 6 | `Spacing::sm` | **no** | shared inline-gap rhythm (see below) |
//! | crumb | `row_pad_x` | 12 | `Spacing::md` | yes | trail's horizontal padding |
//! | crumb | `row_pad_y` | 4 | `Spacing::xs` | yes | trail's shallow vertical padding |
//! | crumb | `btn_pad_x` | 4 | `Spacing::xs` | yes | per-crumb button horizontal padding |
//! | crumb | `btn_pad_y` | 2 | `Spacing::xs` | **no** | no token smaller than `xs`; used as the floor |
//! | crumb | `btn_radius` | 3 | `Radius::sm` | **no** | `sm` is the smallest radius available |
//! | crumb | `label_size` | host's default (RFC-104: no literal) | `Typography::label` (14) | — | same role as the tab's, and the separator follows the crumbs |
//! | menu | `label_size` | host's default (RFC-104: no literal) | `Typography::label` (14) | — | trigger and items are controls |
//! | header | `title_size` | host's default (RFC-104: no literal) | `Typography::title` (18) | — | `title` is documented "card / dialog / notice title"; the header's is the page's. *(Corrected at the 0.63 audit: this row said "Today 16, exact yes"; `title` is 18 and the unstyled header has no literal.)* |
//! | menu | `gap` | 6 | `Spacing::sm` | **no** | shared inline-gap rhythm (see below) |
//!
//! **The sidebar's horizontal padding is derived, not mapped (RFC-099).**
//! RFC-040 mapped the rail's padding to `Spacing::lg` on all four sides.
//! Horizontally that left 32px for a 48px button, and iced rendered the
//! button 32px wide in every preset — a real defect that
//! `side_bar_geometry_matches_mapping_all_presets` could not see, because it
//! asserted token wiring rather than fit. Horizontal padding is now
//! `(RAIL_WIDTH - BUTTON_SIZE) / 2` in `crate::sidebar`, the same in both
//! variants, and deliberately absent from this table: it is what is left
//! over once the button is centred, not a spacing choice. This is a stated
//! departure from RFC-040's all-token framing (RFC-099, Q-1 (a)).
//!
//! **Shared inline-gap rhythm.** Tab's icon-to-label gap, crumb's
//! item-to-separator gap, and menu's icon-to-label gap were all
//! independently hardcoded at `6` — the same value, for the same kind of
//! thing (a compact gap between two adjacent inline elements), in three
//! unrelated files. All three map to `Spacing::sm` (8): `sm` is
//! literally documented as "compact internal gap", the closest semantic
//! fit, and using it uniformly gives these three sites one shared rhythm
//! instead of an accidentally-identical-but-unrelated `6` — which is the
//! whole point of a token scale, per RFC-040's own framing.
//!
//! **Chrome radius.** `header` and `footer` hardcoded `radius: 0.0` —
//! square corners — which RFC-040 names directly as "a large part of why
//! stock snora chrome reads as flat and dated". Both map to `Radius::sm`
//! (4): the smallest available radius, a modest rounding appropriate for
//! a full-width chrome strip rather than the more pronounced rounding
//! `Radius::lg` (cards) or `Radius::md` (buttons) would give.
//!
//! **The tab bar left this rhythm in RFC-102.** It was the third member:
//! `bar_border_radius` mapped to `Radius::sm` as well. The bar has
//! `background: None`, so that radius was only ever visible through the
//! container border — and RFC-102 replaced that border with a bottom
//! rule element, because iced 0.14 borders are all-sided and the bar was
//! never meant to be outlined. A rule has no corners, so the field
//! configured nothing and was retired rather than left for its mapping
//! test to keep "verifying". The styled bar's appearance therefore
//! changes more than the unstyled one's: a rounded outline becomes a
//! bottom rule.
//!
//! **Unmapped literals** (no `Spacing`/`Radius` equivalent, left as
//! literal constants, identical in both the unstyled and styled paths):
//! sidebar's and crumb's button border *widths* (`0.0` — "no border" is
//! not expressible on either scale); the header's and footer's border
//! *width* (`1.0` — border widths aren't part of either scale); the tab
//! bar's bottom rule and active-tab underline *heights* (`1.0` and `2.0`
//! — the same, and both structural to RFC-102's two edge elements); the
//! tab bar's vertical padding (`0.0` — structural: tabs supply their own
//! vertical padding, this is an absence of a value, not a design
//! literal).
//!
//! # Density (RFC-040 Q-1)
//!
//! Every function below reads geometry from `tokens.spacing`/
//! `tokens.radius` directly — **not** by branching on `tokens.density`.
//! This is deliberate, not an oversight: `snora_design::Density::Compact`
//! is documented as "reserved; not resolved" — `Spacing` has only a
//! `comfortable()` constructor, no compact scale exists to select. Adding
//! one would be inventing token values RFC-040 does not authorize (its
//! own scope: no new token roles or scales). Reading `tokens.spacing`/
//! `tokens.radius` directly means this module is already
//! density-*correct* in the sense the owner asked for: whatever a future
//! compact scale resolves to (or a hand-mutated custom `Tokens` supplies
//! today) flows through unchanged, with no widget-level branch to keep in
//! sync. `widget/tests.rs` verifies this plumbing with a hand-mutated
//! `Tokens` pair, since no built-in preset currently offers two distinct
//! `Spacing` values to compare.
//!
//! [`Spacing`]: snora_design::Spacing
//! [`Radius`]: snora_design::Radius

use iced::{Element, Padding};
use snora_core::{
    BreadcrumbAction, Crumb, LayoutDirection, Menu, MenuAction, MenuItem, SideBar, TabAction,
    TabBar,
};
use snora_design::{Palette, Tokens};
use std::fmt::Debug;
use std::rc::Rc;

use crate::crumb::{CrumbGeometry, SEPARATOR_SHARE, build_breadcrumb};
use crate::footer::{FooterGeometry, build_footer};
use crate::header::{HeaderGeometry, build_header};
use crate::menu::{MenuGeometry, build_context_menu};
use crate::sidebar::{SideBarGeometry, SideBarLabels, TooltipBody, build_side_bar};
use crate::style::ControlGeometry;
use crate::tab::{TabGeometry, TabStyle, build_tab_bar};

/// Token-derived styled variant of [`crate::app_header`] (RFC-040).
/// Colors already follow the theme (RFC-038); this maps geometry —
/// padding, gap, and corner radius — to `tokens.spacing`/`tokens.radius`.
/// See the module documentation for the full mapping table.
#[allow(clippy::too_many_arguments)]
pub fn app_header<'a, Message, MenuId, MenuItemId, F>(
    tokens: &Tokens,
    title: &'a str,
    menus: Vec<Menu<MenuId, MenuItemId>>,
    on_menu_action: &'a F,
    active_menu_id: Option<&MenuId>,
    end_controls: Option<Element<'a, Message>>,
    direction: LayoutDirection,
) -> Element<'a, Message>
where
    Message: Clone + 'a,
    MenuId: Clone + Debug + PartialEq + 'a,
    MenuItemId: Clone + Debug + 'a,
    F: Fn(MenuAction<MenuId, MenuItemId>) -> Message + 'a,
{
    build_header(
        title,
        menus,
        on_menu_action,
        active_menu_id,
        end_controls,
        direction,
        header_geometry(tokens),
    )
}

fn header_geometry(tokens: &Tokens) -> HeaderGeometry {
    HeaderGeometry {
        gap: crate::sound::length(tokens.spacing.md),
        line_gap: crate::sound::length(tokens.spacing.xs),
        pad_x: crate::sound::length(tokens.spacing.lg),
        pad_y: crate::sound::length(tokens.spacing.sm),
        radius: crate::sound::length(tokens.radius.sm),
        title_size: Some(snora_style::text::title_size(tokens).0),
        menu_gap: crate::sound::length(tokens.spacing.sm),
        menu_label_size: Some(snora_style::text::label_size(tokens).0),
        control: ControlGeometry::from_tokens(tokens),
        menu_row: crate::row_look::RowLook::of_tokens(tokens),
    }
}

/// Token-derived styled variant of [`crate::context_menu`]: the card and its rows are drawn as a header's dropdown is, from the same
/// tokens, and the rows stand at the start edge of `direction`.
pub fn context_menu<'a, Message, Id, ItemId, F>(
    tokens: &Tokens,
    content: impl Into<Element<'a, Message>>,
    id: Id,
    menu: Option<Vec<MenuItem<Id, ItemId>>>,
    on_action: &'a F,
    direction: LayoutDirection,
) -> Element<'a, Message>
where
    Message: Clone + 'a,
    Id: Clone + Debug + PartialEq + 'static,
    ItemId: Clone + Debug + 'a,
    F: Fn(MenuAction<Id, ItemId>) -> Message + 'a,
{
    build_context_menu(
        content.into(),
        id,
        menu,
        on_action,
        menu_geometry(tokens, direction),
    )
}

fn menu_geometry(tokens: &Tokens, direction: LayoutDirection) -> MenuGeometry {
    let header = header_geometry(tokens);
    MenuGeometry {
        gap: header.menu_gap,
        label_size: header.menu_label_size,
        control: header.control,
        anchored: None,
        direction,
        row: header.menu_row,
    }
}

/// Token-derived styled variant of [`crate::app_footer`] (RFC-040), with the content at the start
/// edge of `direction` (RFC-133).
pub fn app_footer<'a, Message>(
    tokens: &Tokens,
    content: Element<'a, Message>,
    direction: LayoutDirection,
) -> Element<'a, Message>
where
    Message: Clone + 'a,
{
    build_footer(content, footer_geometry(tokens), direction)
}

fn footer_geometry(tokens: &Tokens) -> FooterGeometry {
    FooterGeometry {
        pad_x: crate::sound::length(tokens.spacing.lg),
        pad_y: crate::sound::length(tokens.spacing.sm),
        radius: crate::sound::length(tokens.radius.sm),
    }
}

/// Token-derived styled variant of [`crate::app_side_bar`] (RFC-040).
pub fn app_side_bar<'a, Message, ViewId>(
    tokens: &Tokens,
    side_bar: SideBar<Message, ViewId>,
    direction: LayoutDirection,
) -> Element<'a, Message>
where
    Message: Clone + 'a,
    ViewId: Clone + PartialEq + 'a,
{
    app_side_bar_with(tokens, side_bar, direction, SideBarLabels::Beneath)
}

/// Token-derived styled variant of [`crate::app_side_bar_with`]
/// (RFC-114): the same three forms, with the names at
/// `Typography::label` and the rail's geometry from `tokens`.
pub fn app_side_bar_with<'a, Message, ViewId>(
    tokens: &Tokens,
    side_bar: SideBar<Message, ViewId>,
    direction: LayoutDirection,
    labels: SideBarLabels,
) -> Element<'a, Message>
where
    Message: Clone + 'a,
    ViewId: Clone + PartialEq + 'a,
{
    build_side_bar(
        side_bar,
        direction,
        side_bar_geometry(tokens),
        side_bar_tooltip_body(tokens),
        labels,
    )
}

/// The styled variant's tooltip body (RFC-102 Q-2 (a)).
///
/// `card_raised` is the popover style, and these four values —
/// `card_raised(tokens)`, padding `[xs, sm]`, label-size text, gap `xs` —
/// are the same four RFC-100's `design::chip::with_close_tooltip` gives
/// the notice and chip tooltips, so a design application's tooltips all
/// look alike. **The two sites are deliberately kept in step**: that
/// helper is `pub(super)` within `design::chip` and cannot be called from
/// here, so the values are reproduced. If either set changes, change
/// both.
fn side_bar_tooltip_body(tokens: &Tokens) -> TooltipBody {
    let for_style = tokens.clone();
    TooltipBody::new(
        std::rc::Rc::new(move |_theme| snora_style::container::card_raised(&for_style)),
        Padding::from([
            crate::sound::length(tokens.spacing.xs),
            crate::sound::length(tokens.spacing.sm),
        ]),
        crate::sound::length(tokens.spacing.xs),
        Some(snora_style::text::label_size(tokens).0),
    )
}

fn side_bar_geometry(tokens: &Tokens) -> SideBarGeometry {
    SideBarGeometry {
        gap: crate::sound::length(tokens.spacing.md),
        vertical_padding: crate::sound::length(tokens.spacing.lg),
        button_radius: crate::sound::length(tokens.radius.md),
        label_size: Some(snora_style::text::label_size(tokens).0),
        control: ControlGeometry::from_tokens(tokens),
    }
}

/// Token-derived styled variant of [`crate::app_tab_bar`] (RFC-040).
pub fn app_tab_bar<'a, Message, TabId, F>(
    tokens: &Tokens,
    bar: TabBar<TabId>,
    on_action: &'a F,
    direction: LayoutDirection,
) -> Element<'a, Message>
where
    Message: Clone + 'a,
    TabId: Clone + Debug + PartialEq + 'a,
    F: Fn(TabAction<TabId>) -> Message + 'a,
{
    // The design path styles its tabs from the tokens, so an inactive tab's label holds the
    // palette's text level (RFC-131): `snora_style::tab`.
    let geometry = tab_geometry(tokens);
    let tokens = tokens.clone();
    let style: TabStyle = Rc::new(move |_theme, status, is_active| {
        if is_active {
            snora_style::tab::active(&tokens, status)
        } else {
            snora_style::tab::inactive(&tokens, status)
        }
    });
    build_tab_bar(bar, on_action, direction, geometry, style)
}

fn tab_geometry(tokens: &Tokens) -> TabGeometry {
    TabGeometry {
        bar_gap: crate::sound::length(tokens.spacing.xs),
        bar_pad_x: crate::sound::length(tokens.spacing.md),
        content_gap: crate::sound::length(tokens.spacing.sm),
        tab_pad_x: crate::sound::length(tokens.spacing.md),
        tab_pad_y: crate::sound::length(tokens.spacing.sm),
        label_size: Some(snora_style::text::label_size(tokens).0),
        control: ControlGeometry::from_tokens(tokens),
    }
}

/// Token-derived styled variant of [`crate::app_breadcrumb`] (RFC-040).
pub fn app_breadcrumb<'a, Message, CrumbId, F>(
    tokens: &Tokens,
    crumbs: Vec<Crumb<CrumbId>>,
    on_action: &'a F,
    direction: LayoutDirection,
) -> Element<'a, Message>
where
    Message: Clone + 'a,
    CrumbId: Clone + Debug + 'a,
    F: Fn(BreadcrumbAction<CrumbId>) -> Message + 'a,
{
    build_breadcrumb(crumbs, on_action, direction, breadcrumb_geometry(tokens))
}

fn breadcrumb_geometry(tokens: &Tokens) -> CrumbGeometry {
    CrumbGeometry {
        gap: crate::sound::length(tokens.spacing.sm),
        row_pad_x: crate::sound::length(tokens.spacing.md),
        row_pad_y: crate::sound::length(tokens.spacing.xs),
        btn_pad_x: crate::sound::length(tokens.spacing.xs),
        btn_pad_y: crate::sound::length(tokens.spacing.xs),
        btn_radius: crate::sound::length(tokens.radius.sm),
        label_size: Some(snora_style::text::label_size(tokens).0),
        control: ControlGeometry::from_tokens(tokens),
        separator_share: separator_share(&tokens.palette),
    }
}

/// **The share of the text color the breadcrumb's separator takes** (RFC-144 step 1): the smallest, from 0.5 up in steps of 0.01,
/// that holds 3:1 against each of the three neutral surfaces. A deterministic function of the palette, not a token.
///
/// The separator has always been half text, half page, and in every preset but `soft_light` that holds 3:1 (the lowest is `light`,
/// at 3.12:1), so **0.5 is what is returned and no pixel moves**. `soft_light`'s text is soft enough that half of it is 2.52:1 on
/// `surface`; it takes the share it needs. A palette that cannot reach 3:1 at any share (the text itself is under 3:1) gets 1.0,
/// the text color, the highest any share can have: the search is total.
pub(crate) fn separator_share(palette: &Palette) -> f32 {
    use snora_design::contrast::contrast_ratio;
    let surfaces = [palette.background, palette.surface, palette.surface_raised];
    let (text, page) = (palette.text_primary, palette.background);
    (50..=100)
        .map(|k| k as f32 / 100.0)
        .find(|&share| {
            let mix = snora_design::Color::rgb(
                text.r * share + page.r * (1.0 - share),
                text.g * share + page.g * (1.0 - share),
                text.b * share + page.b * (1.0 - share),
            );
            surfaces.iter().all(|&s| contrast_ratio(mix, s) >= 3.0)
        })
        .unwrap_or(1.0)
        .max(SEPARATOR_SHARE)
}

#[cfg(test)]
mod tests;
