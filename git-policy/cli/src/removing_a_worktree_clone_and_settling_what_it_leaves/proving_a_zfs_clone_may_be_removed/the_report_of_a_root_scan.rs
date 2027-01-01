//! What:
//!  The report of one root scan:
//!  the holders it names,
//!  one number for the copies it only counts,
//!  and what it may say when it names nobody.
//! Why:
//!  A report that names nobody must say so without claiming more than was read (issue 7256).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const report = theReportOfTheRootScan(scan, lines, told);
//! ```
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_holders_a_refusal_names::TheHoldersARefusalNames;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::scanning_for_holders_and_reading_the_answer_back::holder_scan::HolderScan;

/// What:
///  The report of one root scan:
///  the holders it names,
///  and one number for the copies it only counts.
/// Why:
///  A report that names nobody must say so,
///  and say that what made the clone busy was not found,
///  rather than leave the count to read as the cause.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const report = theReportOfTheRootScan(scan, lines, told);
/// ```
pub(super) fn the_report_of_the_root_scan(
    scan: &HolderScan,
    lines: &[String],
    told: &TheHoldersARefusalNames,
) -> String {
    let followers_not_named: usize = told.followers_not_named;
    let mut followers: String = if followers_not_named == 0 {
        String::new()
    } else {
        format!(
            "\n{followers_not_named} further mount namespace(s) hold a copy of the clone's mount that follows the host's unmount, and nothing read there shows a process using the clone, so they are not listed."
        )
    };
    if told.followers_unread > 0 {
        followers.push_str(&format!(
            " This command could not read the open files of a process in {} of them.",
            told.followers_unread
        ));
    }
    // Somebody was not read, by this command or by the scan, so no sentence may say that nobody holds the clone.
    if lines.is_empty() && (told.followers_unread > 0 || scan.incomplete_reads() > 0) {
        return format!(
            "At {} the root scan of `{}` gave this command no holder to name. {} namespace read(s) were incomplete.{followers}\nNot everything could be read, so this report cannot say which process kept the clone busy.",
            scan.time,
            scan.source,
            scan.incomplete_reads(),
        );
    }
    if lines.is_empty() {
        return format!(
            "At {} the root scan of `{}` named no holder whose copy of the mount stays or whose process uses the clone. {} namespace read(s) were incomplete.{followers}\nWhat kept the clone busy ended before the scan, or the scan could not see it.",
            scan.time,
            scan.source,
            scan.incomplete_reads(),
        );
    }
    return format!(
        "At {} the root scan of `{}` reported the following holders of the clone. {} namespace read(s) were incomplete.\n{}{followers}\nEach holder names the process, with its program and the time it started. A process number can be reused after the process ends, so check what still holds the clone before stopping a job.",
        scan.time,
        scan.source,
        scan.incomplete_reads(),
        lines.join("\n")
    );
}
