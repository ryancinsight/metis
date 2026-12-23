use super::*;
use metis_platform::native::controls::Layout;

fn pages() -> Layout {
    Layout::tabs(
        1,
        "Preferences",
        [
            (
                "Details",
                Layout::row([
                    Control::text_input(2, "Name", ""),
                    Control::dropdown(3, "Mode", ["Auto", "Off"], 0),
                ]),
            ),
            (
                "Options",
                Layout::column([
                    Control::radio_group(4, "Theme", ["Day", "Night"], 1),
                    Control::button(5, "Reset"),
                ]),
            ),
        ],
        0,
    )
}

#[test]
fn tabs_switch_real_pages_and_preserve_inactive_values() {
    let _trace = trace();
    let _test = info_span!("tabs_switch_real_pages").entered();
    let mut driver = info_span!("arrange").in_scope(|| {
        NativeDriver::new(
            Panel::with_layout(620, 430, "Settings", pages(), |controls, c| {
                if c.id == 5 {
                    controls.set_text(2, "reset")?;
                    controls.set_selected(1, 0)?;
                    assert!(controls.set_selected(1, 2).is_err());
                    assert!(controls.set_selected(2, 1).is_err());
                }
                Ok(())
            })
            .expect("valid panel"),
        )
        .expect("install panel")
    });
    let plain_key = |code| key(code, ModifierState::NONE, false);
    info_span!("act").in_scope(|| {
        assert_eq!(driver.application().controls().bounds(4), None);
        driver
            .dispatch(&[plain_key(9), plain_key(9)])
            .expect("dispatch input");
        driver.type_text("Ada").expect("enter text");
        let (x, y) = center(
            driver
                .application()
                .controls()
                .option_bounds(1, 1)
                .expect("displayed option"),
        );
        driver.click(x, y).expect("click control");
        assert_eq!(driver.application().controls().focused(), Some(1));
        assert_eq!(driver.application().controls().bounds(2), None);
        assert_eq!(driver.frame().damage, Damage::Full);
        driver
            .dispatch(&[action(2, AccessibilityAction::Focus, None)])
            .expect("dispatch input");
        driver.type_text("ignored").expect("enter text");
        driver.dispatch(&[plain_key(37)]).expect("dispatch input");
        assert_eq!(driver.application().controls().text(2), Some("Ada"));
        driver
            .dispatch(&[plain_key(39), plain_key(9)])
            .expect("dispatch input");
        assert_eq!(driver.application().controls().focused(), Some(4));
        driver
            .dispatch(&[plain_key(9), plain_key(13)])
            .expect("dispatch input");
    });
    let _check = info_span!("assert").entered();
    let rows = driver.application().controls();
    assert_eq!(rows.text(2), Some("reset"));
    assert_eq!(rows.value(1), Some(Value::Selection(0)));
    assert_eq!(rows.focused(), None);
    assert_eq!(rows.bounds(5), None);
    assert!(rows.bounds(3).is_some());
}

#[test]
fn grid_tiles_uneven_widths_reflows_and_reuses_layout_without_shared_state() {
    let _trace = trace();
    let _test = info_span!("grid_tiles_uneven_widths").entered();
    let grid = info_span!("arrange").in_scope(|| {
        Layout::grid(
            3,
            [
                Control::checkbox(1, "Flag", false),
                Control::button(2, "Action"),
                Control::text_input(3, "Name", "New"),
                Control::switch(4, "Enabled", true),
            ],
        )
    });
    let make = |layout| {
        NativeDriver::new(Panel::with_layout(674, 450, "Grid", layout, reset).expect("valid panel"))
            .expect("valid panel")
    };
    let mut driver = make(grid.clone());
    let other = make(grid);
    let row = |i| {
        other
            .application()
            .controls()
            .bounds(i)
            .expect("visible control")
    };
    let (x, y) = center(row(1));
    info_span!("act").in_scope(|| driver.click(x, y).expect("click control"));
    let _check = info_span!("assert").entered();
    assert_eq!(row(1).x, 24);
    assert_eq!(row(3).x + row(3).width, 674 - 24);
    assert_eq!(row(2).x, row(1).x + row(1).width + 8);
    assert!(row(4).y >= row(3).y + row(3).height);
    assert_eq!(
        driver.application().controls().value(1),
        Some(Value::Checked(true))
    );
    assert_eq!(
        other.application().controls().value(1),
        Some(Value::Checked(false))
    );
    assert_eq!(driver.frame().damage, Damage::Region(row(1)));
    let after = driver.frame().rgba.to_vec();
    driver
        .dispatch(&[WindowEvent::Resized {
            width: 220,
            height: 450,
        }])
        .expect("dispatch input");
    let controls = driver.application().controls();
    for i in 1..4 {
        let a = controls.bounds(i).expect("visible control");
        let b = controls.bounds(i + 1).expect("visible control");
        assert_eq!(a.x, b.x);
        assert!(a.y + a.height <= b.y);
    }
    driver
        .dispatch(&[WindowEvent::Resized {
            width: 674,
            height: 450,
        }])
        .expect("dispatch input");
    assert_eq!(driver.frame().rgba, after);
}

