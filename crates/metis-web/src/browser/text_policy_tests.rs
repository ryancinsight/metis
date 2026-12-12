use super::{
    CompositionPhase, CompositionState, InputOperation, NavigationKey, Selection,
    SelectionDirection, TextError, TextState,
};

#[test]
fn browser_input_types_classify_edit_clipboard_and_history_operations() {
    assert_eq!(
        InputOperation::from_browser_input_type("insertText"),
        InputOperation::Edit
    );
    assert_eq!(
        InputOperation::from_browser_input_type("deleteContentBackward"),
        InputOperation::Delete
    );
    assert_eq!(
        InputOperation::from_browser_input_type("deleteSoftLineForward"),
        InputOperation::Delete
    );
    assert_eq!(
        InputOperation::from_browser_input_type("deleteHardLineBackward"),
        InputOperation::Delete
    );
    assert_eq!(
        InputOperation::from_browser_input_type("deleteByDrag"),
        InputOperation::Delete
    );
    assert_eq!(
        InputOperation::from_browser_input_type("insertFromPaste"),
        InputOperation::Paste
    );
    assert_eq!(
        InputOperation::from_browser_input_type("insertFromPasteAsQuotation"),
        InputOperation::Paste
    );
    assert_eq!(
        InputOperation::from_browser_input_type("insertLineBreak"),
        InputOperation::Edit
    );
    assert_eq!(
        InputOperation::from_browser_input_type("insertTranspose"),
        InputOperation::Edit
    );
    assert_eq!(
        InputOperation::from_browser_input_type("deleteByCut"),
        InputOperation::Cut
    );
    assert_eq!(
        InputOperation::from_browser_input_type("historyUndo"),
        InputOperation::Undo
    );
    assert_eq!(
        InputOperation::from_browser_input_type("historyRedo"),
        InputOperation::Redo
    );
    assert_eq!(
        InputOperation::from_browser_input_type("futureBrowserOperation"),
        InputOperation::Other
    );
}

#[test]
fn clipboard_and_history_input_events_preserve_values_and_report_operations() {
    let mut state = TextState::new("before".to_owned()).expect("text value is bounded");
    let after_selection =
        Selection::new(5, 5, SelectionDirection::None).expect("after caret is ordered");
    state
        .apply_input(
            "after".to_owned(),
            Some("after".to_owned()),
            "insertText".to_owned(),
            CompositionState::Inactive,
            after_selection,
        )
        .expect("ordinary input is valid");
    let before_selection =
        Selection::new(6, 6, SelectionDirection::None).expect("before caret is ordered");
    state
        .apply_input(
            "before".to_owned(),
            None,
            "historyUndo".to_owned(),
            CompositionState::Inactive,
            before_selection,
        )
        .expect("browser undo value is valid");
    assert_eq!(state.value, "before");
    assert_eq!(state.input_type(), "historyUndo");
    assert_eq!(
        state.text_status(),
        "Text: input undo (historyUndo) applied; data none"
    );
    state
        .apply_input(
            "after".to_owned(),
            None,
            "historyRedo".to_owned(),
            CompositionState::Inactive,
            after_selection,
        )
        .expect("browser redo value is valid");
    assert_eq!(state.value, "after");
    assert_eq!(
        state.text_status(),
        "Text: input redo (historyRedo) applied; data none"
    );
    let pasted_selection =
        Selection::new(11, 11, SelectionDirection::None).expect("pasted caret is ordered");
    state
        .apply_input(
            "after pasted".to_owned(),
            Some(" pasted".to_owned()),
            "insertFromPaste".to_owned(),
            CompositionState::Inactive,
            pasted_selection,
        )
        .expect("browser paste value is valid");
    assert_eq!(state.value, "after pasted");
    assert_eq!(
        state.text_status(),
        "Text: input paste (insertFromPaste) applied; data  pasted"
    );
    state
        .apply_input(
            "after".to_owned(),
            None,
            "deleteByCut".to_owned(),
            CompositionState::Inactive,
            after_selection,
        )
        .expect("browser cut value is valid");
    assert_eq!(state.value, "after");
    assert_eq!(
        state.text_status(),
        "Text: input cut (deleteByCut) applied; data none"
    );
}

#[test]
fn clipboard_read_replaces_text_and_moves_caret_to_bounded_end() {
    let mut state = TextState::new("before".to_owned()).expect("text value is bounded");
    state = state
        .clipboard_edit("Résumé — 東京".to_owned())
        .expect("clipboard value is bounded");
    assert_eq!(state.value(), "Résumé — 東京");
    assert_eq!(
        state.selection(),
        Selection::new(11, 11, SelectionDirection::None).expect("caret is ordered")
    );
    assert_eq!(state.input_type(), "insertFromPaste");
    assert_eq!(
        state.text_status(),
        "Text: input paste (insertFromPaste) applied; data none"
    );

    let previous = state.clone();
    let exact = "界".repeat(349_525) + "x";
    let candidate = state.clipboard_edit(exact.clone()).expect("exact limit");
    assert_eq!(candidate.value(), exact);
    assert_eq!(state, previous);
    assert_eq!(
        state.clipboard_edit("x".repeat(1_048_577)),
        Err(TextError::TextTooLong)
    );
    assert_eq!(state, previous);
}

