//! One focus owner, one captured pointer, and one ordered stream of changes.
use super::{Change, Controls, Value, choice::Style, control::Kind};
use crate::native::{ModifierState, MouseButton, WindowEvent};
use metis_core::input::Key;

impl Controls {
    pub(super) fn input(&mut self, event: &WindowEvent) -> Option<Change> {
        match event {
            WindowEvent::PointerDown {
                x,
                y,
                button: MouseButton::Left,
            } => return self.press(*x, *y),
            WindowEvent::PointerMove { x, y } => {
                self.point(*x, *y);
                if let Some(i) = self.capture {
                    return self.drag(i, *x);
                }
                if let Some(i) = self.hover
                    && let Some(option) = self.option_at(i, *x, *y)
                {
                    self.preview(i, option);
                }
            }
            WindowEvent::PointerUp {
                x,
                y,
                button: MouseButton::Left,
            } => {
                let moved = self.pointer.is_none_or(|(previous, _)| previous != *x);
                self.point(*x, *y);
                let i = self.capture.take()?;
                self.mark(Some(i));
                if moved && self.position_field(i, *x, true) {
                    return None;
                }
                if matches!(self.rows[i].kind, Kind::Slider(_)) {
                    return self.drag(i, *x);
                }
                if self.hover == Some(i) {
                    if let Some(choice) = self.rows[i].choice() {
                        let option = self.option_at(i, *x, *y);
                        if option != self.pressed_option.take() {
                            return None;
                        }
                        if let Some(index) = option {
                            return self.select(i, index);
                        }
                        if choice.style == Style::Dropdown {
                            let current = choice.selected;
                            if choice.exposed() {
                                self.dismiss(i);
                            } else {
                                self.preview(i, current);
                            }
                        }
                        return None;
                    }
                    return self.activate(i);
                }
            }
            WindowEvent::PointerCaptureLost => self.cancel(),
            WindowEvent::FocusLost => {
                self.cancel();
                self.focus_on(None);
            }
            WindowEvent::PointerWheel {
                delta_y, modifiers, ..
            } if *modifiers == ModifierState::NONE => {
                self.pan(-i32::from(*delta_y));
            }
            WindowEvent::TextInput { .. } | WindowEvent::TextComposition { .. } => {
                return self.edit(self.focus?, event);
            }
            WindowEvent::KeyDown {
                virtual_key,
                repeated,
                modifiers,
            } => {
                let key = Key::from_windows_virtual_key(*virtual_key)?;
                if key != Key::Tab
                    && self.capture.is_none()
                    && let Some(i) = self.focus
                    && matches!(self.rows[i].kind, Kind::Field(_))
                {
                    return self.edit(i, event);
                }
                return self.key(key, *repeated, *modifiers);
            }
            WindowEvent::AccessibilityAction { request } => return self.assist(request),
            _ => {}
        }
        None
    }

    fn option_at(&self, i: usize, x: i32, y: i32) -> Option<usize> {
        let row = &self.rows[i];
        row.choice()?.hit(row.bounds, self.unit, x, y)
    }

    pub(super) fn dismiss(&mut self, i: usize) -> bool {
        if !self.rows[i].dismiss() {
            return false;
        }
        self.mark(Some(i));
        if self.rows[i].choice().is_some() {
            self.semantic = true;
            self.layout(self.viewport);
        }
        true
    }

    pub(super) fn escape(&mut self) -> bool {
        let pressed = self.capture.is_some();
        self.cancel();
        self.focus.is_some_and(|i| self.dismiss(i)) || pressed
    }

    pub(super) fn cancel(&mut self) {
        self.pressed_option = None;
        self.pointer = None;
        let captured = self.capture.take();
        let hovered = self.hover.take();
        self.mark(captured);
        self.mark(hovered);
    }

    fn point(&mut self, x: i32, y: i32) {
        self.pointer = Some((x, y));
        let next = self.hit(x, y);
        if self.hover != next {
            self.mark(self.hover);
            self.mark(next);
            self.hover = next;
        }
    }

