//! Executable joint frame contract for ADR 0060 and issue 709.
#[path = "timed_frame/capture.rs"]
mod capture;
#[path = "timed_frame/reference.rs"]
mod reference;

use capture::{Clock, Error, Frame, Policy, Step, join};
use metis_platform::{Color, Damage};
use metis_ui_lang::{Easing, Transition, TransitionProperty};
use std::time::Duration;
use tracing::info_span;

fn trace() -> tracing::subscriber::DefaultGuard {
    tracing::subscriber::set_default(
        tracing_subscriber::fmt()
            .with_test_writer()
            .with_span_events(tracing_subscriber::fmt::format::FmtSpan::FULL)
            .finish(),
    )
}

#[test]
fn sampled_badge_matches_the_exact_css_curve_at_every_whole_millisecond() {
    let _trace = trace();
    let _test = info_span!("exact_css_samples").entered();
    let curve = info_span!("arrange").in_scope(|| {
        Transition::new(TransitionProperty::Color, 150, Easing::EaseOut)
            .expect("authored transition")
    });
    for ms in 0..=151 {
        let actual = info_span!("act", ms).in_scope(|| {
            curve.sample(
                Color::rgb(154, 230, 180),
                Color::rgb(254, 178, 178),
                Duration::from_millis(ms),
            )
        });
        info_span!("assert", ms).in_scope(|| assert_eq!(actual, reference::badge(ms)));
    }
}

#[test]
fn semantic_target_and_presented_pixels_share_the_same_step() {
    let _trace = trace();
    for policy in [
        Policy::Full,
        Policy::Reduced,
        Policy::Interrupt,
        Policy::Settle,
    ] {
        let _case = info_span!("timed_form", ?policy).entered();
        let (mut clock, mut oracle) =
            info_span!("arrange").in_scope(|| (Clock::new(policy), reference::Scene::new(policy)));
        let mut previous = None;
        // Start after a nonzero delay to distinguish elapsed from absolute time.
        for (ms, step) in [
            (0, Step::Ready),
            (37, Step::Disconnect),
            (37, Step::Tick),
            (38, Step::Tick),
            (87, Step::Tick),
            (112, Step::Tick),
            (112, Step::PolicyChange),
            (113, Step::Tick),
            (137, Step::Tick),
            (186, Step::Tick),
            (187, Step::Tick),
            (187, Step::Tick),
            (500, Step::Tick),
        ] {
            let frame = info_span!("act", ms, ?step)
                .in_scope(|| clock.step(ms, step).expect("monotone sample"));
            info_span!("assert", ms, ?step).in_scope(|| {
                oracle.verify(&frame, ms, step, previous.as_ref());
            });
            previous = Some(frame);
        }
    }
}

#[test]
fn mismatched_frames_backwards_time_and_unexpected_idle_work_are_rejected() {
    let _trace = trace();
    let _case = info_span!("negative_controls").entered();
    let mut clock = info_span!("arrange").in_scope(|| Clock::new(Policy::Full));
    let (first, second, backwards, mut idle) = info_span!("act").in_scope(|| {
        let first = clock.step(42, Step::Ready).expect("initial");
        let second = clock.step(42, Step::Tick).expect("same time");
        let backwards = clock.step(41, Step::Tick).err();
        let idle = clock
            .step(43, Step::Tick)
            .expect("monotone after rejection");
        (first, second, backwards, idle)
    });
    let _assert = info_span!("assert").entered();
    assert_eq!(backwards, Some(Error::Clock));
    assert_eq!(idle.state.id.sequence, second.state.id.sequence + 1);
    assert_eq!(join(first.state, second.paint).err(), Some(Error::Identity));
    assert_eq!(idle.check_idle(), Ok(()));
    idle.paint.damage = Damage::Full;
    assert_eq!(idle.check_idle(), Err(Error::Damage));
    idle.paint.damage = Damage::Unchanged;
    idle.paint.scheduled = Some(Duration::from_millis(16));
    assert_eq!(idle.check_idle(), Err(Error::Scheduled));
    idle.paint.scheduled = None;
    idle.paint.repainted = Some(true);
    assert_eq!(idle.check_idle(), Err(Error::Repaint));
    let Frame { state, mut paint } = idle;
    paint.id.millis += 1;
    assert_eq!(join(state, paint).err(), Some(Error::Identity));
}
