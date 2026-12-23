//! Browser projection for a keyed, single-selection list.
use metis_core::input::Key;
use metis_frontend::list::{Frame, Viewport};
use moirai_pal::wasm::{PointerModifiers, WebDocument, WebElement, WebEvent, WheelDeltaMode};
use std::{
    io,
    num::NonZeroU32,
    rc::{Rc, Weak},
};

// Reserve the wrapper box for measured geometry. Border-box alone can
// still expand when padding and borders exceed the requested height.
// The formatting context contains child margins even with overflow:clip.
const BLOCK: &str = "display:flow-root;position:static;float:none;clear:none;box-sizing:border-box;margin:0;padding:0;border:0;min-height:0;max-height:none;overflow:clip";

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
    mounted: Option<Vec<Weak<WebElement>>>,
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
        // Keep both spacers adjacent to the visible track but outside its
        // normal flow. Large CSS top and spacer distances rounded separately
        // by the browser need not cancel, even at unit zoom.
        for (spacer, edge) in [(&before, "bottom"), (&after, "top")] {
            spacer.set_attribute("aria-hidden", "true")?;
            spacer.set_attribute(
                "style",
                &format!("{BLOCK};position:absolute;left:0;right:0;{edge}:100%"),
            )?;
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
            mounted: None,
        })
    }

    /// Present bound option blocks in source order. Each binding must own
    /// a distinct noninteractive div with ordinary block flow. The host
    /// provides a stable unique ID per key and decorates the child content.
    /// This projection owns each wrapper's inline style, order and selection
    /// metadata. Keep its `Rc` stable while mounted. Keyboard focus stays on
    /// the listbox. Do not override layout via transforms or important rules.
    ///
    /// # Errors
    /// Rejects invalid or duplicate option IDs and oversized geometry before editing the DOM. Propagates
    /// DOM failures to the host, which may retry the complete frame.
    pub fn render<K: Ord + Clone, B>(
        &mut self,
        frame: &Frame<'_, K, B>,
        node: impl Fn(&B) -> &Rc<WebElement>,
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
        // Identical IDs can reenter with new bindings between presentations.
        // Weak references test allocation identity without retaining old nodes.
        // Invalidate before DOM writes so a failed presentation can be retried.
        let retained = self.mounted.take().filter(|old| {
            old.len() == options.len()
                && old
                    .iter()
                    .zip(&options)
                    .all(|(prior, (_, _, _, option, _))| prior.as_ptr() == Rc::as_ptr(option))
        });
        let reorder = retained.is_none();
        let mut mounted = retained.unwrap_or_else(|| Vec::with_capacity(options.len()));
        self.root
            .set_style_property("height", &format!("{}px", frame.height()))?;
        // The track starts at the first prefix. Subtract in integer
        // coordinates. This translation is smaller than one row stride.
        let inset = frame.offset() - frame.before();
        self.track
            .set_style_property("top", &format!("-{inset}px"))?;
        self.before
            .set_style_property("height", &format!("{}px", frame.before()))?;
        self.after
            .set_style_property("height", &format!("{}px", frame.after()))?;
        if reorder {
            self.track.set_inner_html("");
            self.track.append_child(&self.before)?;
        }
        let size = frame.row_count().to_string();
        let mut active = String::new();
        for (index, extent, selected, option, id) in options {
            let position = (index + 1).to_string();
            option.set_attribute("role", "option")?;
            option.set_attribute("aria-posinset", &position)?;
            option.set_attribute("aria-setsize", &size)?;
            option.set_attribute("aria-selected", if selected { "true" } else { "false" })?;
            option.set_attribute("style", &format!("{BLOCK};height:{extent}px"))?;
            if reorder {
                self.track.append_child(option)?;
                mounted.push(Rc::downgrade(option));
            }
            if selected {
                active = id;
            }
        }
        if reorder {
            self.track.append_child(&self.after)?;
        }
        self.root.set_attribute("aria-activedescendant", &active)?;
        self.mounted = Some(mounted);
        Ok(())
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
