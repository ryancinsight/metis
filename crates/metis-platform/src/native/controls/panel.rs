//! Bounded presentation policy shared by native windows and the headless driver.
use super::{Change, Control, ControlTheme, Controls, Layout};
use crate::{
    Damage, Framebuffer,
    native::{AccessibilityTree, ModifierState, NativeApplication, NativeFlow, WindowEvent},
};
use metis_core::input::Key;
use std::io;

/// A responsive native settings panel. The generic callback receives each
/// accepted change before the next event, including within a single batch.
/// Return an error to terminate the application with that failure.
///
/// Tab and Shift+Tab traverse enabled controls. Space toggles a binary
/// choice, Space or Enter invokes a button, and arrows, Home and End set
/// a slider. Escape cancels a press, preview or composition before exiting an idle panel.
pub struct Panel<F> {
    controls: Controls,
    frame: Framebuffer,
    on_change: F,
    damage: Damage,
    suspended: bool,
}

impl<F> Panel<F>
where
    F: FnMut(&mut Controls, Change) -> io::Result<()>,
{
    /// Construct and paint a panel in declaration order at 96 DPI. Resize
    /// and DPI events relayout the same controls. Scroll with the wheel or
    /// traverse with Tab when the content exceeds the client area.
    ///
    /// # Errors
    /// Requires a valid framebuffer, unique control IDs other than zero and
    /// `u64::MAX`, and nonblank single-line names. The title and controls
    /// must fit the native accessibility text and node limits.
    pub fn new(
        width: u32,
        height: u32,
        title: impl Into<String>,
        controls: impl IntoIterator<Item = Control>,
        on_change: F,
    ) -> io::Result<Self> {
        Self::with_layout(width, height, title, Layout::column(controls), on_change)
    }

    /// Construct a panel with responsive cells and persistent tab pages.
    /// Traversal follows declaration order, skipping hidden and disabled controls.
    ///
    /// # Errors
    /// In addition to [`Self::new`] requirements, containers and choice lists must
    /// be nonempty, indices in range and layout nesting at most 32 containers.
    /// Every page and option counts towards the native node budget.
    pub fn with_layout(
        width: u32,
        height: u32,
        title: impl Into<String>,
        layout: Layout,
        on_change: F,
    ) -> io::Result<Self> {
        Self::with_layout_and_theme(
            width,
            height,
            title,
            layout,
            ControlTheme::default(),
            on_change,
        )
    }

    /// Construct a panel with responsive cells, persistent tab pages, and an explicit theme.
    ///
    /// # Errors
    /// In addition to [`Self::with_layout`] requirements, `theme` metrics must pass validation
    /// and fit within the font size limit at 96 DPI.
    pub fn with_layout_and_theme(
        width: u32,
        height: u32,
        title: impl Into<String>,
        layout: Layout,
        theme: ControlTheme,
        on_change: F,
    ) -> io::Result<Self> {
        let mut controls = Controls::new(title.into(), layout, theme)?;
        let mut frame = Framebuffer::new(width, height).map_err(io::Error::other)?;
        controls.layout(frame.clip().rect());
        let damage = controls.paint(&mut frame)?;
        Ok(Self {
            controls,
            frame,
            on_change,
            damage,
            suspended: false,
        })
    }

    /// Apply a visual palette and layout density configuration, reflowing and repainting.
    ///
    /// # Errors
    /// Rejects invalid metrics or a base unit whose scaled heading exceeds the font size limit.
    pub fn with_theme(mut self, theme: ControlTheme) -> io::Result<Self> {
        self.set_theme(theme)?;
        Ok(self)
    }

    /// Replace the active visual palette and layout density, reflowing and repainting.
    ///
    /// # Errors
    /// Rejects invalid metrics or a base unit whose scaled heading exceeds the font size limit.
    pub fn set_theme(&mut self, theme: ControlTheme) -> io::Result<()> {
        self.controls.set_theme(theme)?;
        if !self.suspended {
            let damage = self.controls.paint(&mut self.frame)?;
            self.damage = self.damage.merge(damage);
        }
        Ok(())
    }

    /// Current values, focus and layout.
    #[must_use]
    pub fn controls(&self) -> &Controls {
        &self.controls
    }

    fn resize(&mut self, width: u32, height: u32) -> io::Result<()> {
        if width == 0 || height == 0 {
            self.suspended = true;
            // A zero-sized host may swallow the terminal IME event. Discard
            // uncommitted interaction state without synthesizing a focus loss.
            self.controls.cancel_interaction();
            return Ok(());
        }
        let changed = (self.frame.width(), self.frame.height()) != (width, height);
        if changed {
            self.frame = Framebuffer::new(width, height).map_err(io::Error::other)?;
        }
        if changed || self.suspended {
            self.suspended = false;
            self.controls.layout(self.frame.clip().rect());
        }
        Ok(())
    }
}

impl<F> NativeApplication for Panel<F>
where
    F: FnMut(&mut Controls, Change) -> io::Result<()>,
{
    type Error = io::Error;

    fn framebuffer(&self) -> &Framebuffer {
        &self.frame
    }

    fn take_damage(&mut self) -> Damage {
        std::mem::replace(&mut self.damage, Damage::Unchanged)
    }

    fn take_accessibility_damage(&mut self) -> bool {
        std::mem::take(&mut self.controls.semantic)
    }

    fn accessibility_tree(&self) -> io::Result<Option<AccessibilityTree>> {
        self.controls.tree().map(Some)
    }

    fn handle_events(&mut self, events: &[WindowEvent]) -> io::Result<NativeFlow> {
        for event in events {
            match event {
                WindowEvent::CloseRequested | WindowEvent::Destroyed => {
                    return Ok(NativeFlow::Exit);
                }
                WindowEvent::Resized { width, height } => self.resize(*width, *height)?,
                WindowEvent::DpiChanged { dpi } => self.controls.scale(*dpi)?,
                _ if self.suspended && !matches!(event, WindowEvent::FocusLost) => {}
                WindowEvent::KeyDown {
                    virtual_key,
                    repeated: false,
                    modifiers,
                } if *modifiers == ModifierState::NONE
                    && Key::from_windows_virtual_key(*virtual_key) == Some(Key::Escape) =>
                {
                    if !self.controls.cancel_interaction() {
                        return Ok(NativeFlow::Exit);
                    }
                }
                _ => {
                    if let Some(change) = self.controls.input(event) {
                        (self.on_change)(&mut self.controls, change)?;
                    }
                }
            }
        }
        if self.suspended {
            return Ok(NativeFlow::Continue { repaint: false });
        }
        let damage = self.controls.paint(&mut self.frame)?;
        self.damage = self.damage.merge(damage);
        Ok(NativeFlow::Continue {
            repaint: damage != Damage::Unchanged,
        })
    }
}
