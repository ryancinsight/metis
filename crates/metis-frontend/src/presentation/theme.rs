//! Theme palette projection for the authored software-rendered surface.

use super::found;
use crate::app::FrontendApp;
use crate::commands::ApplicationTheme;
use metis_core::Result;
use metis_ipc::IpcTransport;
use metis_platform::rasterizer::GradientStop;
use metis_ui_lang::{Color, ComputedStyle, LinearGradient, palette};
use std::sync::Arc;

impl<T: IpcTransport> FrontendApp<T> {
    /// Styles the document with the current theme's palette, reporting whether
    /// the palette moved.
    ///
    /// The palette styles are written only here and the document is never
    /// replaced, so once applied they stay until the theme changes. A caller
    /// needs the report because a palette change recolors every command, so it
    /// must paint the new palette rather than interpolate towards it.
    pub(super) fn apply_theme(&mut self) -> Result<bool> {
        if self.applied_theme == Some(self.effective_theme()) {
            return Ok(false);
        }
        let palette = ThemePalette::for_theme(self.effective_theme());
        self.set_background("main-screen", palette.page)?;
        self.set_gradient("header", &palette.header)?;
        self.set_background("application-navigation", palette.panel)?;
        self.set_background("command-menu", palette.surface)?;
        self.set_background("theme-list", palette.surface)?;
        self.set_border("theme-list", palette.border)?;
        self.set_background("patient-card", palette.surface)?;
        self.set_background("results-card", palette.surface)?;
        for id in ["patient-card", "results-card", "command-menu"] {
            self.set_border(id, palette.border)?;
        }
        for id in [
            "label-patient",
            "label-weight",
            "label-conc",
            "label-dose",
            "command-status",
        ] {
            self.set_text_color(id, palette.muted)?;
        }
        for id in ["patient-heading", "results-heading"] {
            self.set_text_color(id, palette.text)?;
        }
        for id in ["output-status", "output-signature"] {
            self.set_text_color(id, palette.muted)?;
        }
        self.set_text_color("output-rate", palette.accent)?;
        self.set_text_color("header", Color::WHITE)?;
        self.set_text_color("patient-card", palette.text)?;
        self.set_text_color("results-card", palette.text)?;
        for id in [
            "command-menu-toggle",
            "command-focus-patient",
            "command-theme-dark",
            "command-theme-system",
            "command-copy-result",
            "btn-calc",
        ]
        .into_iter()
        .chain(crate::NumberField::STEPS.map(|(id, _, _)| id))
        {
            self.set_gradient(id, &palette.control)?;
            self.set_text_color(id, palette.control_text)?;
            self.set_text_color(&format!("caption-{id}"), palette.control_text)?;
        }
        self.set_gradient("theme-mode", &palette.control)?;
        self.set_text_color("theme-caption", palette.control_text)?;
        for mode in ApplicationTheme::ALL {
            self.set_gradient(mode.option(), &palette.control)?;
            self.set_text_color(&format!("caption-{}", mode.value()), palette.control_text)?;
        }
        self.applied_theme = Some(self.effective_theme());
        Ok(true)
    }

    fn set_background(&mut self, id: &str, color: Color) -> Result<()> {
        self.restyle(id, "styled", |style| style.background_color = Some(color))
    }

    /// Replaces the element's background with `gradient`, as the
    /// `background` shorthand does.
    fn set_gradient(&mut self, id: &str, gradient: &LinearGradient) -> Result<()> {
        self.restyle(id, "styled", |style| {
            style.background_color = None;
            style.background_gradient = Some(Arc::new(gradient.clone()));
        })
    }

    fn set_border(&mut self, id: &str, color: Color) -> Result<()> {
        self.restyle(id, "bordered", |style| style.border_color = color)
    }

    fn set_text_color(&mut self, id: &str, color: Color) -> Result<()> {
        self.restyle(id, "colored", |style| style.text_color = color)
    }

