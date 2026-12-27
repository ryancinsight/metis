//! Configurable color palette and layout density for native controls.
use super::collection::invalid;
use crate::Color;
use std::io;

mod tokens;

const MAX_METRIC_UNITS: i32 = 64;

/// Colors, borders, and button weight used to paint native [`Controls`](super::Controls).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ControlPalette {
    /// Window and gutter background fill.
    pub paper: Color,
    /// Primary text color for labels and headings.
    pub ink: Color,
    /// Secondary text color for captions, disabled labels, and inactive indicators.
    pub dim: Color,
    /// Primary accent color for focus rings, active tabs, sliders, and checked indicators.
    pub accent: Color,
    /// Hairline border color for outlined controls, dropdown dividers, and slider rails.
    pub edge: Color,
    /// Resting background fill for non-button controls.
    pub surface: Color,
    /// Hovered background fill for non-button controls.
    pub surface_hovered: Color,
    /// Pressed background fill for non-button controls.
    pub surface_pressed: Color,
    /// Disabled background fill for non-button controls.
    pub surface_disabled: Color,
    /// Resting background fill for primary buttons.
    pub button: Color,
    /// Hovered background fill for primary buttons.
    pub button_hovered: Color,
    /// Pressed background fill for primary buttons.
    pub button_pressed: Color,
    /// Disabled background fill for primary buttons.
    pub button_disabled: Color,
    /// Label text color for enabled primary buttons.
    pub button_ink: Color,
    /// Label text color for disabled primary buttons.
    pub button_ink_disabled: Color,
    /// Focus ring color for primary buttons.
    pub button_focus: Color,
    /// Resting background fill for section buttons created with [`Control::section`](super::Control::section).
    pub section: Color,
    /// Hovered background fill for section buttons.
    pub section_hovered: Color,
    /// Pressed background fill for section buttons.
    pub section_pressed: Color,
    /// Disabled background fill for section buttons.
    pub section_disabled: Color,
    /// Highlight fill for the hovered or keyboard-previewed dropdown option.
    pub choice_preview: Color,
    /// Highlight fill for selected text inside a text input field.
    pub field_selection: Color,
    /// Whether unfocused primary buttons draw an [`edge`](Self::edge) outline.
    pub outline_buttons: bool,
    /// Whether unfocused disabled controls draw an [`edge`](Self::edge) outline.
    pub outline_disabled: bool,
    /// Whether primary button labels use bold weight.
    pub button_bold: bool,
}

impl ControlPalette {
    /// Default light control palette.
    #[must_use]
    pub const fn light() -> Self {
        tokens::LIGHT
    }

    /// Dark control palette tuned for high-contrast desktop sidebars and inspectors.
    #[must_use]
    pub const fn dark() -> Self {
        tokens::DARK
    }
}

impl Default for ControlPalette {
    fn default() -> Self {
        Self::light()
    }
}

/// Grid unit, spacing, scroll inset, and corner geometry for native [`Controls`](super::Controls).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ControlMetrics {
    /// Base grid unit in pixels at 96 DPI (scaled on DPI changes). Must be in `1..=64`.
    pub base_unit: i32,
    /// Horizontal outer margin in grid units, clamped to one-tenth of viewport width. Must be in `0..=64`.
    pub margin_units: i32,
    /// Vertical starting offset of the first control row in grid units. Must be in `0..=64`.
    pub content_top_units: i32,
    /// Vertical trailing space appended below the last control row in grid units. Must be in `0..=64`.
    pub content_bottom_units: i32,
    /// Top inset preserved above a focused control when scrolling it into view, in grid units. Must be in `0..=64`.
    pub scroll_top_inset_units: i32,
    /// Bottom inset preserved below scrolled content and focused controls, in grid units. Must be in `0..=64`.
    pub scroll_bottom_inset_units: i32,
    /// Whether content shorter than the viewport is vertically centered rather than top-aligned.
    pub center_vertically: bool,
    /// Height of button and section controls in grid units. Must be in `1..=64`.
    pub button_height_units: i32,
    /// Numerator of the corner radius ratio relative to the scaled grid unit. Must be in `0..=64`.
    pub corner_radius_numerator: i32,
    /// Denominator of the corner radius ratio relative to the scaled grid unit. Must be in `1..=64`.
    pub corner_radius_denominator: i32,
}

