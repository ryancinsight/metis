use super::*;

#[test]
fn dropdown_preview_cancel_and_commit_have_distinct_outcomes() {
    let _trace = trace();
    let _test = info_span!("dropdown_preview_cancel_and_commit").entered();
    let changes = Rc::new(RefCell::new(Vec::new()));
    let record = changes.clone();
    let mut driver = info_span!("arrange").in_scope(|| {
        NativeDriver::new(
            Panel::new(
                420,
                560,
                "Choices",
                [
                    Control::dropdown(1, "Category", ["One", "Two", "Three"], 1),
                    Control::button(2, "Go"),
                ],
                move |_, c| {
                    record.borrow_mut().push(c);
                    Ok(())
                },
            )
            .expect("valid panel"),
        )
        .expect("install panel")
    });
    let plain_key = |code| key(code, ModifierState::NONE, false);
    info_span!("act").in_scope(|| {
        driver
            .dispatch(&[plain_key(9), plain_key(13), plain_key(40)])
            .expect("dispatch input");
        assert_eq!(
            driver.application().controls().value(1),
            Some(Value::Selection(1))
        );
        assert_eq!(driver.application().controls().is_expanded(1), Some(true));
        driver.dispatch(&[plain_key(27)]).expect("dispatch input");
        assert_eq!(driver.application().controls().is_expanded(1), Some(false));
        assert_eq!(driver.application().controls().option_bounds(1, 0), None);
        driver
            .dispatch(&[plain_key(13), plain_key(36), plain_key(13)])
            .expect("dispatch input");
        let (x, y) = center(
            driver
                .application()
                .controls()
                .bounds(1)
                .expect("visible control"),
        );
        driver.click(x, y).expect("click control");
        let (a, b) = center(
            driver
                .application()
                .controls()
                .option_bounds(1, 2)
                .expect("displayed option"),
        );
        driver
            .dispatch(&[down(a, b), up(x, y)])
            .expect("dispatch input");
        assert_eq!(changes.borrow().len(), 1);
        driver.click(a, b).expect("click control");
    });
    let _check = info_span!("assert").entered();
    assert_eq!(
        &*changes.borrow(),
        &[
            Change {
                id: 1,
                value: Value::Selection(0)
            },
            Change {
                id: 1,
                value: Value::Selection(2)
            }
        ]
    );
    assert_eq!(
        driver.application().controls().selected_label(1),
        Some("Three")
    );
    assert_eq!(driver.application().controls().is_expanded(1), Some(false));
    driver
        .dispatch(&[plain_key(13), plain_key(38), plain_key(9), plain_key(13)])
        .expect("dispatch input");
    assert_eq!(driver.application().controls().is_expanded(1), Some(false));
    assert_eq!(
        driver.application().controls().value(1),
        Some(Value::Selection(2))
    );
    assert_eq!(changes.borrow().last().expect("dispatch input").id, 2);
}

#[test]
fn radio_focus_wraps_and_stable_choice_actions_respect_availability() {
    let _trace = trace();
    let _test = info_span!("radio_focus_wraps_and_stable_choice_actions").entered();
    let mut driver = info_span!("arrange").in_scope(|| {
        NativeDriver::new(
            Panel::new(
                430,
                560,
                "Grouping",
                [
                    Control::radio_group(1, "Theme", ["Auto", "Dark", "Light"], 0),
                    Control::dropdown(u64::MAX - 1, "Mode", ["A", "B"], 0),
                ],
                |controls, c| {
                    if c.id == 1 {
                        controls.set_enabled(u64::MAX - 1, c.value != Value::Selection(2))?;
                    }
                    Ok(())
                },
            )
            .expect("valid panel"),
        )
        .expect("install panel")
    });
    let menu = u64::MAX - 1;
    let pick = driver
        .application()
        .controls()
        .option_id(menu, 1)
        .expect("option identity");
    let dark = driver
        .application()
        .controls()
        .option_id(1, 1)
        .expect("option identity");
    assert_ne!(dark, menu);
    assert_ne!(dark, pick);
    let activate = |node| action(node, AccessibilityAction::Activate, None);
    info_span!("act").in_scope(|| {
        driver
            .dispatch(&[
                key(9, ModifierState::NONE, false),
                key(37, ModifierState::NONE, false),
                activate(pick),
            ])
            .expect("dispatch input");
        assert_eq!(
            driver.application().controls().value(1),
            Some(Value::Selection(2))
        );
        assert_eq!(
            driver.application().controls().is_enabled(menu),
            Some(false)
        );
        let (x, y) = center(
            driver
                .application()
                .controls()
                .option_bounds(1, 0)
                .expect("displayed option"),
        );
        driver.click(x, y).expect("click control");
        assert_eq!(
            driver.application().controls().value(1),
            Some(Value::Selection(0))
        );
        driver
            .dispatch(&[activate(dark), activate(pick)])
            .expect("dispatch input");
        assert_eq!(
            driver.application().controls().value(menu),
            Some(Value::Selection(0))
        );
        driver
            .dispatch(&[
                action(menu, AccessibilityAction::Open, None),
                activate(pick),
            ])
            .expect("dispatch input");
    });
    let _check = info_span!("assert").entered();
    let rows = driver.application().controls();
    assert_eq!(rows.selected_label(1), Some("Dark"));
    assert_eq!(rows.selected_label(menu), Some("B"));
    assert_eq!(rows.option_id(1, 1), Some(dark));
    assert_eq!(rows.option_id(menu, 1), Some(pick));
    assert_eq!(rows.is_expanded(menu), Some(false));
}

