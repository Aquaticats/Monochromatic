//! What:
//!  Controls for the record that says the wrapper made one linked worktree.
//! Why:
//!   Every automatic removal asks this record first,
//!  so a record that a later path change could satisfy would remove a person's worktree,
//!  and a record that a replaced registration could satisfy would remove another one's.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(addedByTheWrapper(admin, worktree)).toBe(true);
//! ```

use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::git_text;
use crate::extra_working_folders_for_one_project::planning_a_worktree_add_and_what_git_made::worktree_added_by_the_wrapper::{
    ADDED_RECORD_NAME,
    added_by_the_wrapper,
    record,
    record_when_started,
    started_of_the_add,
};
use std::os::unix::ffi::OsStrExt as _;
use std::path::PathBuf;
use std::time::{
    Duration,
    UNIX_EPOCH,
};

/// A repository and one linked worktree of it.
struct Added {
    /// The repository's common Git directory.
    common: PathBuf,
    /// The worktree.
    worktree: PathBuf,
}

/// What:
///  A repository with one linked worktree.
/// Why:
///   The record lives beside that worktree's registration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const added = aRepositoryWithOneWorktree(name);
/// ```
fn a_repository_with_one_worktree(name: &str) -> Added {
    let root: PathBuf = fixture(name);
    let main: PathBuf = repository(root.as_path(), "main");
    let worktree: PathBuf = main.join(".claude").join("worktrees").join("worktree");
    std::fs::create_dir_all(worktree.parent().expect("the worktrees folder"))
        .expect("the worktrees folder");
    git(
        main.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "feature",
            worktree.to_str().expect("a UTF-8 fixture path"),
        ],
    );
    return Added {
        common: main.join(".git"),
        worktree,
    };
}

/// The one registration below a common directory.
fn only_registration(common: &std::path::Path) -> PathBuf {
    let found: Vec<PathBuf> = std::fs::read_dir(common.join("worktrees"))
        .expect("the registrations")
        .flatten()
        .map(|entry| return entry.path())
        .collect();
    assert_eq!(found.len(), 1, "{found:?}");
    return found.into_iter().next().expect("one registration");
}

#[test]
fn the_record_names_the_worktree_the_wrapper_made() {
    let added: Added = a_repository_with_one_worktree("added-record");
    record(added.common.as_path(), added.worktree.as_path()).expect("the record is written");
    let admin: PathBuf = only_registration(added.common.as_path());
    assert!(
        added_by_the_wrapper(admin.as_path(), added.worktree.as_path()),
        "the record answers for this worktree"
    );
    assert!(
        admin.join(ADDED_RECORD_NAME).exists(),
        "the record sits beside the registration"
    );
}

#[test]
fn a_record_of_another_worktree_answers_no() {
    let added: Added = a_repository_with_one_worktree("added-other");
    record(added.common.as_path(), added.worktree.as_path()).expect("the record is written");
    let admin: PathBuf = only_registration(added.common.as_path());
    assert!(
        !added_by_the_wrapper(
            admin.as_path(),
            added.worktree.join("somewhere else").as_path()
        ),
        "another path is not this worktree"
    );
}

#[test]
fn an_absent_record_answers_no() {
    let added: Added = a_repository_with_one_worktree("added-absent");
    let admin: PathBuf = only_registration(added.common.as_path());
    assert!(
        !added_by_the_wrapper(admin.as_path(), added.worktree.as_path()),
        "no record, no proof"
    );
}

#[test]
fn a_directory_that_is_no_worktree_gets_no_record() {
    let root: PathBuf = fixture("added-plain");
    let plain: PathBuf = root.join("plain");
    std::fs::create_dir(plain.as_path()).expect("a plain directory");
    let failure: String = record(root.as_path(), plain.as_path())
        .expect_err("a plain directory is no linked worktree");
    assert!(failure.contains("the worktree's pointer"), "{failure}");
    assert!(
        !plain.join(ADDED_RECORD_NAME).exists(),
        "nothing is written"
    );
}

/// The record must never be taken for a worktree Git does not register there.
#[test]
fn the_registration_is_read_from_the_worktree_pointer() {
    let added: Added = a_repository_with_one_worktree("added-pointer");
    record(added.common.as_path(), added.worktree.as_path()).expect("the record is written");
    let pointer: String = git_text(
        added.worktree.as_path(),
        &["rev-parse", "--absolute-git-dir"],
    );
    let admin: PathBuf = std::fs::canonicalize(pointer).expect("the administrative directory");
    assert!(
        admin.join(ADDED_RECORD_NAME).exists(),
        "the record sits in the directory the worktree names: {}",
        admin.display()
    );
}

