//! Unit tests for the focus order.

/// What:
///      `use super::{configure_then_focus, promote};`.
///  The focus-order helper and the first-commit ordering helper under test.
/// Why:
///       Tests cover both decisions in this module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { configureThenFocus, promote } from "./focus";
/// ```
use super::{
    configure_then_focus,
    promote,
};

/// A new entry goes first.
#[test]
fn a_new_entry_goes_first() {
    let mut order = vec![1, 2];
    promote(&mut order, 3);
    assert_eq!(order, vec![3, 1, 2]);
}

/// An entry already present moves to the front and is not duplicated.
#[test]
fn an_existing_entry_moves_to_the_front_once() {
    let mut order = vec![3, 1, 2];
    promote(&mut order, 2);
    assert_eq!(order, vec![2, 3, 1]);
    promote(&mut order, 2);
    assert_eq!(order, vec![2, 3, 1]);
}

/// Dropping the first entry leaves the previous focus first,
///  the order focus returns through.
#[test]
fn removing_the_front_exposes_the_previous_focus() {
    let mut order = vec![1];
    promote(&mut order, 2);
    order.retain(|entry| return *entry != 2);
    assert_eq!(order.first(), Some(&1));
}

/// The first configure is sent before keyboard focus reaches the new toplevel.
#[test]
fn first_configure_is_sent_before_keyboard_focus() {
    // What:     `let steps = RefCell::new(Vec::new());`. A shared step log that both
    //           closures update in turn; `RefCell` lends a mutable borrow at run time.
    // Why:      Both closures are passed together, so they cannot share one static
    //           mutable borrow.
    let steps = std::cell::RefCell::new(Vec::new());
    // What:     Call the production ordering helper with one logging closure per step.
    // Why:      The recorded order proves configure runs before focus.
    configure_then_focus(
        || steps.borrow_mut().push("configure"),
        || steps.borrow_mut().push("focus"),
    );
    // What:     Compare the recorded steps with the required order.
    // Why:      The order is what keeps the client's surface configured before focus.
    assert_eq!(steps.into_inner(), vec!["configure", "focus"]);
}

/// A surface's readiness-gated first focus is claimed once,
/// so a later commit cannot take focus back.
#[test]
fn first_mapped_focus_is_claimed_only_once_per_surface() {
    let first = smithay::utils::user_data::UserDataMap::new();
    assert!(super::claim_first_mapped_focus(&first));
    assert!(!super::claim_first_mapped_focus(&first));
    let second = smithay::utils::user_data::UserDataMap::new();
    assert!(super::claim_first_mapped_focus(&second));
}
