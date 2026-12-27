//! The semantic color [`Palette`].

use crate::{Color, TextContrast};

/// Semantic color roles for a theme, and the contrast level its text is held to.
///
/// Roles are named by *meaning*, not by a color scale. Status background roles
/// (`success`/`warning`/`danger`/`info`) each have a paired on-status
/// foreground (`*_text`) so status surfaces — starting with the danger
/// button — have a contrast-tested foreground rather than borrowing
/// `accent_text`.
///
/// `Palette` is `#[non_exhaustive]`: new roles (the documented future roles
/// such as `surface_sunken`, `overlay`, `selection`, `separator`) can be added
/// without a breaking change. Construct one through a [`crate::Tokens`] preset
/// rather than a struct literal; you may still mutate individual fields
/// (`tokens.palette.accent = ...`).
///
/// `text_muted` is the lowest-contrast text role, for non-essential text,
/// and — like every other text role — meets WCAG AA body-text contrast
/// (4.5:1) against all three surfaces, asserted in the contrast suite
/// (RFC-058).
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Palette {
    /// Window / app background.
    pub background: Color,
    /// Primary surface (cards, panels).
    pub surface: Color,
    /// Raised surface (elevated cards, popovers).
    pub surface_raised: Color,

    /// Primary body text.
    pub text_primary: Color,
    /// Secondary text. Meets WCAG AA body-text contrast (4.5:1) against all
    /// three surfaces.
    pub text_secondary: Color,
    /// Muted text for non-essential content. Meets WCAG AA body-text
    /// contrast (4.5:1) against all three surfaces (RFC-058), same as every
    /// other text role.
    pub text_muted: Color,

    /// Borders and separators.
    pub border: Color,
    /// Accent / primary action color.
    pub accent: Color,
    /// Foreground used on top of `accent`.
    pub accent_text: Color,

    /// Success background.
    pub success: Color,
    /// Foreground used on top of `success`.
    pub success_text: Color,
    /// Warning background.
    pub warning: Color,
    /// Foreground used on top of `warning`.
    pub warning_text: Color,
    /// Danger / destructive background.
    pub danger: Color,
    /// Foreground used on top of `danger`.
    pub danger_text: Color,
    /// Informational background.
    pub info: Color,
    /// Foreground used on top of `info`.
    pub info_text: Color,

    /// The focus ring's color: **drawn, and checked at 4.5:1** (from 0.75; until then the ring was drawn from a color field of
    /// `FocusTokens`, and this was only checked).
    ///
    /// Every snora control's ring and the text input's focused edge are this color where it holds 4.5:1 against what is behind
    /// them, and black or white where it does not; [`Palette::check`] holds it to that 4.5:1 on the three neutral surfaces, so the
    /// color the check approves is the color drawn.
    pub focus: Color,

    /// The contrast level snora holds **every hovered and pressed label** to (RFC-129): `Aa` is
    /// 4.5:1, `Aaa` is 7:1. It is not a color role. `light`, `dark`, `soft_light` and `soft_dark`
    /// set `Aa`; `light_aaa`, `dark_aaa` and both high-contrast presets set `Aaa`.
    ///
    /// **It is a level snora aims the states at, and the level [`Palette::check`] holds the resting colors to.** At rest the
    /// colors are the application's, and snora cannot hold them. Changing `accent` on `light_aaa` leaves `Aaa`: the hovered and
    /// pressed states still aim at 7:1 against the new accent, and the resting accent is what the application chose. What
    /// `check()` does is **tell it**: it measures every declared pair, at this level, and names each that falls short.
    ///
    /// The level lives here, and not on [`crate::Tokens`], because it describes these colors and
    /// must be copied with them: `tokens.palette = Tokens::light_aaa().palette` brings AAA colors
    /// and the AAA level together.
    ///
    /// Lowering it is an explicit act: `palette.text_contrast = TextContrast::Aa`. There is no
    /// `Default`: a palette starts from a preset and inherits that preset's level.
    pub text_contrast: TextContrast,
}

