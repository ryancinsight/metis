//! Both hosts run these transitions against both production components.
use crate::host::Host;
use metis_core::units::{
    MicrogramsPerKilogramMinute, drug_concentration_mg_per_ml, patient_mass_kg,
};
use metis_frontend::{
    FormInputs, FormState,
    component::{ClinicalForm, Component, FormMessage, Keyed, MountError, Ticket},
    reactive::{MAX_SUBSCRIBERS, Store, Subscription, Writable},
};
use metis_starter::Greeting;
use std::{cell::Cell, rc::Rc};

pub(super) trait Case: Component + Default {
    fn expected(name: &str) -> String;
    fn input(name: &str) -> Self::Message;
    fn label(view: Self::View<'_>) -> String;
}

impl Case for Greeting {
    fn expected(name: &str) -> String {
        format!("Hello, {name}! You've been greeted from Rust!")
    }

    fn input(name: &str) -> String {
        name.into()
    }

    fn label(view: &str) -> String {
        view.into()
    }
}

impl Case for ClinicalForm {
    fn expected(name: &str) -> String {
        name.to_owned()
    }
    fn input(name: &str) -> FormMessage {
        FormMessage::Inputs(FormInputs::new(
            name,
            patient_mass_kg(80.0),
            drug_concentration_mg_per_ml(4.0),
            MicrogramsPerKilogramMinute::new(0.5),
        ))
    }

    fn label(view: Self::View<'_>) -> String {
        assert_eq!(view.state, &FormState::Idle);
        view.inputs.patient_id.clone()
    }
}

struct Binding {
    _source: Subscription,
    _host: crate::host::Listener,
    detached: Rc<Cell<usize>>,
}

impl Drop for Binding {
    fn drop(&mut self) {
        self.detached.set(self.detached.get() + 1);
    }
}

pub(super) struct Scenario<C: Case> {
    rows: Keyed<u8, C, Binding>,
    source: Writable<usize>,
    received: Rc<Cell<usize>>,
    detached: Rc<Cell<usize>>,
    cancelled: Rc<Cell<usize>>,
    late: Option<Ticket>,
    host: Host,
}

impl<C: Case> Scenario<C> {
    pub(super) fn new() -> Self {
        Self {
            rows: Keyed::new(),
            source: Writable::new(1),
            received: Rc::default(),
            detached: Rc::default(),
            cancelled: Rc::default(),
            late: None,
            host: Host::new(),
        }
    }

    fn attach(&mut self, key: u8) -> Result<(), MountError<&'static str>> {
        // subscribe immediately supplies one value. Hold it privately until
        // both subscriptions succeed and the map publishes the new key.
        let staged = Rc::new(Cell::new(None));
        self.rows.mount(key, || {
            let received = self.received.clone();
            let initial = staged.clone();
            let sub = self.source.subscribe(move |&n| {
                if initial.get().is_none() {
                    initial.set(Some(n));
                } else {
                    received.set(received.get() + n);
                }
            });
            if !sub.is_active() {
                return Err("at capacity");
            }
            Ok((
                C::default(),
                Binding {
                    _source: sub,
                    _host: self.host.listen(key)?,
                    detached: self.detached.clone(),
                },
            ))
        })?;
        self.received
            .set(self.received.get() + staged.get().expect("initial delivery"));
        Ok(())
    }

    fn start(&mut self, key: u8) -> Ticket {
        let calls = self.cancelled.clone();
        self.rows
            .begin(&key, move || calls.set(calls.get() + 1))
            .expect("live key")
    }

