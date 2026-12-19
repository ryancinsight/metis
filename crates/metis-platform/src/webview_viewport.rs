//! Reusable `WebView` viewport hosting contract and state machine.
//!
//! Metis owns pointer capture, drag/wheel input filtering, clamped container
//! resizing, redraw coalescing, stale-frame dropping, atomic visible-frame
//! tracking, and CSS-to-presented-frame coordinate mapping. Rendering, camera
//! math, depth testing, and surface picking remain in the geometry engine (e.g.
//! Gaia) and host application.

/// Canonical filename for the embedded `WebView` viewport JS helper asset.
pub const WEBVIEW_VIEWPORT_ASSET_NAME: &str = "metis_webview_viewport.js";

/// Embedded zero-dependency JavaScript viewport host matching [`WebViewViewportHost`].
pub const WEBVIEW_VIEWPORT_JS: &str = include_str!("../assets/metis_webview_viewport.js");

/// Backing-store dimension bounds applied when clamping CSS container sizes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ViewportBounds {
    /// Minimum render width in pixels.
    pub min_width: u32,
    /// Maximum render width in pixels.
    pub max_width: u32,
    /// Minimum render height in pixels.
    pub min_height: u32,
    /// Maximum render height in pixels.
    pub max_height: u32,
}

impl Default for ViewportBounds {
    fn default() -> Self {
        Self {
            min_width: 160,
            max_width: 960,
            min_height: 120,
            max_height: 720,
        }
    }
}

impl ViewportBounds {
    /// Clamps floating-point CSS pixel dimensions to valid integer backing-store sizes.
    ///
    /// Returns `None` when either dimension is non-finite or too small (`<= 40.0`)
    /// to represent an active layout box.
    #[must_use]
    pub fn clamp(self, css_width: f64, css_height: f64) -> Option<ViewportSize> {
        if !css_width.is_finite() || !css_height.is_finite() {
            return None;
        }
        if css_width <= 40.0 || css_height <= 40.0 {
            return None;
        }
        let width = clamp_dimension(css_width, self.min_width, self.max_width);
        let height = clamp_dimension(css_height, self.min_height, self.max_height);
        Some(ViewportSize { width, height })
    }
}

#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "value is clamped to [min, max] where both endpoints are non-negative u32 bounds"
)]
fn clamp_dimension(value: f64, min: u32, max: u32) -> u32 {
    let hi = max.max(min);
    let rounded = value.round().clamp(f64::from(min), f64::from(hi));
    rounded as u32
}

/// Integer pixel dimensions of a viewport backing store or render request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ViewportSize {
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
}

/// Correlation token tying an asynchronous render request to its generation and sequence.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ViewportFrameToken {
    /// Monotonic sequence number issued when rendering begins or invalidates.
    pub seq: u64,
    /// Caller-owned scene or patient generation number.
    pub generation: u64,
}

/// Render job handed from [`WebViewViewportHost::begin_next_render`] to the renderer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ViewportRenderRequest<S> {
    /// Token that must be echoed back to [`WebViewViewportHost::complete_render`].
    pub token: ViewportFrameToken,
    /// Target backing-store size captured when the redraw was queued.
    pub size: ViewportSize,
    /// Snapshot of caller-owned view state to render.
    pub state: S,
}

/// Metadata describing the frame currently visible on the viewport surface.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PresentedFrame<S> {
    /// Token of the render that produced the visible frame.
    pub token: ViewportFrameToken,
    /// Exact backing-store size of the visible frame.
    pub size: ViewportSize,
    /// Renderer-reported scene revision matching the visible pixels.
    pub revision: u64,
    /// Exact view state used to render the visible frame.
    pub state: S,
}

/// Result of mapping a CSS client pick coordinate onto the currently visible frame.
#[derive(Debug, Clone, PartialEq)]
pub struct ViewportPick<S> {
    /// Horizontal pixel coordinate inside `presented.size.width`.
    pub x: f64,
    /// Vertical pixel coordinate inside `presented.size.height`.
    pub y: f64,
    /// Snapshot of the visible frame that was clicked.
    pub presented: PresentedFrame<S>,
}

/// Outcome returned by [`WebViewViewportHost::complete_render`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RenderCompletion {
    /// `true` if the completed frame was current and replaced the visible frame.
    pub presented: bool,
    /// `true` if another coalesced redraw is waiting to start.
    pub has_pending_redraw: bool,
}

