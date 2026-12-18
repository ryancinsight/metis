//! Typed updates and keyed mount lifetime. See the accompanying design.md.
mod clinical;
mod keyed;
mod mount;

pub use clinical::{ClinicalForm, ClinicalView, FormMessage};
pub use keyed::{Keyed, MountError};
pub use mount::{Mounted, Ticket};

/// Application state transitions independent of host and transport.
pub trait Component {
    /// An input accepted by this component.
    type Message;
    /// A projection which may borrow the state for one render.
    type View<'a>
    where
        Self: 'a;

    /// Apply an input synchronously, without recursively dispatching.
    fn update(&mut self, message: Self::Message);

    /// Read the state without starting work.
    fn view(&self) -> Self::View<'_>;
}
