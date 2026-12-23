//! Controls for creating the next pipe instance before an action.

/// What:
///     `super::*` brings `replace_before_action` from `pipe_instance_order.rs`
///     into this test file,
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
