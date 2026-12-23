//! Prefix sums are the independent specification, including partial rows.
use metis_core::{ErrorCode, input::Key};
use metis_frontend::list::{ListError, Viewport};
use metis_ui_lang::ComputedStyle;
use std::{cell::Cell, rc::Rc};
use tracing::info_span;

fn trace() -> tracing::subscriber::DefaultGuard {
    tracing::subscriber::set_default(
        tracing_subscriber::fmt()
            .with_test_writer()
            .with_span_events(tracing_subscriber::fmt::format::FmtSpan::FULL)
            .finish(),
    )
}
#[test]
fn prefix_oracle_for_every_small_viewport_and_integer_edges() {
    let _trace = trace();
    let _case = info_span!("window_oracle").entered();
    for code in 0..81 {
        let rows = info_span!("arrange", code).in_scope(|| {
            (0..4)
                .map(|i| (i, 1 + code / 3_u32.pow(i) % 3))
                .collect::<Vec<_>>()
        });
        let total = rows.iter().map(|r| u64::from(r.1)).sum::<u64>();
        let mut list = Viewport::new(0);
        list.replace(rows.iter().copied())
            .expect("valid list fixture");
        for height in (0..=13).chain([u32::MAX]) {
            list.resize(height);
            for request in (0..=total + 1).chain([u64::MAX]) {
                let frame = info_span!("act", height, request).in_scope(|| {
                    list.scroll_to(request);
                    list.frame(|&k| Ok::<_, ()>(k)).expect("valid list fixture")
                });
                let _check = info_span!("assert", height, request).entered();
                let offset = request.min(total.saturating_sub(u64::from(height)));
                let mut y = 0;
                let mut expected = Vec::new();
                for &(key, h) in &rows {
                    let end = y + u64::from(h);
                    if height != 0 && end > offset && y < offset + u64::from(height) {
                        expected.push((
                            key,
                            i64::try_from(y).expect("small prefix")
                                - i64::try_from(offset).expect("small offset"),
                            h,
                        ));
                    }
                    y = end;
                }
                let actual = frame
                    .rows()
                    .map(|r| (*r.binding, r.top, r.extent))
                    .collect::<Vec<_>>();
                assert_eq!(frame.offset(), offset);
                assert_eq!(actual, expected);
                if let Some(first) = expected.first() {
                    assert_eq!(
                        frame.before(),
                        offset
                            .checked_add_signed(first.1)
                            .expect("valid list fixture")
                    );
                }
                assert_eq!(
                    frame.before()
                        + frame.after()
                        + actual.iter().map(|r| u64::from(r.2)).sum::<u64>(),
                    total
                );
            }
        }
    }
}

#[test]
fn invalid_changes_are_atomic_and_measurement_preserves_the_anchor() {
    let _trace = trace();
    let _case = info_span!("changed_rows").entered();
    let mut v = info_span!("arrange").in_scope(|| {
        let mut v = Viewport::<_, ()>::new(5);
        v.replace([('a', 7), ('b', 10), ('c', 9), ('d', 13)])
            .expect("valid list fixture");
        v.scroll_to(12);
        v.key(Key::ArrowDown);
        v
    });
    info_span!("act").in_scope(|| {
        assert_eq!(v.replace([('a', 3), ('a', 4)]), Err(ListError::Duplicate));
        assert_eq!(v.replace([('a', 0)]), Err(ListError::Extent));
        assert_eq!(v.measure(&'a', 65_537), Err(ListError::Extent));
        assert_eq!(v.measure(&'q', 1), Err(ListError::Missing));
    });
    let _s = info_span!("assert").entered();
    assert_eq!(v.selected(), Some(&'b'));
    assert_eq!(v.offset(), 12);
    v.measure(&'a', 11).expect("valid list fixture");
    assert_eq!(v.offset(), 16);
    v.measure(&'b', 3).expect("valid list fixture");
    assert_eq!(v.offset(), 13);
    v.replace([('d', 13), ('b', 3), ('c', 9)])
        .expect("valid list fixture");
    assert_eq!(v.offset(), 15);
    v.replace([('d', 13), ('c', 9)])
        .expect("valid list fixture");
    assert_eq!(v.offset(), 13);
    assert!(v.selected().is_none());
    v.replace([('d', 13)]).expect("valid list fixture");
    assert_eq!(v.offset(), 0);
    v.scroll_by(i64::MAX);
    assert_eq!(v.offset(), 8);
    v.scroll_by(i64::MIN);
    assert_eq!(v.offset(), 0);
    assert_eq!(
        ComputedStyle::parse("overflow: scroll")
            .expect_err("strict software overflow")
            .code,
        ErrorCode::InvalidCssStyle
    );
}

