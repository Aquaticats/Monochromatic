//! What:
//!  The read-only account of this boot's sweep work that Git doctor gathers.
//! Why:
//!  The newest claim file can outlive its owner.
//!  The claim tells who holds it.
//!  The mark requests another pass.
//!  The window records what a completed pass cost,
//!  and none of those reads may prepare the directory or consume a pending pass.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const details = sweepProgress(folder, limit);
//! ```

use super::pass_budget::{PassLimit, boot_time};
use super::pass_budget_file::{NAME, read_window};
use super::pass_budget_record::Window;
use super::sweeps_folder::{PASS_MARK_NAME, RUN_CLAIM_PREFIX, SWEEPS_FOLDER_MODE, SweepsFolder};
use crate::converting_the_main_checkout::single_owner_claim_files::{generations, read_record};
use crate::converting_the_main_checkout::single_owner_claim_record::CLAIM_FILE_MODE;
use crate::converting_the_main_checkout::single_owner_claim_liveness::{OwnerEvidence, owner_evidence};
use crate::converting_the_main_checkout::subvolume_error::MigrateError;
use crate::waits_logs_names_and_checksums_used_everywhere::who_owns_a_transaction_folder::process_numbers_in_other_containers::ForeignRefusal;
use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::utc_time_stamps_like_javascript::format_iso_milliseconds;
use std::ffi::OsStr;
use std::fs::Metadata;
use std::io::ErrorKind;
use std::os::unix::fs::MetadataExt;
use std::path::Path;
use std::time::{Duration, UNIX_EPOCH};

/// What:
///  Detail lines under readiness,
///  captured as part of the same gather.
/// Why:
///  An expired account and a held claim are observations,
///  never an exit decision.
///  A missing directory is a normal boot with no records.
///  Refuse to consult records in a substituted directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lines = sweepProgress(sweepsFolder, activeLimit);
/// ```
pub(crate) fn sweep_progress(
    folder: &SweepsFolder,
    limit: Option<PassLimit>,
) -> Vec<String> {
    let directory = folder.directory();
    let mut lines = vec![format!("    Sweep records under {}", directory.display())];
    match std::fs::symlink_metadata(directory) {
        Err(error) if error.kind() == ErrorKind::NotFound => {
            lines.push(String::from(NO_CLAIM));
            lines.push(no_mark());
            lines.push(no_window());
        }
        Ok(info) if info.is_dir() && info.uid() == folder.owner && info.mode() & 0o7777 == SWEEPS_FOLDER_MODE => {
            lines.push(claim_line(folder));
            lines.push(mark_line(folder));
            lines.push(window_line(folder, limit, boot_time()));
        }
        Ok(info) => lines.push(format!(
            "    Sweep records unknown. Expected a directory owned by user {} with mode {SWEEPS_FOLDER_MODE:04o}. Found {:?}, user {} and mode {:04o}.",
            folder.owner, info.file_type(), info.uid(), info.mode() & 0o7777,
        )),
        Err(error) => lines.push(format!("    Sweep records unknown. Could not inspect {} ({error}).", directory.display())),
    }
    lines.push(match limit {
        None => String::from("    The pass time limit is inactive in this build."),
        Some(rule) => format!(
            "    This build allows {} ms of completed sweep time per {} s window. An unanswered request can still run. A running pass finishes.",
            rule.allowance.as_millis(), rule.period.as_secs(),
        ),
    });
    return lines;
}

/// No retained generation means this boot has no recorded owner.
const NO_CLAIM: &str = "    No run claim is recorded.";

/// What:
///  Turns an error value into the text a report carries.
/// Why:
///  This file reports every failure as one string.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// (error) => String(error)
/// ```
fn error_text<Error: std::fmt::Display>(error: Error) -> String {
    return error.to_string();
}

/// The generation is visible even when only the owner of the directory can read the record.
fn claim_line(folder: &SweepsFolder) -> String {
    let prefix = OsStr::new(RUN_CLAIM_PREFIX);
    let newest = match generations(folder.directory(), prefix) {
        Ok(numbers) => numbers.last().copied(),
        Err(error) => return format!("    The newest run claim is unknown ({error})."),
    };
    let Some(generation) = newest else {
        return String::from(NO_CLAIM);
    };
    let file = folder.run_claim_file(generation);
    let status = match claim_status(&file, folder.owner) {
        Ok(status) => status,
        Err(reason) => format!(
            "The owner is unknown ({reason}). Leave the claim in place. Have an administrator check the record and the ZFS mount handler before retrying."
        ),
    };
    return format!(
        "    Newest run claim {}.{generation}. {status}",
        RUN_CLAIM_PREFIX
    );
}

