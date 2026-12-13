use super::super::tests::trace;
use super::{Input, MAX_ACCESSIBILITY_ACTIONS, State, WindowEvent};
use crate::native::{AccessibilityAction, AccessibilityActionRequest, MAX_WINDOW_EVENTS};
use tracing::info_span;

fn request(index: usize) -> AccessibilityActionRequest {
    AccessibilityActionRequest {
        target_node: u64::try_from(index + 1).expect("bounded action index"),
        action: AccessibilityAction::Activate,
        value: None,
        delta: None,
    }
}

#[test]
fn coalesced_actions_keep_order_and_rearm_after_drain() {
    let _trace = trace();
    let (mut state, mut input) =
        info_span!("arrange").in_scope(|| (State::default(), Input::default()));
    let wakes = info_span!("act").in_scope(|| {
        let wakes: Vec<_> = (0..MAX_ACCESSIBILITY_ACTIONS)
            .filter(|&index| state.enqueue(request(index)))
            .collect();
        state.drain(&mut input).expect("complete batch fits");
        wakes
    });
    info_span!("assert").in_scope(|| {
        assert_eq!(wakes, [0]);
        assert_eq!(input.events.len(), MAX_ACCESSIBILITY_ACTIONS);
        for (index, event) in input.events.iter().enumerate() {
            assert_eq!(
                event,
                &WindowEvent::AccessibilityAction {
                    request: request(index)
                }
            );
        }
        assert!(state.enqueue(request(0)));
    });
}

#[test]
fn overflow_rejects_the_whole_action_batch_and_recovers() {
    let _trace = trace();
    for (queued, existing, error_kind) in [
        (MAX_ACCESSIBILITY_ACTIONS + 1, 0, std::io::ErrorKind::Other),
        (2, MAX_WINDOW_EVENTS - 1, std::io::ErrorKind::InvalidData),
    ] {
        let (mut state, mut input) = info_span!("arrange", queued, existing).in_scope(|| {
            let mut input = Input::default();
            input.events.resize(existing, WindowEvent::FocusGained);
            (State::default(), input)
        });
        let result = info_span!("act").in_scope(|| {
            for index in 0..queued {
                state.enqueue(request(index));
            }
            state.drain(&mut input)
        });
        info_span!("assert").in_scope(|| {
            assert_eq!(result.expect_err("reject overflow").kind(), error_kind);
            assert_eq!(input.events, vec![WindowEvent::FocusGained; existing]);
            assert!(state.enqueue(request(1)));
            state.drain(&mut input).expect("complete batch fits");
            assert_eq!(
                input.events.last(),
                Some(&WindowEvent::AccessibilityAction {
                    request: request(1)
                })
            );
        });
    }
}
