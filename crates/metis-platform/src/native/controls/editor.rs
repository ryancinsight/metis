//! UTF-8 editing. Both endpoints are byte offsets at extended grapheme boundaries.
use super::{Change, Controls, Value, collection::invalid, control::Kind};
use crate::native::{CompositionPhase, MAX_ACCESSIBILITY_TEXT_BYTES, ModifierState, WindowEvent};
use metis_core::input::Key;
use std::{io, ops::Range};
use unicode_segmentation::UnicodeSegmentation;

/// Returns the starting UTF-8 byte of the last extended grapheme cluster,
/// or `None` for empty input. For backward editing, pass the complete prefix
/// ending at a grapheme boundary so regional-indicator parity is preserved.
///
/// ```
/// use metis_platform::native::controls::last_grapheme_start;
/// assert_eq!(last_grapheme_start(""), None);
/// assert_eq!(last_grapheme_start("界e\u{301}"), Some(3));
/// assert_eq!(last_grapheme_start("A🇯🇵"), Some(1));
/// ```
#[must_use]
pub fn last_grapheme_start(text: &str) -> Option<usize> {
    text.grapheme_indices(true).next_back().map(|(i, _)| i)
}

pub(super) fn valid_line(text: &str) -> bool {
    text.len() <= MAX_ACCESSIBILITY_TEXT_BYTES
        && !text
            .chars()
            .any(|c| c.is_control() || matches!(c, '\u{2028}' | '\u{2029}'))
}

#[derive(Debug, Clone)]
pub(super) struct Editor {
    pub(super) text: String,
    pub(super) preedit: Option<String>,
    pub(super) cursor: usize,
    anchor: usize,
    pub(super) offset: i32,
}

impl Editor {
    pub(super) fn new(text: String) -> Self {
        Self {
            anchor: text.len(),
            offset: 0,
            cursor: text.len(),
            text,
            preedit: None,
        }
    }

    pub(super) fn selection(&self) -> Range<usize> {
        self.cursor.min(self.anchor)..self.cursor.max(self.anchor)
    }

    pub(super) fn position(&mut self, at: usize, extend: bool) {
        self.preedit = None;
        if !extend {
            self.anchor = at;
        }
        self.cursor = at;
    }

    fn adjacent(&self, forward: bool) -> usize {
        if forward {
            let tail = &self.text[self.cursor..];
            self.cursor + tail.graphemes(true).next().map_or(0, str::len)
        } else {
            last_grapheme_start(&self.text[..self.cursor]).unwrap_or(0)
        }
    }

    fn admits(&self, text: &str) -> bool {
        valid_line(text)
            && self.text.len() - self.selection().len() + text.len() <= MAX_ACCESSIBILITY_TEXT_BYTES
    }

    fn replace(&mut self, text: &str) -> bool {
        self.preedit = None;
        if !self.admits(text) {
            return false;
        }
        let range = self.selection();
        let end = range.start + text.len();
        let changed = &self.text[range.clone()] != text;
        if changed {
            self.text.replace_range(range, text);
        }
        // A splice can combine both neighbours (e.g. after inserting a ZWJ).
        // Snap to the first boundary at or after the end of the insertion.
        let next = if end == self.text.len() {
            end
        } else {
            self.text
                .grapheme_indices(true)
                .map(|(i, _)| i)
                .find(|&i| i >= end)
                .unwrap_or(self.text.len())
        };
        self.position(next, false);
        changed
    }