#[test]
fn failed_mount_releases_staging_and_retry_keeps_surviving_bindings() {
    let _trace = trace();
    let _case = info_span!("binding_failure").entered();
    let (mut v, owner) = info_span!("arrange").in_scope(|| {
        let mut v = Viewport::new(1);
        v.replace([(9, 1), (8, 1), (7, 1)])
            .expect("valid list fixture");
        let owner = Rc::new(Cell::new(0));
        v.frame(|_| Ok::<_, ()>(owner.clone()))
            .expect("valid list fixture");
        v.resize(3);
        (v, owner)
    });
    let failed = info_span!("act").in_scope(|| {
        v.frame(|k| match *k {
            8 => Ok(owner.clone()),
            7 => Err("refused"),
            _ => panic!("rebuilt survivor"),
        })
        .err()
    });
    let _s = info_span!("assert").entered();
    assert_eq!(failed, Some("refused"));
    assert_eq!(Rc::strong_count(&owner), 2);
    let mut made = Vec::new();
    let frame = v
        .frame(|k| {
            made.push(*k);
            Ok::<_, ()>(owner.clone())
        })
        .expect("valid list fixture");
    assert_eq!(made, [8, 7]);
    assert_eq!(frame.rows().count(), 3);
    assert_eq!(Rc::strong_count(&owner), 4);
    v.resize(0);
    assert_eq!(Rc::strong_count(&owner), 1);
}

#[test]
fn hidden_origin_and_end_clamp_survive_edits_and_reopening() {
    let _trace = trace();
    let _case = info_span!("hidden_viewport").entered();
    let mut list = info_span!("arrange").in_scope(|| {
        let mut list = Viewport::<_, ()>::new(0);
        list.replace([(3, 8), (9, 10)]).expect("two keys");
        list.scroll_to(11);
        list
    });
    info_span!("act").in_scope(|| {
        list.replace([(1, 16), (3, 8), (9, 10)]).expect("prepend");
        list.measure(&3, 5).expect("known row");
    });
    let _check = info_span!("assert").entered();
    assert_eq!(list.offset(), 24);
    assert_eq!(
        list.frame::<()>(|_| panic!("invisible"))
            .expect("empty frame")
            .rows()
            .len(),
        0
    );
    list.scroll_to(u64::MAX);
    list.measure(&9, 17).expect("grow final row");
    assert_eq!(list.offset(), 38);
    list.replace([(1, 16), (9, 21)]).expect("retire row");
    assert_eq!(list.offset(), 37);
    list.resize(7);
    assert_eq!(list.offset(), 30);
    assert!(list.key(Key::ArrowUp));
    assert_eq!(list.selected(), Some(&9));
    assert!(list.key(Key::ArrowUp));
    assert_eq!(list.selected(), Some(&1));
    assert!(list.offset() < 16);
    let frame = list.frame(|_| Ok::<_, ()>(())).expect("visible frame");
    let mut surface = metis_platform::Framebuffer::new(1, 6).expect("short surface");
    assert_eq!(
        frame
            .paint(&mut surface, |_, _, _| panic!("oversize draw"))
            .expect_err("oversize")
            .code,
        ErrorCode::LayoutOverflow
    );
}

#[test]
fn exhausted_store_rolls_back_the_frame_and_recovers_after_resize() {
    use metis_frontend::reactive::{MAX_SUBSCRIBERS, Store, Writable};
    let _trace = trace();
    let _test = info_span!("subscription_limit").entered();
    let (mut list, store, seen) = info_span!("arrange").in_scope(|| {
        let height = u32::try_from(MAX_SUBSCRIBERS + 1).expect("bounded subscribers");
        let mut list = Viewport::new(height);
        list.replace((0..height).map(|k| (k, 1)))
            .expect("unit strides");
        (list, Writable::new(0), Rc::new(Cell::new(0)))
    });
    let bind = |&key: &u32| {
        let count = Rc::clone(&seen);
        let sub = store.subscribe(move |version| {
            if *version > 0 {
                count.set(count.get() + 1);
            }
        });
        sub.is_active().then_some(sub).ok_or(key)
    };
    let limit = u32::try_from(MAX_SUBSCRIBERS).expect("finite limit");
    let failed = info_span!("act").in_scope(|| list.frame(bind).err());
    let _check = info_span!("assert").entered();
    assert_eq!(failed, Some(limit));
    assert_eq!(store.subscriber_count(), 0);
    list.resize(limit);
    assert_eq!(
        list.frame(bind).expect("at limit").rows().len(),
        MAX_SUBSCRIBERS
    );
    list.scroll_by(1);
    let frame = list.frame(bind).expect("departure frees slot before entry");
    assert!(frame.rows().map(|row| *row.key).eq(1..=limit));
    store.set(1).expect("publish");
    assert_eq!(seen.get(), MAX_SUBSCRIBERS);
    list.resize(0);
    assert_eq!(store.subscriber_count(), 0);
}
