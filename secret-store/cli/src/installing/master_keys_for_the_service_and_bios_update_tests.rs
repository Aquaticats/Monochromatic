//! What:
//! What the first step of the service does with the folder of a person.
//! Why:
//! A computer installed earlier gets the ignore file for backups at the next start,
//! without installing again.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('handing over master keys', () => {});
//! ```

/// What:
/// Files and permissions.
/// Why:
/// The ignore file and the handed-over key are checked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { chmodSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
/// ```
use std::{
    fs,
    os::unix::fs::PermissionsExt,
    path::PathBuf,
};

/// What:
/// A folder for one test that is deleted when it ends.
/// Why:
/// The installation of this computer is not touched.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdtempDisposable } from 'node:fs/promises';
/// ```
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::fixture;

/// What:
/// The function under test.
/// Why:
/// It is the part of the service's first step that works on an open folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { handOverMasterKeysIn } from './master_keys_for_the_service_and_bios_update.ts';
/// ```
use super::hand_over_master_keys_in;

/// What:
/// A master key that can be kept as text.
/// Why:
/// The handed-over file has its text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TheKey } from '../keeping_secrets_in_files/the_key.ts';
/// ```
use crate::keeping_secrets_in_files::the_key::TheKey;

/// What:
/// An open folder that belongs to the person who runs the test.
/// Why:
/// The handler writes into it as the administrator does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TheFolder } from '../places_on_this_computer/the_folder_of_a_person.ts';
/// ```
use crate::places_on_this_computer::the_folder_of_a_person::TheFolder;

/// What:
/// The number of the person who runs the tests.
/// Why:
/// It stands in for the administrator.
fn me() -> u32 {
    return rustix::process::getuid().as_raw();
}

/// An older installation gets the ignore file at the next start of the service,
/// and the person can read it while only the administrator can change it.
#[test]
fn an_older_installation_gets_the_ignore_file_for_backups() {
    let base: PathBuf = fixture("hand-over-master-keys");
    let path: PathBuf = base.join("secret");
    fs::create_dir(&path).expect("makes a folder");
    fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).expect("can be set");
    let keys: PathBuf = path.join("master-keys");
    let secrets: PathBuf = path.join("secrets");
    let target: PathBuf = base.join("runtime");
    for folder in [&keys, &secrets, &target] {
        fs::create_dir(folder).expect("makes a folder");
    }
    let key: TheKey = TheKey::new_random();
    fs::write(keys.join("with-a-copy.key"), key.to_text().as_bytes()).expect("writes");
    let folder: TheFolder = TheFolder::open(&path, me(), None).expect("is mine");
    hand_over_master_keys_in(&folder, &target).expect("hands over");
    let ignore: PathBuf = keys.join(".kopiaignore");
    assert_eq!(fs::read_to_string(&ignore).expect("is there"), "*\n");
    assert_eq!(
        fs::metadata(&ignore)
            .expect("is there")
            .permissions()
            .mode()
            & 0o777,
        0o644
    );
    assert_eq!(
        fs::read(target.join("with-a-copy")).expect("is there"),
        key.to_text().as_bytes()
    );
}