/// The threshold class a role's contrast pairs are measured against (RFC-063, public since RFC-144 R-3).
///
/// Explicit per role, not inferred from the name: `focus` and `border` are both non-text and share no naming convention with the
/// `*_text` roles, and "something was implicit" is the defect RFC-063 exists to close.
///
/// `Focus` and `NonText` are kept distinct for the same reason the contrast suite's own floors are: `focus` and `border` contrast
/// are allowed to diverge later without one silently following the other.
///
/// `#[non_exhaustive]`: a fourth class would be a new WCAG criterion, and an application's `match` on this must have a wildcard.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ThresholdClass {
    /// WCAG AA body text, 4.5:1 (or the palette's own [`TextContrast`] level: 7:1 at AAA).
    Text,
    /// A focus ring, **4.5:1** against what it sits on (from 0.75; 3:1 before). 4.5:1 is the floor snora draws the ring to
    /// (RFC-114: the ring is kept in its own color only where it reads at the text floor, and is black or white where it does
    /// not), so what the check approves is what is drawn. It is above WCAG 1.4.11's 3:1 for non-text contrast, as the ring has been
    /// since RFC-114.
    Focus,
    /// A non-text boundary other than focus, 3:1 (WCAG 1.4.11).
    NonText,
}

/// One `Palette` role's declared use: the surfaces it is meant to render on and the threshold class it is measured against
/// (RFC-063, public since RFC-144 R-3).
///
/// `class` is `None`, and `surfaces` empty, for a role that renders as a surface or fill itself and is never measured as a
/// foreground (`background`, `surface`, `surface_raised`): declared that way explicitly by [`Palette::usages`], not omitted.
///
/// **The labels and the surface lists are frozen once public.** A label names a *usage*, not a role (`accent` appears twice: as a
/// fill at [`ThresholdClass::NonText`], and as `"accent (as text)"` at [`ThresholdClass::Text`]), and a surface newly declared for
/// a role would be a behaviour change to every [`Palette::check`]. They change only with a major version.
///
/// `#[non_exhaustive]`: a field can be added without a breaking change. Read the fields; snora builds these.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq)]
pub struct RoleUsage {
    /// The usage's name: `"text_muted"`, `"accent (as text)"`, `"danger_text"`. Used in [`PaletteFailure`]'s messages.
    pub label: &'static str,
    /// The role's own color.
    pub fg: Color,
    /// `None` for a role with no measurable foreground usage.
    pub class: Option<ThresholdClass>,
    /// `(surface label, surface color)` pairs this role is *intended* to render on, not the cross-product of every surface it
    /// could technically sit on. `accent_text` declares only `accent`, because `accent_text` exists to sit on `accent`; asserting
    /// it against surfaces it never renders on would be noise in an accessibility gate, which is how gates get ignored.
    pub surfaces: Vec<(&'static str, Color)>,
}

impl Palette {
    /// Declares every role's intended rendering surfaces and threshold class (RFC-063; public since RFC-144 R-3): the declared
    /// pairs that [`Palette::check`] measures, and that snora's own contrast suite measures for every preset.
    ///
    /// **Exhaustive destructuring, deliberately.** `Palette` is `#[non_exhaustive]` for *other* crates; that attribute does not
    /// constrain the crate that defines it. Adding a field to `Palette` makes the `let Palette { .. } = *self;` below fail to
    /// compile (`E0027: pattern does not mention field ...`) until this function says where the new role renders and what it must
    /// be measured against: that is the whole enforcement mechanism. **Do not add `..` to the pattern below.** The compiler will
    /// suggest it on a missing-field error; that suggestion silently defeats the entire point of this function.
    ///
    /// ```
    /// use snora_design::Tokens;
    ///
    /// let palette = Tokens::light().palette;
    /// let muted = palette
    ///     .usages()
    ///     .into_iter()
    ///     .find(|u| u.label == "text_muted")
    ///     .expect("text_muted is declared");
    /// assert_eq!(muted.surfaces.len(), 3); // background, surface, surface_raised
    /// ```
    #[must_use]
    pub fn usages(&self) -> Vec<RoleUsage> {
        let Palette {
            background,
            surface,
            surface_raised,
            text_primary,
            text_secondary,
            text_muted,
            border,
            accent,
            accent_text,
            success,
            success_text,
            warning,
            warning_text,
            danger,
            danger_text,
            info,
            info_text,
            focus,
            // Not a role: the level every hovered and pressed label is held to (RFC-129 Q-4),
            // read by `snora-style`. Bound here so a new field still has to be placed.
            text_contrast: _,
        } = *self;

        let neutral_surfaces = || {
            vec![
                ("background", background),
                ("surface", surface),
                ("surface_raised", surface_raised),
            ]
        };

        vec![
            // Fill/surface roles: rendered as a surface itself, never
            // measured as a foreground on top of another surface.
            // Declared explicitly, empty, rather than silently omitted.
            RoleUsage {
                label: "background",
                fg: background,
                class: None,
                surfaces: vec![],
            },
            RoleUsage {
                label: "surface",
                fg: surface,
                class: None,
                surfaces: vec![],
            },
            RoleUsage {
                label: "surface_raised",
                fg: surface_raised,
                class: None,
                surfaces: vec![],
            },
            // RFC-063 review (R-1): `accent`/`danger` back two *filled,
            // borderless* interactive controls (`snora_style::button::
            // {primary, danger}` — `Border::default()`, width 0). With no
            // border, the fill itself is the button's identifying
            // boundary against whatever neutral surface it sits on —
            // the identical argument RFC-058 used for the dialog card's
            // border, applied to a fill instead of a stroke.
            RoleUsage {
                label: "accent",
                fg: accent,
                class: Some(ThresholdClass::NonText),
                surfaces: neutral_surfaces(),
            },
            // **A second entry for the same role, at the text floor**
            // (RFC-117 R-5). `accent` is not only a fill: it is also
            // drawn *as text* on the neutral surfaces, by
            // `snora_style::button::ghost`'s label
            // (`snora-style/src/button.rs:138`) and by RFC-117's link.
            // The entry above covers the filled, borderless primary
            // button, where the fill is the control's own boundary and
            // 3:1 is the right floor; it says nothing about the role
            // used as a foreground, which needs 4.5:1.
            //
            // One role, two usages, two floors — so two entries. The
            // alternative, raising the single entry to `Text`, would
            // assert 4.5:1 of the filled button's boundary, which WCAG
            // does not ask and which would be a different claim about a
            // different element.
            //
            // Measured when this was added: the lowest is 5.63:1
            // (Dark, `surface_raised`), so no preset moves. What the
            // entry buys is that a later palette edit cannot quietly
            // take the ghost button's label under the text floor.
            RoleUsage {
                label: "accent (as text)",
                fg: accent,
                class: Some(ThresholdClass::Text),
                surfaces: neutral_surfaces(),
            },
            RoleUsage {
                label: "danger",
                fg: danger,
                class: Some(ThresholdClass::NonText),
                surfaces: neutral_surfaces(),
            },
            // `success`/`warning`/`info` have no filled-button counterpart
            // in `button.rs`; their only usage
            // (`snora-widgets/src/design/notice.rs`) is a 4px left tone bar
            // and a 1px border on an *informational* panel that also carries
            // the same tone in its title/body text.
            //
            // **Declared anyway (architect's call, RFC-063 round 2).** The
            // question a declaration answers is "does this role render on
            // this surface", not "does WCAG compel a ratio there" — and it
            // demonstrably does render on all three. Leaving it undeclared
            // is precisely the silently-breakable state this RFC exists to
            // close: a later palette edit could drop the tone bar below 3:1
            // with nothing to catch it.
            //
            // The obligation is nonetheless **redundant-signal**, not
            // sole-identifier: unlike accent/danger's borderless filled
            // buttons, the tone is also carried in text, which is snora's own
            // non-color-status-encoding principle. So if a future edit ever
            // trips one of these, that is a prompt for a judgement call, not
            // an automatic defect — the opposite of the accent/danger case
            // above. Current worst case 4.63:1 (`success`/`surface`, light),
            // clearing NON_TEXT_MIN by 54%.
            RoleUsage {
                label: "success",
                fg: success,
                class: Some(ThresholdClass::NonText),
                surfaces: neutral_surfaces(),
            },
            RoleUsage {
                label: "warning",
                fg: warning,
                class: Some(ThresholdClass::NonText),
                surfaces: neutral_surfaces(),
            },
            RoleUsage {
                label: "info",
                fg: info,
                class: Some(ThresholdClass::NonText),
                surfaces: neutral_surfaces(),
            },
            // Body text — rendered directly on any of the three
            // neutral surfaces.
            RoleUsage {
                label: "text_primary",
                fg: text_primary,
                class: Some(ThresholdClass::Text),
                surfaces: neutral_surfaces(),
            },
            RoleUsage {
                label: "text_secondary",
                fg: text_secondary,
                class: Some(ThresholdClass::Text),
                surfaces: neutral_surfaces(),
            },
            RoleUsage {
                label: "text_muted",
                fg: text_muted,
                class: Some(ThresholdClass::Text),
                surfaces: neutral_surfaces(),
            },
            // Non-text boundaries — a border or focus ring can appear
            // around a control drawn on any of the three neutral
            // surfaces.
            RoleUsage {
                label: "border",
                fg: border,
                class: Some(ThresholdClass::NonText),
                surfaces: neutral_surfaces(),
            },
            RoleUsage {
                label: "focus",
                fg: focus,
                class: Some(ThresholdClass::Focus),
                surfaces: neutral_surfaces(),
            },
            // On-status text — each exists to sit on exactly its own
            // status background, not the neutral surfaces.
            RoleUsage {
                label: "accent_text",
                fg: accent_text,
                class: Some(ThresholdClass::Text),
                surfaces: vec![("accent", accent)],
            },
            RoleUsage {
                label: "success_text",
                fg: success_text,
                class: Some(ThresholdClass::Text),
                surfaces: vec![("success", success)],
            },
            RoleUsage {
                label: "warning_text",
                fg: warning_text,
                class: Some(ThresholdClass::Text),
                surfaces: vec![("warning", warning)],
            },
            RoleUsage {
                label: "danger_text",
                fg: danger_text,
                class: Some(ThresholdClass::Text),
                surfaces: vec![("danger", danger)],
            },
            RoleUsage {
                label: "info_text",
                fg: info_text,
                class: Some(ThresholdClass::Text),
                surfaces: vec![("info", info)],
            },
        ]
    }
}

// ---------------------------------------------------------------------
// check (RFC-144 R-3)
// ---------------------------------------------------------------------

/// The floor for a non-text boundary, WCAG 1.4.11. Named apart from the contrast suite's own constants (which a script pins by name
/// and count): this one is the runtime's, and the suite does not read it.
const NON_TEXT_FLOOR: f32 = 3.0;
/// The floor for a focus ring, 4.5:1 (RFC-153): **the floor the ring is drawn to** (`snora_interaction::readable_text` keeps the
/// preferred color only where it reads at the text floor), so the check approves what is drawn. Above WCAG 1.4.11's 3:1, and
/// separate from [`NON_TEXT_FLOOR`] for the reason the classes are.
const FOCUS_FLOOR: f32 = 4.5;

/// What is wrong with one declared pair, in a [`PaletteReport`] (RFC-144 R-3).
///
/// `#[non_exhaustive]`: a kind of problem can be added without a breaking change.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PaletteProblem {
    /// The pair's contrast is under its floor.
    BelowFloor,
    /// One of the two colors is translucent (`a` is not `1.0`): a contrast ratio cannot be read without knowing what lies under
    /// it, so none is. A role the application means to draw translucent is not measured by `check`.
    NotOpaque,
    /// One of the two colors has a channel that is not finite, or not within `0.0..=1.0`.
    OutOfRange,
}

