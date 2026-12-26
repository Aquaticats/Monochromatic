//! The answer is a stand-in's and the notification is posted by the test to a center of its own,
//! so no setting of the machine is changed and the system's centers hear nothing.

/// Where the stand-in's answer and the told answers are held.
use std::cell::{
    Cell,
    RefCell,
};
/// One value with several owners on one thread.
use std::rc::Rc;

/// The notification's name,
/// as the workspace posts it.
use objc2_app_kit::NSWorkspaceAccessibilityDisplayOptionsDidChangeNotification;
/// A center of the test's own.
use objc2_foundation::NSNotificationCenter;

/// What is under test.
use super::observe;

#[test]
fn what_the_workspace_answers_is_told_at_once_and_at_every_notification() {
    let center = NSNotificationCenter::new();
    let system = Rc::new(Cell::new(true));
    let heard = Rc::new(RefCell::new(Vec::<bool>::new()));
    let answered = Rc::clone(&system);
    let told = Rc::clone(&heard);
    observe(
        &center,
        move || return answered.get(),
        move |less| told.borrow_mut().push(less),
    );
    assert_eq!(*heard.borrow(), [true], "read at the start");
    for now in [false, true] {
        system.set(now);
        // Unsafe only for what a sender of the wrong kind could do; none is named here.
        unsafe {
            center.postNotificationName_object(
                NSWorkspaceAccessibilityDisplayOptionsDidChangeNotification,
                None,
            );
        }
        assert_eq!(
            heard.borrow().last(),
            Some(&now),
            "told after the notification"
        );
    }
    assert_eq!(heard.borrow().len(), 3);
}