/// What:
///  A worktree whose own path ends in a space answers the record the wrapper wrote for it.
/// Why:
///   Every ASCII whitespace byte was taken from the record,
///  so the space that belongs to the path went with the terminator
/// and the only proof that lets a later command remove this worktree by itself was never true.
#[test]
fn a_worktree_whose_path_ends_in_a_space_answers_its_record() {
    let root: PathBuf = fixture("added-trailing-space");
    let main: PathBuf = repository(root.as_path(), "main");
    let worktree: PathBuf = root.join("spaced ");
    git(
        main.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "feature",
            worktree.to_str().expect("a UTF-8 fixture path"),
        ],
    );
    let common: PathBuf = main.join(".git");
    record(common.as_path(), worktree.as_path()).expect("the record is written");
    let admin: PathBuf = only_registration(common.as_path());
    assert!(
        added_by_the_wrapper(admin.as_path(), worktree.as_path()),
        "the record answers for a worktree whose path ends in a space"
    );
}

/// What:
///  A registration whose administrative directory name ends in a space is still read from the worktree's pointer.
/// Why:
///   Every ASCII whitespace byte was taken from the pointer,
///  so the space that belongs to the directory name went with the terminator,
/// the registration resolved to a directory that is not there,
///  and the worktree was never recorded as one the wrapper made.
#[test]
fn the_registration_is_read_from_a_pointer_that_ends_in_a_space() {
    let added: Added = a_repository_with_one_worktree("added-pointer-space");
    let administration: PathBuf = only_registration(added.common.as_path());
    let spaced: PathBuf = administration.with_file_name("spaced ");
    std::fs::rename(administration.as_path(), spaced.as_path())
        .expect("the administrative directory is renamed");
    let mut pointer: Vec<u8> = Vec::from(b"gitdir: ".as_slice());
    pointer.extend_from_slice(crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::paths_as_exact_bytes::path_bytes_of(spaced.as_path()));
    pointer.push(b'\n');
    std::fs::write(added.worktree.join(".git"), pointer).expect("pointer file");
    record(added.common.as_path(), added.worktree.as_path())
        .expect("the record is written beside the registration the pointer names");
    assert!(
        spaced.join(ADDED_RECORD_NAME).exists(),
        "the record sits in the renamed registration"
    );
}

/// What:
///  Give a real Git registration a clone binding and change one fact at a time.
/// Why:
///  A prior add,
///  a lock with different text and a replacement at the same path must stay manual.
///  A Git that only understands the ordinary path record must keep even a complete clone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(creationForRemoval(common, admin, slot)).toEqual({ clone: binding })
/// ```
#[cfg(target_os = "linux")]
#[test]
fn a_clone_needs_its_own_creation_record_and_the_whole_matching_lock() {
    use super::{Creation, creation_for_removal, record_clone};
    use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::{
        binding_encoding::FolderIdentity,
        binding_words::Phase,
        fixture_zfs_binding_record::{a_registered_slot, publish_under, record_naming},
        lock_words::lock_file_bytes,
    };
    let one = a_registered_slot("zfs-creation-evidence");
    let admin = &one.registration;
    let lock = admin.join("locked");
    let mut binding = record_naming(Phase::Filled, &one.slot, admin, Some(one.pointer.clone()));
    binding.repository = one.common.as_os_str().as_encoded_bytes().to_vec();
    binding.repository_identity = FolderIdentity::of_folder(&one.common).expect("common folder");
    binding.registration_identity = Some(FolderIdentity::of_folder(admin).expect("registration"));
    publish_under(&one.common, &binding, "one");
    let complete = lock_file_bytes(&binding.nonce);
    std::fs::write(&lock, &complete).expect("managed lock");
    let creation = || return creation_for_removal(&one.common, admin, &one.slot);

    assert_eq!(
        creation(),
        None,
        "an older binding cannot authorize a merge cleanup"
    );
    record_clone(&one.common, &one.slot, &binding).expect("fresh add");
    assert!(!added_by_the_wrapper(admin, &one.slot));
    assert_eq!(creation(), Some(Creation::Clone(Box::new(binding.clone()))));
    std::fs::write(&lock, &complete[..complete.len() - 1]).expect("cut short");
    assert_eq!(creation(), None);
    std::fs::write(&lock, b"leave this worktree here\n").expect("personal lock");
    assert_eq!(creation(), None);
    std::fs::remove_file(&lock).expect("remove only this fixture lock");
    assert_eq!(creation(), None);
    std::fs::write(&lock, complete).expect("restore the exact bytes");
    assert!(matches!(creation(), Some(Creation::Clone(_))));

    binding.claim += 1;
    publish_under(&one.common, &binding, "one");
    assert_eq!(creation(), None, "new binding at the same pathname");
    assert!(!added_by_the_wrapper(admin, &one.slot));
}

