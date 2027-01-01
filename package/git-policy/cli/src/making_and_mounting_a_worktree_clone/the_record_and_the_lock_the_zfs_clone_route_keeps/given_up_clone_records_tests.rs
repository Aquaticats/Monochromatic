//! What:
//!  Controls of the finding of the clones an add gave up.
//! Why:
//!  A clone that is not found is never removed,
//!  and one found for the wrong dataset would let a later add use a name that is taken.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { describe, expect, test } from 'module-test';
//! ```

/// Import what is under test.
/// What:
///     `super` is the module this test module is a child of,
///     and `*` takes every name of it.
/// Why:
///     The controls call its functions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as given from './given_up_clone_records';
/// ```
use super::*;
/// Import the record fixtures.
/// What:
///     A binding whose paths are a fixture's own,
///     and the write that puts it under one.
/// Why:
///     The finding reads real binding files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { recordNaming, CLONE_DATASET } from './fixture_zfs_binding_record';
/// ```
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::fixture_zfs_binding_record::{
    CLONE_DATASET,
    common_directory_in,
    record_naming,
};
/// Import the phase words.
/// What:
///     `Phase` names how far an add got.
/// Why:
///     A given-up clone's binding stands at `settling`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Phase } from './binding_words';
/// ```
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_words::Phase;
/// Import the write of one binding.
/// What:
///     `write_binding` writes `<key>.binding` into an open folder.
/// Why:
///     The reader refuses a file the account did not write the way the product does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeBinding } from './record_publication';
/// ```
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::record_publication::write_binding;

/// Write one record into the given-up folder of `common` under `key`.
fn keep_under(
    common: &Path,
    key: &str,
    record: &BindingRecord,
) {
    // The folder one clone's records live in.
    let folder: PathBuf = given_up_folder(common).join(key);
    // `expect` unwraps the success and panics with this sentence on a refusal.
    std::fs::create_dir_all(&folder).expect("the folder is made");
    // The product's own write, so the file has the mode its reading asks for.
    let held: std::fs::File = std::fs::File::open(&folder).expect("the folder opens");
    // `&held` lends the open folder to the write.
    write_binding(&held, key, record).expect("the record writes");
}

/// What:
///     A clone is found by the folder that holds its binding,
///     a folder whose binding is not written yet is left out,
///     and only the recorded dataset counts as given up.
/// Why:
///     The add writes the binding last,
///     so a half-written folder must not be taken up.
#[test]
fn only_a_folder_with_its_binding_is_a_given_up_clone() {
    // A folder of this test's own.
    let root: PathBuf = monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture("given-up-clone-records");
    let common: PathBuf = common_directory_in(&root);
    // Nothing stands yet.
    assert!(given_up_clones(&common).is_empty());
    let record: BindingRecord = record_naming(
        Phase::Settling,
        &root.join("one"),
        &common.join("worktrees").join("one"),
        // A record at `settling` carries the slot's `.git` pointer, or its reader refuses it.
        Some(b"gitdir: fixture\n".to_vec()),
    );
    // `expect` unwraps the record's clone number.
    let key: String = given_up_key(
        record
            .clone_guid
            .expect("a settling record names its clone"),
    );
    keep_under(&common, &key, &record);
    // A folder that holds no binding.
    std::fs::create_dir_all(given_up_folder(&common).join("given-up-1"))
        .expect("the half-written folder");
    let found: Vec<GivenUpClone> = given_up_clones(&common);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].key, key);
    assert_eq!(found[0].record, record);
    assert!(is_a_given_up_clone(&common, CLONE_DATASET));
    assert!(!is_a_given_up_clone(
        &common,
        "tank/monochromatic-git-worktree-clone-datasets/two"
    ));
}
