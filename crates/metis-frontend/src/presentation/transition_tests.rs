//! A declared transition sampled at the paint boundary.
//!
//! These tests drive the sampler against real layouts: the document declares
//! the transition and the colors, and the overlay writes the interpolated
//! value into the commands the animated element owns.

use super::transition::{TICK_INTERVAL, Transitions};
use metis_platform::MotionPreference;
use metis_platform::framebuffer::Damage;
use metis_ui_lang::{
    Color, DisplayList, LayoutViewport, Rect, TransitionProperty, compute_layout, parse_markup,
};
use std::time::Duration;

const SOURCE: Color = Color::rgb(255, 255, 255);
const TARGET: Color = Color::rgb(0, 0, 0);

/// A form whose badge paints `color` and declares a 150 ms color transition.
fn layout(color: &str) -> DisplayList {
    render("", color)
}

/// The same form with one element ahead of the badge, so every later element
/// index shifts.
fn shifted(color: &str) -> DisplayList {
    render(
        r#"  <text id="lead" style="color: #4a5568; font-size: 13px;">Lead</text>
"#,
        color,
    )
}

fn render(leading: &str, color: &str) -> DisplayList {
    let markup = format!(
        r#"<screen id="root" style="display: flex; flex-direction: column; width: 100%; height: 100%; background-color: #ffffff;">
{leading}  <text id="badge" style="color: {color}; font-size: 13px; transition: color 150ms linear;">SYSTEM READY</text>
</screen>"#
    );
    let document = parse_markup(&markup).expect("authored markup");
    compute_layout(&document, LayoutViewport::new(400, 200)).expect("bounded layout")
}

fn badge_color(display: &DisplayList) -> Option<Color> {
    let badge = display.element_index("badge")?;
    display.element_color(badge, TransitionProperty::Color)
}

#[test]
fn a_transition_samples_from_the_shown_color_to_the_painted_one() {
    let painted = layout("#ffffff");
    let mut next = layout("#000000");
    let mut transitions = Transitions::default();
    transitions.observe(
        &next,
        Some(&painted),
        MotionPreference::Full,
        Some(Duration::ZERO),
    );
    assert_eq!(transitions.next_tick(), Some(TICK_INTERVAL));

    // The frame that starts the run paints the color the surface already
    // showed, so the change is never a jump.
    transitions.apply(&mut next, Some(Duration::ZERO));
    assert_eq!(badge_color(&next), Some(SOURCE));

    transitions.apply(&mut next, Some(Duration::from_millis(150)));
    assert_eq!(badge_color(&next), Some(TARGET));
    assert_eq!(
        transitions.next_tick(),
        None,
        "a settled run schedules no tick"
    );
}

#[test]
fn a_sample_between_the_endpoints_moves_without_reaching_either() {
    let painted = layout("#ffffff");
    let mut next = layout("#000000");
    let mut transitions = Transitions::default();
    transitions.observe(
        &next,
        Some(&painted),
        MotionPreference::Full,
        Some(Duration::ZERO),
    );
    transitions.apply(&mut next, Some(Duration::from_millis(75)));
    let middle = badge_color(&next).expect("sampled badge");
    assert_ne!(middle, SOURCE);
    assert_ne!(middle, TARGET);
    assert_eq!(middle, Color::rgb(128, 128, 128));

    // Sampling is a function of elapsed time, so the same instant repeats.
    let mut repeated = layout("#000000");
    transitions.observe(
        &repeated,
        Some(&painted),
        MotionPreference::Full,
        Some(Duration::ZERO),
    );
    transitions.apply(&mut repeated, Some(Duration::from_millis(75)));
    assert_eq!(badge_color(&repeated), Some(middle));
}

#[test]
fn an_interruption_starts_from_the_sampled_value() {
    use tracing::info_span;
    let _trace = super::diagnostics::tracing_guard();
    let _case = info_span!("linear_retarget").entered();
    let (mut transitions, mut shown, mut next) = info_span!("arrange").in_scope(|| {
        let source = layout("#ffffff");
        let mut shown = layout("#000000");
        let mut transitions = Transitions::default();
        transitions.observe(
            &shown,
            Some(&source),
            MotionPreference::Full,
            Some(Duration::ZERO),
        );
        transitions.apply(&mut shown, Some(Duration::from_millis(30)));
        assert_eq!(badge_color(&shown), Some(Color::rgb(204, 204, 204)));
        (transitions, shown, layout("#ff0000"))
    });

    // The previous presentation is stale at the interruption. At 75 ms
    // white to black reaches 127.5, stored as 128. Redirection to red
    // then passes (191.5,64,64) at its own midpoint before reaching red.
    let now = Some(Duration::from_millis(75));
    info_span!("act")
        .in_scope(|| transitions.observe(&next, Some(&shown), MotionPreference::Full, now));
    for (ms, ink, reference, running) in [
        (75, Color::rgb(128, 128, 128), "#808080", true),
        (150, Color::rgb(192, 64, 64), "#c04040", true),
        (225, Color::rgb(255, 0, 0), "#ff0000", false),
        (226, Color::rgb(255, 0, 0), "#ff0000", false),
    ] {
        let damage = info_span!("act", ms)
            .in_scope(|| transitions.apply(&mut next, Some(Duration::from_millis(ms))));
        info_span!("assert", ms).in_scope(|| {
            if ms == 75 {
                // Also compare with a sampled presentation at this timestamp.
                let mut original = Transitions::default();
                let black = layout("#000000");
                original.observe(
                    &black,
                    Some(&layout("#ffffff")),
                    MotionPreference::Full,
                    Some(Duration::ZERO),
                );
                original.apply(&mut shown, now);
                assert_eq!(badge_color(&next), badge_color(&shown));
            }
            assert_eq!(badge_color(&next), Some(ink));
            assert_eq!(transitions.next_tick(), running.then_some(TICK_INTERVAL));
            assert_eq!(damage == Damage::Unchanged, ms == 226);
            let render = |list: &DisplayList| {
                let mut frame =
                    metis_platform::Framebuffer::new(400, 200).expect("transition surface");
                list.render_to(&mut frame);
                frame
            };
            let actual = render(&next);
            let expected = render(&layout(reference));
            assert!(actual.pixels() == expected.pixels(), "retarget at {ms} ms");
        });
    }
}

