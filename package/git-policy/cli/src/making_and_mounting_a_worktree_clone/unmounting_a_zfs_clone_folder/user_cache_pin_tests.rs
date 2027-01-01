//! What:
//!  Controls for the `user-cache` pin and the cache descriptor.
//! Why:
//!  The pin's source is the ordering check and its inode the root check,
//!  and each must fail alone;
//!  the descriptor must reach a fixture's `.cache` with no mount at all,
//!  which is the shape this host's tests can give it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! checkUserCacheMount(cache, pin, { source: 'pool/cache', root: '/' });
//! ```

use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::control_home;
use crate::linux_file_and_disk_calls::which_disk_a_folder_is_on::mounted_disks_and_their_options::MountFacts;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::user_cache_pin::check_pin;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::user_cache_pin_home_and_cache::{
    open_cache,
    passwd_home_of,
};
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::user_cache_pin_record::{
    PIN_KIND,
    PIN_VERSION,
    PinRefusal,
    UserCachePin,
    pin_from_text,
    read_pin,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::the_ceiling_a_control_gives_a_child_or_a_command::FIXTURE_GIT_BOUND;
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
use std::os::unix::fs::MetadataExt;
use std::path::PathBuf;

/// The pin a fixture writes.
fn pin(root_inode: u64) -> UserCachePin {
    return UserCachePin {
        source: String::from("pool/cache"),
        root_inode,
        device: 9,
    };
}

/// One mount's facts,
/// with the fields the pin check compares.
fn facts(source: &str) -> MountFacts {
    return MountFacts {
        mount_id: 7,
        parent_id: 1,
        root: PathBuf::from("/"),
        optional_fields: Vec::new(),
        mount_point: PathBuf::from(control_home("one", ".cache")),
        filesystem_type: String::from("zfs"),
        source: String::from(source),
        mount_options: Vec::new(),
        super_options: Vec::new(),
    };
}

/// The pin text carries its source and never its device as a compared field.
#[test]
fn one_pin_survives_its_text() {
    let written: UserCachePin = pin(34);
    let text: String = written.encode();
    assert!(text.contains(PIN_VERSION));
    assert!(text.contains(PIN_KIND));
    assert_eq!(pin_from_text(text.as_str()), Ok(written));
}

/// A pin file that is absent is a refusal,
/// not a silent default.
#[test]
fn an_absent_pin_is_refused() {
    let path: PathBuf =
        monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_root().join("user-cache-pin-absent/pin");
    assert!(matches!(
        read_pin(path.as_path()),
        Err(crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::user_cache_pin_record::PinRefusal::Missing { .. })
    ));
}

/// A pin of another shape is refused.
#[test]
fn a_foreign_pin_is_refused() {
    assert!(pin_from_text("{}").is_err());
    assert!(pin_from_text("{\"version\":\"v2\",\"kind\":\"user-cache-pin\",\"source\":\"a\",\"root-inode\":\"1\",\"device\":\"1\"}").is_err());
    assert!(pin_from_text("{\"version\":\"v1\",\"kind\":\"user-cache-pin\",\"source\":\"a\",\"root-inode\":\"x\",\"device\":\"1\"}").is_err());
}

/// The cache descriptor reaches a fixture's `.cache` and the pin passes on the fixture's own mount.
#[test]
fn the_cache_descriptor_and_the_pin_agree() {
    let home: PathBuf = monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_root().join("user-cache-pin-home");
    let cache_path: PathBuf = home.join(".cache");
    std::fs::create_dir_all(cache_path.as_path()).expect("the fixture's cache is made");
    let cache: std::fs::File = open_cache(home.as_path()).expect("the fixture's cache opens");
    let inode: u64 = cache
        .metadata()
        .expect("the cache's metadata is read")
        .ino();
    check_pin(&cache, &pin(inode), &facts("pool/cache")).expect("the fixture's own mount passes");
}

/// A pin of another source fails on the source and names both.
#[test]
fn a_pin_of_another_source_is_refused() {
    let home: PathBuf = monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_root().join("user-cache-pin-source");
    std::fs::create_dir_all(home.join(".cache").as_path()).expect("the fixture's cache is made");
    let cache: std::fs::File = open_cache(home.as_path()).expect("the fixture's cache opens");
    let inode: u64 = cache
        .metadata()
        .expect("the cache's metadata is read")
        .ino();
    let refusal =
        check_pin(&cache, &pin(inode), &facts("pool/home")).expect_err("another source is refused");
    assert!(matches!(
        refusal,
        crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::user_cache_pin_record::PinRefusal::Source { .. }
    ));
}

/// A pin whose root inode is another folder fails on the inode.
#[test]
fn a_pin_of_another_inode_is_refused() {
    let home: PathBuf = monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_root().join("user-cache-pin-inode");
    std::fs::create_dir_all(home.join(".cache").as_path()).expect("the fixture's cache is made");
    let cache: std::fs::File = open_cache(home.as_path()).expect("the fixture's cache opens");
    let inode: u64 = cache
        .metadata()
        .expect("the cache's metadata is read")
        .ino();
    let refusal = check_pin(&cache, &pin(inode + 1), &facts("pool/cache"))
        .expect_err("another inode is refused");
    assert!(matches!(
        refusal,
        crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::user_cache_pin_record::PinRefusal::Inode { .. }
    ));
}

/// A container may give its process a numeric user id without a passwd entry.
/// Compare this run's own lookup with the system database even when HOME is set.
#[test]
fn the_passwd_home_is_the_accounts() {
    // SAFETY: `getuid` reads this process's own real UID and touches no memory of ours.
    let uid: u32 = unsafe { libc::getuid() };
    let mut lookup = std::process::Command::new("getent");
    lookup.args(["passwd", &uid.to_string()]);
    let entry = output_of_within_bound(&mut lookup, FIXTURE_GIT_BOUND)
        .expect("ask the system account database about the test process");
    // getent returns this status when a supplied key was absent.
    const NO_SUCH_KEY: i32 = 2;
    if entry.status.code() == Some(NO_SUCH_KEY) {
        assert!(entry.stdout.is_empty(), "{entry:?}");
        assert_missing_home(uid);
        return;
    }
    assert!(entry.status.success(), "{entry:?}");
    let row = String::from_utf8_lossy(&entry.stdout);
    let (before_shell, _) = row.trim_end().rsplit_once(':').expect("the shell field");
    let (_, directory) = before_shell.rsplit_once(':').expect("the home field");
    let home = passwd_home_of(uid).expect("the process has an account");
    assert_eq!(home, PathBuf::from(directory));
}

/// A missing passwd mapping must refuse even when the process has a home.
fn assert_missing_home(uid: u32) {
    assert!(matches!(
        passwd_home_of(uid),
        Err(PinRefusal::Home { uid: rejected, said })
            if rejected == uid && said.contains("no passwd entry")
    ));
}

/// Exercise both outcomes on hosts with a named account and on numeric-only workers.
#[test]
fn the_root_account_has_a_home_and_the_reserved_user_id_has_none() {
    const ROOT: libc::uid_t = 0;
    let root_home = passwd_home_of(ROOT).expect("the root account is in the password database");
    assert!(root_home.is_absolute());
    // The all-ones uid is reserved for leaving the owner unchanged.
    assert_missing_home(libc::uid_t::MAX);
}
