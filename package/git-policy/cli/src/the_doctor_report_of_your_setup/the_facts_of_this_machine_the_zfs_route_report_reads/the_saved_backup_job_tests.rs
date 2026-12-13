//! What:
//!  Controls for the account files and mount rows the backup report reads.
//! Why:
//!  A child mount can be visible while the service's precondition fails.
//!  Keep a missing file distinct from a changed job or an unreadable file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(readJob(home, [child]).mountSeen).toBe(false);
//! ```

use super::{
    BackupJobFacts,
    KOPIA,
    MOUNT_PATH,
    PRECONDITION,
    SERVICE,
    SavedLine,
    TheRoutePlaces,
    saved_line,
    the_saved_backup_job,
};
use crate::linux_file_and_disk_calls::which_disk_a_folder_is_on::mounted_disks_and_their_options::parse_mount_table;
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::backup_coverage_checks::check_backup_coverage;
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::check_outcome::CheckOutcome;
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_test_facts_mounts_and_staging_folder::mount_row;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_with_prefix;
use std::fs;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::symlink;
use std::path::Path;

/// Never look up a relative account under the folder Git was called from.
#[test]
fn a_missing_or_relative_home_cannot_name_the_service() {
    let root = fixture_with_prefix("doctor", "backup_home");
    let mut places = TheRoutePlaces::under(root.as_path());
    for home in [None, Some("relative".into())] {
        places.home = home;
        assert_eq!(the_saved_backup_job(&places, &[]), BackupJobFacts::NoHome);
    }
    places.home = Some(
        root
            .join(std::ffi::OsStr::from_bytes(b"account-\xff")),
    );
    assert!(matches!(
        the_saved_backup_job(&places, &[]),
        BackupJobFacts::AccountFiles {
            snapshot: SavedLine::Unrecognized,
            ..
        }
    ));
}

/// A file with an override or a continued line needs systemd's interpretation.
/// The text of a different command must never reach the report.
#[test]
fn only_a_unique_plain_service_command_counts() {
    let root = fixture_with_prefix("doctor", "backup_file");
    let file = root.join("example.service");
    let read = || return saved_line(&file, "ExecStart", "/account/kopia snapshot create --all");
    assert_eq!(read(), SavedLine::Missing);
    let command = "ExecStart=/account/kopia snapshot create --all";
    for contents in [
        format!("# [Service]\n{command}"),
        format!("[Service]\n[Install]\n{command}"),
        format!("[Service]\n; {command}\n"),
        format!("[Service]\n{command}\nExecStart="),
        format!("[Service]\n{command}\n{command}"),
        format!("[Service]\nEnvironment=unrelated\\\n{command}"),
        format!("[Service]\n{command}\0"),
        String::from("[Service]\nExecStart=/other/job"),
    ] {
        fs::write(&file, contents).expect("write alternate job");
        assert_eq!(read(), SavedLine::Unrecognized);
    }
    fs::write(&file, [u8::MAX]).expect("non-text file");
    assert_eq!(read(), SavedLine::Unreadable);
    let target = root.join("original");
    fs::write(
        &file,
        format!("[Unit]\n\n[Service]\n# saved job\n{command}\n"),
    )
    .expect("write service");
    assert_eq!(read(), SavedLine::Present);
    fs::rename(&file, &target).expect("move service");
    symlink(&target, &file).expect("link to service");
    assert_eq!(read(), SavedLine::Unreadable);
}

/// A known saved job is still only evidence about a file.
/// Distinguish the child mount from the required mount and from a missing table.
#[test]
fn the_mount_check_uses_the_exact_row_and_keeps_coverage_unknown() {
    let root = fixture_with_prefix("doctor", "backup_mount");
    let places = TheRoutePlaces::under(root.as_path());
    let home: &Path = places.home.as_deref().expect("fixture home");
    let drop_in = home.join(PRECONDITION);
    fs::create_dir_all(drop_in.parent().expect("drop-in folder")).expect("make folder");
    let program = home.join(KOPIA);
    let service = format!(
        "[Service]\nExecStart={} snapshot create --all\n",
        program.display()
    );
    fs::write(home.join(SERVICE), &service).expect("service");
    let check = format!("[Service]\nExecStartPre=/usr/bin/mountpoint --quiet {MOUNT_PATH}\n");
    fs::write(&drop_in, &check).expect("mount check");
    let line = |path| return mount_row(1, 0, "/", path, "tmpfs", "fixture", "");
    for (table, mount_seen, detail) in [
        (String::new(), None, "No mount rows"),
        (line("/"), Some(false), "no mount row"),
        (
            line(&format!("{MOUNT_PATH}/rclone")),
            Some(false),
            "alone does not satisfy",
        ),
        (line(MOUNT_PATH), Some(true), "sees a mount at"),
    ] {
        let rows = parse_mount_table(table.as_bytes());
        let facts = the_saved_backup_job(&places, &rows);
        assert_eq!(
            facts,
            BackupJobFacts::AccountFiles {
                snapshot: SavedLine::Present,
                mount_check: SavedLine::Present,
                mount_seen,
            }
        );
        let CheckOutcome::Unknown {
            reason,
        } = check_backup_coverage(&facts)
        else {
            panic!("saved files do not prove a restore");
        };
        assert!(reason.contains(detail), "{reason}");
        assert!(reason.contains(MOUNT_PATH), "{reason}");
    }
    assert_eq!(
        fs::read_to_string(home.join(SERVICE)).expect("service"),
        service
    );
    assert_eq!(fs::read_to_string(drop_in).expect("check"), check);
}