#[derive(Debug, Clone)]
struct CapturedPointer {
    id: i64,
    last_x: f64,
    last_y: f64,
}

#[derive(Debug, Clone)]
struct PendingRedraw<S> {
    generation: u64,
    size: ViewportSize,
    state: S,
}

/// Platform-independent host state machine mirroring `metis_webview_viewport.js`.
///
/// Tracks pointer capture, drag deltas, wheel filtering, target resize clamping,
/// single-flight redraw coalescing, stale-frame rejection, and visible-frame
/// pick mapping without embedding any camera math or rendering logic.
#[derive(Debug, Clone)]
pub struct WebViewViewportHost<S> {
    bounds: ViewportBounds,
    target_size: ViewportSize,
    captured: Option<CapturedPointer>,
    in_flight: bool,
    seq: u64,
    generation: u64,
    pending: Option<PendingRedraw<S>>,
    presented: Option<PresentedFrame<S>>,
}

impl<S: Clone> WebViewViewportHost<S> {
    /// Creates a viewport host with the given dimension bounds and initial size.
    #[must_use]
    pub const fn new(bounds: ViewportBounds, initial_size: ViewportSize) -> Self {
        Self {
            bounds,
            target_size: initial_size,
            captured: None,
            in_flight: false,
            seq: 0,
            generation: 0,
            pending: None,
            presented: None,
        }
    }

    /// Returns the clamped backing-store size requested for future renders.
    #[must_use]
    pub const fn target_size(&self) -> ViewportSize {
        self.target_size
    }

    /// Returns the frame currently visible on the viewport surface, if any.
    #[must_use]
    pub const fn presented(&self) -> Option<&PresentedFrame<S>> {
        self.presented.as_ref()
    }

    /// Returns the active captured pointer ID, if a drag is in progress.
    #[must_use]
    pub fn captured_pointer(&self) -> Option<i64> {
        self.captured.as_ref().map(|p| p.id)
    }

    /// Returns the current host generation.
    #[must_use]
    pub const fn generation(&self) -> u64 {
        self.generation
    }

    /// Returns whether an asynchronous render request is currently in flight.
    #[must_use]
    pub const fn is_in_flight(&self) -> bool {
        self.in_flight
    }

    /// Updates `target_size` from a CSS layout resize without clearing `presented`.
    ///
    /// Keeping `presented` intact ensures picks during an in-flight resize still
    /// map onto the frame actually visible to the user.
    pub fn resize(&mut self, css_width: f64, css_height: f64) -> Option<ViewportSize> {
        let next = self.bounds.clamp(css_width, css_height)?;
        if next != self.target_size {
            self.target_size = next;
            return Some(next);
        }
        None
    }

    /// Begins pointer capture for the primary pointer if no capture is active.
    pub fn pointer_down(&mut self, pointer_id: i64, x: f64, y: f64) -> bool {
        if self.captured.is_some() || !x.is_finite() || !y.is_finite() {
            return false;
        }
        self.captured = Some(CapturedPointer {
            id: pointer_id,
            last_x: x,
            last_y: y,
        });
        true
    }

    /// Computes a drag delta `(dx, dy)` for the captured pointer only.
    pub fn pointer_move(&mut self, pointer_id: i64, x: f64, y: f64) -> Option<(f64, f64)> {
        if !x.is_finite() || !y.is_finite() {
            return None;
        }
        let pointer = self.captured.as_mut()?;
        if pointer.id != pointer_id {
            return None;
        }
        let dx = x - pointer.last_x;
        let dy = y - pointer.last_y;
        pointer.last_x = x;
        pointer.last_y = y;
        if dx == 0.0 && dy == 0.0 {
            None
        } else {
            Some((dx, dy))
        }
    }

    /// Releases capture if `pointer_id` matches the active captured pointer.
    pub fn pointer_up(&mut self, pointer_id: i64) -> bool {
        self.release_matching_pointer(pointer_id)
    }

    /// Cancels capture if `pointer_id` matches the active captured pointer.
    pub fn pointer_cancel(&mut self, pointer_id: i64) -> bool {
        self.release_matching_pointer(pointer_id)
    }

    /// Clears any active pointer capture when the window loses focus.
    pub fn focus_lost(&mut self) -> bool {
        self.captured.take().is_some()
    }

