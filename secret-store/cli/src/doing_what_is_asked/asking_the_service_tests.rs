//! What:
//! What a person is told when the service cannot be reached.
//! Why:
//! The way to repair it is a different one each time.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('a service that is not there', () => {});
//! ```

/// What:
/// Files.
/// Why:
/// The settings of systemd are one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeFileSync } from 'node:fs';
/// ```
use std::fs;

/// What:
/// A function that makes a folder for one test,
/// which is deleted when the test ends.
/// Why:
/// It takes the place of the folder of systemd.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdtempDisposable } from 'node:fs/promises';
/// ```
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::fixture;

/// What:
/// The function under test.
/// Why:
/// It finds the words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { nobodyThere } from './asking_the_service.ts';
/// ```
use super::nobody_there;

/// Without the settings of systemd it was never installed,
/// and with them it is only switched off.
/// Those of somebody else do not count.
#[test]
fn switched_off_is_not_the_same_as_never_installed() {
    let units = fixture("units");
    assert!(nobody_there(&units, 7).contains("./secret install"));
    fs::write(units.join("secret-store-8.socket"), "").expect("writes");
    assert!(nobody_there(&units, 7).contains("./secret install"));
    fs::write(units.join("secret-store-7.socket"), "").expect("writes");
    assert!(nobody_there(&units, 7).ends_with("sudo systemctl start secret-store-7.socket"));
}
