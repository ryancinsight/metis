//! Wheel and keyboard routes share pixel origin and selection.
use super::Viewport;
use metis_core::input::Key;
use metis_ui_lang::ScrollAlign;

impl<K: Ord + Clone, B> Viewport<K, B> {
    /// Handle an unmodified key while the viewport owns focus.
    /// Page keys scroll without moving selection. An arrow with no selection
    /// selects the nearest visible edge. Subsequent arrows reveal the target.
    /// Returns whether the key belongs to the list.
    ///
    /// # Panics
    /// Only if the private selection map disagrees with the extent index.
    pub fn key(&mut self, key: Key) -> bool {
        match key {
            Key::PageUp => self.scroll_by(-i64::from(self.height)),
            Key::PageDown => self.scroll_by(i64::from(self.height)),
            Key::Home => self.scroll_to(0),
            Key::End => self.scroll_to(u64::MAX),
            Key::ArrowDown | Key::ArrowUp if !self.visible.items.is_empty() => {
                let down = key == Key::ArrowDown;
                let current = self
                    .selected()
                    .and_then(|k| self.layout.positions.get(k))
                    .copied();
                let target = match current {
                    None if down => self.visible.items.start,
                    None => self.visible.items.end - 1,
                    Some(i) if down => (i + 1).min(self.layout.keys.len() - 1),
                    Some(i) => i.saturating_sub(1),
                };
                if current.is_some() {
                    let offset = self
                        .layout
                        .index
                        .scroll_to(target, self.height, self.offset(), ScrollAlign::Nearest)
                        .expect("selected index exists");
                    self.scroll_to(offset);
                }
                self.selected = Some(self.layout.keys[target].clone());
            }
            _ => return false,
        }
        true
    }

    /// Dispatch a native event already routed to this viewport. Native
    /// wheel units point up, while content offsets increase downward.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn input(&mut self, event: &metis_platform::native::WindowEvent) -> bool {
        use metis_platform::native::{ModifierState, WindowEvent};
        match event {
            WindowEvent::PointerWheel {
                delta_y, modifiers, ..
            } if *modifiers == ModifierState::NONE && *delta_y != 0 => {
                self.scroll_by(-i64::from(*delta_y));
                true
            }
            WindowEvent::KeyDown {
                virtual_key,
                modifiers,
                ..
            } if *modifiers == ModifierState::NONE => {
                Key::from_windows_virtual_key(*virtual_key).is_some_and(|k| self.key(k))
            }
            _ => false,
        }
    }
}
