use super::*;
use metis_platform::native::{CompositionPhase as Phase, MAX_ACCESSIBILITY_TEXT_BYTES};

fn ime(phase: Phase, text: &str) -> WindowEvent {
    WindowEvent::TextComposition {
        phase,
        text: text.into(),
    }
}

#[test]
fn edit_graphemes_and_commit_preedit_once() {
    let _trace = trace();
    let _test = info_span!("edit_graphemes_and_commit_preedit_once").entered();
    let updates = Rc::new(RefCell::new(Vec::new()));
    let log = updates.clone();
    let mut driver = info_span!("arrange").in_scope(|| {
        NativeDriver::new(
            Panel::new(
                420,
                260,
                "Editor",
                [
                    Control::text_input(1, "Title", "Cafe\u{301}👩‍🔬"),
                    Control::text_input(2, "Other", "hidden").disabled(),
                ],
                move |rows, c| {
                    log.borrow_mut()
                        .push((c, rows.text(c.id).expect("field text").to_owned()));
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
            .dispatch(&[
                plain_key(9),
                plain_key(8),
                plain_key(37),
                key(39, ModifierState::SHIFT, false),
            ])
            .expect("dispatch input");
        assert_eq!(
            driver.application().controls().text_selection(1),
            Some(3..6)
        );
        let original = driver.frame().rgba.to_vec();
        driver
            .dispatch(&[ime(Phase::Started, ""), ime(Phase::Updated, "na")])
            .expect("dispatch input");
        assert_eq!(driver.application().controls().text(1), Some("Cafe\u{301}"));
        assert_ne!(driver.frame().rgba, original);
        driver
            .dispatch(&[ime(Phase::Canceled, "")])
            .expect("dispatch input");
        assert_eq!(driver.frame().rgba, original);
        driver
            .dispatch(&[
                ime(Phase::Updated, "na"),
                ime(Phase::Committed, "な"),
                plain_key(36),
                plain_key(46),
                plain_key(35),
            ])
            .expect("dispatch input");
        driver.type_text("!").expect("enter text");
    });
    let _check = info_span!("assert").entered();
    let observed = updates.borrow();
    assert!(observed.iter().all(|(c, _)| *c
        == Change {
            id: 1,
            value: Value::Text
        }));
    assert_eq!(
        observed.iter().map(|(_, s)| s.as_str()).collect::<Vec<_>>(),
        ["Cafe\u{301}", "Cafな", "afな", "afな!"]
    );
    drop(observed);
    assert_eq!(driver.application().controls().text(2), Some("hidden"));
    driver
        .dispatch(&[key(65, ModifierState::META, false)])
        .expect("dispatch input");
    driver.type_text("x").expect("enter text");
    assert_eq!(driver.application().controls().text(1), Some("x"));
    driver
        .dispatch(&[
            key(65, ModifierState::CONTROL, false),
            ime(Phase::Updated, "abc"),
            plain_key(27),
        ])
        .expect("dispatch input");
    assert_eq!(driver.application().controls().text(1), Some("x"));
    assert_eq!(
        driver.application().controls().text_selection(1),
        Some(0..1)
    );
}

#[test]
fn pointer_selection_and_bounded_atomic_edits() {
    let _trace = trace();
    let _test = info_span!("pointer_selection_and_bounded_atomic_edits").entered();
    let mut driver = info_span!("arrange").in_scope(|| {
        NativeDriver::new(
            Panel::new(
                320,
                220,
                "Form",
                [Control::text_input(1, "Project", "seed")],
                reset,
            )
            .expect("valid panel"),
        )
        .expect("install panel")
    });
    let b = driver
        .application()
        .controls()
        .bounds(1)
        .expect("visible control");
    let y = center(b).1;
    let exact = "é".repeat(MAX_ACCESSIBILITY_TEXT_BYTES / 2);
    info_span!("act").in_scope(|| {
        driver
            .dispatch(&[
                down(b.x + 1, y),
                WindowEvent::PointerMove {
                    x: b.x + b.width - 1,
                    y,
                },
                up(b.x + b.width - 1, y),
            ])
            .expect("dispatch input");
        assert_eq!(
            driver.application().controls().text_selection(1),
            Some(0..4)
        );
        driver
            .dispatch(&[ime(Phase::Committed, &exact)])
            .expect("dispatch input");
        driver.type_text("z").expect("enter text");
        assert_eq!(
            driver.application().controls().text(1),
            Some(exact.as_str())
        );
        driver
            .dispatch(&[
                key(65, ModifierState::CONTROL, false),
                ime(Phase::Committed, "a\nb"),
                ime(Phase::Committed, &(exact.clone() + "x")),
            ])
            .expect("dispatch input");
    });
    let _check = info_span!("assert").entered();
    assert_eq!(
        driver.application().controls().text(1),
        Some(exact.as_str())
    );
    assert_eq!(
        driver.application().controls().text_selection(1),
        Some(0..exact.len())
    );
    driver
        .dispatch(&[WindowEvent::FocusLost])
        .expect("dispatch input");
    driver.type_text("ignored").expect("enter text");
    assert_eq!(
        driver.application().controls().text(1),
        Some(exact.as_str())
    );
}

#[test]
fn assistive_text_replacement_and_programmatic_edits_obey_the_same_limit() {
    let _trace = trace();
    let _test = info_span!("assistive_text_replacement").entered();
    let mut driver = info_span!("arrange").in_scope(|| {
        NativeDriver::new(
            Panel::new(
                390,
                320,
                "Settings",
                [
                    Control::text_input(1, "Name", ""),
                    Control::text_input(2, "Copy", "").disabled(),
                ],
                |rows, c| {
                    assert_eq!(c.id, 1);
                    let name = rows.text(1).expect("field text").to_owned();
                    rows.set_text(2, &name)?;
                    assert!(rows.set_text(2, "bad\rname").is_err());
                    assert!(rows.set_text(77, "x").is_err());
                    Ok(())
                },
            )
            .expect("valid panel"),
        )
        .expect("install panel")
    });
    let replace = |target_node, value: &str| WindowEvent::AccessibilityAction {
        request: AccessibilityActionRequest {
            target_node,
            action: AccessibilityAction::SetValue,
            value: Some(value.to_owned()),
            delta: None,
        },
    };
    info_span!("act").in_scope(|| {
        driver
            .dispatch(&[replace(1, "New"), replace(2, "No"), replace(1, "\n")])
            .expect("dispatch input")
    });
    let _check = info_span!("assert").entered();
    assert_eq!(driver.application().controls().text(1), Some("New"));
    assert_eq!(driver.application().controls().text(2), Some("New"));
    assert_eq!(driver.application().controls().focused(), Some(1));
    let mut root = AccessibilityNode::new(u64::MAX, AccessibilityRole::Application, "Settings")
        .expect("accessibility node");
    root.set_children(vec![1, 2]).expect("node children");
    let mut name = AccessibilityNode::new(1, AccessibilityRole::TextInput, "Name")
        .expect("accessibility node");
    name.set_value(Some("New".into())).expect("node value");
    name.set_focusable(true);
    name.add_action(AccessibilityAction::SetValue);
    let mut copy = AccessibilityNode::new(2, AccessibilityRole::TextInput, "Copy")
        .expect("accessibility node");
    copy.set_value(Some("New".into())).expect("node value");
    copy.set_disabled(true);
    let expected =
        AccessibilityTree::from_nodes(u64::MAX, 1, vec![root, name, copy]).expect("validated tree");
    assert_eq!(driver.accessibility_tree(), Some(&expected));
}

#[test]
fn stationary_pointer_in_a_scrolled_line_preserves_the_caret() {
    let _trace = trace();
    let _test = info_span!("scrolled_line_hit").entered();
    let mut driver = info_span!("arrange").in_scope(|| {
        NativeDriver::new(
            Panel::new(
                256,
                180,
                "Document",
                [Control::text_input(1, "File", "M".repeat(90))],
                reset,
            )
            .expect("valid line"),
        )
        .expect("install panel")
    });
    let (x, y) = center(driver.application().controls().bounds(1).expect("field"));
    info_span!("act").in_scope(|| driver.dispatch(&[down(x, y)]).expect("place caret"));
    let original = driver
        .application()
        .controls()
        .text_selection(1)
        .expect("caret");
    assert!((1..90).contains(&original.start));
    driver
        .dispatch(&[WindowEvent::PointerMove { x, y }, up(x, y)])
        .expect("stationary release");
    let _check = info_span!("assert").entered();
    assert_eq!(
        driver.application().controls().text_selection(1),
        Some(original)
    );
}

#[test]
fn joining_clusters_and_drag_release_keep_valid_byte_offsets() {
    let _trace = trace();
    let _test = info_span!("joined_clusters").entered();
    let mut driver = info_span!("arrange").in_scope(|| {
        NativeDriver::new(
            Panel::new(
                360,
                210,
                "Editor",
                [Control::text_input(1, "Title", "👩🔬")],
                reset,
            )
            .expect("valid line"),
        )
        .expect("install panel")
    });
    info_span!("act").in_scope(|| {
        driver
            .dispatch(&[
                key(9, ModifierState::NONE, false),
                key(37, ModifierState::NONE, false),
            ])
            .expect("between symbols");
        driver.type_text("\u{200d}").expect("join symbols");
    });
    let _check = info_span!("assert").entered();
    assert_eq!(
        driver.application().controls().text_selection(1),
        Some(11..11)
    );
    let b = driver.application().controls().bounds(1).expect("title");
    let y = center(b).1;
    driver
        .dispatch(&[down(b.x + 1, y), up(b.x + b.width - 1, y)])
        .expect("drag without intermediate samples");
    assert_eq!(
        driver.application().controls().text_selection(1),
        Some(0..11)
    );
    driver.type_text("X").expect("replace selection");
    assert_eq!(driver.application().controls().text(1), Some("X"));
}

#[test]
fn rejected_preedit_keeps_the_transaction_active_until_escape() {
    let _trace = trace();
    let _case = info_span!("reject_preedit").entered();
    let initial = "x".repeat(MAX_ACCESSIBILITY_TEXT_BYTES - 1);
    let mut driver = info_span!("arrange").in_scope(|| {
        NativeDriver::new(
            Panel::new(
                320,
                210,
                "Editor",
                [Control::text_input(1, "Name", &initial)],
                reset,
            )
            .expect("one remaining byte"),
        )
        .expect("install panel")
    });
    driver
        .dispatch(&[key(9, ModifierState::NONE, false)])
        .expect("focus field");
    let original = driver.frame().rgba.to_vec();
    driver
        .dispatch(&[ime(Phase::Started, ""), ime(Phase::Updated, "a")])
        .expect("preview final byte");
    let preview = driver.frame().rgba.to_vec();
    assert_ne!(original, preview);
    info_span!("act").in_scope(|| {
        driver
            .dispatch(&[ime(Phase::Updated, "á"), key(8, ModifierState::NONE, false)])
            .expect("composition owns backspace");
    });
    let _check = info_span!("assert").entered();
    assert_eq!(
        driver.application().controls().text(1),
        Some(initial.as_str())
    );
    assert_eq!(driver.frame().rgba, preview);
    driver
        .dispatch(&[key(27, ModifierState::NONE, false)])
        .expect("cancel composition");
    assert_eq!(driver.frame().rgba, original);
    driver.type_text("!").expect("editor still active");
    assert_eq!(
        driver.application().controls().text(1),
        Some(format!("{initial}!").as_str())
    );
}

#[test]
fn composition_canceled_while_suspended_cannot_block_input_after_restore() {
    let _trace = trace();
    let _case = info_span!("suspended_ime").entered();
    let mut driver = info_span!("arrange").in_scope(|| {
        NativeDriver::new(
            Panel::new(
                320,
                210,
                "Editor",
                [Control::text_input(1, "Name", "seed")],
                reset,
            )
            .expect("valid field"),
        )
        .expect("install panel")
    });
    info_span!("act").in_scope(|| {
        driver
            .dispatch(&[
                key(9, ModifierState::NONE, false),
                ime(Phase::Updated, "draft"),
            ])
            .expect("preview");
        driver
            .dispatch(&[
                WindowEvent::Resized {
                    width: 0,
                    height: 210,
                },
                ime(Phase::Canceled, ""),
                WindowEvent::TextInput { character: '?' },
            ])
            .expect("suspended cancellation");
        assert_eq!(driver.frame().damage, Damage::Unchanged);
        driver
            .dispatch(&[WindowEvent::Resized {
                width: 320,
                height: 210,
            }])
            .expect("restore");
        assert_eq!(driver.frame().damage, Damage::Full);
        driver.type_text("!").expect("resume typing");
    });
    let _check = info_span!("assert").entered();
    assert_eq!(driver.application().controls().text(1), Some("seed!"));
    assert_eq!(driver.application().controls().focused(), Some(1));
}

#[test]
fn empty_and_invalid_previews_leave_selected_text_visible() {
    let _trace = trace();
    let _case = info_span!("pending_composition").entered();
    let mut driver = info_span!("arrange").in_scope(|| {
        NativeDriver::new(
            Panel::new(
                300,
                190,
                "Editor",
                [Control::text_input(1, "Name", "seed")],
                reset,
            )
            .expect("valid field"),
        )
        .expect("install panel")
    });
    driver
        .dispatch(&[
            key(9, ModifierState::NONE, false),
            key(65, ModifierState::CONTROL, false),
        ])
        .expect("select all");
    let selected = driver.frame().rgba.to_vec();
    for event in [ime(Phase::Started, ""), ime(Phase::Updated, "bad\nline")] {
        info_span!("act").in_scope(|| driver.dispatch(&[event]).expect("composition"));
        let _check = info_span!("assert").entered();
        assert_eq!(
            driver.application().controls().text_selection(1),
            Some(0..4)
        );
        assert_eq!(driver.frame().rgba, selected);
    }
    driver
        .dispatch(&[ime(Phase::Committed, "new")])
        .expect("commit replacement");
    assert_eq!(driver.application().controls().text(1), Some("new"));
}
