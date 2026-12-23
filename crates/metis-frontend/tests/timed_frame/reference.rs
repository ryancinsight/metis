//! The expected scene never receives a clock. Paint the entire command
//! stream with the expected ink, bypassing recolor, damage and tick sampling.
use super::capture::{Form, Frame, Policy, Step, close, form};
use metis_frontend::ApplicationCommand;
use metis_platform::{Color, Damage, Framebuffer, Rect};
use metis_ui_lang::{DisplayCommand, DisplayList, SemanticNode};
use std::time::Duration;

const READY: Color = Color::rgb(154, 230, 180);
const CLOSED: Color = Color::rgb(254, 178, 178);

/// For CSS ease-out the abscissa at parameter t is (87t²−37t³)/50,
/// strictly increasing inside [0,1], and the ordinate is 3t²−2t³.
/// Bracket the exact inverse at ms/150 on a dyadic grid. Check that the
/// endpoints round to the same RGB bytes. Monotonicity then certifies those
/// bytes throughout the interval, including the exact inverse.
/// At scale 2^32 the largest product is below 150×87×2^96 < 2^110.
/// No floating-point approximation or production easing call enters here.
pub fn badge(ms: u64) -> Color {
    const SCALE: u128 = 1 << 32;
    const CUBE: u128 = SCALE * SCALE * SCALE;
    if ms >= 150 {
        return CLOSED;
    }
    let (mut lo, mut hi) = (0, SCALE);
    while hi - lo > 1 {
        let t = lo.midpoint(hi);
        if 150 * t * t * (87 * SCALE - 37 * t) <= 50 * u128::from(ms) * CUBE {
            lo = t;
        } else {
            hi = t;
        }
    }
    let at = |t: u128| {
        let y = t * t * (3 * SCALE - 2 * t);
        let mix = |a: u8, b: u8| {
            let value = u128::from(a) * (CUBE - y) + u128::from(b) * y;
            u8::try_from((value + CUBE / 2) / CUBE).expect("rounded convex combination")
        };
        Color::rgb(mix(154, 254), mix(230, 178), mix(180, 178))
    };
    let color = at(lo);
    assert_eq!(color, at(hi), "unresolved rounding at {ms} ms");
    color
}

fn node<'a>(root: &'a SemanticNode, id: &str) -> Option<&'a SemanticNode> {
    if root.id.as_deref() == Some(id) {
        return Some(root);
    }
    root.children.iter().find_map(|child| node(child, id))
}

pub struct Scene {
    app: Form,
    policy: Policy,
    settled: bool,
    start: Option<u64>,
    sequence: usize,
}

impl Scene {
    pub fn new(policy: Policy) -> Self {
        Self {
            app: form(),
            policy,
            settled: policy == Policy::Reduced,
            start: None,
            sequence: 0,
        }
    }

    fn expected_color(&mut self, ms: u64, step: Step) -> Color {
        if step == Step::Disconnect {
            close(&mut self.app);
            self.start = Some(ms);
        }
        if step == Step::PolicyChange {
            if self.policy == Policy::Interrupt {
                self.app
                    .activate_command(ApplicationCommand::ThemeDark)
                    .expect("settled theme");
                self.settled = true;
            } else if self.policy == Policy::Settle {
                self.settled = true;
            }
        }
        match self.start {
            None => READY,
            Some(_) if self.settled => CLOSED,
            Some(start) => badge(ms - start),
        }
    }

    pub fn verify(&mut self, frame: &Frame, ms: u64, step: Step, previous: Option<&Frame>) {
        let color = self.expected_color(ms, step);
        self.sequence += 1;
        let state = &frame.state;
        let paint = &frame.paint;
        assert_eq!(state.id, paint.id);
        assert_eq!(state.id.sequence, self.sequence);
        assert_eq!(state.id.millis, ms);
        assert_eq!(state.id.policy, self.policy);
        assert_eq!(
            state.tree,
            self.app.semantic_tree().expect("target semantics")
        );
        let label = if self.start.is_some() {
            "SESSION CLOSED"
        } else {
            "SYSTEM READY"
        };
        assert_eq!(
            node(&state.tree.root, "status-badge").expect("badge").name,
            label
        );
        assert_eq!(
            node(&state.tree.root, "label-patient")
                .expect("field")
                .value
                .as_deref(),
            Some("frame-709")
        );
        assert_eq!(state.focus, "btn-calc");
        assert!(
            node(&state.tree.root, &state.focus)
                .expect("focus target")
                .focusable
        );
        assert_eq!(
            state.bounds,
            self.app
                .painted_rect("status-badge")
                .expect("target bounds")
        );
        assert_eq!(paint.color, color);
        let (expected, damage) = self.redraw(label, color);
        assert_eq!(paint.pixels.len(), expected.pixels().len());
        assert_eq!(
            paint
                .pixels
                .iter()
                .zip(expected.pixels())
                .position(|(a, b)| a != b),
            None,
            "first divergent pixel"
        );
        let active = self
            .start
            .is_some_and(|start| ms - start < 150 && !self.settled);
        assert_eq!(paint.scheduled, active.then_some(Duration::from_millis(16)));
        match step {
            Step::Ready => assert_eq!(paint.damage, Damage::Full),
            Step::Disconnect => assert_ne!(paint.damage, Damage::Unchanged),
            Step::PolicyChange => {
                let changed = matches!(self.policy, Policy::Interrupt | Policy::Settle);
                assert_eq!(paint.damage != Damage::Unchanged, changed);
                assert_eq!(
                    paint.pixels != previous.expect("preceding sample").paint.pixels,
                    changed
                );
            }
            Step::Tick => Self::verify_tick(
                frame,
                previous.expect("tick follows presentation"),
                damage,
                active,
            ),
        }
    }

    fn verify_tick(frame: &Frame, prior: &Frame, damage: Rect, active: bool) {
        let state = &frame.state;
        let paint = &frame.paint;

        assert_eq!(state.id.revision, prior.state.id.revision);
        let changed = paint.color != prior.paint.color;
        assert_eq!(paint.pixels != prior.paint.pixels, changed);
        assert_eq!(paint.repainted, Some(changed));
        assert_eq!(
            paint.damage,
            if changed {
                Damage::Region(damage)
            } else {
                Damage::Unchanged
            }
        );
        if !active && !changed {
            assert_eq!(frame.check_idle(), Ok(()));
        }
    }

    fn redraw(&self, label: &str, color: Color) -> (Framebuffer, Rect) {
        let display = self.app.painted_display().expect("unanimated target");
        let mut commands = display.commands().to_vec();
        let mut bounds = None;
        for command in &mut commands {
            if let DisplayCommand::DrawText { text, x, y, style } = command
                && &**text == label
            {
                assert!(bounds.is_none(), "ambiguous badge");
                assert_eq!(
                    style.color,
                    if self.start.is_some() { CLOSED } else { READY }
                );
                bounds = style.extent(*x, *y, text);
                style.color = color;
            }
        }
        let mut surface = Framebuffer::new(800, 600).expect("form size");
        surface.clear(Color::rgb(240, 244, 248));
        DisplayList::from_commands(commands).render_to(&mut surface);
        (surface, bounds.expect("badge glyph bounds"))
    }
}
