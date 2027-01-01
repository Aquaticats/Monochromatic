//! The tests of how the manager's refusals are read.

use crate::manager_commands::absent_unit;

#[test]
fn a_systemctl_answer_that_does_not_know_the_unit_is_read_as_the_unit_already_gone() {
    // The lines a manager answered, captured in
    // `doc/troubleshooting/a-user-manager-reads-a-unit-file-when-it-first-loads-it.md`.
    assert!(absent_unit(
        "Failed to disable unit: Unit pi-plugins-refresh.path does not exist"
    ));
    assert!(absent_unit("Unit pi-plugins-refresh.path not loaded."));
    assert!(
        !absent_unit("Failed to connect to bus: No medium found"),
        "a manager that did not answer is not a unit that is gone"
    );
}
