// What:     Tests for the folder chooser's re-entry guard.
// Why:      the Open button, the first-run button and Ctrl+Shift+O share one chooser slot, so a
//           second click while a chooser is open must start no second thread or dialog.

use super::*;
use std::sync::mpsc;

/// What:
/// `finish_immediately` is the worker body for the refused and later-allowance cases.
/// Why:
/// those cases only observe whether a thread started,
/// not what it did.
fn finish_immediately() {}

/// What:
/// `a_second_click_while_a_chooser_is_open_starts_nothing` keeps one chooser open and checks a second start is refused.
/// Why:
/// stacked portal dialogs used to let the last close overwrite the first pick.
#[test]
fn a_second_click_while_a_chooser_is_open_starts_nothing() {
    let (entered_tx, entered_rx) = mpsc::channel::<()>();
    let (release_tx, release_rx) = mpsc::channel::<()>();
    let (finished_tx, finished_rx) = mpsc::channel::<()>();
    let first = start_folder_chooser(move || {
        let _ = entered_tx.send(());
        let _ = release_rx.recv_timeout(monochromatic_waiting_in_tests::A_HANG);
        let _ = finished_tx.send(());
    })
    .expect("the first click starts a chooser");
    entered_rx
        .recv_timeout(monochromatic_waiting_in_tests::A_HANG)
        .expect("the first chooser entered its work");
    assert!(
        start_folder_chooser(finish_immediately).is_none(),
        "the second click is refused while the first chooser is open"
    );
    let _ = release_tx.send(());
    finished_rx
        .recv_timeout(monochromatic_waiting_in_tests::A_HANG)
        .expect("the first chooser finished its work");
    first.join().expect("the first chooser thread ended");
    let again = start_folder_chooser(finish_immediately)
        .expect("a new chooser is allowed after the first ended");
    again.join().expect("the second chooser thread ended");
}