    pub(super) fn advance(&mut self, step: usize) {
        // The browser can move focus independently between transitions.
        let current = self.host.focused();
        if let Some(key) = current {
            assert!(self.rows.focus(&key));
        } else {
            self.rows.clear_focus();
        }
        match step {
            0 => self.mount(),
            1 => self.reverse(),
            2 => {
                assert!(self.rows.remove(&1));
                assert!(!self.rows.remove(&1));
                assert_eq!(self.detached.get(), 1);
                assert_eq!(self.cancelled.get(), 1);
                assert_eq!(self.source.subscriber_count(), 1);
                self.source.set(3).expect("notify survivor");
                assert_eq!(self.received.get(), 5);
            }
            3 => self.remount(),
            4 => {
                let outstanding = self.start(2);
                drop(std::mem::take(&mut self.rows));
                assert!(!outstanding.is_current());
                assert_eq!(self.source.subscriber_count(), 0);
                assert_eq!(self.detached.get(), 3);
                assert_eq!(self.cancelled.get(), 5);
                self.source.set(9).expect("no listeners");
                assert_eq!(self.received.get(), 8);
            }
            _ => panic!("unknown transition"),
        }
        let labels: Vec<_> = self
            .rows
            .order()
            .iter()
            .map(|&key| (key, C::label(self.rows.view(&key).expect("ordered key"))))
            .collect();
        let expected: &[(u8, &str)] = match step {
            0 => &[(1, "Ada"), (2, "Lin")],
            1 => &[(2, "Lin"), (1, "Ada")],
            2 => &[(2, "Lin")],
            3 => &[(2, "Lin"), (1, "Eve")],
            4 => &[],
            _ => unreachable!("checked before dispatch"),
        };
        assert_eq!(
            labels,
            expected
                .iter()
                .map(|(k, name)| (*k, C::expected(name)))
                .collect::<Vec<_>>()
        );
        let focus = self.rows.focused().copied();
        let expected_focus = match step {
            0 => Some(1),
            1 => current,
            2 | 3 => current.filter(|key| *key != 1),
            _ => None,
        };
        assert_eq!(focus, expected_focus);
        self.host.project(step, &labels, focus);
    }

    fn mount(&mut self) {
        self.attach(1).expect("first");
        assert_eq!(self.attach(1), Err(MountError::Duplicate));
        assert!(self.rows.update(&1, C::input("Ada")));
        assert!(self.rows.focus(&1));
        let fanout = Rc::new(Cell::new(0));
        let holders: Vec<_> = (1..MAX_SUBSCRIBERS)
            .map(|_| {
                let seen = fanout.clone();
                self.source
                    .subscribe(move |value| seen.set(seen.get() + value))
            })
            .collect();
        assert_eq!(fanout.get(), MAX_SUBSCRIBERS - 1);
        assert!(holders.iter().all(Subscription::is_active));
        assert_eq!(self.attach(2), Err(MountError::Binding("at capacity")));
        assert_eq!(self.rows.order(), &[1]);
        assert_eq!(self.rows.focused(), Some(&1));
        drop(holders);
        self.attach(2).expect("second");
        assert_eq!(self.received.get(), 2, "immediate deliveries");
        assert!(self.rows.update(&2, C::input("Lin")));
        self.late = Some(self.start(1));
    }

    fn reverse(&mut self) {
        for invalid in [vec![1], vec![2, 2], vec![1, 3], vec![2, 1, 3]] {
            assert!(!self.rows.reorder(&invalid));
            assert_eq!(self.rows.order(), &[1, 2]);
        }
        assert!(!self.rows.focus(&3));
        assert!(!self.rows.update(&3, C::input("missing")));
        assert!(self.rows.reorder(&[2, 1]));
        assert_eq!(self.rows.order(), &[2, 1]);
        assert_eq!(self.cancelled.get(), 0);
        assert!(self.late.as_ref().expect("work").is_current());
        assert_eq!(self.detached.get(), 0);
    }

    fn remount(&mut self) {
        self.attach(1).expect("reuse key");
        assert_eq!(self.received.get(), 8);
        let stale = self.late.take().expect("removed generation");
        let edited = self.start(1);
        assert!(self.rows.update(&1, C::input("Grace")));
        assert!(!edited.is_current());
        let after_edit = C::label(self.rows.view(&1).expect("edited"));
        let replaced = self.start(1);
        let current = self.start(1);
        assert_eq!(self.cancelled.get(), 3);
        for obsolete in [stale, edited, replaced] {
            assert!(!self.rows.complete(&1, obsolete, C::input("obsolete")));
            assert!(current.is_current());
        }
        let foreign = self.start(2);
        assert!(!self.rows.complete(&1, foreign, C::input("foreign")));
        assert_eq!(C::label(self.rows.view(&1).expect("fresh")), after_edit);
        assert!(self.rows.complete(&1, current, C::input("Eve")));
    }
}
