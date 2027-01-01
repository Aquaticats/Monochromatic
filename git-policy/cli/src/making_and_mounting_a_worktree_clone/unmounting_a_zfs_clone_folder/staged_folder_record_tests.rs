//! What:
//!  Controls for the staged-folder record's one name pair,
//!  its whole-object write and its bounded read.
//! Why:
//!  A reader that accepted half a record,
//!  a record from another GUID or another shape would act on a folder nothing described,
//!  so each refusal is proved by its own fixture.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! writeStagedFolderRecord(cache, record); const text = readRecord(cache, guid);
//! ```

use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::DatasetGuid;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staged_folder_error::StagedFolderRefusal;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staged_folder_identity::StagedFolderIdentity;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staged_folder_record::{
    read_record_from,
    read_record_text,
    write_record,
};
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staged_folder_record_text::{
    StagedFolderRecord,
    record_from_text,
};
use std::os::unix::fs::MetadataExt;

/// The GUID the fixtures use.
fn guid() -> DatasetGuid {
    return DatasetGuid::parse("1234567890123456789").expect("the fixture GUID parses");
}

/// One whole record.
fn record() -> StagedFolderRecord {
    return StagedFolderRecord {
        component: crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staging_folder_name::staging_folder_name(guid()),
        dataset: String::from("pool/clones/one"),
        guid: guid(),
        identity: StagedFolderIdentity {
            device: 42,
            filesystem_id: Some(77),
            inode: 7,
            birth: Some((1_700_000_000, 12)),
            owner: 1000,
            mode: 0o700,
        },
        handle_type: 1,
        handle: vec![0xab, 0xcd, 0x00, 0xff],
        nonce: String::from("0123456789abcdef0123456789abcdef"),
        namespace_device: 3,
        namespace_inode: 9,
        boot: String::from("11111111-2222-3333-4444-555555555555"),
    };
}

/// The whole record survives its own encoding.
#[test]
fn cleanup_checks_the_writer_mode_and_link_count_on_the_open_record() {
    use std::os::unix::fs::PermissionsExt as _;
    let root = monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture("trusted-staging-record");
    let cache = std::fs::File::open(&root).expect("open the cache");
    let path = root.join(super::staging_record_name(guid()));
    let uid = rustix::process::geteuid().as_raw();
    let read = || return read_record_from(&cache, guid(), Some(uid));
    assert_eq!(read(), Ok(None));
    write_record(&cache, &record()).expect("write the record");
    assert_eq!(read(), Ok(Some(record().encode())));
    assert!(read_record_from(&cache, guid(), Some(uid.wrapping_add(1))).is_err());
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o666))
        .expect("open permissions");
    assert!(read().is_err());
    write_record(&cache, &record()).expect("replace the record");
    assert_eq!(read(), Ok(Some(record().encode())));
    std::fs::hard_link(&path, root.join("another-name")).expect("link the record");
    assert!(read().is_err());
    assert_eq!(
        read_record_text(&cache, guid()),
        Ok(Some(record().encode()))
    );
}

#[test]
fn one_record_survives_its_encoding() {
    let written: StagedFolderRecord = record();
    let text: String = written.encode();
    assert!(text.ends_with('\n'));
    assert_eq!(record_from_text(text.as_str(), guid()), Ok(written));
}

/// A record whose handle is absent is no record this route acts on.
#[test]
fn a_record_without_a_handle_is_refused() {
    let text: String = record()
        .encode()
        .replace("\"handle\":\"abcd00ff\"", "\"handle\":\"\"");
    assert!(matches!(
        record_from_text(text.as_str(), guid()),
        Err(StagedFolderRefusal::Handle { .. })
    ));
}

/// A record renamed beside another clone describes nothing.
#[test]
fn a_record_of_another_guid_is_refused() {
    let other: DatasetGuid = DatasetGuid::parse("987").expect("the other GUID parses");
    assert!(matches!(
        record_from_text(record().encode().as_str(), other),
        Err(StagedFolderRefusal::WrongGuid { .. })
    ));
}

/// A record of another shape is refused rather than read as a current one.
#[test]
fn a_foreign_shape_is_refused() {
    assert!(matches!(
        record_from_text("[]", guid()),
        Err(StagedFolderRefusal::Malformed { .. })
    ));
    let version: String = record()
        .encode()
        .replace("\"version\":\"v1\"", "\"version\":\"v2\"");
    assert!(matches!(
        record_from_text(version.as_str(), guid()),
        Err(StagedFolderRefusal::Malformed { .. })
    ));
    let mode: String = record()
        .encode()
        .replace("\"mode\":\"0700\"", "\"mode\":\"700z\"");
    assert!(matches!(
        record_from_text(mode.as_str(), guid()),
        Err(StagedFolderRefusal::Field {
            field: "mode",
            ..
        })
    ));
}