    fn key(&mut self, key: Key, mods: ModifierState) -> bool {
        if self.preedit.is_some() || mods.alt() {
            return false;
        }
        if mods.ctrl() || mods.meta() {
            if matches!(key,Key::Letter(l) if l.byte()==b'A') {
                self.anchor = 0;
                self.cursor = self.text.len();
            }
            return false;
        }
        let range = self.selection();
        let at = match key {
            Key::Home => 0,
            Key::End => self.text.len(),
            Key::ArrowLeft | Key::ArrowRight => {
                let forward = key == Key::ArrowRight;
                if mods.shift() || range.is_empty() {
                    self.adjacent(forward)
                } else if forward {
                    range.end
                } else {
                    range.start
                }
            }
            Key::Delete | Key::Backspace => {
                if range.is_empty() {
                    self.anchor = self.adjacent(key == Key::Delete);
                }
                return self.replace("");
            }
            _ => return false,
        };
        self.position(at, mods.shift());
        false
    }

    fn edit(&mut self, event: &WindowEvent) -> bool {
        match event {
            WindowEvent::KeyDown {
                virtual_key,
                modifiers,
                ..
            } => {
                if let Some(key) = Key::from_windows_virtual_key(*virtual_key) {
                    return self.key(key, *modifiers);
                }
            }
            WindowEvent::TextInput { character } if self.preedit.is_none() => {
                return self.replace(character.encode_utf8(&mut [0; 4]));
            }
            WindowEvent::TextComposition { phase, text } => match phase {
                CompositionPhase::Started | CompositionPhase::Updated => {
                    // Invalid updates do not end the IME transaction. Keep
                    // the last valid preview and let the IME own edit keys.
                    if self.admits(text) {
                        self.preedit = Some(text.clone());
                    } else {
                        self.preedit.get_or_insert_with(String::new);
                    }
                }
                CompositionPhase::Canceled => self.preedit = None,
                CompositionPhase::Committed => return self.replace(text),
            },
            _ => {}
        }
        false
    }
}

impl Controls {
    fn field(&self, id: u64) -> Option<&Editor> {
        if let Kind::Field(field) = &self.rows[self.index(id)?].kind {
            Some(field)
        } else {
            None
        }
    }

    /// Committed text without any pending composition.
    #[must_use]
    pub fn text(&self, id: u64) -> Option<&str> {
        self.field(id).map(|field| field.text.as_str())
    }

    /// Ordered UTF-8 byte range in committed text, empty at the caret.
    #[must_use]
    pub fn text_selection(&self, id: u64) -> Option<Range<usize>> {
        self.field(id).map(Editor::selection)
    }

    /// Replace the line and place the caret at its end, without a callback.
    ///
    /// # Errors
    /// Requires an existing text field and a single line within the native
    /// accessibility byte limit. Control characters and line separators are invalid.
    pub fn set_text(&mut self, id: u64, text: &str) -> io::Result<()> {
        let i = self.require(id)?;
        if !valid_line(text) {
            return Err(invalid("invalid field text"));
        }
        if !matches!(self.rows[i].kind, Kind::Field(_)) {
            return Err(invalid("expected a text input"));
        }
        self.replace_line(i, text);
        Ok(())
    }

    pub(super) fn replace_line(&mut self, i: usize, text: &str) -> Option<Change> {
        let row = &mut self.rows[i];
        let Kind::Field(field) = &mut row.kind else {
            return None;
        };
        let changed = field.text != text;
        if changed {
            field.text.replace_range(.., text);
        }
        field.position(text.len(), false);
        self.edited(i, changed)
    }

    pub(super) fn edit(&mut self, i: usize, event: &WindowEvent) -> Option<Change> {
        let Kind::Field(field) = &mut self.rows[i].kind else {
            return None;
        };
        let before = (field.anchor, field.cursor, field.preedit.is_some());
        let changed = field.edit(event);
        if !changed && !before.2 && before == (field.anchor, field.cursor, field.preedit.is_some())
        {
            return None;
        }
        self.edited(i, changed)
    }

    fn edited(&mut self, i: usize, changed: bool) -> Option<Change> {
        self.mark(Some(i));
        self.reveal();
        self.semantic |= changed;
        changed.then_some(Change {
            id: self.rows[i].id,
            value: Value::Text,
        })
    }
}
