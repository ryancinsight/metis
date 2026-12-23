//! Selection and host appearance are independent of the calculation state.

use super::{ApplicationTheme, CommandMenuState};
use crate::FrontendApp;
use metis_core::Result;
use metis_ipc::IpcTransport;

impl ApplicationTheme {
    /// The four choices in the packaged page's order.
    pub const ALL: [Self; 4] = [Self::System, Self::Light, Self::Dark, Self::HighContrast];

    /// Stable selector value shared with `WebView2`.
    #[must_use]
    pub const fn value(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::Light => "light",
            Self::Dark => "dark",
            Self::HighContrast => "high-contrast",
        }
    }

    /// Authored option identity, distinct from the command menu shortcuts.
    #[must_use]
    pub const fn option(self) -> &'static str {
        match self {
            Self::System => "theme-system",
            Self::Light => "theme-light",
            Self::Dark => "theme-dark",
            Self::HighContrast => "theme-high-contrast",
        }
    }

    /// Visible selector text, including the field name.
    #[must_use]
    pub const fn caption(self) -> &'static str {
        match self {
            Self::System => "Theme: System preference",
            Self::Light => "Theme: Light",
            Self::Dark => "Theme: Dark",
            Self::HighContrast => "Theme: High contrast",
        }
    }
}

impl<T: IpcTransport> FrontendApp<T> {
    /// Palette to paint after resolving the system preference.
    #[must_use]
    pub const fn effective_theme(&self) -> ApplicationTheme {
        match self.theme {
            ApplicationTheme::System if self.system_dark => ApplicationTheme::Dark,
            ApplicationTheme::System => ApplicationTheme::Light,
            explicit => explicit,
        }
    }

    /// Remember a host appearance change even while an explicit palette is in use.
    ///
    /// # Errors
    /// Returns a presentation error if the new palette could not be painted.
    pub fn set_system_dark(&mut self, dark: bool) -> Result<bool> {
        let previous = self.effective_theme();
        self.system_dark = dark;
        if previous == self.effective_theme() {
            return Ok(false);
        }
        if let Err(error) = self.render() {
            self.system_dark = !dark;
            return Err(error);
        }
        Ok(true)
    }

    /// Whether the theme choices are exposed to layout and accessibility.
    #[must_use]
    pub const fn theme_open(&self) -> bool {
        self.theme_open
    }

    /// Show or dismiss the theme choices without changing the selection.
    ///
    /// # Errors
    /// Preserves the previous state on presentation failure.
    pub fn show_themes(&mut self, open: bool) -> Result<bool> {
        if self.theme_open == open {
            return Ok(false);
        }
        let previous = self.command_menu;
        self.theme_open = open;
        self.command_menu = CommandMenuState::Closed;
        if let Err(error) = self.render() {
            self.theme_open = !open;
            self.command_menu = previous;
            return Err(error);
        }
        Ok(true)
    }

    /// Commit a theme and dismiss both popovers. Never submits the form.
    ///
    /// # Errors
    /// Preserves the previous state on presentation failure.
    pub fn select_theme(&mut self, theme: ApplicationTheme) -> Result<()> {
        let previous = (
            self.theme,
            self.theme_open,
            self.command_menu,
            self.command_status.clone(),
        );
        self.theme = theme;
        self.theme_open = false;
        self.command_menu = CommandMenuState::Closed;
        theme.caption().clone_into(&mut self.command_status);
        if let Err(error) = self.render() {
            (
                self.theme,
                self.theme_open,
                self.command_menu,
                self.command_status,
            ) = previous;
            return Err(error);
        }
        Ok(())
    }
}
