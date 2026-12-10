use super::super::{Color, Damage, Framebuffer, Rect};

#[test]
fn padded_backing_keeps_both_updates_and_matches_full_repaint() {
    let mut frame = Framebuffer::new(3, 2).expect("small frame");
    frame.pixels_mut().copy_from_slice(&[
        0xff01_0203,
        0x8040_80c0,
        0x0004_0506,
        0xff07_0809,
        0xff0a_0b0c,
        0xff0d_0e0f,
    ]);
    let mut backing = [0x11; 31];
    frame
        .write_rgba8(&mut backing, 17, Damage::Full)
        .expect("padded plane");
    assert_eq!(
        backing,
        [
            1, 2, 3, 255, 64, 128, 192, 128, 4, 5, 6, 0, 17, 17, 17, 17, 17, 7, 8, 9, 255, 10, 11,
            12, 255, 13, 14, 15, 255, 17, 17
        ]
    );

    frame.set_pixel(0, 0, Color::rgba(20, 21, 22, 23));
    frame
        .write_rgba8(&mut backing, 17, Damage::Region(Rect::new(-2, -2, 3, 3)))
        .expect("clip to first pixel");
    frame.set_pixel(2, 1, Color::rgba(80, 81, 82, 83));
    frame
        .write_rgba8(
            &mut backing,
            17,
            Damage::Region(Rect::new(2, 1, i32::MAX, i32::MAX)),
        )
        .expect("clip to final pixel without overflow");

    let mut fresh = [17; 31];
    // Narrowing the application's render clip does not narrow a redraw.
    frame.render_clipped(Rect::new(50, 50, 1, 1), |frame| {
        frame
            .write_rgba8(&mut fresh, 17, Damage::Full)
            .expect("full redraw");
    });
    assert_eq!(backing, fresh);
    assert_eq!(&fresh[..4], &[20, 21, 22, 23]);
    assert_eq!(&fresh[25..29], &[80, 81, 82, 83]);
    assert_eq!(&fresh[12..17], &[17; 5]);
    assert_eq!(&fresh[29..], &[17; 2]);

    let mut tight = [0; 24];
    frame
        .write_rgba8(&mut tight, 12, Damage::Full)
        .expect("contiguous redraw");
    assert_eq!(&tight[..12], &fresh[..12]);
    assert_eq!(&tight[12..], &fresh[17..29]);
}

#[test]
fn tight_copy_rejects_short_storage_and_preserves_suffix() {
    let mut frame = Framebuffer::new(1, 2).expect("small frame");
    frame.clear(Color::rgba(1, 2, 3, 4));
    assert_eq!(frame.rgba8_byte_count(), 8);
    let mut buffer = [17; 9];
    assert!(frame.write_rgba8_tight(&mut buffer[..7]).is_err());
    assert_eq!(buffer, [17; 9]);
    frame.write_rgba8_tight(&mut buffer).expect("tight backing");
    assert_eq!(buffer, [1, 2, 3, 4, 1, 2, 3, 4, 17]);
}

#[test]
fn invalid_layout_errors_and_empty_damage_do_not_mutate_backing() {
    let mut frame = Framebuffer::new(3, 2).expect("small frame");
    frame.clear(Color::WHITE);
    let mut bytes = [55; 24];
    for stride in [0, 11, 13, usize::MAX] {
        assert!(frame.write_rgba8(&mut bytes, stride, Damage::Full).is_err());
        assert_eq!(bytes, [55; 24]);
    }
    assert!(
        frame
            .write_rgba8(&mut bytes[..23], 12, Damage::Unchanged)
            .is_err()
    );
    assert_eq!(bytes, [55; 24]);

    for damage in [
        Damage::Unchanged,
        Damage::Region(Rect::new(-4, -4, 1, 1)),
        Damage::Region(Rect::new(i32::MAX, i32::MAX, i32::MAX, i32::MAX)),
        Damage::Region(Rect::new(1, 0, i32::MIN, 2)),
        Damage::Region(Rect::new(1, 0, 2, -1)),
    ] {
        frame
            .write_rgba8(&mut bytes, 12, damage)
            .expect("valid backing");
        assert_eq!(bytes, [55; 24]);
    }
}

#[test]
fn region_matches_independent_coordinate_oracle_for_all_small_rectangles() {
    const STRIDE: usize = 23;
    let mut frame = Framebuffer::new(5, 3).expect("small frame");
    for (index, pixel) in frame.pixels_mut().iter_mut().enumerate() {
        let v = u32::try_from(index).expect("small index");
        *pixel = ((v * 13) << 24) | ((v * 7) << 16) | ((v * 11) << 8) | (v * 17);
    }
    for y in -4..6 {
        for x in -6..8 {
            for height in -1..7 {
                for width in -1..9 {
                    let rect = Rect::new(x, y, width, height);
                    let mut actual = [251; STRIDE * 3];
                    frame
                        .write_rgba8(&mut actual, STRIDE, Damage::Region(rect))
                        .expect("valid backing");
                    let mut expected = [251; STRIDE * 3];
                    for row in 0..3 {
                        for col in 0..5 {
                            if x <= col && col < x + width && y <= row && row < y + height {
                                let i = usize::try_from(row).expect("row") * STRIDE
                                    + usize::try_from(col).expect("column") * 4;
                                let v = u8::try_from(row * 5 + col).expect("fixture");
                                expected[i..i + 4].copy_from_slice(&[
                                    v * 7,
                                    v * 11,
                                    v * 17,
                                    v * 13,
                                ]);
                            }
                        }
                    }
                    assert_eq!(actual, expected, "{rect:?}");
                }
            }
        }
    }
}
