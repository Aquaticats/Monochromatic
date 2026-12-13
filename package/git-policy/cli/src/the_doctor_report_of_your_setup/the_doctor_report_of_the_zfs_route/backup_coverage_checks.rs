//! What:
//!  What the caller can see of Kopia's saved job and its mount check.
//! Why:
//!  A local file cannot prove which version of the job ran,
//!  which paths it saved across a ZFS mount or what a restore returns.
//!  Keep those questions open even when the files and the mount agree.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const outcome = unknown(describe(savedFiles) + howToCheckTheBackup);
//! ```

use super::check_outcome::{
    CheckOutcome,
    unknown,
};

/// The file and the path that the account's saved service checks.
/// The reader compares the path literally and the report names that same path.
pub(crate) const MOUNT_PATH: &str = "/mnt/pcloud";

/// What the bounded read of one saved file establishes about a literal line.
/// A different job might work just as well.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SavedLine {
    /// The expected line appears under the service section.
    Present,
    /// There is no file at this particular path.
    Missing,
    /// The path did not yield bounded plain text.
    Unreadable,
    /// The file did not match the known command form.
    Unrecognized,
}

/// Evidence from the account's default unit folder and this process's mount table.
/// Neither is the service manager's view of the job.
#[derive(Debug, Eq, PartialEq)]
pub enum BackupJobFacts {
    /// No absolute home was available to name the account's folder.
    NoHome,
    /// What the saved service and its mount check say.
    AccountFiles {
        /// The job that takes snapshots of scheduled sources.
        snapshot: SavedLine,
        /// The command the saved drop-in runs before the snapshot.
        mount_check: SavedLine,
        /// Whether this process saw an exact row, or nothing when it got no usable rows.
        mount_seen: Option<bool>,
    },
}

/// The checks that need the operator's account and a separate restore destination.
/// Doctor never opens the repository or contacts the user manager.
const VERIFY: &str = "Inspect the unit files with `systemctl --user cat kopia-snapshot-all.service` and the schedule with `systemctl --user status kopia-snapshot-all.timer`. From the checkout root, use the job's Kopia account and repository to run `kopia --no-auto-maintenance policy show . --json` and `kopia --no-auto-maintenance snapshot list --all`. Check manual scheduling, exclusions, .kopiaignore and files.oneFileSystem. Verify the saved paths and restore the checkout and its configuration in isolation with origins still pinned.";

/// The mount check is meaningful only when the saved job was recognized.
fn checked_mount(
    mount_check: SavedLine,
    mount_seen: Option<bool>,
) -> String {
    return match mount_check {
        SavedLine::Missing => String::from("No saved 60-keep-trying.conf mount check."),
        SavedLine::Unreadable => String::from("Could not read 60-keep-trying.conf as plain text."),
        SavedLine::Unrecognized => {
            String::from("The mount check in 60-keep-trying.conf is unrecognized.")
        }
        SavedLine::Present => match mount_seen {
            Some(true) => format!(
                "This process sees a mount at {MOUNT_PATH}, the path checked in 60-keep-trying.conf."
            ),
            Some(false) => format!(
                "This process sees no mount row for {MOUNT_PATH}, the path checked in 60-keep-trying.conf. A mount at {MOUNT_PATH}/rclone alone does not satisfy that check."
            ),
            None => format!(
                "No mount rows are available to compare with the {MOUNT_PATH} check in 60-keep-trying.conf."
            ),
        },
    };
}

/// Describe the local evidence without treating another configuration as a failure.
fn saved_job(facts: &BackupJobFacts) -> String {
    let BackupJobFacts::AccountFiles {
        snapshot,
        mount_check,
        mount_seen,
    } = facts
    else {
        return String::from("No absolute home directory to check the saved Kopia job.");
    };
    return match snapshot {
        SavedLine::Missing => {
            String::from("No saved kopia-snapshot-all.service in ~/.config/systemd/user.")
        }
        SavedLine::Unreadable => String::from(
            "Could not read ~/.config/systemd/user/kopia-snapshot-all.service as plain text.",
        ),
        SavedLine::Unrecognized => String::from(
            "The saved ~/.config/systemd/user/kopia-snapshot-all.service has an unfamiliar command.",
        ),
        SavedLine::Present => format!(
            "The saved Kopia job names `snapshot create --all`. {}",
            checked_mount(*mount_check, *mount_seen)
        ),
    };
}

/// The operator needs the active service, source policy and a restore to confirm coverage.
pub fn check_backup_coverage(facts: &BackupJobFacts) -> CheckOutcome {
    return unknown(format!("{} {VERIFY}", saved_job(facts)));
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "backup_coverage_checks_tests.rs"]
mod tests;