impl ControlMetrics {
    /// Default spacing and sizing (`base_unit = 8`, vertically centered).
    #[must_use]
    pub const fn standard() -> Self {
        Self {
            base_unit: tokens::GAP,
            margin_units: 3,
            content_top_units: 9,
            content_bottom_units: 2,
            scroll_top_inset_units: 0,
            scroll_bottom_inset_units: 0,
            center_vertically: true,
            button_height_units: 7,
            corner_radius_numerator: 3,
            corner_radius_denominator: 2,
        }
    }

    /// Compact spacing and sizing (`base_unit = 6`, top-aligned with scroll insets).
    #[must_use]
    pub const fn compact() -> Self {
        Self {
            base_unit: tokens::COMPACT_GAP,
            margin_units: 2,
            content_top_units: 10,
            content_bottom_units: 6,
            scroll_top_inset_units: 10,
            scroll_bottom_inset_units: 4,
            center_vertically: false,
            button_height_units: 5,
            corner_radius_numerator: 2,
            corner_radius_denominator: 3,
        }
    }

    pub(super) fn validate(&self) -> io::Result<()> {
        let valid_pos = |v: i32| (1..=MAX_METRIC_UNITS).contains(&v);
        let valid_nonneg = |v: i32| (0..=MAX_METRIC_UNITS).contains(&v);
        if !valid_pos(self.base_unit) {
            return Err(invalid("theme base_unit must be in 1..=64"));
        }
        if !valid_nonneg(self.margin_units)
            || !valid_nonneg(self.content_top_units)
            || !valid_nonneg(self.content_bottom_units)
            || !valid_nonneg(self.scroll_top_inset_units)
            || !valid_nonneg(self.scroll_bottom_inset_units)
        {
            return Err(invalid("theme spacing units must be in 0..=64"));
        }
        if !valid_pos(self.button_height_units) {
            return Err(invalid("theme button_height_units must be in 1..=64"));
        }
        if !valid_nonneg(self.corner_radius_numerator) || !valid_pos(self.corner_radius_denominator)
        {
            return Err(invalid("theme corner radius ratio is out of bounds"));
        }
        Ok(())
    }

    pub(super) fn corner_radius(&self, unit: i32) -> i32 {
        i32::try_from(
            i64::from(unit) * i64::from(self.corner_radius_numerator)
                / i64::from(self.corner_radius_denominator),
        )
        .unwrap_or(i32::MAX)
    }
}

impl Default for ControlMetrics {
    fn default() -> Self {
        Self::standard()
    }
}

/// Complete visual palette and layout density configuration for native [`Controls`](super::Controls)
/// and [`Panel`](super::Panel).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ControlTheme {
    /// Color palette, border policy, and button weight.
    pub palette: ControlPalette,
    /// Unit scale, margins, scroll insets, alignment, and corner geometry.
    pub metrics: ControlMetrics,
}

impl ControlTheme {
    /// Default light palette with standard spacing (`base_unit = 8`).
    #[must_use]
    pub const fn light() -> Self {
        Self {
            palette: ControlPalette::light(),
            metrics: ControlMetrics::standard(),
        }
    }

    /// Black surfaces, white labels and yellow primary focus with standard spacing.
    #[must_use]
    pub const fn high_contrast() -> Self {
        Self {
            palette: tokens::HIGH_CONTRAST,
            metrics: ControlMetrics::standard(),
        }
    }

    /// Dark palette with compact spacing (`base_unit = 6`, top-aligned scrolling).
    #[must_use]
    pub const fn dark_compact() -> Self {
        Self {
            palette: ControlPalette::dark(),
            metrics: ControlMetrics::compact(),
        }
    }

    pub(super) fn validate(&self) -> io::Result<()> {
        self.metrics.validate()
    }
}