/// One declared pair a palette fails, as [`Palette::check`] reports it (RFC-144 R-3).
///
/// Its [`Display`](std::fmt::Display) is a sentence an application can show as it is:
/// `text_muted on surface_raised: 3.90:1, needs 4.5:1`.
///
/// `#[non_exhaustive]`: a field can be added without a breaking change.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq)]
pub struct PaletteFailure {
    /// The usage that fails: a [`RoleUsage::label`].
    pub role: &'static str,
    /// The surface it was declared for and fails on: `"surface_raised"`, or the fill an on-status text sits on (`"accent"`).
    pub surface: &'static str,
    /// The pair's threshold class.
    pub class: ThresholdClass,
    /// The contrast measured. **Truncated to two decimals, never rounded**, so that a printed failing ratio is always under its
    /// floor (`4.496` is `4.49`, not `4.50` against a floor of `4.5`). `0.0` when no ratio could be read
    /// ([`PaletteProblem::NotOpaque`], [`PaletteProblem::OutOfRange`]).
    pub ratio: f32,
    /// The floor: `4.5` or `7.0` for text (the palette's own [`TextContrast`]), `4.5` for a focus ring, `3.0` for a non-text boundary.
    pub needs: f32,
    /// What is wrong.
    pub problem: PaletteProblem,
}

