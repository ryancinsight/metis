//! Theme palette projection for the authored software-rendered surface.

use super::found;
use crate::app::FrontendApp;
use crate::commands::{ApplicationCommand, ApplicationTheme};
use metis_core::Result;
use metis_ipc::IpcTransport;
use metis_platform::rasterizer::GradientStop;
use metis_ui_lang::{Color, ComputedStyle, LinearGradient};
use std::sync::Arc;

mod tokens;
pub(super) use tokens::{RING_GAP, RING_WIDTH};

impl<T: IpcTransport> FrontendApp<T> {
    /// Styles the document with the current theme's palette, reporting whether
    /// the palette moved.
    ///
    /// The palette styles are written only here and the document is never
    /// replaced, so once applied they stay until the theme changes. A caller
    /// needs the report because a palette change recolors every command, so it
    /// must paint the new palette rather than interpolate towards it.
    pub(super) fn apply_theme(&mut self) -> Result<bool> {
        // Copy requires a live session. Losing it changes only this control,
        // and must not settle the separate session-badge transition.
        let disabled = !self.command_enabled(ApplicationCommand::CopyResult);
        let key = (self.theme, disabled);
        if self.applied_theme == Some(key) {
            return Ok(false);
        }
        let palette = FormTokens::for_theme(self.theme);
        let changed = self
            .applied_theme
            .is_none_or(|(theme, _)| theme != self.theme);
        let control = palette.control();
        if changed {
            self.style_form(palette, &control)?;
        }
        let copy = ApplicationCommand::CopyResult.id();
        let state = if disabled { "true" } else { "false" };
        found(self.doc.set_attribute(copy, "aria-disabled", state), || {
            "Authored form is missing the copy command".to_owned()
        })?;
        let ink = if disabled {
            self.restyle(copy, "disabled", |style| {
                style.background_gradient = None;
                style.background_color = Some(palette.disabled);
            })?;
            palette.disabled_text
        } else {
            self.set_gradient(copy, &control)?;
            palette.action_text
        };
        self.set_text_color(copy, ink)?;
        self.set_text_color("copy-label", ink)?;
        self.applied_theme = Some(key);
        Ok(changed)
    }

    fn style_form(&mut self, palette: &FormTokens, control: &LinearGradient) -> Result<()> {
        self.set_background("main-screen", palette.page)?;
        for id in ["application-navigation", "application-toolbar"] {
            self.restyle(id, "spaced", |style| style.gap = tokens::GAP)?;
        }
        self.set_gradient("header", &palette.header())?;
        self.set_background("application-navigation", palette.panel)?;
        self.set_background("command-menu", palette.surface)?;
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
        self.set_text_color("output-rate", palette.readout)?;
        self.set_text_color("header", Color::WHITE)?;
        self.set_text_color("patient-card", palette.text)?;
        self.set_text_color("results-card", palette.text)?;
        for (id, label) in [
            ("command-menu-toggle", "commands-label"),
            ("command-focus-patient", "focus-label"),
            ("command-theme-dark", "dark-label"),
            ("command-theme-system", "system-label"),
            ("btn-calc", "calculate-label"),
        ] {
            self.set_gradient(id, control)?;
            self.set_text_color(id, palette.action_text)?;
            self.set_text_color(label, palette.action_text)?;
        }
        Ok(())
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

/// Flat, package-local values. Looking up the ring never builds gradients.
pub(super) struct FormTokens {
    page: Color,
    surface: Color,
    text: Color,
    muted: Color,
    border: Color,
    panel: Color,
    pub(super) focus: Color,
    readout: Color,
    action_text: Color,
    disabled: Color,
    disabled_text: Color,
    header_start: Color,
    header_end: Color,
    control_start: Color,
    control_end: Color,
}

impl FormTokens {
    pub(super) const fn for_theme(theme: ApplicationTheme) -> &'static Self {
        match theme {
            ApplicationTheme::System => &tokens::LIGHT,
            ApplicationTheme::Dark => &tokens::DARK,
            ApplicationTheme::HighContrast => &tokens::HIGH_CONTRAST,
        }
    }

    fn header(&self) -> LinearGradient {
        ramp(135.0, self.header_start, self.header_end)
    }

    fn control(&self) -> LinearGradient {
        ramp(180.0, self.control_start, self.control_end)
    }
}

#[cfg(test)]
#[path = "theme_tests.rs"]
mod tests;