#[test]
fn hidden_pages_still_validate_all_ids_and_container_arities() {
    let _trace = trace();
    let _test = info_span!("layout_validation").entered();
    let layouts = info_span!("arrange").in_scope(|| {
        [
            Layout::column([pages(), Control::button(5, "Collision").into()]),
            Layout::grid(0, [Control::button(1, "Invalid")]),
            Layout::row(Vec::<Control>::new()),
            Layout::tabs(1, "Bad", [("A", pages())], 1),
        ]
    });
    for layout in layouts {
        let result =
            info_span!("act").in_scope(|| Panel::with_layout(420, 420, "Invalid", layout, reset));
        info_span!("assert")
            .in_scope(|| assert!(matches!(result,Err(e) if e.kind()==io::ErrorKind::InvalidInput)));
    }
}

#[test]
fn wrapped_tab_cells_and_every_boundary_pixel_select_the_correct_page() {
    let _trace = trace();
    let _case = info_span!("tab_partition").entered();
    let mut driver = info_span!("arrange").in_scope(|| {
        NativeDriver::new(
            Panel::new(
                431,
                315,
                "Tabs",
                [Control::tabs(1, "Page", ["A", "B", "C", "D", "E"], 0)],
                reset,
            )
            .expect("panel"),
        )
        .expect("driver")
    });
    // At 96 DPI, 383 pixels divide into 127, 128 and 128, then a second band.
    for (index, (left, width)) in [(24, 127), (151, 128), (279, 128), (24, 127), (151, 128)]
        .into_iter()
        .enumerate()
    {
        let rect = driver
            .application()
            .controls()
            .option_bounds(1, index)
            .expect("tab");
        assert_eq!((rect.x, rect.width), (left, width));
        for x in [left, left + width - 1] {
            info_span!("act", x)
                .in_scope(|| driver.click(x, center(rect).1).expect("boundary click"));
            info_span!("assert", index).in_scope(|| {
                assert_eq!(
                    driver.application().controls().value(1),
                    Some(Value::Selection(index))
                );
            });
        }
    }
    let last = driver
        .application()
        .controls()
        .option_bounds(1, 4)
        .expect("last tab");
    driver.click(279, center(last).1).expect("empty cell");
    assert_eq!(
        driver.application().controls().value(1),
        Some(Value::Selection(4))
    );
}

#[cfg(all(feature = "desktop", any(target_os = "linux", target_os = "macos")))]
#[test]
fn tab_focus_identifies_the_selected_page_in_the_os_tree() {
    let _trace = trace();
    let mut driver = info_span!("arrange").in_scope(|| {
        NativeDriver::new(
            Panel::with_layout(620, 430, "Settings", pages(), |_, _| Ok(())).expect("valid panel"),
        )
        .expect("install panel")
    });
    for (code, label) in [(9, "Details"), (39, "Options"), (37, "Details")] {
        let update = info_span!("act", code).in_scope(|| {
            driver
                .dispatch(&[key(code, ModifierState::NONE, false)])
                .expect("key");
            driver
                .accessibility_tree()
                .expect("panel semantics")
                .to_accesskit()
        });
        info_span!("assert", label).in_scope(|| {
            let (_, list) = update
                .nodes
                .iter()
                .find(|(_, n)| n.label() == Some("Preferences"))
                .expect("page list");
            assert_eq!(list.role(), accesskit::Role::TabList);
            assert_eq!(list.children().len(), 2);
            for expected in ["Details", "Options"] {
                let (id, node) = update
                    .nodes
                    .iter()
                    .find(|(_, n)| n.label() == Some(expected))
                    .expect("page");
                assert!(list.children().contains(id));
                assert_eq!(node.role(), accesskit::Role::Tab);
                assert_eq!(node.is_selected(), Some(label == expected));
                assert_eq!(update.focus == *id, label == expected);
            }
        });
    }
}
