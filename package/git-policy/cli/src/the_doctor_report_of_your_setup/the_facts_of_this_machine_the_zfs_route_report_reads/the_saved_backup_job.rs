//! What:
//!  Read the saved Kopia service and its mount check without starting anything.
//! Why:
//!  The account's files and mount table are local evidence.
//!  The service may use other files or may have loaded an older version.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const facts = backupJob(places.home, mountRows);
//! ```

use super::the_route_places::TheRoutePlaces;
use crate::linux_file_and_disk_calls::which_disk_a_folder_is_on::mounted_disks_and_their_options::MountFacts;
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::backup_coverage_checks::{
    BackupJobFacts,
    MOUNT_PATH,
    SavedLine,
};
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text;
use std::io::ErrorKind;
use std::path::Path;

/// The two plain files on the workstation and the program named in the service.
/// The reader deliberately checks just this layout under the supplied home.
const SERVICE: &str = ".config/systemd/user/kopia-snapshot-all.service";
/// The drop-in the operator can inspect with the unit.
const PRECONDITION: &str = ".config/systemd/user/kopia-snapshot-all.service.d/60-keep-trying.conf";
/// The program in the saved service can differ from the one found on PATH.
const KOPIA: &str = ".local/share/monochromatic-dev/toolchain-global/exposure/kopia";

/// What:
///  Recognize one literal command in a service section of a saved file.
/// Why:
///  Let the manager interpret continuations and repeated or cleared commands.
///  Keep credentials out of the report by never echoing file contents.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const found = uniqueServiceLine(text, directive) === expected;
/// ```
fn saved_line(
    path: &Path,
    directive: &str,
    expected: &str,
) -> SavedLine {
    let text: String = match read_plain_text(path) {
        Ok(text) => text,
        Err(error) if error.kind() == ErrorKind::NotFound => return SavedLine::Missing,
        Err(_) => return SavedLine::Unreadable,
    };
    let mut service: bool = false;
    let mut found: bool = false;
    for line in text.lines().map(str::trim) {
        if line.starts_with(['#', ';']) || line.is_empty() {
            continue;
        }
        if line.ends_with('\\') || line.contains('\0') {
            return SavedLine::Unrecognized;
        }
        if line.starts_with('[') {
            service = line == "[Service]";
            continue;
        }
        if service
            && let Some((key, value)) = line.split_once('=')
            && key.trim() == directive
        {
            if found || value.trim() != expected {
                return SavedLine::Unrecognized;
            }
            found = true;
        }
    }
    if found {
        return SavedLine::Present;
    }
    return SavedLine::Unrecognized;
}

/// Read only from an absolute home supplied by the gatherer.
/// A mount of a child or a parent cannot establish an exact row for the precondition.
pub(crate) fn the_saved_backup_job(
    places: &TheRoutePlaces,
    rows: &[MountFacts],
) -> Option<BackupJobFacts> {
    let Some(home) = places.home.as_deref() else {
        return None;
    };
    if !home.is_absolute() {
        return None;
    }
    let program = home.join(KOPIA);
    let snapshot: SavedLine = match program.to_str() {
        Some(path) => saved_line(
            &home.join(SERVICE),
            "ExecStart",
            &format!("{path} snapshot create --all"),
        ),
        None => SavedLine::Unrecognized,
    };
    let mount_check: SavedLine = saved_line(
        &home.join(PRECONDITION),
        "ExecStartPre",
        &format!("/usr/bin/mountpoint --quiet {MOUNT_PATH}"),
    );
    let mount_seen: Option<bool> = if rows.is_empty() {
        None
    } else {
        let mut seen: bool = false;
        for row in rows {
            if row.mount_point == Path::new(MOUNT_PATH) {
                seen = true;
                break;
            }
        }
        Some(seen)
    };
    return Some(BackupJobFacts {
        snapshot,
        mount_check,
        mount_seen,
    });
}

/// Disposable account files and mount rows stay out of the installed program.
#[cfg(test)]
#[path = "the_saved_backup_job_tests.rs"]
mod tests;