/// What:
///  A fresh ZFS add that records its clone binding clears an old swept mark of the same slot.
/// Why:
///  The mark describes an earlier cut-off add's folder,
///  not the clone this add has just completed and registered;
///  keeping it would hide a later hand deletion from doctor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// recordClone(common, slot, binding); expect(exists(mark)).toBe(false);
/// ```
const SWEPT_SUFFIX_FOR_CONTROL: &str = ".swept";

fn home_folder_for_control(common: &std::path::Path) -> PathBuf {
    return crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::home_folder(common);
}

/// What:
///  The record call a reflink add makes clears an old swept mark of its slot.
/// Why:
///  A reflink add shares the ordinary add's record path;
///  keeping the old mark would explain away a later hand deletion of the new worktree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// recordOrLog(common, worktree); expect(exists(mark)).toBe(false);
/// ```
#[test]
fn a_reflink_adds_record_call_clears_the_slots_swept_mark() {
    use super::record_or_log_when_started;
    use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::slot_of;
    use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::home_folder;
    let added: Added = a_repository_with_one_worktree("reflink-added-swept");
    let slot: String = slot_of(added.worktree.as_path()).expect("the slot name");
    let home: PathBuf = home_folder(added.common.as_path());
    std::fs::create_dir_all(home.as_path()).expect("the record folder");
    let mark: PathBuf = home.join(format!("{slot}{SWEPT_SUFFIX_FOR_CONTROL}"));
    std::fs::write(mark.as_path(), b"cut-off add\n").expect("an old mark");
    record_or_log_when_started(
        added.common.as_path(),
        added.worktree.as_path(),
        std::time::SystemTime::now(),
    );
    assert!(
        !mark.exists(),
        "the reflink add's record call cleared the old mark"
    );
}

/// What:
///  An ordinary add into a folder whose name is no slot name is still recorded.
/// Why:
///  `slot_of` refuses names that are not plain slot names,
///  and such a folder owns no mark;
///  its record is what lets a later command remove the worktree by itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// record(common, worktreeNamedWithTrailingSpace); expect(addedByTheWrapper(admin, worktree)).toBe(true);
/// ```
#[test]
fn an_ordinary_add_into_a_folder_that_is_no_slot_still_records_it() {
    use crate::extra_working_folders_for_one_project::planning_a_worktree_add_and_what_git_made::worktree_added_by_the_wrapper::record_or_log_when_started;
    let root: PathBuf = fixture("added-no-slot");
    let main: PathBuf = repository(root.as_path(), "main");
    let worktree: PathBuf = root.join("spaced ");
    git(
        main.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "feature",
            worktree.to_str().expect("a UTF-8 fixture path"),
        ],
    );
    let common: PathBuf = main.join(".git");
    let home: PathBuf = home_folder_for_control(common.as_path());
    std::fs::create_dir_all(home.as_path()).expect("the record folder");
    let mark: PathBuf = home.join(format!("spaced {}", SWEPT_SUFFIX_FOR_CONTROL));
    std::fs::write(mark.as_path(), b"cut-off add\n").expect("an old mark");
    record_or_log_when_started(
        common.as_path(),
        worktree.as_path(),
        std::time::SystemTime::now(),
    );
    let admin: PathBuf = only_registration(common.as_path());
    assert!(
        added_by_the_wrapper(admin.as_path(), worktree.as_path()),
        "the ordinary add is recorded although its folder name is no slot"
    );
    assert!(
        mark.exists(),
        "a name that is no slot has no mark to remove"
    );
}

