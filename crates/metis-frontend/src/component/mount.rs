//! Single-owner effects and disposal.
use super::Component;
use std::rc::{Rc, Weak};

/// Single-use proof of ownership for one pending result.
///
/// A weak reference prevents reuse of this allocation while a ticket can
/// still name it. A new mount or effect always allocates a fresh identity.
#[derive(Debug)]
#[must_use = "retain the ticket to deliver the result"]
pub struct Ticket(Weak<()>);

impl Ticket {
    /// Whether the issuing mount still accepts this result.
    #[must_use]
    pub fn is_current(&self) -> bool {
        self.0.strong_count() != 0
    }
}

// Runtime providers supply unrelated cleanup types. Only one-shot
// cancellations use type erasure, outside the rendering path.
type Cancellation = Box<dyn FnOnce()>;

struct Pending {
    identity: Rc<()>,
    cancel: Option<Cancellation>,
}

/// Owns one component, its binding handles and one pending effect.
///
/// Bindings drop after cancellation. Cleanup must be infallible and
/// must not re-enter the owner.
pub struct Mounted<C: Component, B = ()> {
    pending: Option<Pending>,
    _bindings: B,
    component: C,
}

impl<C: Component, B> Mounted<C, B> {
    /// Publish an initialized component with its live bindings.
    #[must_use]
    pub const fn new(component: C, bindings: B) -> Self {
        Self {
            pending: None,
            _bindings: bindings,
            component,
        }
    }

    /// Project the current state.
    #[inline]
    pub fn view(&self) -> C::View<'_> {
        self.component.view()
    }

    /// Invalidate obsolete work before applying the input.
    #[inline]
    pub fn update(&mut self, message: C::Message) {
        self.cancel();
        self.component.update(message);
    }

    /// Grant the right to publish a result from a host-owned exchange.
    /// Revocation leaves the host responsible for draining the transport.
    pub fn track(&mut self) -> Ticket {
        self.issue(None)
    }

    /// Start component-owned work, cancelling any previous effect first.
    /// The cancellation action runs exactly once if the work is superseded
    /// or the owner goes away before delivery.
    pub fn begin(&mut self, cancel: impl FnOnce() + 'static) -> Ticket {
        self.issue(Some(Box::new(cancel)))
    }

    fn issue(&mut self, cancel: Option<Cancellation>) -> Ticket {
        self.cancel();
        let identity = Rc::new(());
        let ticket = Ticket(Rc::downgrade(&identity));
        self.pending = Some(Pending { identity, cancel });
        ticket
    }

    /// Accept only the current ticket of this owner. A stale or unrelated
    /// ticket leaves the active effect, bindings and component unchanged.
    #[must_use]
    pub fn complete(&mut self, ticket: Ticket, message: C::Message) -> bool {
        let Ticket(issued) = ticket;
        if !self
            .pending
            .as_ref()
            .is_some_and(|work| Weak::ptr_eq(&Rc::downgrade(&work.identity), &issued))
        {
            return false;
        }
        self.pending = None;
        self.component.update(message);
        true
    }

    /// Revoke delivery before invoking the cleanup, if any.
    pub fn cancel(&mut self) {
        if let Some(Pending { identity, cancel }) = self.pending.take() {
            drop(identity);
            if let Some(cancel) = cancel {
                cancel();
            }
        }
    }
}

impl<C: Component, B> Drop for Mounted<C, B> {
    fn drop(&mut self) {
        self.cancel();
    }
}