    fn release_matching_pointer(&mut self, pointer_id: i64) -> bool {
        if self.captured.as_ref().is_some_and(|p| p.id == pointer_id) {
            self.captured = None;
            true
        } else {
            false
        }
    }

    /// Filters a wheel delta, returning `Some(delta_y)` only for non-zero finite input.
    #[must_use]
    pub fn wheel(&self, delta_y: f64) -> Option<f64> {
        if delta_y.is_finite() && delta_y != 0.0 {
            Some(delta_y)
        } else {
            None
        }
    }

    /// Invalidates any presented and in-flight frames for a new scene or patient generation.
    pub fn invalidate(&mut self, generation: u64) {
        self.generation = generation;
        self.seq = self.seq.wrapping_add(1);
        self.pending = None;
        self.presented = None;
    }

    /// Queues or coalesces a redraw for `generation` using the latest `state` and `target_size`.
    ///
    /// If `generation` differs from the host's current generation, the old
    /// visible frame and any in-flight request are invalidated immediately.
    pub fn request_redraw(&mut self, generation: u64, state: S) {
        if generation != self.generation {
            self.invalidate(generation);
        }
        self.pending = Some(PendingRedraw {
            generation,
            size: self.target_size,
            state,
        });
    }

    /// Starts the latest coalesced redraw if no render is currently in flight.
    pub fn begin_next_render(&mut self) -> Option<ViewportRenderRequest<S>> {
        if self.in_flight {
            return None;
        }
        let pending = self.pending.take()?;
        self.in_flight = true;
        self.seq = self.seq.wrapping_add(1);
        Some(ViewportRenderRequest {
            token: ViewportFrameToken {
                seq: self.seq,
                generation: pending.generation,
            },
            size: pending.size,
            state: pending.state,
        })
    }

    /// Completes an asynchronous render, presenting it only if it is still current.
    pub fn complete_render(
        &mut self,
        token: ViewportFrameToken,
        size: ViewportSize,
        revision: u64,
        state: S,
    ) -> RenderCompletion {
        self.in_flight = false;
        let current = token.seq == self.seq && token.generation == self.generation;
        if current {
            self.presented = Some(PresentedFrame {
                token,
                size,
                revision,
                state,
            });
        }
        RenderCompletion {
            presented: current,
            has_pending_redraw: self.pending.is_some(),
        }
    }

    /// Maps a CSS client coordinate onto the currently visible frame's pixel coordinates.
    ///
    /// Returns `None` if no frame is presented, the visible frame belongs to a
    /// previous generation, or any input coordinate/rectangle is degenerate.
    #[must_use]
    #[allow(
        clippy::too_many_arguments,
        reason = "mirrors browser getBoundingClientRect + PointerEvent client coordinates"
    )]
    pub fn map_pick(
        &self,
        client_x: f64,
        client_y: f64,
        rect_left: f64,
        rect_top: f64,
        rect_width: f64,
        rect_height: f64,
        current_generation: u64,
    ) -> Option<ViewportPick<S>> {
        let presented = self.presented.as_ref()?;
        if presented.token.generation != current_generation || rect_width <= 0.0 || rect_height <= 0.0 {
            return None;
        }
        if !client_x.is_finite()
            || !client_y.is_finite()
            || !rect_left.is_finite()
            || !rect_top.is_finite()
            || !rect_width.is_finite()
            || !rect_height.is_finite()
        {
            return None;
        }
        let nx = ((client_x - rect_left) / rect_width).clamp(0.0, 1.0);
        let ny = ((client_y - rect_top) / rect_height).clamp(0.0, 1.0);
        Some(ViewportPick {
            x: nx * f64::from(presented.size.width),
            y: ny * f64::from(presented.size.height),
            presented: presented.clone(),
        })
    }

    /// Accept a reply only while the exact frame that was clicked remains visible.
    #[must_use]
    pub fn accept_pick_result(&self, token: ViewportFrameToken, current_generation: u64) -> bool {
        token.generation == current_generation
            && self
                .presented
                .as_ref()
                .is_some_and(|frame| frame.token == token)
    }
}

