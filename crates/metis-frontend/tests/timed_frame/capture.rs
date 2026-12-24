//! Test-owned presentation time stays separate from transport time.
//! Read both sides of a synchronous frame under one exclusive application borrow.
use metis_core::ErrorCode;
use metis_frontend::{ApplicationCommand, FocusOrigin, FrontendApp, InfusionInputs};
use metis_ipc::{MemoryTransport, client::HandshakeError};
use metis_platform::{Color, Damage, MotionPreference, Rect};
use metis_ui_lang::{SemanticTree, TransitionProperty};
use std::time::Duration;

pub type Form = FrontendApp<MemoryTransport>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Policy {
    Full,
    Reduced,
    Interrupt,
    Settle,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    Ready,
    Disconnect,
    Tick,
    PolicyChange,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    Clock,
    Identity,
    Damage,
    Scheduled,
    Repaint,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Id {
    pub policy: Policy,
    pub sequence: usize,
    pub millis: u64,
    pub revision: (u64, u64),
}

pub struct State {
    pub id: Id,
    pub tree: SemanticTree,
    pub focus: String,
    pub bounds: Rect,
}

pub struct Paint {
    pub id: Id,
    pub pixels: Vec<u32>,
    pub color: Color,
    pub damage: Damage,
    pub scheduled: Option<Duration>,
    pub repainted: Option<bool>,
}

pub struct Frame {
    pub state: State,
    pub paint: Paint,
}

impl Frame {
    pub fn check_idle(&self) -> Result<(), Error> {
        if self.paint.damage != Damage::Unchanged {
            return Err(Error::Damage);
        }
        if self.paint.scheduled.is_some() {
            return Err(Error::Scheduled);
        }
        if self.paint.repainted != Some(false) {
            return Err(Error::Repaint);
        }
        Ok(())
    }
}

pub fn join(state: State, paint: Paint) -> Result<Frame, Error> {
    if state.id != paint.id {
        return Err(Error::Identity);
    }
    Ok(Frame { state, paint })
}

pub fn form() -> Form {
    let (transport, peer) = MemoryTransport::pair();
    let mut app = Form::new(transport, 800, 600).expect("real form");
    app.set_inputs(
        "frame-709",
        InfusionInputs {
            weight_kg: 60.0,
            concentration_mg_ml: 2.0,
            target_dose_mcg_kg_min: 0.2,
        },
    )
    .expect("synthetic data");
    assert!(
        app.focus_control("btn-calc", FocusOrigin::Keyboard)
            .expect("focus")
    );
    drop(peer);
    app
}

pub fn close(app: &mut Form) {
    let error = app
        .init(std::process::id(), [7; 16])
        .expect_err("closed peer");
    assert!(
        matches!(error,HandshakeError::Local(ref e) if e.code==ErrorCode::ConnectionClosed),
        "{error:?}"
    );
}

pub struct Clock {
    app: Form,
    policy: Policy,
    millis: u64,
    sequence: usize,
}

impl Clock {
    pub fn new(policy: Policy) -> Self {
        let mut app = form();
        app.set_motion_preference(if policy == Policy::Reduced {
            MotionPreference::Reduced
        } else {
            MotionPreference::Full
        });
        Self {
            app,
            policy,
            millis: 0,
            sequence: 0,
        }
    }

    fn id(&self) -> Id {
        Id {
            policy: self.policy,
            sequence: self.sequence,
            millis: self.millis,
            revision: self.app.accessibility_revision(),
        }
    }

    pub fn step(&mut self, ms: u64, step: Step) -> Result<Frame, Error> {
        if ms < self.millis {
            return Err(Error::Clock);
        }
        self.millis = ms;
        self.sequence += 1;
        self.app.set_now(Duration::from_millis(ms));
        let repainted = match step {
            Step::Ready => None,
            Step::Disconnect => {
                close(&mut self.app);
                None
            }
            Step::Tick => Some(self.app.advance_transitions()),
            Step::PolicyChange => {
                match self.policy {
                    Policy::Interrupt => self
                        .app
                        .activate_command(ApplicationCommand::ThemeDark)
                        .expect("interrupt with palette change"),
                    Policy::Settle => {
                        self.app.set_motion_preference(MotionPreference::Reduced);
                        self.app.render().expect("apply reduced motion");
                    }
                    Policy::Full | Policy::Reduced => self.app.render().expect("repeat batch"),
                }
                None
            }
        };
        let state = State {
            id: self.id(),
            tree: self.app.semantic_tree().expect("semantic projection"),
            focus: self.app.focused_control().to_owned(),
            bounds: self.app.painted_rect("status-badge").expect("badge bounds"),
        };
        let display = self.app.painted_display().expect("painted frame");
        let badge = display.element_index("status-badge").expect("badge owner");
        let paint = Paint {
            color: display
                .element_color(badge, TransitionProperty::Color)
                .expect("badge color"),
            pixels: self.app.framebuffer().pixels().to_vec(),
            damage: self.app.take_damage(),
            scheduled: self.app.next_tick(),
            repainted,
            id: self.id(),
        };
        join(state, paint)
    }
}