/// Check the very generation we name.
/// A second listing could instead answer for its successor.
fn claim_status(
    file: &Path,
    owner: u32,
) -> Result<String, String> {
    let info = std::fs::symlink_metadata(file).map_err(error_text)?;
    if !info.is_file() || info.uid() != owner || info.mode() & 0o7777 != CLAIM_FILE_MODE {
        return Err(format!(
            "{} must be a regular file owned by user {owner} with mode {CLAIM_FILE_MODE:04o}",
            file.display()
        ));
    }
    if rustix::process::geteuid().as_raw() != owner {
        return Ok(format!(
            "Only root can check the owner of this {CLAIM_FILE_MODE:04o} record. The generation remains after release."
        ));
    }
    let record = match read_record(file) {
        Err(MigrateError::Journal(_)) => {
            return Err(format!(
                "{} has an unrecognized claim format",
                file.display()
            ));
        }
        Err(other) => return Err(other.to_string()),
        Ok(None) => return Err(String::from("the record disappeared during the read")),
        Ok(Some(record)) => record,
    };
    return match owner_evidence(&record, file) {
        OwnerEvidence::Observed(pid) => Ok(format!("Process {pid} holds this claim.")),
        OwnerEvidence::Free => Ok(String::from("No live owner holds this claim.")),
        OwnerEvidence::ByAge(pid) => Ok(format!(
            "The sweep honors the claim by age. Process {pid} is recorded in another PID namespace. This check cannot tell if it is running."
        )),
        OwnerEvidence::LocalUnknown(pid, error) => Err(format!(
            "could not verify process {pid} for {} ({error})",
            file.display()
        )),
        OwnerEvidence::ForeignUnknown(pid, refused) => {
            let reason = match refused.because {
                ForeignRefusal::TimeAhead => String::from("the file time is ahead of this clock"),
                ForeignRefusal::PastThePatience(age) => {
                    format!("the age of {} seconds exceeds the hold", age.as_secs())
                }
                ForeignRefusal::TimeUnreadable(error) => {
                    format!("the file time is unreadable ({error})")
                }
            };
            return Err(format!(
                "{} names process {pid} in another PID namespace and {reason}",
                file.display()
            ));
        }
    };
}

/// Absence has the same meaning with or without a directory.
fn no_mark() -> String {
    return format!("    {PASS_MARK_NAME} is absent.");
}

/// Observe the directory entry,
/// exactly as the taker does.
/// Never follow a link for its time.
fn mark_line(folder: &SweepsFolder) -> String {
    return match std::fs::symlink_metadata(folder.pass_mark_path()) {
        Err(error) if error.kind() == ErrorKind::NotFound => no_mark(),
        Err(error) => format!("    Could not check {PASS_MARK_NAME} ({error})."),
        Ok(info) => match mark_time(&info) {
            Ok(stamp) => format!("    {PASS_MARK_NAME} is present. Last modified {stamp}."),
            Err(reason) => format!(
                "    {PASS_MARK_NAME} is present. Its modification time is unknown ({reason})."
            ),
        },
    };
}

/// The modification timestamp belongs to the mark,
/// independently of the budget clock.
fn mark_time(info: &Metadata) -> Result<String, String> {
    let time = info.modified().map_err(error_text)?;
    let age = time.duration_since(UNIX_EPOCH).map_err(error_text)?;
    let millis = i64::try_from(age.as_millis()).map_err(error_text)?;
    return Ok(format_iso_milliseconds(millis));
}

/// Absence means no window in this boot.
/// It does not prove any policy is disabled.
fn no_window() -> String {
    return format!("    No {NAME} window is recorded.");
}

/// Use the handler's actual input validator and monotonic expiry rule.
fn window_line(
    folder: &SweepsFolder,
    limit: Option<PassLimit>,
    clock: Result<Duration, String>,
) -> String {
    let now = match clock {
        Ok(value) => value,
        Err(reason) => return format!("    The {NAME} window is unknown ({reason})."),
    };
    let window = match read_window(folder, now) {
        Ok(Some(account)) => account,
        Ok(None) => return no_window(),
        Err(reason) => return format!("    The {NAME} window is unknown ({reason})."),
    };
    let state = window_state(&window, limit, now);
    return format!(
        "    The {NAME} window opened {} and recorded {} ms of sweep time. {state}",
        window.stamp,
        window.spent.as_millis()
    );
}

/// Eligibility belongs to the current build,
/// which may differ from the writer.
fn window_state(
    window: &Window,
    limit: Option<PassLimit>,
    now: Duration,
) -> String {
    let Some(rule) = limit else {
        return String::from("This build does not enforce the saved charge.");
    };
    if !window.open_at(now, rule.period) {
        return String::from("This window has expired.");
    }
    if window.spent >= rule.allowance {
        return String::from("The allowance is spent. General events are held for this window.");
    }
    return format!(
        "{} ms remain in this window.",
        rule.allowance.saturating_sub(window.spent).as_millis()
    );
}

#[cfg(test)]
#[path = "sweep_progress_report_tests.rs"]
mod tests;
