//! What:
//! What is written down about the lock.
//! Why:
//! The locking itself needs the administrator and a chip,
//! so it is tried in a virtual machine.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('master keys on this computer', () => {});
//! ```

/// What:
/// The part under test.
/// Why:
/// The installation writes it and other commands read it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Locked } from './master_keys_on_this_computer.ts';
/// ```
use super::Locked;

/// What:
/// A new empty folder for a test.
/// Why:
/// Tests run at the same time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { fixture } from '../for_tests.ts';
/// ```
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::fixture;

/// What was written is read again,
/// and only a lock that nobody chose has a warning.
#[test]
fn the_lock_is_remembered() {
    let path = fixture("how-locked").join("how");
    assert_eq!(Locked::read(&path), None);
    for locked in Locked::ALL {
        std::fs::write(&path, format!("{}\n", locked.as_text())).expect("can be written");
        assert_eq!(Locked::read(&path), Some(locked));
        let is_a_choice = matches!(locked, Locked::AsChosen(_));
        assert_eq!(locked.warning().is_none(), is_a_choice, "{locked:?}");
    }
    std::fs::write(&path, "something else").expect("can be written");
    assert_eq!(Locked::read(&path), None);
}