    fn press(&mut self, x: i32, y: i32) -> Option<Change> {
        if self.capture.is_some() {
            return None;
        }
        self.point(x, y);
        if self.focus != self.hover
            && let Some(i) = self.focus
            && self.rows[i].choice().is_some_and(|c| c.preview.is_some())
        {
            // Closing an inline list moves other rows. Consume this press.
            self.focus_on(None);
            return None;
        }
        self.focus_on(self.hover);
        let i = self.hover?;
        if matches!(self.rows[i].kind, Kind::Slider(_)) {
            let track = self.rows[i].track(self.unit)?;
            if !(track.y..track.y + track.height).contains(&y) {
                return None;
            }
        }
        self.pressed_option = self.option_at(i, x, y);
        if let Some(c) = self.rows[i].choice()
            && c.style != Style::Dropdown
            && self.pressed_option.is_none()
        {
            return None;
        }
        self.capture = Some(i);
        self.mark(Some(i));
        if self.position_field(i, x, false) {
            return None;
        }
        self.drag(i, x)
    }

    fn drag(&mut self, i: usize, x: i32) -> Option<Change> {
        if self.position_field(i, x, true) {
            return None;
        }
        let row = &self.rows[i];
        let Kind::Slider(slider) = row.kind else {
            return None;
        };
        let track = row.track(self.unit)?;
        let span = u32::try_from(track.width - 1).expect("positive track");
        let offset = x
            .clamp(track.x, track.x + track.width - 1)
            .abs_diff(track.x);
        // Several ticks may share one column. Preserve keyboard precision
        // on a stationary thumb, even at the first or last column. Dragging
        // beyond the track still selects the respective endpoint.
        if (track.x..track.x + track.width).contains(&x) && offset == slider.offset(span) {
            return None;
        }
        self.level(i, slider.select(offset, span))
    }

    pub(super) fn focus_on(&mut self, next: Option<usize>) {
        if next != self.focus {
            if let Some(i) = self.focus {
                self.dismiss(i);
            }
            self.mark(self.focus);
            self.mark(next);
            self.focus = next;
            self.semantic = true;
        }
    }

    fn traverse(&mut self, backward: bool) {
        let n = self.rows.len();
        let start = self.focus.unwrap_or(if backward { 0 } else { n - 1 });
        let next = (1..=n)
            .map(|gap| {
                if backward {
                    (start + n - gap) % n
                } else {
                    (start + gap) % n
                }
            })
            .find(|&i| self.rows[i].visible && self.rows[i].enabled);
        self.focus_on(next);
        self.reveal();
    }

    fn key(&mut self, key: Key, repeated: bool, modifiers: ModifierState) -> Option<Change> {
        if modifiers.ctrl() || modifiers.alt() || modifiers.meta() {
            return None;
        }
        if key == Key::Tab {
            self.cancel();
            if let Some(i) = self.focus {
                self.dismiss(i);
            }
            self.traverse(modifiers.shift());
            return None;
        }
        if self.capture.is_some() || modifiers.shift() {
            return None;
        }
        let i = self.focus?;
        match (key, &self.rows[i].kind) {
            (key, Kind::Choice(_)) => self.choice_key(i, key, repeated),
            (Key::Enter | Key::Space, Kind::Button) | (Key::Space, Kind::Binary { .. })
                if !repeated =>
            {
                self.reveal();
                self.activate(i)
            }
            (key, Kind::Slider(slider)) => {
                let value = match key {
                    Key::ArrowDown | Key::ArrowLeft => slider.adjust(-1),
                    Key::ArrowUp | Key::ArrowRight => slider.adjust(1),
                    Key::Home | Key::End => slider.endpoint(key == Key::End),
                    _ => return None,
                };
                self.reveal();
                self.level(i, value)
            }
            _ => None,
        }
    }

    pub(super) fn activate(&mut self, i: usize) -> Option<Change> {
        let row = &mut self.rows[i];
        let id = row.id;
        let value = match &mut row.kind {
            Kind::Button => Value::Button,
            Kind::Binary { checked, .. } => {
                *checked = !*checked;
                let result = Value::Checked(*checked);
                self.changed(i);
                result
            }
            Kind::Slider(_) | Kind::Choice(_) | Kind::Field(_) => return None,
        };
        Some(Change { id, value })
    }

    pub(super) fn level(&mut self, i: usize, value: i32) -> Option<Change> {
        let row = &mut self.rows[i];
        let Kind::Slider(slider) = &mut row.kind else {
            return None;
        };
        if slider.value() == value {
            return None;
        }
        slider.set(value);
        self.changed(i);
        Some(Change {
            id: self.rows[i].id,
            value: Value::Level(value),
        })
    }
}
