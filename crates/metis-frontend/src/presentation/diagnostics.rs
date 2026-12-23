//! Synthetic software diagnostics for #715 and #716. Only compiled into the unit-test binary.
mod cost;
mod form;
mod pixel;
mod redraw;
pub(super) mod reference;
mod retained;
mod sequence;

pub(super) use cost::Builds;

pub(super) fn tracing_guard() -> tracing::subscriber::DefaultGuard {
    tracing::subscriber::set_default(
        tracing_subscriber::fmt()
            .with_test_writer()
            .with_span_events(tracing_subscriber::fmt::format::FmtSpan::FULL)
            .finish(),
    )
}

/// Called only on failure, in place of dumping two entire software planes.
/// The reference comes from the same extent as the retained surface.
pub(super) fn mismatch(
    list: &metis_ui_lang::DisplayList,
    retained: &metis_platform::Framebuffer,
    fresh: &metis_platform::Framebuffer,
) -> String {
    let index = retained
        .pixels()
        .iter()
        .zip(fresh.pixels())
        .position(|(a, b)| a != b)
        .expect("unequal same-sized frames");
    let width = usize::try_from(retained.width()).expect("frame width");
    let x = i32::try_from(index % width).expect("column");
    let y = i32::try_from(index / width).expect("row");
    let trace = pixel::trace_pixel(list, retained, (x, y), pixel::MAX_ENTRIES);
    format!(
        "({x},{y}) retained {:?}, fresh {:?}, {trace:?}",
        retained.get_pixel(x, y),
        fresh.get_pixel(x, y)
    )
}
