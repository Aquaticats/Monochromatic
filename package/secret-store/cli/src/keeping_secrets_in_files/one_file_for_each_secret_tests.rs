//! What:
//! Setting,
//! reading and removing one secret among others.
//! Why:
//! The store exists so that one secret can be handled without opening the rest.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('one file for each secret', () => {});
//! ```

/// What:
/// The standard library's files,
/// and the numbers that tell two files apart.
/// Why:
/// The tests look at the folder from outside.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFile, stat } from 'node:fs/promises';
/// ```
use std::{
    fs,
    os::unix::fs::MetadataExt,
};

/// What:
/// The type for a path that owns its text.
/// Why:
/// The folder of a test is handed around as one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string.
/// ```
use std::path::PathBuf;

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
/// The types under test.
/// Why:
/// Each test does something with one secret.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FolderOfSecrets, SecretProblem, SetResult } from './one_file_for_each_secret.ts';
/// ```
use super::{
    FolderOfSecrets,
    SecretProblem,
    SetResult,
};

/// What:
/// The checked name of a secret.
/// Why:
/// Every function takes one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SecretName } from './names_of_secrets.ts';
/// ```
use crate::keeping_secrets_in_files::names_of_secrets::SecretName;

/// What:
/// The key.
/// Why:
/// Secrets are locked and opened with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TheKey } from './the_key.ts';
/// ```
use crate::keeping_secrets_in_files::the_key::TheKey;

/// What:
/// Several master keys,
/// and what they are called.
/// Why:
/// The name of a file says which one opens it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MasterKeys } from './master_keys.ts';
/// import { MasterKeyName, THIS_COMPUTER } from './names_of_master_keys.ts';
/// ```
use crate::keeping_secrets_in_files::{
    master_keys::MasterKeys,
    names_of_master_keys::{
        MasterKeyName,
        THIS_COMPUTER,
    },
};

/// What:
/// An empty folder and a new key.
/// Why:
/// Every test starts from there.
fn empty_store() -> (PathBuf, FolderOfSecrets, TheKey) {
    let folder: PathBuf = fixture("store");
    let secrets: FolderOfSecrets = FolderOfSecrets::at(folder.clone());
    return (folder, secrets, TheKey::new_random());
}

/// What:
/// A name that is known to be good.
/// Why:
/// It keeps the tests short.
fn name(text: &str) -> SecretName {
    return SecretName::from_text(text).expect("this is a name");
}

/// A value comes back byte for byte,
/// also when it is no text or empty.
#[test]
fn a_value_comes_back_as_it_was() {
    let (_folder, secrets, key) = empty_store();
    for value in [
        &b"plain"[..],
        &b"two\nlines\n"[..],
        &[0, 255, 10, 13][..],
        &b""[..],
    ] {
        secrets
            .set(&name("KEY"), value, &key.for_writing())
            .expect("sets");
        assert_eq!(
            secrets.read(&name("KEY"), &key).expect("reads").as_slice(),
            value
        );
    }
}

/// The first time adds and the second time changes.
#[test]
fn setting_says_whether_it_was_there() {
    let (_folder, secrets, key) = empty_store();
    let first = secrets
        .set(&name("KEY"), b"1", &key.for_writing())
        .expect("sets");
    let second = secrets
        .set(&name("KEY"), b"2", &key.for_writing())
        .expect("sets");
    assert_eq!((first, second), (SetResult::Added, SetResult::Changed));
}

/// All other files hold rubbish that no key opens.
/// Reading,
/// changing and removing one secret works anyway and leaves them as they were,
/// so none of them was opened or written.
#[test]
fn one_secret_is_handled_without_the_others() {
    let (folder, secrets, key) = empty_store();
    let other = folder.join(format!("OTHER.{THIS_COMPUTER}.age"));
    fs::write(&other, "rubbish").expect("writes");
    let before = fs::metadata(&other).expect("is there");
    secrets
        .set(&name("KEY"), b"1", &key.for_writing())
        .expect("sets");
    secrets
        .set(&name("KEY"), b"2", &key.for_writing())
        .expect("changes");
    assert_eq!(
        secrets.read(&name("KEY"), &key).expect("reads").as_slice(),
        b"2"
    );
    secrets.remove(&name("KEY")).expect("removes");
    let after = fs::metadata(&other).expect("is still there");
    assert_eq!(
        (before.ino(), before.mtime_nsec()),
        (after.ino(), after.mtime_nsec())
    );
    assert_eq!(fs::read(&other).expect("reads"), b"rubbish");
    let problem = secrets
        .read(&name("OTHER"), &key)
        .expect_err("is no secret");
    assert!(
        matches!(problem, SecretProblem::Damaged { .. }),
        "{problem:?}"
    );
}

