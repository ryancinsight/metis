//! Writable stores and change delivery.

use super::dispatch::{Dispatcher, Listener};
use super::{Store, Subscription};
use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

/// Most listeners one store keeps; further subscriptions are refused.
pub const MAX_SUBSCRIBERS: usize = 256;
/// Most notification rounds one change may cascade through.
pub const MAX_CASCADE: usize = 64;

/// A change cascaded through more than [`MAX_CASCADE`] rounds; the store
/// holds the latest value, and later rounds were not delivered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CascadeLimit;

impl std::fmt::Display for CascadeLimit {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("reactive update cascaded past its round limit")
    }
}

impl std::error::Error for CascadeLimit {}

pub(super) struct Shared<T> {
    value: RefCell<T>,
    dispatcher: Rc<Dispatcher<T>>,
    pending: Cell<bool>,
}

/// A store whose value the owner sets.
pub struct Writable<T> {
    shared: Rc<Shared<T>>,
}

impl<T> Clone for Writable<T> {
    fn clone(&self) -> Self {
        Self {
            shared: Rc::clone(&self.shared),
        }
    }
}

impl<T: Clone + PartialEq + 'static> Writable<T> {
    /// A store holding `value`.
    #[must_use]
    pub fn new(value: T) -> Self {
        Self {
            shared: Rc::new(Shared {
                value: RefCell::new(value),
                dispatcher: Rc::new(Dispatcher::new()),
                pending: Cell::new(false),
            }),
        }
    }

    /// A copy of the current value.
    #[must_use]
    pub fn get(&self) -> T {
        self.shared.value.borrow().clone()
    }

    /// Replaces the value, notifying subscribers when it changed. Returns
    /// whether it changed.
    ///
    /// # Errors
    /// Returns [`CascadeLimit`] when listeners keep changing stores past
    /// [`MAX_CASCADE`] rounds; the value is still set.
    pub fn set(&self, value: T) -> Result<bool, CascadeLimit> {
        if *self.shared.value.borrow() == value {
            return Ok(false);
        }
        *self.shared.value.borrow_mut() = value;
        self.shared.notify().map(|()| true)
    }

    /// Changes the value in place with `change`, notifying subscribers when
    /// the result differs. Returns whether it changed.
    ///
    /// # Errors
    /// Returns [`CascadeLimit`] as [`Self::set`] does.
    pub fn update(&self, change: impl FnOnce(&mut T)) -> Result<bool, CascadeLimit> {
        let mut next = self.get();
        change(&mut next);
        self.set(next)
    }

    /// Number of live subscriptions.
    #[must_use]
    pub fn subscriber_count(&self) -> usize {
        self.shared.dispatcher.subscriber_count()
    }

    #[cfg(test)]
    pub(super) fn is_notifying(&self) -> bool {
        self.shared.dispatcher.is_delivering()
    }

    #[cfg(test)]
    pub(super) fn has_empty_slot(&self) -> bool {
        self.shared.dispatcher.has_empty_slot()
    }

    pub(super) fn downgrade(&self) -> Weak<Shared<T>> {
        Rc::downgrade(&self.shared)
    }

    pub(super) fn from_shared(shared: Rc<Shared<T>>) -> Self {
        Self { shared }
    }
}

impl<T: Clone + PartialEq + 'static> Store<T> for Writable<T> {
    fn with<R>(&self, read: impl FnOnce(&T) -> R) -> R {
        read(&self.shared.value.borrow())
    }

    fn subscribe(&self, listener: impl FnMut(&T) + 'static) -> Subscription {
        self.shared.subscribe(Box::new(listener))
    }
}

impl<T: Clone + PartialEq + 'static> Shared<T> {
    fn subscribe(&self, listener: Listener<T>) -> Subscription {
        let current = self.value.borrow().clone();
        self.dispatcher.subscribe(
            listener,
            &current,
            || self.pending.get(),
            |dispatcher| {
                self.pending.set(false);
                let snapshot = self.value.borrow().clone();
                dispatcher.dispatch_event(&snapshot);
                self.pending.get()
            },
            || self.pending.set(false),
        )
    }

    /// Delivers the current value to every listener, repeating while a
    /// listener changed this store during delivery.
    fn notify(&self) -> Result<(), CascadeLimit> {
        if self.dispatcher.is_delivering() {
            // The running delivery loop sees the change after its round.
            self.pending.set(true);
            return Ok(());
        }
        self.dispatcher.deliver(
            |dispatcher| {
                self.pending.set(false);
                let snapshot = self.value.borrow().clone();
                dispatcher.dispatch_event(&snapshot);
                self.pending.get()
            },
            || self.pending.set(false),
        )
    }
}
