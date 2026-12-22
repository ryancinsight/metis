use super::*;

#[test]
fn pointer_capture_tracks_single_pointer_and_releases_on_cancel_or_blur() {
    let mut host = WebViewViewportHost::<u32>::new(
        ViewportBounds::default(),
        ViewportSize {
            width: 320,
            height: 240,
        },
    );
    assert!(host.pointer_down(1, 100.0, 100.0));
    // Secondary pointer cannot steal capture.
    assert!(!host.pointer_down(2, 200.0, 200.0));
    assert_eq!(host.captured_pointer(), Some(1));
    assert_eq!(host.pointer_move(2, 220.0, 210.0), None);
    assert_eq!(host.pointer_move(1, 112.0, 95.0), Some((12.0, -5.0)));
    assert!(!host.pointer_up(2));
    assert!(host.pointer_cancel(1));
    assert_eq!(host.captured_pointer(), None);
    assert!(host.pointer_down(3, 50.0, 60.0));
    assert!(host.focus_lost());
    assert_eq!(host.captured_pointer(), None);
    assert_eq!(host.wheel(0.0), None);
    assert_eq!(host.wheel(f64::NAN), None);
    assert_eq!(host.wheel(120.0), Some(120.0));
}

#[test]
fn resize_clamps_target_without_discarding_visible_presented_frame() {
    let mut host = WebViewViewportHost::new(
        ViewportBounds::default(),
        ViewportSize {
            width: 320,
            height: 240,
        },
    );
    host.request_redraw(0, 1_u32);
    let Some(req) = host.begin_next_render() else {
        panic!("expected initial render request");
    };
    let done = host.complete_render(req.token, req.size, 7, req.state);
    assert_eq!(
        done,
        RenderCompletion {
            presented: true,
            has_pending_redraw: false,
        }
    );
    assert_eq!(
        host.resize(1400.0, 80.0),
        Some(ViewportSize {
            width: 960,
            height: 120
        })
    );
    // Tiny collapsed layout boxes are ignored.
    assert_eq!(host.resize(10.0, 10.0), None);
    // Visible frame retains its old dimensions until the resize render presents.
    assert_eq!(
        host.presented().map(|p| p.size),
        Some(ViewportSize {
            width: 320,
            height: 240
        })
    );
}

#[test]
fn redraw_coalesces_burst_to_latest_state_and_drops_stale_frames() {
    let mut host = WebViewViewportHost::new(
        ViewportBounds::default(),
        ViewportSize {
            width: 400,
            height: 300,
        },
    );
    host.request_redraw(1, "v0");
    let Some(first) = host.begin_next_render() else {
        panic!("expected first render request");
    };
    // Multiple rapid drags arrive while the first render is in flight.
    host.request_redraw(1, "v1");
    host.request_redraw(1, "v2");
    host.request_redraw(1, "v3");
    assert_eq!(host.begin_next_render(), None);
    let done = host.complete_render(first.token, first.size, 1, first.state);
    assert_eq!(
        done,
        RenderCompletion {
            presented: true,
            has_pending_redraw: true,
        }
    );
    // Only the latest coalesced state ("v3") is dispatched next.
    let Some(second) = host.begin_next_render() else {
        panic!("expected coalesced render request");
    };
    assert_eq!(second.state, "v3");
    // Simulate stale completion from an outdated sequence token.
    let stale = ViewportFrameToken {
        seq: second.token.seq.saturating_sub(1),
        generation: 1,
    };
    assert_eq!(
        host.complete_render(stale, second.size, 2, "old"),
        RenderCompletion {
            presented: false,
            has_pending_redraw: false,
        }
    );
    assert!(host.is_in_flight());
    assert_eq!(
        host.complete_render(second.token, second.size, 3, second.state),
        RenderCompletion {
            presented: true,
            has_pending_redraw: false,
        }
    );
    assert_eq!(host.presented().map(|p| p.state), Some("v3"));
}

