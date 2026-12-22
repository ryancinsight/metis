//! Costs between two synthetic presentation boundaries. A frame is a
//! successful copy out of `RenderCache`, distinct from a layout cache miss.
use crate::presentation::RenderCache;
use metis_platform::{Damage, Framebuffer};
use metis_ui_lang::{DisplayList, LayoutViewport};
use std::collections::BTreeMap;

/// Only scalar work counters and the cache key. Never retain the document,
/// commands, element identifiers, text or a copy of the surface.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(in crate::presentation) struct Builds {
    key: Option<(u64, LayoutViewport)>,
    viewport_changes: usize,
    frames: usize,
    layouts: usize,
    command_bytes: usize,
}

impl Builds {
    pub(in crate::presentation) fn laid_out(&mut self) {
        self.layouts += 1;
    }

    pub(in crate::presentation) fn copied(
        &mut self,
        list: &DisplayList,
        key: Option<(u64, LayoutViewport)>,
    ) {
        // Revisions increase monotonically, but a resize batch can return
        // to its initial viewport before the host presents the result.
        if let (Some((_, old)), Some((_, new))) = (self.key, key) {
            self.viewport_changes += usize::from(old != new);
        }
        self.key = key;
        self.frames += 1;
        // The vec copies initialized slots. Arc payloads and spare capacity
        // stay where they are. This is logical copy volume, not allocations.
        self.command_bytes += size_of_val(list.commands());
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Cause {
    Initial,
    Unchanged,
    Document,
    Viewport,
    Focus,
    Paint,
    Combined,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Snapshot {
    builds: Builds,
    focus: u64,
}

impl Snapshot {
    fn cause(self, next: Self, damage: Damage) -> Cause {
        let Some((revision, _)) = self.builds.key else {
            return Cause::Initial;
        };
        let (current, _) = next.builds.key.expect("a successfully built frame");
        match (
            current != revision,
            self.builds.viewport_changes != next.builds.viewport_changes,
            self.focus != next.focus,
        ) {
            (true, false, false) => Cause::Document,
            (false, true, false) => Cause::Viewport,
            (false, false, true) => Cause::Focus,
            (false, false, false) if damage == Damage::Unchanged => Cause::Unchanged,
            (false, false, false) => Cause::Paint,
            _ => Cause::Combined,
        }
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(super) struct Cost {
    pub builds: usize,
    pub layouts: usize,
    pub command_bytes: usize,
    pub copied_bytes: usize,
    pub dirty_pixels: usize,
}

#[derive(Debug, PartialEq, Eq)]
pub(super) struct Reading {
    pub cause: Cause,
    pub cost: Cost,
    pub damage: Damage,
    snapshot: Snapshot,
}

#[derive(Default)]
pub(super) struct Meter {
    last: Snapshot,
    pub totals: BTreeMap<Cause, Cost>,
}

impl Meter {
    /// No render, damage drain, presentation or counter advancement. Repeated
    /// reads before a presentation observe the same interval.
    pub fn measure(
        &self,
        cache: &RenderCache,
        focus: u64,
        surface: &Framebuffer,
        damage: Damage,
    ) -> Reading {
        let builds = cache.observed;
        let snapshot = Snapshot { builds, focus };
        let before = self.last.builds;
        Reading {
            cause: self.last.cause(snapshot, damage),
            cost: Cost {
                builds: builds.frames - before.frames,
                layouts: builds.layouts - before.layouts,
                command_bytes: builds.command_bytes - before.command_bytes,
                copied_bytes: copied_bytes(surface, damage),
                dirty_pixels: dirty_pixels(surface, damage),
            },
            damage,
            snapshot,
        }
    }

    /// Commit only the diagnostic interval, after the host has presented it.
    pub fn record(&mut self, reading: &Reading) {
        let total = self.totals.entry(reading.cause).or_default();
        total.builds += reading.cost.builds;
        total.layouts += reading.cost.layouts;
        total.command_bytes += reading.cost.command_bytes;
        total.copied_bytes += reading.cost.copied_bytes;
        total.dirty_pixels += reading.cost.dirty_pixels;
        self.last = reading.snapshot;
        tracing::info!(?reading, ?total, "synthetic presentation");
    }
}

/// Half-open intersection with the surface. Widen before adding signed
/// endpoints. The product cannot exceed the validated framebuffer area.
fn dirty_pixels(frame: &Framebuffer, damage: Damage) -> usize {
    let span = |start: i32, extent: i32, bound: u32| {
        let end = (i64::from(start) + i64::from(extent)).min(i64::from(bound));
        (end - i64::from(start.max(0))).max(0)
    };
    let area = match damage {
        Damage::Unchanged => 0,
        Damage::Full => i64::from(frame.width()) * i64::from(frame.height()),
        Damage::Region(r) => {
            span(r.x, r.width, frame.width()) * span(r.y, r.height, frame.height())
        }
    };
    usize::try_from(area).expect("subset of a validated framebuffer")
}

/// Probe the actual presentation writer on private scratch. Each destination
/// byte starts as the complement of its source, so every write is observable
/// even when a retained pixel would keep exactly its previous value. RGBA
/// writes depend on damage and dimensions alone, independent of paint.
fn copied_bytes(frame: &Framebuffer, damage: Damage) -> usize {
    let rgba = |pixel: &u32| {
        let [a, r, g, b] = pixel.to_be_bytes();
        [r, g, b, a]
    };
    let mut probe = Vec::with_capacity(frame.rgba8_byte_count());
    for pixel in frame.pixels() {
        probe.extend_from_slice(&rgba(pixel).map(|byte| !byte));
    }
    let stride = probe.len() / usize::try_from(frame.height()).expect("bounded height");
    frame
        .write_rgba8(&mut probe, stride, damage)
        .expect("probe plane");
    let mut copied = 0;
    for (observed, source) in probe.as_chunks::<4>().0.iter().zip(frame.pixels()) {
        let expected = rgba(source);
        if *observed == expected {
            copied += observed.len();
        } else {
            assert_eq!(
                *observed,
                expected.map(|byte| !byte),
                "partial or invalid RGBA write"
            );
        }
    }
    copied
}

#[test]
fn clipped_writes_match_integer_pixel_membership_at_signed_limits() {
    use metis_platform::Rect;
    let _guard = super::tracing_guard();
    let (frame, origins, spans) = tracing::info_span!("arrange").in_scope(|| {
        let frame = Framebuffer::new(3, 2).expect("small plane");
        // One cell either side of each edge, including endpoints whose
        // sums would overflow signed coordinates.
        (
            frame,
            [i32::MIN, -1, 0, 1, 2, 3, i32::MAX],
            [-1, 0, 1, 2, i32::MAX],
        )
    });
    let samples = tracing::info_span!("act").in_scope(|| {
        let mut samples = Vec::new();
        for x in origins {
            for y in origins {
                for width in spans {
                    for height in spans {
                        let rect = Rect::new(x, y, width, height);
                        let damage = Damage::Region(rect);
                        let area = dirty_pixels(&frame, damage);
                        samples.push((rect, area, copied_bytes(&frame, damage)));
                    }
                }
            }
        }
        samples
    });
    tracing::info_span!("assert").in_scope(|| {
        assert_eq!(samples.len(), origins.len().pow(2) * spans.len().pow(2));
        for (rect, area, bytes) in samples {
            let count = (0..3)
                .flat_map(|col| [(col, 0), (col, 1)])
                .filter(|&(col, row)| rect.contains(col, row))
                .count();
            assert_eq!((area, bytes), (count, count * 4), "{rect:?}");
        }
    });
}
