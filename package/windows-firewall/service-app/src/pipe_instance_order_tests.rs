//! Controls for creating the next pipe instance before an action.

/// Everything in the file under test.
use super::*;
use std::cell::{
    Cell,
    RefCell,
};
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
