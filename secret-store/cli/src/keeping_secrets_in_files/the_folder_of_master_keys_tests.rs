//! What:
//! What the files in the folder of master keys mean.
//! Why:
//! A wrong kind would show a master key that is meant to stay here.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('the folder of master keys', () => {});
//! ```

/// What:
/// The parts under test.
/// Why:
/// A test needs a folder and the kinds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FolderOfMasterKeys } from './the_folder_of_master_keys.ts';
/// ```
use super::{
    FolderOfMasterKeys,
    Kind,
    MasterKeyName,
};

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

/// The ending of a file says the kind,
/// and everything else in the folder is left alone.
#[test]
fn endings_say_the_kind() {
    let path = fixture("master-keys");
    let folder = FolderOfMasterKeys::at(path.clone());
    let (here, copied) = (MasterKeyName::this_computer(), MasterKeyName::with_a_copy());
    let lost = folder.name_for_a_lost_one(&here).expect("is free");
    for (name, kind) in [
        (&here, Kind::OnlyHere),
        (&copied, Kind::WithACopy),
        (&lost, Kind::Lost),
    ] {
        assert_eq!(folder.kind_of(name).expect("can be read"), None);
        std::fs::write(folder.path_of(name, kind), "").expect("can be written");
        assert_eq!(folder.kind_of(name).expect("can be read"), Some(kind));
        assert_eq!(
            folder.of_kind(kind).expect("can be read"),
            std::slice::from_ref(name)
        );
    }
    std::fs::write(path.join(".this-computer.sealed.new"), "").expect("can be written");
    std::fs::write(path.join("notes.txt"), "").expect("can be written");
    std::fs::write(path.join(".kopiaignore"), "*\n").expect("can be written");
    assert_eq!(
        folder.what_is_there().expect("can be read"),
        [
            (here.clone(), Kind::OnlyHere),
            (lost.clone(), Kind::Lost),
            (copied, Kind::WithACopy),
        ]
    );
    assert_ne!(folder.name_for_a_lost_one(&here).expect("is free"), lost);
}

/// The ignore file for backups is not taken for a master key,
/// so `secret doctor` does not call it foreign.
#[test]
fn the_ignore_file_for_backups_is_no_master_key() {
    let path = fixture("master-keys-ignore");
    let folder = FolderOfMasterKeys::at(path.clone());
    std::fs::write(path.join(".kopiaignore"), "*\n").expect("can be written");
    assert!(folder.what_is_there().expect("can be read").is_empty());
    assert!(
        folder
            .of_kind(Kind::OnlyHere)
            .expect("can be read")
            .is_empty()
    );
}
