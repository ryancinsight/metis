//! Compare a real subscription-owning viewport to a full ordered prefix traversal.
use crate::text::bar_alpha;
use metis_frontend::{
    list::{Frame, ListError, Viewport},
    reactive::{Store, Subscription, Writable},
};
use metis_platform::{
    Color, Framebuffer, Rect,
    typeface::{GlyphWeight, TextSize, TextStyle, draw_text},
};
use std::{cell::RefCell, collections::BTreeMap, rc::Rc};

struct Binding {
    serial: usize,
    _subscription: Subscription,
}

type List = Viewport<u16, Binding>;
type VisibleRow = (u16, usize, i64, u32, bool);

struct Audit {
    revision: Writable<usize>,
    calls: Rc<RefCell<Vec<(u16, usize)>>>,
    live: BTreeMap<u16, usize>,
    built: usize,
    pixels: usize,
}

impl Audit {
    fn inspect(
        &mut self,
        list: &mut List,
        rows: &[(u16, u32)],
        offset: u64,
        height: u32,
        selected: Option<u16>,
    ) {
        assert_eq!(list.offset(), offset);
        assert_eq!(list.height(), height);
        assert_eq!(list.selected().copied(), selected);
        let mut serial = self.built;
        let mut next = BTreeMap::new();
        let mut expected = Vec::new();
        let (mut before, mut after, mut top) = (0, 0, 0);
        for (index, &(key, h)) in rows.iter().enumerate() {
            let bottom = top + u64::from(h);
            if bottom <= offset {
                before += u64::from(h);
            } else if height != 0 && top < offset + u64::from(height) {
                let serial = self.live.get(&key).copied().unwrap_or_else(|| {
                    self.built += 1;
                    self.built
                });
                next.insert(key, serial);
                expected.push((
                    key,
                    index,
                    i64::try_from(top).expect("prefix") - i64::try_from(offset).expect("origin"),
                    h,
                    selected == Some(key),
                ));
            } else {
                after += u64::from(h);
            }
            top = bottom;
        }
        // Departures must have unsubscribed before any replacement is acquired.
        assert_eq!(
            self.revision.subscriber_count(),
            self.live.keys().filter(|k| next.contains_key(k)).count()
        );
        let frame = list
            .frame(|&key| {
                serial += 1;
                let id = serial;
                let calls = Rc::clone(&self.calls);
                let subscription = self
                    .revision
                    .subscribe(move |_| calls.borrow_mut().push((key, id)));
                subscription
                    .is_active()
                    .then_some(Binding {
                        serial: id,
                        _subscription: subscription,
                    })
                    .ok_or(key)
            })
            .expect("visible slots available");
        assert_eq!(frame.row_count(), rows.len());
        assert_eq!(frame.total_extent(), top);
        assert_eq!((frame.before(), frame.after()), (before, after));
        assert_eq!(serial, self.built);
        let actual = frame
            .rows()
            .map(|r| {
                assert_eq!(r.binding.serial, next[r.key]);
                (*r.key, r.index, r.top, r.extent, r.selected)
            })
            .collect::<Vec<_>>();
        assert_eq!(actual, expected);

        // Initial subscription delivery is synchronous. Count the next revision only.
        self.calls.borrow_mut().clear();
        assert!(self.revision.update(|v| *v += 1).expect("revision"));
        let mut calls = self.calls.take();
        calls.sort_unstable();
        assert!(calls.into_iter().eq(next.iter().map(|(&k, &s)| (k, s))));
        self.live = next;
        self.pixels += verify_paint(&frame, &expected, height);
    }
}

fn verify_paint(frame: &Frame<'_, u16, Binding>, expected: &[VisibleRow], height: u32) -> usize {
    let mut surface = Framebuffer::new(48, height + 7).expect("surface with guard rows");
    let guard = Color::rgb(237, 93, 191);
    surface.clear(guard);
    let h = i32::try_from(height).expect("viewport height");
    let full = surface.clip();
    let style = TextStyle::new(Color::BLACK, TextSize::new(31.25).expect("font size"));
    surface.render_clipped(Rect::new(8, 2, 33, h + 2), |target| {
        let damage = target.clip();
        let mut visited = Vec::new();
        frame
            .paint(target, |fb, row, rect| {
                let [red, green] = row.key.to_be_bytes();
                fb.clear(Color::rgb(red, green, if row.selected { 17 } else { 221 }));
                draw_text(fb, 5, rect.y, "|", style);
                visited.push((*row.key, rect));
            })
            .expect("paint inside damage");
        assert_eq!(target.clip(), damage);
        assert!(
            visited
                .into_iter()
                .eq(expected.iter().map(|&(key, _, top, extent, _)| {
                    (
                        key,
                        Rect::new(
                            0,
                            i32::try_from(top).expect("top"),
                            48,
                            i32::try_from(extent).expect("stride"),
                        ),
                    )
                }))
        );
    });
    assert_eq!(surface.clip(), full);
    let mut rgba = vec![0; 48 * usize::try_from(h + 7).expect("surface height") * 4];
    surface
        .write_rgba8_tight(&mut rgba)
        .expect("RGBA presentation");
    for (index, actual) in rgba.chunks_exact(4).enumerate() {
        let x = i32::try_from(index % 48).expect("column");
        let y = i32::try_from(index / 48).expect("row");
        let mut pixel = [237, 93, 191, 255];
        if (8..41).contains(&x)
            && (2..h).contains(&y)
            && let Some(&(key, _, top, _, selected)) =
                expected.iter().find(|&&(_, _, origin, extent, _)| {
                    (origin..origin + i64::from(extent)).contains(&i64::from(y))
                })
        {
            let alpha = bar_alpha(
                x - 5,
                y - i32::try_from(top).expect("origin"),
                32,
                0,
                GlyphWeight::Regular,
            );
            // Black ink over an opaque row leaves each channel multiplied by 1-coverage.
            let channel = |value: u16| {
                u8::try_from((value * u16::from(255 - alpha) + 127) / 255).expect("channel")
            };
            pixel = [
                channel(key / 256),
                channel(key % 256),
                channel(if selected { 17 } else { 221 }),
                255,
            ];
        }
        assert_eq!(actual, pixel, "offset {} pixel ({x},{y})", frame.offset());
    }
    rgba.len() / 4
}