#[cfg(test)]
mod tests {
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
        let req = host.begin_next_render();
        assert!(req.is_some());
        if let Some(req) = req {
            let done = host.complete_render(req.token, req.size, 7, req.state);
            assert!(done.presented);
        }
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
        let first = host.begin_next_render();
        assert!(first.is_some());
        // Multiple rapid drags arrive while the first render is in flight.
        host.request_redraw(1, "v1");
        host.request_redraw(1, "v2");
        host.request_redraw(1, "v3");
        assert!(host.begin_next_render().is_none());
        if let Some(first) = first {
            let done = host.complete_render(first.token, first.size, 1, first.state);
            assert!(done.presented);
            assert!(done.has_pending_redraw);
        }
        // Only the latest coalesced state ("v3") is dispatched next.
        let second = host.begin_next_render();
        assert_eq!(second.as_ref().map(|r| r.state), Some("v3"));
        if let Some(second) = second {
            // Simulate stale completion from an outdated sequence token.
            let stale = ViewportFrameToken {
                seq: second.token.seq.saturating_sub(1),
                generation: 1,
            };
            assert!(!host.complete_render(stale, second.size, 2, "old").presented);
            assert!(host.complete_render(second.token, second.size, 3, second.state).presented);
        }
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
        let req_a = host.begin_next_render();
        assert!(req_a.is_some());
        // Switching patient invalidates generation 1 immediately.
        host.invalidate(2);
        assert!(host.presented().is_none());
        let old = req_a.as_ref().map(|r| r.token).expect("first frame");
        assert!(!host.accept_pick_result(old, 2));
        // Late render completion for patient A must be dropped.
        if let Some(req_a) = req_a {
            let done = host.complete_render(req_a.token, req_a.size, 10, req_a.state);
            assert!(!done.presented);
        }
        assert!(host.presented().is_none());
        assert_eq!(
            host.map_pick(160.0, 120.0, 0.0, 0.0, 320.0, 240.0, 2),
            None
        );
        // Once patient B presents, picks succeed only for generation 2.
        host.request_redraw(2, "patient_b");
        if let Some(req_b) = host.begin_next_render() {
            assert!(host.complete_render(req_b.token, req_b.size, 11, req_b.state).presented);
            assert!(host.accept_pick_result(req_b.token, 2));
        }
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
        if let Some(req) = host.begin_next_render() {
            assert!(host.complete_render(req.token, req.size, 9, req.state).presented);
        }
        // Container doubles in CSS size before the new frame finishes rendering.
        assert!(host.resize(640.0, 480.0).is_some());
        let mid_pick = host.map_pick(170.0, 130.0, 10.0, 10.0, 640.0, 480.0, 4);
        assert!(mid_pick.is_some());
        if let Some(ref pick) = mid_pick {
            assert!(host.accept_pick_result(pick.presented.token, 4));
            assert!((pick.x - 80.0).abs() < 1.0e-9);
            assert!((pick.y - 60.0).abs() < 1.0e-9);
            assert_eq!(pick.presented.size, ViewportSize { width: 320, height: 240 });
            assert_eq!(pick.presented.revision, 9);
        }
        // Once the resized frame presents, picks map onto 640x480.
        host.request_redraw(4, "cam_resized");
        if let Some(req) = host.begin_next_render() {
            assert!(host.complete_render(req.token, req.size, 9, req.state).presented);
        }
        let post_pick = host.map_pick(170.0, 130.0, 10.0, 10.0, 640.0, 480.0, 4);
        if let Some(pick) = mid_pick {
            assert!(!host.accept_pick_result(pick.presented.token, 4));
        }
        assert!(post_pick.is_some());
        if let Some(pick) = post_pick {
            assert!((pick.x - 160.0).abs() < 1.0e-9);
            assert!((pick.y - 120.0).abs() < 1.0e-9);
            assert_eq!(pick.presented.size, ViewportSize { width: 640, height: 480 });
        }
    }

    #[test]
    fn embedded_js_asset_exposes_metis_viewport_contract() {
        assert_eq!(WEBVIEW_VIEWPORT_ASSET_NAME, "metis_webview_viewport.js");
        assert!(WEBVIEW_VIEWPORT_JS.contains("MetisWebViewViewport"));
        assert!(WEBVIEW_VIEWPORT_JS.contains("setPointerCapture"));
        assert!(WEBVIEW_VIEWPORT_JS.contains("ResizeObserver"));
        assert!(WEBVIEW_VIEWPORT_JS.contains("mapClientPoint"));
        assert!(WEBVIEW_VIEWPORT_JS.contains("scene_revision"));
    }
}