    fn restyle(
        &mut self,
        id: &str,
        role: &str,
        update: impl FnOnce(&mut ComputedStyle),
    ) -> Result<()> {
        found(self.doc.restyle(id, update), || {
            format!("Authored form is missing {role} element {id}")
        })
    }
}

/// A two-stop gradient between `from` and `to` at `degrees`.
fn ramp(degrees: f64, from: Color, to: Color) -> LinearGradient {
    let stops = [from, to].map(|color| GradientStop {
        color,
        position: None,
    });
    LinearGradient::new(degrees, &stops)
        .expect("invariant: two stops at a finite angle form a gradient")
}

/// Theme colors. Every text color meets WCAG 2.2 criterion 1.4.3 on the
/// fill it is painted over, as the theme contrast tests assert.
pub(super) struct ThemePalette {
    page: Color,
    surface: Color,
    header: LinearGradient,
    text: Color,
    muted: Color,
    border: Color,
    /// Fill of the command bar, which carries muted status text.
    panel: Color,
    /// Rate readout color.
    accent: Color,
    control_text: Color,
    /// Command control fill keeps labels at a 4.5:1
    /// contrast or better (WCAG 2.2 criterion 1.4.3).
    control: LinearGradient,
}

impl ThemePalette {
    /// Keyboard focus ring color; at least 3:1 against every fill it can
    /// border (WCAG 2.2 criterion 1.4.11).
    ///
    /// A color alone, so painting a ring does not build the gradients of the
    /// whole palette.
    pub(super) const fn focus_color(theme: ApplicationTheme) -> Color {
        match theme {
            ApplicationTheme::System | ApplicationTheme::Light => Color::rgb(43, 108, 176),
            ApplicationTheme::HighContrast => Color::rgb(0, 255, 255),
            ApplicationTheme::Dark => Color::rgb(56, 189, 248),
        }
    }

    pub(super) fn for_theme(theme: ApplicationTheme) -> Self {
        match theme {
            ApplicationTheme::System | ApplicationTheme::Light => ThemePalette {
                page: Color::rgb(240, 244, 248),
                surface: Color::WHITE,
                header: ramp(135.0, palette::DARK_BLUE, Color::rgb(44, 82, 130)),
                text: Color::rgb(45, 55, 72),
                muted: Color::rgb(74, 85, 104),
                border: Color::rgb(226, 232, 240),
                panel: Color::rgb(226, 232, 240),
                accent: Color::rgb(43, 108, 176),
                control_text: Color::WHITE,
                control: ramp(180.0, Color::rgb(44, 120, 196), Color::rgb(38, 98, 168)),
            },
            ApplicationTheme::HighContrast => {
                let yellow = Color::rgb(255, 255, 0);
                ThemePalette {
                    page: Color::BLACK,
                    surface: Color::BLACK,
                    header: ramp(135.0, Color::BLACK, Color::BLACK),
                    text: Color::WHITE,
                    muted: Color::WHITE,
                    border: Color::WHITE,
                    panel: Color::BLACK,
                    accent: yellow,
                    control_text: Color::BLACK,
                    control: ramp(180.0, yellow, yellow),
                }
            }
            ApplicationTheme::Dark => ThemePalette {
                page: Color::rgb(15, 23, 42),
                surface: Color::rgb(30, 41, 59),
                header: ramp(135.0, Color::rgb(51, 65, 85), Color::rgb(38, 50, 70)),
                text: Color::rgb(226, 232, 240),
                muted: Color::rgb(186, 230, 253),
                border: Color::rgb(100, 116, 139),
                panel: Color::rgb(39, 52, 72),
                accent: Color::rgb(56, 189, 248),
                control_text: Color::WHITE,
                control: ramp(180.0, Color::rgb(14, 116, 144), Color::rgb(21, 94, 117)),
            },
        }
    }
}

#[cfg(test)]
#[path = "theme_tests.rs"]
mod tests;
