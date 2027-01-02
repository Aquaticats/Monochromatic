//! Controls for handing a connected pipe instance to a worker after its next waiting instance exists.

/// What:
///     `super::*` brings `hand_off_connected` from `handing_off_a_connected_pipe.rs` into this test file.
/// Why:
///     The controls pass it closures that record the order and refusal decisions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as handingOffAConnectedPipe from './handing_off_a_connected_pipe.ts';
/// ```
use super::*;
/// What:
///     `Cell` is one value shared and changed through a shared reference;
///     `RefCell` checks borrows at run time;
///     their siblings are a plain `let` and a `Mutex`.
/// Why:
///     The test closures share counters and recorded events without threads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: mutable variables closed over by callbacks.
/// ```
use std::cell::{
    Cell,
    RefCell,
};
/// What:
///     `Rc` shares one value in several places on one thread;
///     its siblings `Box` and `Arc` own alone or share between threads.
/// Why:
///     The closures and the test share the same counters and event list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: references are shared by default.
/// ```
use std::rc::Rc;

/// The next waiting instance exists before the connected one is handed to a worker.
#[test]
fn the_next_waiting_instance_exists_before_the_connected_one_is_served() {
    let order = Rc::new(RefCell::new(Vec::<&'static str>::new()));
    let order_create = Rc::clone(&order);
    let order_serve = Rc::clone(&order);
    let next = hand_off_connected(
        "connected",
        move || {
            order_create.borrow_mut().push("create next");
            return Some("next");
        },
        || return false,
        move |connection| {
            order_serve.borrow_mut().push("serve connected");
            assert_eq!(connection, "connected");
            return Ok(());
        },
        |_busy| panic!("a served connection is not refused busy"),
    );
    assert_eq!(next, Some("next"));
    assert_eq!(*order.borrow(), vec!["create next", "serve connected"]);
}

/// The next waiting instance is returned while the worker still serves the connected one.
#[test]
fn the_next_instance_is_ready_while_the_worker_still_serves() {
    let serving = Rc::new(Cell::new(false));
    let serving_worker = Rc::clone(&serving);
    let next = hand_off_connected(
        "connected",
        || return Some("next"),
        || return false,
        move |_connection| {
            serving_worker.set(true);
            return Ok(());
        },
        |_busy| panic!("a served connection is not refused busy"),
    );
    assert_eq!(next, Some("next"));
    assert!(
        serving.get(),
        "the next waiting instance is ready while the first worker still serves"
    );
}

/// A refused worker is told busy at once,
/// and the next waiting instance stays for the next start.
#[test]
fn a_refused_worker_gets_the_busy_answer_and_the_next_instance_stays() {
    let busy = Rc::new(RefCell::new(Vec::<&'static str>::new()));
    let busy_refuse = Rc::clone(&busy);
    let next = hand_off_connected(
        "connected",
        || return Some("next"),
        || return false,
        |connection| return Err(connection),
        move |connection| busy_refuse.borrow_mut().push(connection),
    );
    assert_eq!(next, Some("next"));
    assert_eq!(*busy.borrow(), vec!["connected"]);
}

/// A refused instance is tried again,
/// and the next later start is served after it.
#[test]
fn a_refused_instance_is_tried_again_and_the_next_connection_is_served() {
    let creates = Rc::new(Cell::new(0usize));
    let creates_first = Rc::clone(&creates);
    let served = Rc::new(RefCell::new(Vec::<&'static str>::new()));
    let served_first = Rc::clone(&served);
    let first = hand_off_connected(
        "first",
        move || {
            let attempt = creates_first.get() + 1;
            creates_first.set(attempt);
            if attempt < 3 {
                return None;
            }
            return Some("next-one");
        },
        || return false,
        move |connection| {
            served_first.borrow_mut().push(connection);
            return Ok(());
        },
        |_busy| panic!("a served connection is not refused busy"),
    );
    assert_eq!(first, Some("next-one"));
    assert_eq!(creates.get(), 3);
    assert_eq!(*served.borrow(), vec!["first"]);

    let served_second = Rc::clone(&served);
    let second = hand_off_connected(
        "second",
        || return Some("next-two"),
        || return false,
        move |connection| {
            served_second.borrow_mut().push(connection);
            return Ok(());
        },
        |_busy| panic!("a served connection is not refused busy"),
    );
    assert_eq!(second, Some("next-two"));
    assert_eq!(*served.borrow(), vec!["first", "second"]);
}

/// Stopping after refused instances answers the connected client busy and ends the loop.
#[test]
fn stopping_while_the_instance_is_refused_answers_busy_and_ends() {
    let stops = Rc::new(Cell::new(0usize));
    let stops_check = Rc::clone(&stops);
    let busy = Rc::new(RefCell::new(Vec::<&'static str>::new()));
    let busy_refuse = Rc::clone(&busy);
    let next = hand_off_connected(
        "connected",
        || return None,
        move || {
            let check = stops_check.get() + 1;
            stops_check.set(check);
            return check >= 2;
        },
        |_connection| panic!("no worker is started without a next waiting instance"),
        move |connection| busy_refuse.borrow_mut().push(connection),
    );
    assert_eq!(next, None);
    assert_eq!(stops.get(), 2);
    assert_eq!(*busy.borrow(), vec!["connected"]);
}
