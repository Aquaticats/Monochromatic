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

use super::check_backup_coverage;
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::check_outcome::{
    Check,
    CheckOutcome,
    CheckReport,
};

/// The backup coverage answers unknown.
#[test]
fn the_backup_coverage_is_unknown() {
    let outcome: CheckOutcome = check_backup_coverage();
    assert!(
        matches!(outcome, CheckOutcome::Unknown { .. }),
        "{outcome:?}"
    );
}

/// Give the operator the missing checks in terms of the installed job.
#[test]
fn the_reason_names_the_job_and_the_remaining_evidence() {
    let outcome: CheckOutcome = check_backup_coverage();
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
    let report: CheckReport = CheckReport::new(Check::BackupCoverage, check_backup_coverage());
    assert!(
        report.line().starts_with("zfs: backup-coverage: unknown: "),
        "{}",
        report.line()
    );
}
