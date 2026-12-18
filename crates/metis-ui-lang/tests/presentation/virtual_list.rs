//! Public list windows at extreme offsets and margins.
use super::trace;

#[test]
fn mixed_extents_match_the_visible_interval_after_a_long_jump() {
    use metis_ui_lang::{ScrollAlign, VirtualList};
    let _trace = trace();
    let _case = tracing::info_span!("mixed_extents", rows = 20_000, viewport = 500).entered();
    let list = tracing::info_span!("arrange").in_scope(|| {
        // Give each row its following 4 px gap, except for the last.
        let mut extents = [28, 52, 100, 40, 76].repeat(4_000);
        *extents.last_mut().expect("last row") -= 4;
        VirtualList::variable(&extents).expect("valid extents")
    });
    let (offset, window) = tracing::info_span!("act").in_scope(|| {
        let offset = list
            .scroll_to(18_000, 500, 0, ScrollAlign::Start)
            .expect("row");
        (offset, list.window(offset, 500))
    });
    tracing::info_span!("assert").in_scope(|| {
        // 3600 blocks precede the row. The last 204 px show four more
        // rows (180 px through the third, 220 through the fourth).
        assert_eq!(list.total_extent(), 4_000 * 296 - 4);
        assert_eq!(offset, 3_600 * 296);
        assert_eq!(window.items, 18_000..18_009);
        assert_eq!((window.start, window.end), (offset, offset + 516));
    });
}

#[test]
fn overscan_preserves_the_viewport_at_the_integer_boundary() {
    use metis_ui_lang::VirtualList;
    let _trace = trace();
    let _case = tracing::info_span!("overscan", rows = 3, viewport = 1).entered();
    // At offset 17, the middle row alone intersects [17, 18).
    // Any positive margin must cover the two neighbours exactly once.
    for margin in [0, 1, 3, usize::MAX - 2, usize::MAX - 1, usize::MAX] {
        let list = tracing::info_span!("arrange", margin).in_scope(|| {
            VirtualList::uniform(3, 17)
                .expect("valid list")
                .with_overscan(margin)
        });
        let window = tracing::info_span!("act", margin).in_scope(|| list.window(17, 1));
        tracing::info_span!("assert", margin).in_scope(|| {
            let expected = if margin == 0 { 1..2 } else { 0..3 };
            assert_eq!(window.items, expected);
            assert_eq!(window.offset, 17);
        });
    }
}

#[test]
fn overscan_matches_linear_prefixes_for_both_storage_modes() {
    use metis_ui_lang::{VirtualList, VisibleWindow};
    let _trace = trace();
    for heights in [&[3, 3, 3, 3][..], &[0, 2, 0, 4, 0], &[0, 0], &[]] {
        let _case = tracing::info_span!("list", ?heights).entered();
        let (lists, prefix) = tracing::info_span!("arrange").in_scope(|| {
            let mut lists = vec![VirtualList::variable(heights).expect("valid heights")];
            if heights.iter().all(|&h| h == 3) {
                lists.push(VirtualList::uniform(heights.len(), 3).expect("uniform"));
            }
            let mut prefix = vec![0_u64];
            let mut total = 0_u64;
            for &h in heights {
                total += u64::from(h);
                prefix.push(total);
            }
            (lists, prefix)
        });
        let total = prefix[heights.len()];
        for viewport in [0, 1, 4, u32::MAX] {
            for requested in (0..=total).chain([u64::MAX]) {
                let offset = requested.min(total.saturating_sub(u64::from(viewport)));
                let first = prefix[1..].iter().take_while(|&&p| p <= offset).count();
                let stop = offset + u64::from(viewport);
                // Locate the last covered pixel by walking actual positive spans.
                let last = prefix.windows(2).rposition(|span| {
                    span[0] < span[1] && span[0] < stop && span[1] > offset && viewport > 0
                });
                for margin in [0, 1, 2, usize::MAX - 2, usize::MAX - 1, usize::MAX] {
                    // Cap by the size of the input before doing any reference arithmetic.
                    let pad = margin.min(heights.len());
                    let items = last.map_or(first..first, |i| {
                        first.saturating_sub(pad)..(i + 1 + pad).min(heights.len())
                    });
                    let expected = VisibleWindow {
                        start: prefix[items.start],
                        end: prefix[items.end],
                        items,
                        offset,
                    };
                    for list in &lists {
                        let actual = tracing::info_span!("act", requested, viewport, margin)
                            .in_scope(|| {
                                list.clone()
                                    .with_overscan(margin)
                                    .window(requested, viewport)
                            });
                        tracing::info_span!("assert").in_scope(|| assert_eq!(actual, expected));
                    }
                }
            }
        }
    }
}

#[test]
fn tall_viewport_stops_at_the_last_nonempty_row_before_overscan() {
    use metis_ui_lang::{VirtualList, VisibleWindow};
    let _trace = trace();
    let list = tracing::info_span!("arrange")
        .in_scope(|| VirtualList::variable(&[0, 2, 0, 4, 0]).expect("valid heights"));
    let actual = tracing::info_span!("act").in_scope(|| list.window(0, 7));
    tracing::info_span!("assert").in_scope(|| {
        assert_eq!(
            actual,
            VisibleWindow {
                items: 1..4,
                start: 0,
                end: 6,
                offset: 0
            }
        );
    });
}