#[test]
fn a_run_follows_its_element_when_a_relayout_renumbers_it() {
    let painted = layout("#ffffff");
    let next = layout("#000000");
    let mut transitions = Transitions::default();
    transitions.observe(
        &next,
        Some(&painted),
        MotionPreference::Full,
        Some(Duration::ZERO),
    );

    // A leading element shifts every later index; the run is keyed on the
    // authored identifier, so it still addresses the badge.
    let mut moved = shifted("#000000");
    transitions.observe(
        &moved,
        Some(&next),
        MotionPreference::Full,
        Some(Duration::from_millis(75)),
    );
    transitions.apply(&mut moved, Some(Duration::from_millis(75)));
    let sampled = badge_color(&moved).expect("sampled badge");
    assert_ne!(sampled, TARGET, "the run lost its element on relayout");
    assert_ne!(sampled, SOURCE);
}

#[test]
fn reduced_motion_paints_the_target_in_one_frame() {
    let painted = layout("#ffffff");
    let mut next = layout("#000000");
    let mut transitions = Transitions::default();
    transitions.observe(
        &next,
        Some(&painted),
        MotionPreference::Reduced,
        Some(Duration::ZERO),
    );
    assert_eq!(transitions.next_tick(), None);
    assert_eq!(
        transitions.apply(&mut next, Some(Duration::ZERO)),
        Damage::Unchanged
    );
    assert_eq!(badge_color(&next), Some(TARGET));
}

#[test]
fn a_host_without_a_clock_paints_the_target() {
    let painted = layout("#ffffff");
    let mut next = layout("#000000");
    let mut transitions = Transitions::default();
    transitions.observe(&next, Some(&painted), MotionPreference::Full, None);
    assert_eq!(transitions.next_tick(), None);
    assert_eq!(transitions.apply(&mut next, None), Damage::Unchanged);
    assert_eq!(
        badge_color(&next),
        Some(TARGET),
        "an untimed host must not leave a value part-way"
    );
}

#[test]
fn a_transition_damages_only_its_element() {
    let painted = layout("#ffffff");
    let mut next = layout("#000000");
    let mut transitions = Transitions::default();
    transitions.observe(
        &next,
        Some(&painted),
        MotionPreference::Full,
        Some(Duration::ZERO),
    );
    transitions.apply(&mut next, Some(Duration::from_millis(75)));

    let surface = Rect::new(0, 0, 400, 200);
    let Damage::Region(region) = next.damage_since(&painted, surface) else {
        panic!("a recolored run must damage a region, not the surface");
    };

    // The damage is exactly the extent the sampler recolored: no other command
    // moved, and the frame claims no pixel the transition did not touch.
    let badge = next.element_index("badge").expect("authored badge");
    let mut probe = next.copy_with_room(0).expect("bounded copy");
    let repainted = probe
        .recolor(badge, TransitionProperty::Color, Color::rgb(1, 2, 3))
        .expect("a recolored run");
    assert_eq!(region, repainted);
    assert!(region.width < surface.width && region.height < surface.height);
}

#[test]
fn a_tick_reuses_the_frame_buffer_it_samples() {
    let painted = layout("#ffffff");
    let mut next = layout("#000000");
    let mut transitions = Transitions::default();
    transitions.observe(
        &next,
        Some(&painted),
        MotionPreference::Full,
        Some(Duration::ZERO),
    );
    transitions.apply(&mut next, Some(Duration::ZERO));

    // A tick rewrites colors in the frame the surface shows; it never rebuilds
    // the command storage, which is what keeps it allocation-free.
    let buffer = next.commands().as_ptr();
    let count = next.commands().len();
    assert!(matches!(
        transitions.apply(&mut next, Some(Duration::from_millis(16))),
        Damage::Region(_)
    ));
    assert_eq!(next.commands().as_ptr(), buffer, "a tick moved the frame");
    assert_eq!(next.commands().len(), count);
}