#[test]
fn invalidate_on_generation_change_drops_in_flight_frame_and_blocks_stale_picks() {
    let mut host = WebViewViewportHost::new(
        ViewportBounds::default(),
        ViewportSize {
            width: 320,
            height: 240,
        },
    );
    host.request_redraw(1, "patient_a");
    let Some(req_a) = host.begin_next_render() else {
        panic!("expected patient A render request");
    };
    // Switching patient invalidates generation 1 immediately.
    host.invalidate(2);
    assert_eq!(host.presented(), None);
    let old = req_a.token;
    assert!(!host.accept_pick_result(old, 2));
    // Late render completion for patient A must be dropped.
    let done = host.complete_render(req_a.token, req_a.size, 10, req_a.state);
    assert_eq!(
        done,
        RenderCompletion {
            presented: false,
            has_pending_redraw: false,
        }
    );
    assert_eq!(host.presented(), None);
    assert_eq!(host.map_pick(160.0, 120.0, 0.0, 0.0, 320.0, 240.0, 2), None);
    // Once patient B presents, picks succeed only for generation 2.
    host.request_redraw(2, "patient_b");
    let Some(req_b) = host.begin_next_render() else {
        panic!("expected patient B render request");
    };
    assert_eq!(
        host.complete_render(req_b.token, req_b.size, 11, req_b.state),
        RenderCompletion {
            presented: true,
            has_pending_redraw: false,
        }
    );
    assert!(host.accept_pick_result(req_b.token, 2));
    assert!(!host.accept_pick_result(old, 2));
}

#[test]
fn map_pick_maps_css_coordinates_onto_presented_frame_across_resize() {
    let mut host = WebViewViewportHost::new(
        ViewportBounds::default(),
        ViewportSize {
            width: 320,
            height: 240,
        },
    );
    host.request_redraw(4, "cam_initial");
    let Some(req) = host.begin_next_render() else {
        panic!("expected initial render request");
    };
    assert_eq!(
        host.complete_render(req.token, req.size, 9, req.state),
        RenderCompletion {
            presented: true,
            has_pending_redraw: false,
        }
    );
    // Container doubles in CSS size before the new frame finishes rendering.
    assert_eq!(
        host.resize(640.0, 480.0),
        Some(ViewportSize {
            width: 640,
            height: 480,
        })
    );
    let Some(mid_pick) = host.map_pick(170.0, 130.0, 10.0, 10.0, 640.0, 480.0, 4) else {
        panic!("expected pick mapped to presented frame");
    };
    assert!(host.accept_pick_result(mid_pick.presented.token, 4));
    assert!((mid_pick.x - 80.0).abs() < 1.0e-9);
    assert!((mid_pick.y - 60.0).abs() < 1.0e-9);
    assert_eq!(
        mid_pick.presented.size,
        ViewportSize {
            width: 320,
            height: 240
        }
    );
    assert_eq!(mid_pick.presented.revision, 9);
    // Once the resized frame presents, picks map onto 640x480.
    host.request_redraw(4, "cam_resized");
    let Some(req) = host.begin_next_render() else {
        panic!("expected resized render request");
    };
    assert_eq!(
        host.complete_render(req.token, req.size, 9, req.state),
        RenderCompletion {
            presented: true,
            has_pending_redraw: false,
        }
    );
    let Some(post_pick) = host.map_pick(170.0, 130.0, 10.0, 10.0, 640.0, 480.0, 4) else {
        panic!("expected post-resize pick");
    };
    assert!(!host.accept_pick_result(mid_pick.presented.token, 4));
    assert!((post_pick.x - 160.0).abs() < 1.0e-9);
    assert!((post_pick.y - 120.0).abs() < 1.0e-9);
    assert_eq!(
        post_pick.presented.size,
        ViewportSize {
            width: 640,
            height: 480
        }
    );
}
