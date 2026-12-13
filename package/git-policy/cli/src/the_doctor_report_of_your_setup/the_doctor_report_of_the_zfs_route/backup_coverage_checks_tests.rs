//! What:
//!  Controls for the backup line of the ZFS route report.
//! Why:
//!  The operator needs to check the active job and recover actual files.
//!  A saved unit or a mounted disk alone proves neither coverage nor recovery.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(checkBackupCoverage().kind).toEqual('unknown');
//! ```

use super::{
    BackupJobFacts,
    SavedLine,
    check_backup_coverage,
};
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::check_outcome::{
    Check,
    CheckOutcome,
    CheckReport,
};

/// The backup coverage answers unknown.
#[test]
fn the_backup_coverage_is_unknown() {
    let outcome: CheckOutcome = check_backup_coverage(&BackupJobFacts::NoHome);
    assert!(
        matches!(outcome, CheckOutcome::Unknown { .. }),
        "{outcome:?}"
    );
}

/// Give the operator the missing checks in terms of the installed job.
#[test]
fn the_reason_names_the_job_and_the_remaining_evidence() {
    let outcome: CheckOutcome = check_backup_coverage(&BackupJobFacts::NoHome);
    let report: CheckReport = CheckReport::new(Check::BackupCoverage, outcome);
    let line: String = report.line();
    for word in [
        "systemctl --user cat kopia-snapshot-all.service",
        "systemctl --user status kopia-snapshot-all.timer",
        "policy show",
        "snapshot list --all",
        "oneFileSystem",
        "checkout and its configuration",
        "origins still pinned",
    ] {
        assert!(line.contains(word), "{word} is in {line}");
    }
}

/// The line reports under the coverage's own check name,
/// so a person finds it where the step says it stands.
#[test]
fn the_line_reports_under_the_backup_coverage_name() {
    let report: CheckReport = CheckReport::new(
        Check::BackupCoverage,
        check_backup_coverage(&BackupJobFacts::NoHome),
    );
    assert!(
        report.line().starts_with("zfs: backup-coverage: unknown: "),
        "{}",
        report.line()
    );
}

/// Every file outcome must keep proving coverage separate from recognizing the job.
#[test]
fn each_unknown_names_the_file_and_the_failed_check() {
    for (line, detail) in [
        (SavedLine::Missing, "No saved"),
        (SavedLine::Unreadable, "Could not read"),
        (SavedLine::Unrecognized, "unfamiliar command"),
    ] {
        let facts = BackupJobFacts::AccountFiles {
            snapshot: line,
            mount_check: SavedLine::Present,
            mount_seen: Some(true),
        };
        let CheckOutcome::Unknown {
            reason,
        } = check_backup_coverage(&facts)
        else {
            panic!("no evidence of a restore");
        };
        assert!(reason.contains(detail), "{reason}");
        assert!(!reason.contains("sees a mount at"), "{reason}");
    }
    for (line, detail) in [
        (SavedLine::Missing, "No saved"),
        (SavedLine::Unreadable, "Could not read"),
        (SavedLine::Unrecognized, "unrecognized"),
    ] {
        let facts = BackupJobFacts::AccountFiles {
            snapshot: SavedLine::Present,
            mount_check: line,
            mount_seen: Some(false),
        };
        let CheckOutcome::Unknown {
            reason,
        } = check_backup_coverage(&facts)
        else {
            panic!("no evidence of a restore");
        };
        assert!(reason.contains(detail), "{reason}");
        assert!(reason.contains("60-keep-trying.conf"), "{reason}");
        assert!(!reason.contains("no mount row"), "{reason}");
    }
}