impl std::fmt::Display for PaletteFailure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.problem {
            PaletteProblem::BelowFloor => write!(
                f,
                "{} on {}: {:.2}:1, needs {}:1",
                self.role, self.surface, self.ratio, self.needs
            ),
            PaletteProblem::NotOpaque => write!(
                f,
                "{} on {}: not opaque, so no ratio can be read (needs {}:1)",
                self.role, self.surface, self.needs
            ),
            PaletteProblem::OutOfRange => write!(
                f,
                "{} on {}: a channel is not within 0.0 to 1.0 (needs {}:1)",
                self.role, self.surface, self.needs
            ),
        }
    }
}

/// What [`Palette::check`] found (RFC-144 R-3): every declared pair the palette fails, and how many it measured.
///
/// **A report never changes a color.** snora reports, and the application decides whether to warn, refuse or accept: a user's
/// explicit choice still wins.
///
/// `#[non_exhaustive]`: it can carry more without a breaking change.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq)]
pub struct PaletteReport {
    failures: Vec<PaletteFailure>,
    pairs_checked: usize,
}

impl PaletteReport {
    /// Every failing pair, in the order [`Palette::usages`] declares them.
    #[must_use]
    pub fn failures(&self) -> &[PaletteFailure] {
        &self.failures
    }

