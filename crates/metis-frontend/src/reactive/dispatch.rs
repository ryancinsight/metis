//! Shared subscriber slot table and bounded cascade delivery loop.

use super::{CascadeLimit, MAX_CASCADE, MAX_SUBSCRIBERS, Subscription};
use std::cell::{Cell, RefCell};
use std::rc::Rc;

pub(super) type Listener<E> = Box<dyn FnMut(&E)>;

struct Slot<E> {
    id: u64,
    /// `None` while the listener runs, so it can be called without holding a
    /// borrow of the slot list.
    listener: Option<Listener<E>>,
}

/// Holds subscriber slots and coordinates re-entrant, unwind-safe delivery.
pub(super) struct Dispatcher<E> {
    slots: RefCell<Vec<Slot<E>>>,
    next_id: Cell<u64>,
    delivering: Cell<bool>,
}

struct DeliveryGuard<'a, C: FnOnce()> {
    delivering: &'a Cell<bool>,
    clear_pending: Option<C>,
}

impl<C: FnOnce()> Drop for DeliveryGuard<'_, C> {
    fn drop(&mut self) {
        if let Some(clear_pending) = self.clear_pending.take() {
            clear_pending();
        }
        self.delivering.set(false);
    }
}

struct SlotGuard<'a, E: 'static> {
    dispatcher: &'a Dispatcher<E>,
    id: u64,
    listener: Option<Listener<E>>,
}

impl<E: 'static> SlotGuard<'_, E> {
    fn finish(mut self) {
        let Some(listener) = self.listener.take() else {
            return;
        };
        if let Some(slot) = self
            .dispatcher
            .slots
            .borrow_mut()
            .iter_mut()
            .find(|slot| slot.id == self.id)
        {
            slot.listener = Some(listener);
        }
    }
}

impl<E: 'static> Drop for SlotGuard<'_, E> {
    fn drop(&mut self) {
        if self.listener.is_some() {
            // Unwound while the listener was out of its slot: drop the slot
            // rather than leaking a zombie `None` entry against MAX_SUBSCRIBERS.
            self.dispatcher.remove(self.id);
        }
    }
}

impl<E: 'static> Dispatcher<E> {
    pub(super) fn new() -> Self {
        Self {
            slots: RefCell::new(Vec::new()),
            next_id: Cell::new(0),
            delivering: Cell::new(false),
        }
    }

    pub(super) fn subscriber_count(&self) -> usize {
        self.slots.borrow().len()
    }

    pub(super) fn is_delivering(&self) -> bool {
        self.delivering.get()
    }

    #[cfg(test)]
    pub(super) fn has_empty_slot(&self) -> bool {
        self.slots
            .borrow()
            .iter()
            .any(|slot| slot.listener.is_none())
    }

    pub(super) fn remove(&self, id: u64) {
        self.slots.borrow_mut().retain(|slot| slot.id != id);
    }

    /// Reserves a slot before invoking `listener` with `initial`.
    ///
    /// If this call starts delivery, mutations made during `initial` remain
    /// pending until `listener` returns and are drained before `subscribe`
    /// completes so the new subscriber never misses them.
    pub(super) fn subscribe(
        self: &Rc<Self>,
        listener: Listener<E>,
        initial: &E,
        has_pending: impl FnOnce() -> bool,
        next_round: impl FnMut(&Self) -> bool,
        clear_pending: impl FnOnce(),
    ) -> Subscription {
        if self.slots.borrow().len() >= MAX_SUBSCRIBERS {
            return Subscription::inert();
        }
        let id = self.next_id.get();
        self.next_id.set(id + 1);
        self.slots.borrow_mut().push(Slot { id, listener: None });
        let guard = (!self.delivering.get()).then(|| {
            self.delivering.set(true);
            DeliveryGuard {
                delivering: &self.delivering,
                clear_pending: Some(clear_pending),
            }
        });
        let mut slot_guard = SlotGuard {
            dispatcher: self,
            id,
            listener: Some(listener),
        };
        if let Some(callback) = slot_guard.listener.as_mut() {
            callback(initial);
        }
        slot_guard.finish();
        if let Some(guard) = guard {
            if has_pending() {
                let _ = self.drain_locked(next_round);
            }
            drop(guard);
        }
        let weak = Rc::downgrade(self);
        Subscription::new(move || {
            if let Some(dispatcher) = weak.upgrade() {
                dispatcher.remove(id);
            }
        })
    }

    /// Runs delivery when idle, or leaves the recorded mutation for the active
    /// delivery loop.
    pub(super) fn deliver(
        &self,
        next_round: impl FnMut(&Self) -> bool,
        clear_pending: impl FnOnce(),
    ) -> Result<(), CascadeLimit> {
        if self.delivering.get() {
            return Ok(());
        }
        self.delivering.set(true);
        let _guard = DeliveryGuard {
            delivering: &self.delivering,
            clear_pending: Some(clear_pending),
        };
        self.drain_locked(next_round)
    }

    fn drain_locked(&self, mut next_round: impl FnMut(&Self) -> bool) -> Result<(), CascadeLimit> {
        let mut rounds = 0;
        loop {
            rounds += 1;
            if !next_round(self) {
                return Ok(());
            }
            if rounds == MAX_CASCADE {
                return Err(CascadeLimit);
            }
        }
    }

    pub(super) fn dispatch_event(&self, event: &E) {
        let ids: Vec<u64> = self.slots.borrow().iter().map(|slot| slot.id).collect();
        for id in ids {
            self.call(id, event);
        }
    }

    /// Runs listener `id` without holding the slot list, then restores it
    /// unless it unsubscribed or panicked while running.
    fn call(&self, id: u64, event: &E) {
        let taken = self
            .slots
            .borrow_mut()
            .iter_mut()
            .find(|slot| slot.id == id)
            .and_then(|slot| slot.listener.take());
        let Some(listener) = taken else {
            return;
        };
        let mut slot_guard = SlotGuard {
            dispatcher: self,
            id,
            listener: Some(listener),
        };
        if let Some(callback) = slot_guard.listener.as_mut() {
            callback(event);
        }
        slot_guard.finish();
    }
}