/// The write leaves one whole record and no temporary name.
#[test]
fn the_write_leaves_one_whole_record() {
    // Reproduce a service with a private creation mask in its own process.
    // The route promises a readable record even when creation stripped the group and other read bits.
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::umask_child_test_support::run_the_body_under_umask(
        module_path!(),
        "the_write_leaves_one_whole_record",
        0o077,
        || {
            let root: std::path::PathBuf =
                monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture("staging-record-write");
            let cache: std::fs::File =
                std::fs::File::open(root.as_path()).expect("the fixture folder opens");
            write_record(&cache, &record()).expect("the record is written");
            let text: String = read_record_text(&cache, guid())
                .expect("the record is read")
                .expect("the record is there");
            assert_eq!(record_from_text(text.as_str(), guid()), Ok(record()));
            let temporary: std::path::PathBuf = root
                .join(crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staging_folder_name::staging_temporary_name(guid()));
            assert!(
                !temporary.exists(),
                "the temporary name is gone after the rename"
            );
            let written: std::path::PathBuf =
                root.join(crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staging_folder_name::staging_record_name(guid()));
            assert_eq!(
                written.metadata().expect("the record exists").mode() & 0o777,
                0o644
            );
        },
    );
}

/// A record past its bound is refused rather than read whole.
#[test]
fn an_oversized_record_is_refused() {
    let root: std::path::PathBuf =
        monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_root().join("staging-record-oversized");
    std::fs::create_dir_all(root.as_path()).expect("the fixture folder is made");
    let cache: std::fs::File =
        std::fs::File::open(root.as_path()).expect("the fixture folder opens");
    let name: std::path::PathBuf =
        root.join(crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staging_folder_name::staging_record_name(guid()));
    std::fs::write(
        name.as_path(),
        vec![
            b'x';
            usize::try_from(
                crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staged_folder_record_text::MAXIMUM_RECORD_BYTES
            )
            .expect("the bound fits")
                + 1
        ],
    )
    .expect("the oversized record is written");
    assert!(matches!(
        read_record_text(&cache, guid()),
        Err(StagedFolderRefusal::TooLarge { .. })
    ));
}

/// An absent record is no record,
/// not a refusal.
#[test]
fn an_absent_record_is_nothing() {
    let root: std::path::PathBuf =
        monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_root().join("staging-record-absent");
    std::fs::create_dir_all(root.as_path()).expect("the fixture folder is made");
    let cache: std::fs::File =
        std::fs::File::open(root.as_path()).expect("the fixture folder opens");
    assert_eq!(read_record_text(&cache, guid()), Ok(None));
}

/// A completed duplicate from an old boot is safe to retire.
/// A different request,
/// a partial write and this boot's pending writer are not.
#[test]
fn temporary_recovery_proves_the_writer_and_the_same_old_record() {
    use super::super::staging_calls_the_handles::BOOT_ID_PATH;
    use super::{
        matching_temporary,
        names,
    };
    let root=monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture("staging-record-interrupted-boot");
    std::fs::create_dir_all(&root).expect("the cache");
    let cache = std::fs::File::open(&root).expect("the held cache");
    let (temporary, final_name) = names(guid());
    let pending = root.join(temporary);
    let published = root.join(final_name);
    let writer = rustix::process::geteuid().as_raw();
    let check = || return matching_temporary(&cache, guid(), writer);
    write_record(&cache, &record()).expect("the older boot's record");
    assert_eq!(check(), Ok(false));
    std::fs::copy(&published, &pending).expect("the matching temporary file");
    assert_eq!(check(), Ok(true));
    assert!(matching_temporary(&cache, guid(), writer.wrapping_add(1)).is_err());
    std::fs::write(&pending, b"partial").expect("a partial replacement");
    assert!(check().is_err());
    let mut current = record();
    current.boot = std::fs::read_to_string(BOOT_ID_PATH)
        .expect("the current boot")
        .trim()
        .to_owned();
    write_record(&cache, &current).expect("the new attempt");
    std::fs::copy(&published, &pending).expect("a temporary file on the same boot");
    assert!(check().is_err());
    std::fs::remove_file(&pending).expect("remove only the fixture copy");
    std::os::unix::fs::symlink(&published, &pending)
        .expect("a link cannot prove a second owned file");
    assert!(check().is_err());
    assert!(pending.is_symlink());
}