#[test]
fn browser_navigation_keys_are_closed_and_format_neutral() {
    assert_eq!(
        NavigationKey::from_browser_key("ArrowLeft"),
        Some(NavigationKey::ArrowLeft)
    );
    assert_eq!(
        NavigationKey::from_browser_key("PageDown"),
        Some(NavigationKey::PageDown)
    );
    assert_eq!(NavigationKey::from_browser_key("a"), None);
}

#[test]
fn keyboard_navigation_records_the_browser_selection_after_default_action() {
    let mut state = TextState::new("e\u{301}😀x".to_owned()).expect("Unicode value is bounded");
    let selection =
        Selection::new(2, 2, SelectionDirection::None).expect("cluster boundary is ordered");
    state
        .apply_navigation(NavigationKey::ArrowRight, selection)
        .expect("browser selection remains on a grapheme boundary");
    assert_eq!(state.selection(), selection);
    assert_eq!(state.state_name(), "navigated");
    assert_eq!(
        state.text_status(),
        "Text: keyboard ArrowRight moved selection"
    );
}

#[test]
fn keyboard_navigation_rejects_a_split_grapheme_without_mutation() {
    let mut state = TextState::new("e\u{301}😀x".to_owned()).expect("Unicode value is bounded");
    let before = state.clone();
    let split =
        Selection::new(1, 1, SelectionDirection::None).expect("selection ordering is valid");
    assert_eq!(
        state
            .apply_navigation(NavigationKey::ArrowLeft, split)
            .expect_err("navigation must preserve extended grapheme boundaries"),
        TextError::SelectionSplitsGrapheme
    );
    assert_eq!(state, before);
}

#[test]
fn unicode_values_preserve_utf16_selection_coordinates() {
    let mut state = TextState::new("A😀é".to_owned()).expect("Unicode value is bounded");
    let selection =
        Selection::new(1, 3, SelectionDirection::Backward).expect("selection ordering is valid");
    state
        .apply_input(
            "A😀é!".to_owned(),
            Some("!".to_owned()),
            "insertText".to_owned(),
            CompositionState::Inactive,
            selection,
        )
        .expect("selection fits the UTF-16 value");
    assert_eq!(state.value, "A😀é!");
    assert_eq!(state.last_input_data.as_deref(), Some("!"));
    assert_eq!(state.input_type(), "insertText");
    assert!(state.text_status().contains("insertText"));
    assert_eq!(state.selection(), selection);
    assert_eq!(state.selection().start(), 1);
    assert_eq!(state.selection().end(), 3);
    assert_eq!(state.selection().direction(), SelectionDirection::Backward);
    assert!(state.selection_status().contains("range 1–3"));
    assert_eq!(state.state_name(), "editing");

    let forward =
        Selection::new(0, 0, SelectionDirection::Forward).expect("forward caret ordering is valid");
    state
        .apply_selection(forward)
        .expect("forward caret fits the value");
    assert_eq!(state.selection().direction(), SelectionDirection::Forward);
    assert_eq!(state.state_name(), "selected");
    let unknown =
        Selection::new(0, 0, SelectionDirection::Other).expect("unknown caret ordering is valid");
    state
        .apply_selection(unknown)
        .expect("unknown caret fits the value");
    assert!(state.selection_status().contains("direction other"));
}

#[test]
fn invalid_selection_and_oversize_input_leave_state_unchanged() {
    let mut state = TextState::default();
    let before = state.clone();
    let reversed = Selection::new(4, 2, SelectionDirection::None)
        .expect_err("reversed selection must be rejected");
    assert_eq!(reversed, TextError::SelectionReversed);
    let selection =
        Selection::new(0, 0, SelectionDirection::None).expect("caret ordering is valid");
    assert_eq!(
        state.apply_input(
            "x".repeat(1_048_577),
            None,
            "insertText".to_owned(),
            CompositionState::Inactive,
            selection,
        ),
        Err(TextError::TextTooLong)
    );
    assert_eq!(state, before);
}

#[test]
fn selection_rejects_offsets_inside_a_surrogate_pair() {
    let mut state = TextState::new("A😀é".to_owned()).expect("Unicode value is bounded");
    let before = state.clone();
    let split =
        Selection::new(2, 2, SelectionDirection::None).expect("selection ordering is valid");
    assert_eq!(
        state
            .apply_selection(split)
            .expect_err("selection must stay on a scalar boundary"),
        TextError::SelectionSplitsScalar
    );
    assert_eq!(state, before);
}

