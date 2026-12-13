//! A bounded crossing from native accessibility callbacks to the window thread.
use super::input::Input;
use crate::native::{
    AccessibilityActionRequest, AccessibilityTree, MAX_ACCESSIBILITY_ACTIONS, MAX_WINDOW_EVENTS,
    WindowEvent,
};
use accesskit::{ActionHandler, ActionRequest, ActivationHandler, DeactivationHandler, TreeUpdate};
use accesskit_winit::Adapter;
use std::{
    io,
    sync::{Arc, Mutex},
};
use winit::{
    event_loop::{ActiveEventLoop, EventLoopProxy},
    window::Window,
};

#[derive(Debug)]
pub(super) struct Wake;

#[derive(Default)]
struct State {
    snapshot: Option<Arc<AccessibilityTree>>,
    active: bool,
    pending: Vec<AccessibilityActionRequest>,
    failure: Option<io::Error>,
}

#[derive(Clone)]
pub(super) struct Bridge {
    state: Arc<Mutex<State>>,
    proxy: EventLoopProxy<Wake>,
}

impl Bridge {
    pub(super) fn new(
        proxy: EventLoopProxy<Wake>,
        snapshot: Option<Arc<AccessibilityTree>>,
    ) -> Self {
        Self {
            state: Arc::new(Mutex::new(State {
                snapshot,
                ..State::default()
            })),
            proxy,
        }
    }

    pub(super) fn attach(&self, events: &ActiveEventLoop, window: &Window) -> Adapter {
        Adapter::with_direct_handlers(events, window, self.clone(), self.clone(), self.clone())
    }

    pub(super) fn update(
        &self,
        adapter: &mut Adapter,
        tree: &Arc<AccessibilityTree>,
    ) -> io::Result<()> {
        let active = {
            let mut state = self
                .state
                .lock()
                .map_err(|_| io::Error::other("accessibility lock poisoned"))?;
            state.snapshot = Some(tree.clone());
            state.active
        };
        // AccessKit can synchronously ask for a tree or issue another action.
        // Never hold the shared lock across callbacks.
        if active {
            adapter.update_if_active(|| tree.to_accesskit());
        }
        Ok(())
    }

    pub(super) fn drain(&self, input: &mut Input) -> io::Result<()> {
        let mut state = self
            .state
            .lock()
            .map_err(|_| io::Error::other("accessibility lock poisoned"))?;
        state.drain(input)
    }
}

impl State {
    /// Only the transition from empty to nonempty needs a wake.
    fn enqueue(&mut self, request: AccessibilityActionRequest) -> bool {
        if self.failure.is_some() {
            return false;
        }
        if self.pending.len() == MAX_ACCESSIBILITY_ACTIONS {
            self.failure = Some(io::Error::other("native accessibility queue overflow"));
            return false;
        }
        self.pending.push(request);
        self.pending.len() == 1
    }

    fn drain(&mut self, input: &mut Input) -> io::Result<()> {
        if let Some(error) = self.failure.take() {
            self.pending.clear();
            return Err(error);
        }
        // The entire queue must fit before any action reaches the input batch.
        if self.pending.len() > MAX_WINDOW_EVENTS.saturating_sub(input.events.len()) {
            self.pending.clear();
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "native input batch overflow",
            ));
        }
        for request in self.pending.drain(..) {
            input.push(WindowEvent::AccessibilityAction { request })?;
        }
        Ok(())
    }
}

impl ActivationHandler for Bridge {
    fn request_initial_tree(&mut self) -> Option<TreeUpdate> {
        let tree = {
            let mut state = self.state.lock().ok()?;
            state.active = true;
            state.snapshot.clone()
        };
        tree.map(|tree| tree.to_accesskit())
    }
}

impl DeactivationHandler for Bridge {
    fn deactivate_accessibility(&mut self) {
        if let Ok(mut state) = self.state.lock() {
            state.active = false;
        }
    }
}

impl ActionHandler for Bridge {
    fn do_action(&mut self, action: ActionRequest) {
        let Some(request) = AccessibilityActionRequest::from_accesskit(action) else {
            return;
        };
        let Ok(mut state) = self.state.lock() else {
            return;
        };
        // Release the lock before a potentially reentrant platform call.
        if state.enqueue(request) {
            drop(state);
            if self.proxy.send_event(Wake).is_err()
                && let Ok(mut state) = self.state.lock()
            {
                state.failure = Some(io::Error::new(
                    io::ErrorKind::BrokenPipe,
                    "accessibility wake failed",
                ));
            }
        }
    }
}

#[cfg(test)]
mod tests;