/// What:
///  An add of a folder with a slot's last name elsewhere leaves that slot's mark.
/// Why:
///  The mark belongs to the slot below the wrapper's own worktrees folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// write(mark); record(common, elsewhere/topic); expect(exists(mark)).toBe(true);
/// ```
#[test]
fn an_add_of_the_same_last_name_elsewhere_leaves_the_slots_swept_mark() {
    use crate::extra_working_folders_for_one_project::planning_a_worktree_add_and_what_git_made::worktree_added_by_the_wrapper::record;
    let root: PathBuf = fixture("added-elsewhere");
    let main: PathBuf = repository(root.as_path(), "main");
    let elsewhere: PathBuf = root.join("elsewhere");
    std::fs::create_dir_all(elsewhere.as_path()).expect("the elsewhere folder");
    let worktree: PathBuf = elsewhere.join("topic");
    git(
        main.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "feature",
            worktree.to_str().expect("a UTF-8 fixture path"),
        ],
    );
    let common: PathBuf = main.join(".git");
    let home: PathBuf = home_folder_for_control(common.as_path());
    std::fs::create_dir_all(home.as_path()).expect("the record folder");
    let mark: PathBuf = home.join(format!("topic{}", SWEPT_SUFFIX_FOR_CONTROL));
    std::fs::write(mark.as_path(), b"cut-off add\n").expect("an old mark");
    record(common.as_path(), worktree.as_path()).expect("the worktree is recorded");
    assert!(
        mark.exists(),
        "a folder elsewhere with the same last name leaves the mark"
    );
}

#[cfg(target_os = "linux")]
#[test]
fn a_zfs_add_clears_the_slots_swept_mark() {
    use super::record_clone;
    use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::{
        binding_encoding::FolderIdentity,
        binding_words::Phase,
        fixture_zfs_binding_record::{a_registered_slot, publish_under, record_naming},
        lock_words::lock_file_bytes,
        registration_home::{home_folder, slot_of},
    };
    let one = a_registered_slot("zfs-add-swept-mark");
    let admin = &one.registration;
    let worktrees: PathBuf = one.repository.join(".claude").join("worktrees");
    std::fs::create_dir_all(worktrees.as_path()).expect("the worktrees folder");
    let slot_path: PathBuf = worktrees.join("one");
    std::fs::rename(one.slot.as_path(), slot_path.as_path())
        .expect("the slot moves into the worktrees folder");
    std::fs::write(
        admin.join("gitdir"),
        format!("{}\n", slot_path.join(".git").display()),
    )
    .expect("the registration's back link");
    let mut binding = record_naming(
        Phase::Filled,
        slot_path.as_path(),
        admin,
        Some(one.pointer.clone()),
    );
    binding.repository = one.common.as_os_str().as_encoded_bytes().to_vec();
    binding.repository_identity = FolderIdentity::of_folder(&one.common).expect("common folder");
    binding.registration_identity = Some(FolderIdentity::of_folder(admin).expect("registration"));
    publish_under(&one.common, &binding, "one");
    std::fs::write(admin.join("locked"), lock_file_bytes(&binding.nonce)).expect("managed lock");
    let home = home_folder(&one.common);
    std::fs::create_dir_all(home.as_path()).expect("the record folder");
    let slot: String = slot_of(slot_path.as_path()).expect("the slot name");
    let mark: PathBuf = home.join(format!("{slot}{SWEPT_SUFFIX_FOR_CONTROL}"));
    std::fs::write(mark.as_path(), b"cut-off add\n").expect("an old mark");
    record_clone(&one.common, &slot_path, &binding).expect("fresh add");
    assert!(!mark.exists(), "the ZFS add cleared the old mark");
}

/// What:
///  A new worktree add record carries the add's start,
///  and a path-only record of the version in use still answers the worktree without a start.
/// Why:
///  The sweep judges a copied file against the start when the record holds one,
///  and judges an old record as the version that wrote it judged.
#[test]
fn a_worktree_add_record_carries_its_start_and_reads_an_old_one_without_a_start() {
    let added: Added = a_repository_with_one_worktree("added-record-start");
    let admin: PathBuf = only_registration(added.common.as_path());
    let start = UNIX_EPOCH + Duration::new(1_700_000_000, 123_456_789);
    record_when_started(added.common.as_path(), added.worktree.as_path(), start)
        .expect("the record with its start is written");
    assert!(
        added_by_the_wrapper(admin.as_path(), added.worktree.as_path()),
        "the record with its start answers for this worktree"
    );
    assert_eq!(
        started_of_the_add(admin.as_path(), added.worktree.as_path()),
        Some((1_700_000_000, 123_456_789)),
        "the record carries the add's start"
    );
    let mut old: Vec<u8> = added.worktree.as_os_str().as_bytes().to_vec();
    old.push(b'\n');
    std::fs::write(admin.join(ADDED_RECORD_NAME).as_path(), old.as_slice())
        .expect("the path-only record of the earlier version");
    assert!(
        added_by_the_wrapper(admin.as_path(), added.worktree.as_path()),
        "the path-only record still answers for this worktree"
    );
    assert_eq!(
        started_of_the_add(admin.as_path(), added.worktree.as_path()),
        None,
        "a record without a start is judged as the earlier version judged it"
    );
}