#[test]
fn malformed_declarations_are_rejected_before_display() {
    let _trace = trace();
    let _test = info_span!("malformed_declarations").entered();
    let bad = info_span!("arrange").in_scope(|| {
        [
            Control::dropdown(1, "Pick", ["A", "B"], 2),
            Control::radio_group(1, "Mode", ["A", "  "], 0),
            Control::dropdown(1, "Pick", Vec::<String>::new(), 0),
            Control::text_input(1, "Name", "a\nb"),
            Control::text_input(1, "Name", "x".repeat(4097)),
            Control::radio_group(1, "Overflow", vec!["Item"; 4095], 0),
        ]
    });
    for item in bad {
        let result = info_span!("act").in_scope(|| Panel::new(300, 300, "Form", [item], reset));
        info_span!("assert")
            .in_scope(|| assert!(matches!(result,Err(e) if e.kind()==io::ErrorKind::InvalidInput)));
    }
}

#[test]
fn large_dropdown_scrolls_to_preview_and_an_outside_press_cannot_click_through() {
    let _trace = trace();
    let _test = info_span!("dropdown_reflow").entered();
    let mut driver = info_span!("arrange").in_scope(|| {
        NativeDriver::new(
            Panel::new(
                400,
                180,
                "Options",
                [
                    Control::dropdown(1, "Category", (0..50).map(|i| format!("Option {i}")), 0),
                    Control::checkbox(2, "Enable", false),
                ],
                reset,
            )
            .expect("panel"),
        )
        .expect("driver")
    });
    let plain = |code| key(code, ModifierState::NONE, false);
    info_span!("act").in_scope(|| {
        driver
            .dispatch(&[plain(9), plain(13), plain(35)])
            .expect("last option")
    });
    let _check = info_span!("assert").entered();
    let last = driver
        .application()
        .controls()
        .option_bounds(1, 49)
        .expect("last option");
    assert!(last.y >= 0 && last.y + last.height <= 180);
    driver
        .dispatch(&[
            plain(13),
            WindowEvent::Resized {
                width: 400,
                height: 2400,
            },
            plain(13),
        ])
        .expect("commit and reopen");
    let (x, y) = center(driver.application().controls().bounds(2).expect("checkbox"));
    driver.click(x, y).expect("dismiss");
    let rows = driver.application().controls();
    assert_eq!(rows.value(2), Some(Value::Checked(false)));
    assert_eq!(rows.value(1), Some(Value::Selection(49)));
    assert_eq!(rows.is_expanded(1), Some(false));
}

#[test]
fn focus_loss_during_suspension_cancels_the_dropdown_before_restore() {
    let _trace = trace();
    let _case = info_span!("suspended_dropdown").entered();
    let mut driver = info_span!("arrange").in_scope(|| {
        NativeDriver::new(
            Panel::new(
                400,
                310,
                "Preferences",
                [Control::dropdown(1, "Region", ["West", "East"], 0)],
                reset,
            )
            .expect("valid dropdown"),
        )
        .expect("install panel")
    });
    let initial = driver
        .accessibility_tree()
        .expect("initial dropdown")
        .clone();
    let plain = |code| key(code, ModifierState::NONE, false);
    driver
        .dispatch(&[plain(9), plain(13), plain(40)])
        .expect("preview east");
    assert_eq!(driver.application().controls().is_expanded(1), Some(true));
    info_span!("act").in_scope(|| {
        driver
            .dispatch(&[
                WindowEvent::Resized {
                    width: 0,
                    height: 0,
                },
                WindowEvent::FocusLost,
            ])
            .expect("minimize and blur");
        driver
            .dispatch(&[
                WindowEvent::Resized {
                    width: 400,
                    height: 310,
                },
                plain(13),
            ])
            .expect("restore and send enter");
    });
    let _check = info_span!("assert").entered();
    let controls = driver.application().controls();
    assert_eq!(controls.selected_label(1), Some("West"));
    assert_eq!(controls.focused(), None);
    assert_eq!(controls.is_expanded(1), Some(false));
    assert_eq!(driver.accessibility_tree(), Some(&initial));
}

#[test]
fn assistive_press_opens_the_dropdown_then_commits_the_named_item() {
    let _trace = trace();
    let _test = info_span!("assistive_press").entered();
    let mut driver = info_span!("arrange").in_scope(|| {
        NativeDriver::new(
            Panel::new(
                440,
                400,
                "Locations",
                [Control::dropdown(4, "Region", ["Americas", "Europe"], 0)],
                |controls, change| {
                    assert_eq!(change.id, 4);
                    assert_eq!(controls.selected_label(4), Some("Europe"));
                    Ok(())
                },
            )
            .expect("valid panel"),
        )
        .expect("live driver")
    });
    let option = driver
        .application()
        .controls()
        .option_id(4, 1)
        .expect("Europe");
    let press = |id| action(id, AccessibilityAction::Activate, None);
    info_span!("act").in_scope(|| driver.dispatch(&[press(4)]).expect("press popup"));
    info_span!("assert").in_scope(|| {
        assert_eq!(driver.application().controls().is_expanded(4), Some(true));
        assert_eq!(
            driver.application().controls().selected_label(4),
            Some("Americas")
        );
    });
    info_span!("act").in_scope(|| driver.dispatch(&[press(option)]).expect("choose Europe"));
    let _check = info_span!("assert").entered();
    assert_eq!(driver.application().controls().is_expanded(4), Some(false));
    assert_eq!(
        driver.application().controls().selected_label(4),
        Some("Europe")
    );
}
