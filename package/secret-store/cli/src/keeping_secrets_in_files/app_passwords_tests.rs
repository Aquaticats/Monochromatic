//! What:
//! Making and checking app passwords.
//! Why:
//! A wrong one must not count,
//! and the folder must not give any away.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('app passwords', () => {});
//! ```

/// What:
/// The standard library's files.
/// Why:
/// The tests look into the folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readdir, readFile } from 'node:fs/promises';
/// ```
use std::fs;

/// What:
/// A function that makes a folder for one test,
/// which is deleted when the test ends.
/// Why:
/// Every test has files of its own,
/// and they are in the build folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdtempDisposable } from 'node:fs/promises';
/// ```
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::fixture;

/// What:
/// The type under test.
/// Why:
/// Every test makes an app password.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FolderOfAppPasswords } from './app_passwords.ts';
/// ```
use super::FolderOfAppPasswords;

/// What:
/// The checked name.
/// Why:
/// Every app password has one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SecretName } from './names_of_secrets.ts';
/// ```
use crate::keeping_secrets_in_files::names_of_secrets::SecretName;

/// What:
/// A name that is known to be good.
/// Why:
/// It keeps the tests short.
fn name(text: &str) -> SecretName {
    return SecretName::from_text(text).expect("this is a name");
}

/// The right password counts and every other text does not,
/// also the hash itself and an empty one.
#[test]
fn only_the_right_one_counts() {
    let folder = fixture("app-passwords");
    let passwords = FolderOfAppPasswords::at(folder.clone());
    let right = passwords.make_new(&name("database")).expect("is made");
    assert!(
        passwords
            .is_right(&name("database"), &right)
            .expect("can look")
    );
    let kept: String = fs::read_to_string(folder.join("database.sha256")).expect("is there");
    assert!(!kept.contains(right.trim_start_matches("app-")));
    for wrong in [
        "",
        "app-",
        kept.trim_end(),
        &right[1..],
        &format!("{} ", *right),
    ] {
        assert!(
            !passwords
                .is_right(&name("database"), wrong)
                .expect("can look"),
            "{wrong}"
        );
    }
    assert!(
        !passwords
            .is_right(&name("other"), &right)
            .expect("can look")
    );
}

/// A hash that is given another name fits no password.
#[test]
fn a_renamed_hash_is_worthless() {
    let folder = fixture("renamed-hash");
    let passwords = FolderOfAppPasswords::at(folder.clone());
    let right = passwords.make_new(&name("cheap")).expect("is made");
    fs::rename(folder.join("cheap.sha256"), folder.join("dear.sha256")).expect("can be renamed");
    assert!(!passwords.is_right(&name("dear"), &right).expect("can look"));
}

/// A new one takes the place of the old one,
/// and a removed one is gone.
#[test]
fn old_ones_stop_counting() {
    let passwords = FolderOfAppPasswords::at(fixture("old-passwords"));
    let old = passwords.make_new(&name("a")).expect("is made");
    let new = passwords.make_new(&name("a")).expect("is made");
    assert_ne!(*old, *new);
    assert!(!passwords.is_right(&name("a"), &old).expect("can look"));
    assert!(passwords.remove(&name("a")).expect("can be removed"));
    assert!(!passwords.is_right(&name("a"), &new).expect("can look"));
    assert!(!passwords.remove(&name("a")).expect("is gone already"));
}