#[test]
fn selection_rejects_offsets_inside_extended_grapheme_clusters() {
    let value = "e\u{301}👩‍💻🇺🇸".to_owned();
    let mut state = TextState::new(value.clone()).expect("Unicode value is bounded");
    let valid =
        Selection::new(2, 7, SelectionDirection::Forward).expect("cluster boundaries are ordered");
    state
        .apply_selection(valid)
        .expect("selection at extended grapheme boundaries is valid");
    assert_eq!(state.selection(), valid);
    let before = state.clone();
    let combining_mark = u32::try_from("e".encode_utf16().count())
        .expect("the combining-mark boundary fits the selection coordinate");
    assert_eq!(
        state
            .apply_selection(
                Selection::new(combining_mark, combining_mark, SelectionDirection::None)
                    .expect("selection ordering is valid"),
            )
            .expect_err("a combining mark must remain in its grapheme cluster"),
        TextError::SelectionSplitsGrapheme
    );
    assert_eq!(state, before);

    let zwj_sequence = u32::try_from("e\u{301}👩".encode_utf16().count())
        .expect("the ZWJ boundary fits the selection coordinate");
    assert_eq!(
        state
            .apply_selection(
                Selection::new(zwj_sequence, zwj_sequence, SelectionDirection::None)
                    .expect("selection ordering is valid"),
            )
            .expect_err("a ZWJ sequence must remain in its grapheme cluster"),
        TextError::SelectionSplitsGrapheme
    );
    assert_eq!(state, before);

    assert_eq!(
        state.apply_input(
            value,
            None,
            "insertText".to_owned(),
            CompositionState::Inactive,
            Selection::new(4, 4, SelectionDirection::None).expect("selection ordering is valid"),
        ),
        Err(TextError::SelectionSplitsGrapheme)
    );
    assert_eq!(state, before);
}

#[test]
fn composition_lifecycle_preserves_preedit_and_terminal_data() {
    let mut state = TextState::default();
    state
        .apply_composition(
            CompositionPhase::Start,
            Some("に".to_owned()),
            "ja-JP".to_owned(),
        )
        .expect("composition metadata is bounded");
    assert_eq!(state.composition(), CompositionState::Active);
    assert_eq!(state.preedit(), Some("に"));
    assert_eq!(state.locale, "ja-JP");
    assert!(state.composition_status().contains("composing"));
    state
        .apply_composition(
            CompositionPhase::Update,
            Some("日本".to_owned()),
            "ja-JP".to_owned(),
        )
        .expect("composition update is bounded");
    assert_eq!(state.preedit(), Some("日本"));
    state
        .apply_composition(
            CompositionPhase::Commit,
            Some("日本".to_owned()),
            "ja-JP".to_owned(),
        )
        .expect("composition commit is bounded");
    assert_eq!(state.composition(), CompositionState::Inactive);
    assert_eq!(state.preedit(), None);
    assert!(state.composition_status().contains("committed"));
    state
        .apply_composition(CompositionPhase::Cancel, None, "ja-JP".to_owned())
        .expect("composition cancellation is bounded");
    assert!(state.composition_status().contains("cancelled"));
}

#[test]
fn display_and_metadata_limits_are_utf8_safe() {
    let mut state = TextState::new("é".repeat(80)).expect("Unicode value is bounded");
    let selection =
        Selection::new(0, 0, SelectionDirection::None).expect("caret ordering is valid");
    assert_eq!(
        state.apply_input(
            "ok".to_owned(),
            None,
            "x".repeat(129),
            CompositionState::Inactive,
            selection,
        ),
        Err(TextError::MetadataTooLong)
    );
    assert_eq!(
        state.apply_composition(CompositionPhase::Start, None, "x".repeat(65),),
        Err(TextError::LocaleTooLong)
    );
    let display = state.value_display();
    assert!(display.is_char_boundary(display.len() - 3));
    assert!(display.ends_with("..."));
}

#[test]
fn display_prefix_respects_the_byte_budget_for_every_scalar_length() {
    let _trace = tracing::subscriber::set_default(
        tracing_subscriber::fmt()
            .with_test_writer()
            .with_span_events(tracing_subscriber::fmt::format::FmtSpan::FULL)
            .finish(),
    );
    for scalar in ['a', 'é', '界', '😀'] {
        for end in 96..96 + scalar.len_utf8() {
            let prefix = "a".repeat(end - scalar.len_utf8());
            let value = format!("{prefix}{scalar}");
            let state = tracing::info_span!("arrange")
                .in_scope(|| TextState::new(format!("{value}b")).expect("bounded input"));
            let display = tracing::info_span!("act").in_scope(|| state.value_display());
            let _assert = tracing::info_span!("assert").entered();
            assert_eq!(
                display,
                format!("{}...", if end == 96 { &value } else { &prefix })
            );
        }
    }
}