pub fn check() {
    let mut rows: Vec<_> = (0..20_000_u16)
        .map(|k| {
            (
                k,
                [24, 48, 96, 36, 72][usize::from(k % 5)] + if k == 19_999 { 0 } else { 4 },
            )
        })
        .collect();
    let mut list = List::new(500);
    list.replace(rows.iter().copied()).expect("source order");
    let mut audit = Audit {
        revision: Writable::new(0),
        calls: Rc::default(),
        live: BTreeMap::new(),
        built: 0,
        pixels: 0,
    };
    audit.inspect(&mut list, &rows, 0, 500, None);
    assert_eq!(audit.built, 9);
    assert_eq!(list.total_extent(), 1_183_996);
    // Five rows span 296 pixels, so the 3600th group starts at 1,065,600.
    list.scroll_to(1_065_600);
    audit.inspect(&mut list, &rows, 1_065_600, 500, None);
    assert_eq!(audit.built, 18);
    #[cfg(not(target_arch = "wasm32"))]
    {
        use metis_platform::native::{ModifierState, WindowEvent};
        assert!(list.input(&WindowEvent::PointerWheel {
            x: 11,
            y: 10,
            delta_x: 0,
            delta_y: -13,
            modifiers: ModifierState::NONE
        }));
        assert!(list.input(&WindowEvent::KeyDown {
            virtual_key: 0x28,
            repeated: false,
            modifiers: ModifierState::NONE
        })); // VK_DOWN
    }
    #[cfg(target_arch = "wasm32")]
    {
        list.scroll_by(13);
        assert!(list.key(metis_core::input::Key::ArrowDown));
    }
    let anchor = Some(18_000);
    audit.inspect(&mut list, &rows, 1_065_613, 500, anchor);
    assert_eq!(audit.built, 18);
    assert_eq!(list.replace([(4, 1), (4, 3)]), Err(ListError::Duplicate));
    assert_eq!(list.measure(&18_000, 0), Err(ListError::Extent));
    assert_eq!(list.measure(&18_000, 65_537), Err(ListError::Extent));
    assert_eq!(list.measure(&20_000, 7), Err(ListError::Missing));
    audit.inspect(&mut list, &rows, 1_065_613, 500, anchor);

    rows.insert(0, (20_000, 53));
    rows.swap(18_002, 18_003);
    list.replace(rows.iter().copied())
        .expect("prepend and reorder");
    audit.inspect(&mut list, &rows, 1_065_666, 500, anchor);
    rows[0].1 = 64;
    list.measure(&20_000, 64).expect("earlier row grows by 11");
    audit.inspect(&mut list, &rows, 1_065_677, 500, anchor);
    rows[18_001].1 = 10;
    list.measure(&18_000, 10).expect("inset 13 clamps to 9");
    audit.inspect(&mut list, &rows, 1_065_673, 500, anchor);
    assert_eq!(rows.remove(18_001), (18_000, 10));
    list.replace(rows.iter().copied()).expect("remove anchor");
    audit.inspect(&mut list, &rows, 1_065_664, 500, None);
    list.scroll_by(i64::MAX);
    audit.inspect(&mut list, &rows, 1_183_996 + 64 - 28 - 500, 500, None);
    list.resize(0);
    audit.inspect(&mut list, &rows, 1_183_996 + 64 - 28 - 500, 0, None);
    list.replace([]).expect("empty");
    list.resize(500);
    audit.inspect(&mut list, &[], 0, 500, None);
    assert_eq!(audit.revision.subscriber_count(), 0);
    tracing::info!(
        frames = audit.revision.get(),
        mounts = audit.built,
        pixels = audit.pixels,
        subscriptions = audit.revision.subscriber_count(),
        "keyed presentation verified"
    );
}
