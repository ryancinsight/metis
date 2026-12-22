//! Replay one requested pixel. No framebuffer hooks, global state or payload logs.
use super::super::render::BACKDROP;
use metis_platform::{Color, Framebuffer, Rect};
use metis_ui_lang::{DisplayCommand, DisplayList};
use std::collections::BTreeMap;

/// Retained samples have a hard ceiling, independent of the command count
/// and of the requested budget. The effect histogram has a finite key set.
pub(super) const MAX_ENTRIES: usize = 16;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Unsupported {
    Shadow,
    Gradient,
    Text,
    Image,
    Unknown,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Effect {
    Fill,
    Border,
    Line,
    Polyline,
    Unsupported(Unsupported),
}

#[derive(Debug)]
pub(super) struct Entry {
    pub index: usize,
    pub effect: Effect,
    pub before: Color,
    pub source: Color,
    pub after: Color,
}

#[derive(Debug)]
pub(super) struct PixelTrace {
    pub entries: Vec<Entry>,
    pub unsupported: BTreeMap<Unsupported, usize>,
    pub omitted: usize,
    pub result: Color,
}

/// Return None for a request outside the active clip. The address remains
/// absolute so the rasterizer evaluates the original geometry. Only the
/// requested pixel is writable. Rendering on transparent black first tests
/// actual coverage, including holes and same-color overdraw. For an effect
/// with internal sampling that probe is only its isolated output, never a
/// claim that a single source explains its composite. Replay over the real
/// predecessor as well, even after truncation, to keep later results exact.
pub(super) fn trace_pixel(
    display: &DisplayList,
    frame: &Framebuffer,
    (x, y): (i32, i32),
    budget: usize,
) -> Option<PixelTrace> {
    let clip = frame.clip();
    let col = u32::try_from(x).ok()?;
    let row = u32::try_from(y).ok()?;
    if !(clip.left()..clip.right()).contains(&col) || !(clip.top()..clip.bottom()).contains(&row) {
        return None;
    }
    let mut scratch = Framebuffer::new(col + 1, row + 1).expect("bounded by the requested surface");
    let mut trace = PixelTrace {
        entries: Vec::new(),
        unsupported: BTreeMap::new(),
        omitted: 0,
        result: BACKDROP,
    };
    scratch.render_clipped(Rect::new(x, y, 1, 1), |pixel| {
        for (index, command) in display.commands().iter().enumerate() {
            let effect = match command {
                DisplayCommand::ElementRect { .. } => continue,
                DisplayCommand::FillRect { .. } => Effect::Fill,
                DisplayCommand::DrawBorder { .. } => Effect::Border,
                DisplayCommand::DrawLine { .. } => Effect::Line,
                DisplayCommand::DrawPolyline { .. } => Effect::Polyline,
                DisplayCommand::DrawShadow { .. } => Effect::Unsupported(Unsupported::Shadow),
                DisplayCommand::FillGradient { .. } => Effect::Unsupported(Unsupported::Gradient),
                DisplayCommand::DrawText { .. } => Effect::Unsupported(Unsupported::Text),
                DisplayCommand::DrawImage { .. } => Effect::Unsupported(Unsupported::Image),
                _ => Effect::Unsupported(Unsupported::Unknown),
            };
            let single = DisplayList::from_commands(vec![command.clone()]);
            pixel.set_pixel(x, y, Color::TRANSPARENT);
            single.render_to(pixel);
            let source = pixel.get_pixel(x, y);
            if source.a == 0 {
                continue;
            }
            let before = trace.result;
            pixel.set_pixel(x, y, before);
            single.render_to(pixel);
            let after = pixel.get_pixel(x, y);
            trace.result = after;
            if let Effect::Unsupported(kind) = effect {
                *trace.unsupported.entry(kind).or_default() += 1;
            }
            if trace.entries.len() < budget.min(MAX_ENTRIES) {
                trace.entries.push(Entry {
                    index,
                    effect,
                    before,
                    source,
                    after,
                });
            } else {
                trace.omitted += 1;
            }
        }
    });
    tracing::info!(x, y, ?trace, "synthetic pixel");
    Some(trace)
}
