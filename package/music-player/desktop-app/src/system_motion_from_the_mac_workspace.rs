//! What macOS asks for:
//! `NSWorkspace`'s
//! [`accessibilityDisplayShouldReduceMotion`](https://developer.apple.com/documentation/appkit/nsworkspace/accessibilitydisplayshouldreducemotion)
//! ("avoid large animations"),
//! and for its changes
//! [`NSWorkspaceAccessibilityDisplayOptionsDidChangeNotification`](https://developer.apple.com/documentation/appkit/nsworkspace/accessibilitydisplayoptionsdidchangenotification),
//! which is posted to the workspace's own notification center,
//! not to the default one.
//!
//! The notification says that some display option changed and not which,
//! so the setting is read again at each.
//! The block runs on the thread that posts;
//! the window is told through its event loop whichever that is.

/// A pointer that is never null,
/// which is how a block is handed the notification.
use std::ptr::NonNull;
/// One value with several owners on one thread.
use std::rc::Rc;

/// A Rust closure in the form Apple's libraries call.
use block2::RcBlock;
/// The workspace,
/// which knows the setting,
/// and the name of its notification.
use objc2_app_kit::{
    NSWorkspace,
    NSWorkspaceAccessibilityDisplayOptionsDidChangeNotification,
};
/// The notification and the center that hands it out.
use objc2_foundation::{
    NSNotification,
    NSNotificationCenter,
};

/// Nothing is kept here:
/// the notification center holds the block until the program ends.
pub(super) struct Followed;

/// Calls `tell` with the workspace's answer now and after each notification of the workspace.
pub(super) fn follow(tell: impl Fn(bool) + Send + 'static) -> Followed {
    let center = NSWorkspace::sharedWorkspace().notificationCenter();
    observe(&center, reads_the_workspace, tell);
    return Followed;
}

/// The system's answer at this moment.
fn reads_the_workspace() -> bool {
    return NSWorkspace::sharedWorkspace().accessibilityDisplayShouldReduceMotion();
}

/// Calls `tell` with what `read` answers,
/// now and after each notification of the display options posted to `center`.
/// The tests give a center and an answer of their own.
fn observe(
    center: &NSNotificationCenter,
    read: impl Fn() -> bool + 'static,
    tell: impl Fn(bool) + 'static,
) {
    let answer = Rc::new(move || tell(read()));
    let again = Rc::clone(&answer);
    // What:     `RcBlock::new` wraps the closure as an Objective-C block; `NonNull<NSNotification>` is its argument.
    // Why:      The notification center calls blocks, not Rust closures.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const block = () => answer();
    // ```
    let block = RcBlock::new(move |_: NonNull<NSNotification>| again());
    // What:     `unsafe` allows a call whose conditions the compiler cannot check, and reading a constant Apple's
    //           library defines. `None, None` means any sender and no queue: the block runs on the posting thread.
    // Why:      Listening begins before the first question, so a change in between is not lost.
    //           The condition of the call is that the block may run on the thread that posts: the system posts to
    //           the workspace's center on the main thread, and a test posts on its own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // center.addEventListener("accessibilityDisplayOptionsDidChange", block);
    // ```
    let _observer = unsafe {
        center.addObserverForName_object_queue_usingBlock(
            Some(NSWorkspaceAccessibilityDisplayOptionsDidChangeNotification),
            None,
            None,
            &block,
        )
    };
    answer();
}

/// Tests against a notification center of their own.
#[cfg(test)]
#[path = "system_motion_from_the_mac_workspace_tests.rs"]
mod tests;
