//! Controls for creating the next pipe instance before an action.

/// What:
///     `super::*` brings `replace_before_action` from `pipe_instance_order.rs` into this test file,
///     private names included.
/// Why:
///     The control passes it a create closure and an action closure and checks the order recorded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as pipeInstanceOrder from './pipe_instance_order.ts';
/// ```
use super::*;
/// What:
///     `crate::connection_limits::ConnectionLimits` holds the global and per-user connection caps.
/// Why:
///     The controls fill each cap and check that the next connection is answered with a busy refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ConnectionLimits } from './connection_limits.ts';
/// ```
use crate::connection_limits::ConnectionLimits;
/// What:
///     `crate::trouble::TroubleAction` is one event log line for a trouble that begins or ends.
/// Why:
///     The replacement retry control checks that a long failure logs its beginning and its end once each.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TroubleAction } from './trouble.ts';
/// ```
use crate::trouble::TroubleAction;
/// What:
///     `Cell` is a single shared value that may be changed through a shared reference,
///     and `RefCell` allows borrowing its inside mutably or immutably while checking at run time;
///     their sibling is a plain `let` binding,
///     which stays single-owner.
/// Why:
///     The two closures must share the `alive` flag and the `order` list after the test created them,
///     and `Cell::new` and `RefCell::new` store those values in the shared holders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a mutable variable closed over by both callbacks.
/// ```
use std::cell::{
    Cell,
    RefCell,
};
/// What:
///     `Rc` is a reference-counted shared pointer for one value used in several places;
///     its siblings `Box` and `Arc` own the value alone or share it between threads.
/// Why:
///     The test clones the `Rc` wrappers so the closures and the assertions share the same `Cell`
///     and `RefCell`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: object references are shared by default.
/// ```
use std::rc::Rc;

/// The next instance is created while the current one is still alive.
#[test]
fn next_instance_created_before_handover_or_close() {
    let alive = Rc::new(Cell::new(true));
    let order = Rc::new(RefCell::new(Vec::<&'static str>::new()));
    let alive_create = alive.clone();
    let alive_action = alive.clone();
    let order_create = order.clone();
    let order_action = order.clone();
    let next = replace_before_action(
        true,
        move || {
            assert!(alive_create.get(), "current instance already closed");
            order_create.borrow_mut().push("create");
            return Some(true);
        },
        move |current| {
            order_action.borrow_mut().push("action");
            alive_action.set(false);
            let _ = current;
        },
    );
    assert!(next.is_some());
    assert_eq!(*order.borrow(), vec!["create", "action"]);
}

/// A connection at the global or one user's cap hears that the service is busy.
#[test]
fn connections_at_each_cap_get_a_busy_refusal() {
    let limits = ConnectionLimits::new(32, 8);
    let mut alice = Vec::new();
    for _ in 0..8 {
        alice.push(limits.try_acquire("alice").expect("alice place"));
    }
    let per_user = answer_connection(limits.try_acquire("alice"));
    assert!(
        matches!(per_user, ConnectionAnswer::Refuse("the service is busy")),
        "a client over one user's cap must be told the service is busy"
    );
    let mut others = Vec::new();
    for index in 0..3 {
        let user = format!("user{index}");
        for _ in 0..8 {
            others.push(limits.try_acquire(user.as_str()).expect("other place"));
        }
    }
    let global = answer_connection(limits.try_acquire("another"));
    assert!(
        matches!(global, ConnectionAnswer::Refuse("the service is busy")),
        "a client over the global cap must be told the service is busy"
    );
    let released = alice.remove(0);
    drop(released);
    let after_release = answer_connection(limits.try_acquire("alice"));
    assert!(matches!(after_release, ConnectionAnswer::Serve(_)));
}

/// A replacement instance that is refused for a while logs one beginning and one end.
#[test]
fn replacement_retry_logs_once_when_it_begins_and_once_when_it_ends() {
    let mut attempts = 0;
    let mut waits = 0;
    let mut logs: Vec<TroubleAction> = Vec::new();
    let created = create_instance_until_stopped(
        "test-pipe",
        || {
            attempts += 1;
            if attempts < 3 {
                return Err(format!("refused {attempts}"));
            }
            return Ok("instance");
        },
        || return false,
        || waits += 1,
        |action| logs.push(action),
    );
    assert_eq!(created, Some("instance"));
    assert_eq!(waits, 2);
    assert_eq!(
        logs.len(),
        2,
        "one log line at the start and one at the end"
    );
    assert!(matches!(
        &logs[0],
        TroubleAction::Began(text)
            if text.contains("test-pipe") && text.contains("refused 1")
    ));
    assert!(matches!(
        &logs[1],
        TroubleAction::Ended(key) if key == "pipe instance test-pipe"
    ));
}
