//! Retained software presentation shared by the synthetic sequences.
use super::cost::{Meter, Reading};
use crate::{
    document::TrackedDocument,
    presentation::{RenderCache, repaint},
};
use metis_platform::{Damage, Framebuffer, Rect};
use metis_ui_lang::{DisplayList, LayoutViewport};

pub(super) struct Retained {
    viewport: LayoutViewport,
    cache: RenderCache,
    painted: Option<DisplayList>,
    pub meter: Meter,
    pub surface: Framebuffer,
    pub plane: Vec<u8>,
}

impl Retained {
    pub fn new(viewport: LayoutViewport) -> Self {
        let surface = Framebuffer::new(
            u32::try_from(viewport.width()).expect("width"),
            u32::try_from(viewport.height()).expect("height"),
        )
        .expect("retained surface");
        Self {
            viewport,
            cache: RenderCache::default(),
            painted: None,
            meter: Meter::default(),
            plane: vec![0; surface.rgba8_byte_count()],
            surface,
        }
    }

    pub fn display(&self) -> &DisplayList {
        self.painted.as_ref().expect("presented frame")
    }

    /// Keep the previous pixels and RGBA bytes across frames. The diagnostic
    /// observes pending work before paint and commits it after presentation.
    pub fn present(&mut self, doc: &TrackedDocument) -> Reading {
        let next = self.cache.frame(doc, self.viewport).expect("frame");
        let bounds = Rect::new(0, 0, self.viewport.width(), self.viewport.height());
        let damage = self
            .painted
            .as_ref()
            .map_or(Damage::Full, |last| next.damage_since(last, bounds));
        let reading = self.meter.measure(&self.cache, 0, &self.surface, damage);
        repaint(&mut self.surface, &next, damage);
        let stride = 4 * usize::try_from(self.viewport.width()).expect("width");
        self.surface
            .write_rgba8(&mut self.plane, stride, damage)
            .expect("present");
        self.painted = Some(next);
        self.meter.record(&reading);
        reading
    }
}
