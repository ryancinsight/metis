use super::*;

#[test]
fn every_track_pixel_selects_nearest_tick_with_upward_ties() {
    let _trace = trace();
    let _case = info_span!("driver", case = "quantization").entered();
    let mut driver = info_span!("arrange").in_scope(|| NativeDriver::new(panel()).expect("driver"));
    let track = driver.application().controls().track(3).expect("track");
    let y = center(track).1;
    let span: i32 = track.width - 1;
    assert!(span >= 8);
    for x in 0..=span {
        info_span!("act", x).in_scope(|| {
            driver.click(track.x + x, y).expect("select");
        });
        info_span!("assert", x).in_scope(|| {
            // Independently minimize the absolute distance to all nine ticks.
            let index = (0_i32..=8)
                .rev()
                .min_by_key(|i| i32::abs(i * span - 8 * x))
                .expect("tick");
            assert_eq!(
                driver.application().controls().value(3),
                Some(Value::Level(5 * index - 20))
            );
        });
    }
}

#[test]
fn captured_drag_clamps_then_cancels_and_uses_signed_adjustments() {
    let _trace = trace();
    let _case = info_span!("driver", case = "drag").entered();
    let mut driver = info_span!("arrange").in_scope(|| NativeDriver::new(panel()).expect("driver"));
    let (x, y) = center(driver.application().controls().track(3).expect("track"));
    info_span!("act").in_scope(|| {
        driver
            .dispatch(&[
                down(x, y),
                WindowEvent::PointerMove { x: i32::MAX, y: -1 },
                WindowEvent::PointerCaptureLost,
                up(i32::MIN, y),
            ])
            .expect("drag");
        assert_eq!(
            driver.application().controls().value(3),
            Some(Value::Level(20))
        );
        driver
            .dispatch(&[
                action(3, AccessibilityAction::AdjustValue, Some(-3)),
                key(37, ModifierState::NONE, true),
            ])
            .expect("adjust");
        assert_eq!(
            driver.application().controls().value(3),
            Some(Value::Level(0))
        );
        driver
            .dispatch(&[
                key(35, ModifierState::NONE, false),
                key(39, ModifierState::NONE, true),
            ])
            .expect("end");
        assert_eq!(
            driver.application().controls().value(3),
            Some(Value::Level(20))
        );
        driver
            .dispatch(&[
                key(36, ModifierState::NONE, false),
                key(38, ModifierState::NONE, false),
            ])
            .expect("home and up");
    });
    info_span!("assert").in_scope(|| {
        assert_eq!(
            driver.application().controls().value(3),
            Some(Value::Level(-15))
        );
    });
}

#[test]
fn full_integer_range_keeps_subpixel_steps_and_rejects_off_grid_values() {
    let _trace = trace();
    let _case = info_span!("driver", case = "extremes").entered();
    let mut driver = info_span!("arrange").in_scope(|| {
        let slider = Slider::new(i32::MIN, i32::MAX, 1, 7).expect("full range");
        NativeDriver::new(
            Panel::new(
                320,
                200,
                "Limits",
                [Control::slider(3, "Ticks", slider)],
                reset,
            )
            .expect("panel"),
        )
        .expect("driver")
    });
    let track = driver.application().controls().track(3).expect("track");
    let (x, y) = center(track);
    info_span!("act").in_scope(|| {
        driver.click(x, y).expect("thumb");
        assert_eq!(
            driver.application().controls().value(3),
            Some(Value::Level(7))
        );
        driver
            .dispatch(&[down(x, y), up(i32::MIN, y)])
            .expect("minimum");
        assert_eq!(
            driver.application().controls().value(3),
            Some(Value::Level(i32::MIN))
        );
        driver
            .dispatch(&[down(track.x, y), up(i32::MAX, y)])
            .expect("maximum");
    });
    let _assert = info_span!("assert").entered();
    assert_eq!(
        driver.application().controls().value(3),
        Some(Value::Level(i32::MAX))
    );
    for (min, max, step, value) in [
        (5, 5, 1, 5),
        (5, -1, 1, 2),
        (0, 2, 0, 0),
        (-2, 2, 3, 1),
        (-2, 2, 2, 1),
        (-2, 2, 2, -4),
    ] {
        assert_eq!(
            Slider::new(min, max, step, value)
                .expect_err("invalid domain")
                .kind(),
            io::ErrorKind::InvalidInput
        );
    }
}

#[test]
fn stationary_thumb_keeps_a_keyboard_step_at_an_endpoint_column() {
    let _trace = trace();
    let _case = info_span!("driver", case = "subpixel").entered();
    let mut driver = info_span!("arrange").in_scope(|| {
        let slider = Slider::new(i32::MIN, i32::MAX, 1, i32::MIN).expect("full range");
        NativeDriver::new(
            Panel::new(
                320,
                200,
                "Limits",
                [Control::slider(3, "Ticks", slider)],
                reset,
            )
            .expect("panel"),
        )
        .expect("driver")
    });
    let track = driver.application().controls().track(3).expect("track");
    let y = center(track).1;
    info_span!("act").in_scope(|| {
        driver
            .dispatch(&[action(3, AccessibilityAction::AdjustValue, Some(1))])
            .expect("step");
        driver.click(track.x, y).expect("stationary");
    });
    let _assert = info_span!("assert").entered();
    assert_eq!(
        driver.application().controls().value(3),
        Some(Value::Level(i32::MIN + 1))
    );
    driver
        .dispatch(&[down(track.x, y), up(track.x - 1, y)])
        .expect("drag beyond start");
    assert_eq!(
        driver.application().controls().value(3),
        Some(Value::Level(i32::MIN))
    );
}
