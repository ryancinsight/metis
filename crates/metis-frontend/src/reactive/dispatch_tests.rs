use super::{ListModel, MAX_SUBSCRIBERS, RowChange, Store, Writable};
use std::cell::{Cell, RefCell};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::rc::Rc;

fn panic_message(result: std::thread::Result<()>) -> String {
    let payload = result.expect_err("listener panic must unwind");
    payload
        .downcast_ref::<&str>()
        .map(|message| (*message).to_owned())
        .or_else(|| payload.downcast_ref::<String>().cloned())
        .expect("string panic payload")
}

#[test]
fn panicking_writable_listener_clears_notifying_and_leaks_no_slots() {
    let store = Writable::new(0_u32);
    let seen = Rc::new(RefCell::new(Vec::new()));
    let sink = Rc::clone(&seen);
    let _survivor = store.subscribe(move |value| sink.borrow_mut().push(*value));
    let _panicker = store.subscribe(|value| {
        assert!(*value != 1, "boom");
    });
    assert_eq!(store.subscriber_count(), 2);
    let result = catch_unwind(AssertUnwindSafe(|| {
        let _ = store.set(1);
    }));
    assert_eq!(panic_message(result), "boom");
    assert!(!store.is_notifying());
    assert!(!store.has_empty_slot());
    assert_eq!(store.subscriber_count(), 1);
    store.set(2).expect("notifications resume after panic");
    assert_eq!(*seen.borrow(), [0, 1, 2]);
}

#[test]
fn panicking_initial_writable_listener_clears_flags_and_leaks_no_slot() {
    let store = Writable::new(0_u32);
    let setter = store.clone();
    let result = catch_unwind(AssertUnwindSafe(|| {
        let _ = store.subscribe(move |_| {
            let _ = setter.set(9);
            panic!("initial boom");
        });
    }));
    assert_eq!(panic_message(result), "initial boom");
    assert!(!store.is_notifying());
    assert!(!store.has_empty_slot());
    assert_eq!(store.subscriber_count(), 0);
}

#[test]
fn writable_reentrant_subscribe_respects_bound_and_sees_initial_mutation() {
    let crowded = Writable::new(0_u32);
    let kept: Vec<_> = (0..MAX_SUBSCRIBERS - 1)
        .map(|_| crowded.subscribe(|_| {}))
        .collect();
    let nested_active = Rc::new(Cell::new(true));
    let nested_flag = Rc::clone(&nested_active);
    let inner_store = crowded.clone();
    let _outer = crowded.subscribe(move |_| {
        nested_flag.set(inner_store.subscribe(|_| {}).is_active());
    });
    assert!(!nested_active.get());
    assert_eq!(crowded.subscriber_count(), MAX_SUBSCRIBERS);
    drop(kept);

    let store = Writable::new(0_u32);
    let seen = Rc::new(RefCell::new(Vec::new()));
    let sink = Rc::clone(&seen);
    let mutator = store.clone();
    let did_set = Rc::new(Cell::new(false));
    let flag = Rc::clone(&did_set);
    let _sub = store.subscribe(move |value| {
        sink.borrow_mut().push(*value);
        if !flag.replace(true) {
            mutator.set(42).expect("set during initial callback");
        }
    });
    assert_eq!(*seen.borrow(), [0, 42]);
    assert!(!store.is_notifying());
    assert!(!store.has_empty_slot());
}

#[test]
fn panicking_model_peer_clears_delivery_state_and_leaks_no_slots() {
    let model = ListModel::from_rows(vec![1_u32]).expect("bounded rows");
    let after = Rc::new(RefCell::new(Vec::new()));
    let sink = Rc::clone(&after);
    let _survivor = model.subscribe(move |change| sink.borrow_mut().push(*change));
    let _panicker = model.subscribe(|change| {
        assert!(*change == RowChange::Reset, "boom");
    });
    assert_eq!(model.subscriber_count(), 2);
    let result = catch_unwind(AssertUnwindSafe(|| {
        let _ = model.push_row(2);
    }));
    assert_eq!(panic_message(result), "boom");
    assert!(!model.is_delivering());
    assert!(model.pending_is_empty());
    assert!(!model.has_empty_slot());
    assert_eq!(model.subscriber_count(), 1);
    model.push_row(3).expect("delivery resumes after panic");
    assert_eq!(
        *after.borrow(),
        [
            RowChange::Reset,
            RowChange::Added { index: 1, count: 1 },
            RowChange::Added { index: 2, count: 1 },
        ]
    );
}

#[test]
fn panicking_initial_model_peer_clears_delivery_state_and_leaks_no_slot() {
    let model = ListModel::<u32>::new();
    let mutator = model.clone();
    let result = catch_unwind(AssertUnwindSafe(|| {
        let _ = model.subscribe(move |_| {
            let _ = mutator.push_row(9);
            panic!("initial boom");
        });
    }));
    assert_eq!(panic_message(result), "initial boom");
    assert!(!model.is_delivering());
    assert!(model.pending_is_empty());
    assert!(!model.has_empty_slot());
    assert_eq!(model.subscriber_count(), 0);
}

#[test]
fn model_reentrant_subscribe_respects_bound_and_sees_initial_mutation() {
    let crowded = ListModel::<u32>::new();
    let kept: Vec<_> = (0..MAX_SUBSCRIBERS - 1)
        .map(|_| crowded.subscribe(|_| {}))
        .collect();
    let nested_active = Rc::new(Cell::new(true));
    let nested_flag = Rc::clone(&nested_active);
    let inner_model = crowded.clone();
    let _outer = crowded.subscribe(move |_| {
        nested_flag.set(inner_model.subscribe(|_| {}).is_active());
    });
    assert!(!nested_active.get());
    assert_eq!(crowded.subscriber_count(), MAX_SUBSCRIBERS);
    drop(kept);

    let model = ListModel::<u32>::new();
    let seen = Rc::new(RefCell::new(Vec::new()));
    let sink = Rc::clone(&seen);
    let mutator = model.clone();
    let did_push = Rc::new(Cell::new(false));
    let flag = Rc::clone(&did_push);
    let _sub = model.subscribe(move |change| {
        sink.borrow_mut().push(*change);
        if *change == RowChange::Reset && !flag.replace(true) {
            mutator.push_row(7).expect("push during initial Reset");
        }
    });
    assert_eq!(
        *seen.borrow(),
        [RowChange::Reset, RowChange::Added { index: 0, count: 1 }]
    );
    assert!(!model.is_delivering());
    assert!(model.pending_is_empty());
    assert!(!model.has_empty_slot());
}
