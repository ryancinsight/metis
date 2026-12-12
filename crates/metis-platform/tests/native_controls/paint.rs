use super::*;

#[test]
fn partial_damage_matches_fresh_render_and_idle_preserves_every_byte() {
    let _trace = trace();
    let _case = info_span!("driver", case = "pixels").entered();
    let mut driver = info_span!("arrange").in_scope(|| NativeDriver::new(panel()).expect("driver"));
    let bounds = driver.application().controls().bounds(1).expect("bounds");
    let (x, y) = center(bounds);
    let before = driver.frame().rgba.to_vec();
    info_span!("act").in_scope(|| driver.click(x, y).expect("click"));
    let _assert = info_span!("assert").entered();
    assert_eq!(driver.frame().damage, Damage::Region(bounds));
    assert_ne!(driver.frame().rgba, before);
    for (i, (new, old)) in driver
        .frame()
        .rgba
        .chunks_exact(4)
        .zip(before.chunks_exact(4))
        .enumerate()
    {
        if !bounds.contains(
            i32::try_from(i % 400).expect("x"),
            i32::try_from(i / 400).expect("y"),
        ) {
            assert_eq!(new, old);
        }
    }
    let after = driver.frame().rgba.to_vec();
    driver.dispatch(&[]).expect("idle");
    assert_eq!(driver.frame().damage, Damage::Unchanged);
    assert_eq!(driver.frame().rgba, after);
    for (width, height) in [(410, 420), (400, 420)] {
        driver
            .dispatch(&[WindowEvent::Resized { width, height }])
            .expect("resize");
        assert_eq!(driver.frame().damage, Damage::Full);
    }
    assert_eq!(driver.frame().rgba, after);
    let frame = driver.application().framebuffer();
    for (rgba, pixel) in after.chunks_exact(4).zip(frame.pixels()) {
        let [alpha, red, green, blue] = pixel.to_be_bytes();
        assert_eq!(rgba, [red, green, blue, alpha]);
    }
}

#[test]
fn scaling_reflows_rows_and_resize_cancels_press() {
    let _trace = trace();
    let _case = info_span!("driver", case = "layout").entered();
    let mut driver = info_span!("arrange").in_scope(|| NativeDriver::new(panel()).expect("driver"));
    let row = driver.application().controls().bounds(1).expect("row");
    let (x, y) = center(row);
    info_span!("act").in_scope(|| {
        driver
            .dispatch(&[
                down(x, y),
                WindowEvent::DpiChanged { dpi: 192 },
                WindowEvent::Resized {
                    width: 800,
                    height: 840,
                },
                up(x * 2, y * 2),
            ])
            .expect("scale");
    });
    let _assert = info_span!("assert").entered();
    let doubled = Rect::new(2 * row.x, 2 * row.y, 2 * row.width, 2 * row.height);
    assert_eq!(driver.application().controls().bounds(1), Some(doubled));
    assert_eq!(
        driver.application().controls().value(1),
        Some(Value::Checked(false))
    );
    driver.click(2 * x, 2 * y).expect("scaled press");
    assert_eq!(
        driver.application().controls().value(1),
        Some(Value::Checked(true))
    );
    driver
        .dispatch(&[
            WindowEvent::Resized {
                width: 220,
                height: 150,
            },
            key(9, ModifierState::SHIFT, false),
        ])
        .expect("scroll");
    let last = driver.application().controls().bounds(4).expect("last");
    assert!(last.y >= 0 && last.y + last.height <= 150);
    assert_eq!(driver.application().controls().focused(), Some(4));
}
