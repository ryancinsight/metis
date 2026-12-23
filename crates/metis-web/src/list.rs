//! Browser projection for a keyed, single-selection list.
use metis_core::input::Key;
use metis_frontend::list::{Frame, Viewport};
use moirai_pal::wasm::{PointerModifiers, WebDocument, WebElement, WebEvent, WheelDeltaMode};
use std::{io, num::NonZeroU32};

/// Conservative CSS coordinate budget at unit zoom. Single-precision
/// coordinates retain integer pixels through 2^24 and this reserves one
/// bit for combining content and viewport positions during layout.
pub const MAX_CSS_EXTENT: u32 = 1 << 23;

/// A focusable listbox with a single application-owned scroll offset.
/// Use a dedicated, empty block with a unique nonempty ID, no padding or
/// border, and ordinary block flow. Route wheel and keydown events from
/// that block to [`Self::input`]. Keep the listener handles in the host.
pub struct DomList {
    root: WebElement,
    track: WebElement,
    before: WebElement,
    after: WebElement,
    line_pixels: NonZeroU32,
    fraction: f64,
}

impl DomList {
    /// Create the clip, presentation track and spacers.
    ///
    /// # Errors
    /// Reports missing identification and DOM failures.
    pub fn new(
        document: &WebDocument,
        root: WebElement,
        label: &str,
        line_pixels: NonZeroU32,
    ) -> io::Result<Self> {
        if root.id().is_empty() || label.trim().is_empty() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "list requires an ID and label",
            ));
        }
        let track = document.create_element("div")?;
        track.set_attribute("role", "presentation")?;
        track.set_attribute(
            "style",
            "position:absolute;left:0;right:0;overflow-anchor:none",
        )?;
        let before = document.create_element("div")?;
        let after = document.create_element("div")?;
        for spacer in [&before, &after] {
            spacer.set_attribute("aria-hidden", "true")?;
        }
        root.set_attribute("role", "listbox")?;
        root.set_attribute("aria-label", label)?;
        root.set_attribute("tabindex", "0")?;
        root.set_style_property("overflow", "clip")?;
        root.set_style_property("position", "relative")?;
        root.append_child(&track)?;
        Ok(Self {
            root,
            track,
            before,
            after,
            line_pixels,
            fraction: 0.0,
        })
    }

    /// Present bound option blocks in source order. Each binding must own
    /// a distinct noninteractive div with ordinary block flow. The host
    /// provides a stable unique ID per key, content and colors. This projection
    /// owns geometry and selection metadata. Keyboard focus stays on the listbox.
    ///
    /// # Errors
    /// Rejects invalid or duplicate option IDs and oversized geometry before editing the DOM. Propagates
    /// DOM failures to the host, which may retry the complete frame.
    pub fn render<K: Ord + Clone, B>(
        &self,
        frame: &Frame<'_, K, B>,
        node: impl Fn(&B) -> &WebElement,
    ) -> io::Result<()> {
        if frame.total_extent() > u64::from(MAX_CSS_EXTENT) || frame.height() > MAX_CSS_EXTENT {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "list exceeds CSS pixel budget",
            ));
        }
        let mut ids = std::collections::BTreeSet::new();
        ids.insert(self.root.id());
        let mut options = Vec::with_capacity(frame.rows().len());
        for row in frame.rows() {
            let option = node(row.binding);
            let id = option.id();
            if id.is_empty()
                || id.bytes().any(|c| c.is_ascii_whitespace())
                || !ids.insert(id.clone())
            {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "expected distinct option IDs",
                ));
            }
            options.push((row.index, row.extent, row.selected, option, id));
        }
        self.root
            .set_style_property("height", &format!("{}px", frame.height()))?;
        self.track
            .set_style_property("top", &format!("-{}px", frame.offset()))?;
        self.before
            .set_style_property("height", &format!("{}px", frame.before()))?;
        self.after
            .set_style_property("height", &format!("{}px", frame.after()))?;
        self.track.set_inner_html("");
        self.track.append_child(&self.before)?;
        let size = frame.row_count().to_string();
        let mut active = String::new();
        for (index, extent, selected, option, id) in options {
            let position = (index + 1).to_string();
            option.set_attribute("role", "option")?;
            option.set_attribute("aria-posinset", &position)?;
            option.set_attribute("aria-setsize", &size)?;
            option.set_attribute("aria-selected", if selected { "true" } else { "false" })?;
            option.set_style_property("box-sizing", "border-box")?;
            option.set_style_property("margin", "0")?;
            option.set_style_property("overflow", "clip")?;
            option.set_style_property("height", &format!("{extent}px"))?;
            self.track.append_child(option)?;
            if selected {
                active = id;
            }
        }
        self.track.append_child(&self.after)?;
        self.root.set_attribute("aria-activedescendant", &active)
    }

    /// Consume unmodified navigation events, preserving fractional wheel
    /// movement between events. A true result requests a fresh frame.
    ///
    /// # Errors
    /// Reports a failure reading browser keyboard metadata.
    pub fn input<K: Ord + Clone, B>(
        &mut self,
        list: &mut Viewport<K, B>,
        event: &WebEvent,
    ) -> io::Result<bool> {
        let offset = list.offset();
        if let Some(wheel) = event.wheel_metadata() {
            let unit = match wheel.delta_mode() {
                WheelDeltaMode::Pixel => 1,
                WheelDeltaMode::Line => self.line_pixels.get(),
                WheelDeltaMode::Page => list.height(),
                _ => return Ok(false),
            };
            let pixels = wheel.delta_y() * f64::from(unit);
            if modified(wheel.modifiers()) || !pixels.is_finite() || pixels == 0.0 {
                return Ok(false);
            }
            event.prevent_default();
            let limit = f64::from(MAX_CSS_EXTENT);
            let motion = (pixels + self.fraction).clamp(-limit, limit);
            #[expect(
                clippy::cast_possible_truncation,
                reason = "finite truncation within the CSS bound, retaining the fractional remainder"
            )]
            let whole = motion.trunc() as i64;
            list.scroll_by(whole);
            self.fraction = if (list.offset() == 0 && motion < 0.0)
                || (list.offset() + u64::from(list.height()) >= list.total_extent() && motion > 0.0)
            {
                0.0
            } else {
                motion.fract()
            };
            return Ok(offset != list.offset());
        }
        if let Some(key) = event.keyboard_metadata()?
            && !modified(key.modifiers())
            && Key::from_browser_key(key.key()).is_some_and(|k| list.key(k))
        {
            self.fraction = 0.0;
            event.prevent_default();
            return Ok(true);
        }
        Ok(false)
    }
}

fn modified(m: PointerModifiers) -> bool {
    m.ctrl() || m.meta() || m.alt() || m.shift()
}