    /// `true` when no declared pair fails.
    #[must_use]
    pub fn is_ok(&self) -> bool {
        self.failures.is_empty()
    }

    /// How many declared pairs were measured, so that "no failures" can be told from "checked nothing".
    #[must_use]
    pub fn pairs_checked(&self) -> usize {
        self.pairs_checked
    }
}

/// One failure a line; `ok: 38 pairs` when there is none.
impl std::fmt::Display for PaletteReport {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.failures.is_empty() {
            return write!(f, "ok: {} pairs", self.pairs_checked);
        }
        for (i, failure) in self.failures.iter().enumerate() {
            if i > 0 {
                writeln!(f)?;
            }
            write!(f, "{failure}")?;
        }
        Ok(())
    }
}

/// A ratio cut to two decimals, never rounded up: `4.496` is `4.49`.
fn truncated(ratio: f32) -> f32 {
    (ratio * 100.0).floor() / 100.0
}

impl Palette {
    /// Measures every declared pair of this palette ([`Palette::usages`]) against its floor, and reports each that falls short
    /// (RFC-144 R-3).
    ///
    /// The floors are WCAG's, except one: text at **the palette's own [`TextContrast`]** (4.5:1 at `Aa`, 7:1 at `Aaa`), a non-text
    /// boundary at 3:1, and **a focus ring at 4.5:1** (from 0.75: the floor the ring is drawn to, above WCAG's 3:1). A pair that cannot be measured (a translucent or out-of-range color) is a failure too, not a skip.
    ///
    /// **It never changes a color.** A user's explicit choice still wins: the application decides what to do with the report
    /// (warn, refuse, or accept), and snora has no "adjust to pass".
    ///
    /// ```
    /// use snora_design::Tokens;
    ///
    /// // A preset passes its own check.
    /// assert!(Tokens::light().palette.check().is_ok());
    ///
    /// // A custom color that fails is named, with its ratio and what it needs.
    /// let mut palette = Tokens::light().palette;
    /// palette.text_muted = snora_design::Color::rgb(0.75, 0.75, 0.75);
    /// let report = palette.check();
    /// assert!(!report.is_ok());
    /// for failure in report.failures() {
    ///     println!("{failure}"); // text_muted on background: 1.83:1, needs 4.5:1
    /// }
    /// ```
    ///
    /// **What it does not cover**, so that a pass is not read as more: only the declared pairs, on the three neutral surfaces and
    /// the five on-status fills. Hovered and pressed states, the dim behind a dialog and the marks snora draws are held by snora's
    /// own suites at each *preset's* level, and a custom palette is not checked there. Nor is the upper bound `Soft` keeps on body
    /// text (13:1): a palette above it is a choice, and a choice wins.
    #[must_use]
    pub fn check(&self) -> PaletteReport {
        let mut failures = Vec::new();
        let mut pairs_checked = 0;
        for usage in self.usages() {
            let Some(class) = usage.class else { continue };
            let needs = match class {
                ThresholdClass::Text => self.text_contrast.ratio(),
                ThresholdClass::Focus => FOCUS_FLOOR,
                ThresholdClass::NonText => NON_TEXT_FLOOR,
            };
            for (surface, bg) in usage.surfaces {
                pairs_checked += 1;
                let problem = if !usage.fg.is_valid() || !bg.is_valid() {
                    Some((PaletteProblem::OutOfRange, 0.0))
                } else if !usage.fg.is_opaque() || !bg.is_opaque() {
                    Some((PaletteProblem::NotOpaque, 0.0))
                } else {
                    let ratio = crate::contrast::contrast_ratio(usage.fg, bg);
                    (ratio < needs).then_some((PaletteProblem::BelowFloor, truncated(ratio)))
                };
                if let Some((problem, ratio)) = problem {
                    failures.push(PaletteFailure {
                        role: usage.label,
                        surface,
                        class,
                        ratio,
                        needs,
                        problem,
                    });
                }
            }
        }
        PaletteReport {
            failures,
            pairs_checked,
        }
    }
}