/// The value is nowhere in the file,
/// and the file is not open to everyone.
#[test]
fn the_file_does_not_show_the_value() {
    let (folder, secrets, key) = empty_store();
    secrets
        .set(&name("KEY"), b"very-secret-value", &key.for_writing())
        .expect("sets");
    let path = folder.join(format!("KEY.{THIS_COMPUTER}.age"));
    let contents: Vec<u8> = fs::read(&path).expect("reads");
    assert!(!contents.windows(6).any(|part| return part == b"secret"));
    assert_eq!(fs::metadata(&path).expect("is there").mode() & 0o777, 0o640);
}

/// A key from elsewhere is told apart from a damaged file.
#[test]
fn another_key_is_told_apart() {
    let (_folder, secrets, key) = empty_store();
    secrets
        .set(&name("KEY"), b"1", &TheKey::new_random().for_writing())
        .expect("sets");
    let problem = secrets.read(&name("KEY"), &key).expect_err("stays closed");
    assert!(matches!(problem, SecretProblem::OtherKey(_)), "{problem:?}");
}

/// A secret that is not there is no broken file,
/// for reading and for removing.
#[test]
fn a_missing_secret_is_told() {
    let (_folder, secrets, key) = empty_store();
    let reading = secrets.read(&name("KEY"), &key).expect_err("is not there");
    let removing = secrets.remove(&name("KEY")).expect_err("is not there");
    assert!(matches!(reading, SecretProblem::NotThere(_)), "{reading:?}");
    assert!(
        matches!(removing, SecretProblem::NotThere(_)),
        "{removing:?}"
    );
}

/// What an interrupted change left behind goes away with the secret,
/// and the unfinished file of another secret stays.
/// `KEY` is also the start of `KEY_2`,
/// which must not count.
#[test]
fn removing_takes_unfinished_files_along() {
    let (folder, secrets, key) = empty_store();
    secrets
        .set(&name("KEY"), b"1", &key.for_writing())
        .expect("sets");
    let mine = folder.join(".KEY.1.new");
    let other = folder.join(".KEY_2.1.new");
    fs::write(&mine, "half").expect("writes");
    fs::write(&other, "half").expect("writes");
    secrets.remove(&name("KEY")).expect("removes");
    assert!(!mine.exists());
    assert!(other.exists());
    assert!(!folder.join(format!("KEY.{THIS_COMPUTER}.age")).exists());
}

/// The list is sorted,
/// leaves out unfinished files and tells about anything that does not belong there.
#[test]
fn the_list_tells_what_does_not_belong() {
    let (folder, secrets, key) = empty_store();
    for text in ["B", "A"] {
        secrets
            .set(&name(text), b"1", &key.for_writing())
            .expect("sets");
    }
    for file in [".A.1.new", "not-a-name.age", "notes.txt"] {
        fs::write(folder.join(file), "").expect("writes");
    }
    let found = secrets.what_is_there().expect("lists");
    assert_eq!(found.names, [name("A"), name("B")]);
    assert_eq!(found.other_files, ["not-a-name.age", "notes.txt"]);
}

/// A folder that is not there is a problem that names it,
/// and not an empty list.
#[test]
fn a_missing_folder_is_told() {
    let (folder, _secrets, _key) = empty_store();
    let gone = FolderOfSecrets::at(folder.join("gone"));
    let problem = gone.what_is_there().expect_err("is not there");
    assert!(problem.to_string().contains("gone"), "{problem}");
}

/// A secret is opened with the master key in its file name and stays with it.
/// Without that master key only its own secrets are closed.
#[test]
fn each_secret_has_its_own_master_key() {
    let (folder, secrets, first) = empty_store();
    let (here, copied) = (MasterKeyName::this_computer(), MasterKeyName::with_a_copy());
    let second = TheKey::new_random();
    let for_copied = second.for_writing_as(copied.clone());
    secrets
        .set(&name("A"), b"1", &first.for_writing())
        .expect("is new");
    secrets.set(&name("B"), b"2", &for_copied).expect("is new");
    let refused = secrets
        .set(&name("A"), b"3", &for_copied)
        .expect_err("has another master key");
    assert!(refused.to_string().contains(here.as_text()), "{refused}");
    let mut keys = MasterKeys::default();
    keys.add(here.clone(), first);
    assert_eq!(*secrets.read(&name("A"), &keys).expect("opens"), b"1");
    let closed = secrets
        .read(&name("B"), &keys)
        .expect_err("its master key is missing");
    assert!(closed.to_string().contains(copied.as_text()), "{closed}");
    keys.add(copied.clone(), second);
    assert_eq!(*secrets.read(&name("B"), &keys).expect("opens"), b"2");
    let second_file = format!("A.{copied}.age");
    std::fs::copy(
        folder.join(format!("A.{here}.age")),
        folder.join(&second_file),
    )
    .expect("can be copied");
    let found = secrets.what_is_there().expect("can be listed");
    assert_eq!(found.names, [name("A"), name("B")]);
    assert_eq!(found.locked_with.get(&name("A")), Some(&here));
    assert_eq!(found.other_files, [second_file]);
}
