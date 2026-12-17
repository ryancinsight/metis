//! Ordered siblings. State belongs to a key, independent of position.
use super::{Component, Mounted, Ticket};
use std::collections::{BTreeMap, BTreeSet, btree_map::Entry};

/// Admission failure. Existing keys, order and focus are unchanged.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MountError<E> {
    /// The key already has an owner. The factory did not run.
    Duplicate,
    /// The factory rejected the bindings before insertion.
    Binding(E),
}

/// Mounted siblings with stable distinct keys and one focus owner.
///
/// Dispatch by key is synchronous. Delayed delivery must use a [`Ticket`].
/// As for a standard ordered map, keys must retain their ordering while live.
pub struct Keyed<K, C: Component, B = ()> {
    mounts: BTreeMap<K, Mounted<C, B>>,
    order: Vec<K>,
    focus: Option<K>,
}

impl<K, C: Component, B> Default for Keyed<K, C, B> {
    fn default() -> Self {
        Self::new()
    }
}

impl<K, C: Component, B> Keyed<K, C, B> {
    /// An empty collection without focus.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            mounts: BTreeMap::new(),
            order: Vec::new(),
            focus: None,
        }
    }

    /// Current sibling order, with one occurrence per live key.
    #[must_use]
    pub fn order(&self) -> &[K] {
        &self.order
    }

    /// Key owning focus within this collection.
    #[must_use]
    pub const fn focused(&self) -> Option<&K> {
        self.focus.as_ref()
    }

    /// Called when focus leaves the collection.
    pub fn clear_focus(&mut self) {
        self.focus = None;
    }
}

impl<K: Ord + Clone, C: Component, B> Keyed<K, C, B> {
    /// Append a new owner after all its bindings have been acquired.
    /// The factory must check subscription admission and return only live
    /// handles. Stage immediate store notifications locally until it returns.
    ///
    /// # Errors
    /// Returns [`MountError::Duplicate`] before calling the factory, or
    /// [`MountError::Binding`] if initialization fails.
    pub fn mount<E>(
        &mut self,
        key: K,
        create: impl FnOnce() -> Result<(C, B), E>,
    ) -> Result<(), MountError<E>> {
        let Entry::Vacant(slot) = self.mounts.entry(key.clone()) else {
            return Err(MountError::Duplicate);
        };
        let (component, bindings) = create().map_err(MountError::Binding)?;
        self.order.push(key);
        slot.insert(Mounted::new(component, bindings));
        Ok(())
    }

    /// Admit a permutation only. Equal finite cardinality plus distinct
    /// members proves surjectivity before the first change to the order.
    #[must_use]
    pub fn reorder(&mut self, order: &[K]) -> bool {
        if order.len() != self.mounts.len() {
            return false;
        }
        let mut seen = BTreeSet::new();
        if !order
            .iter()
            .all(|key| self.mounts.contains_key(key) && seen.insert(key))
        {
            return false;
        }
        self.order.clone_from_slice(order);
        true
    }

    /// Project the current owner, if mounted.
    pub fn view(&self, key: &K) -> Option<C::View<'_>> {
        self.mounts.get(key).map(Mounted::view)
    }

    /// Dispatch to a live key. Missing keys leave the collection unchanged.
    #[must_use]
    pub fn update(&mut self, key: &K, message: C::Message) -> bool {
        let Some(owner) = self.mounts.get_mut(key) else {
            return false;
        };
        owner.update(message);
        true
    }

    /// Transfer local focus to a live key. The host retains the focused child.
    #[must_use]
    pub fn focus(&mut self, key: &K) -> bool {
        let Some((stored, _)) = self.mounts.get_key_value(key) else {
            return false;
        };
        self.focus = Some(stored.clone());
        true
    }

    /// Replace component-owned work at a live key. Start the actual work
    /// only after receiving a ticket.
    pub fn begin(&mut self, key: &K, cancel: impl FnOnce() + 'static) -> Option<Ticket> {
        self.mounts.get_mut(key).map(|owner| owner.begin(cancel))
    }

    /// Deliver a result only to its original, still current owner.
    #[must_use]
    pub fn complete(&mut self, key: &K, ticket: Ticket, message: C::Message) -> bool {
        self.mounts
            .get_mut(key)
            .is_some_and(|owner| owner.complete(ticket, message))
    }

    /// Clear membership and focus before cancelling work and dropping bindings.
    #[must_use]
    pub fn remove(&mut self, key: &K) -> bool {
        let Some(owner) = self.mounts.remove(key) else {
            return false;
        };
        self.order.retain(|other| other != key);
        if self.focused() == Some(key) {
            self.clear_focus();
        }
        drop(owner);
        true
    }
}
