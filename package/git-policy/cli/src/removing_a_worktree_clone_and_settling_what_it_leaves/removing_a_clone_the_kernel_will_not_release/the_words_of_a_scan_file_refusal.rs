//! What:
//!  The words a report uses for a root holder scan file that did not answer:
//!  an absent file,
//!  an unreadable one,
//!  an older one whose nonce answers another request,
//!  and every other refusal the scan file's reader makes.
//! Why:
//!  A removal's report and `doctor` both read the file root publishes at every removal,
//!  and a file that is absent,
//!  unreadable or older must be said as exactly that,
//!  never as "no holder".
//!  The words stand here once so the two reports cannot drift apart.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const words = theWordsOfAScanFileRefusal(refusal); // 'the root holder scan file ... is absent'
//! ```

use super::holder_scan_file::ScanFileRefusal;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::scanning_for_holders_and_reading_the_answer_back::holder_scan_acceptance::StaleResult;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::scanning_for_holders_and_reading_the_answer_back::holder_scan_text::escape_path;
use std::path::Path;

/// What:
///  The path one scan file refusal names,
///  and nothing for the two writing refusals that name no file's reading.
/// Why:
///  Each reading refusal names the file a person looks at,
///  and the writing refusals name no read at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theRefusedPath(refusal: ScanFileRefusal): Path | undefined
/// ```
fn the_refused_path(refusal: &ScanFileRefusal) -> Option<&Path> {
    return match refusal {
        ScanFileRefusal::Folder {
            path,
            ..
        }
        | ScanFileRefusal::Absent {
            path,
        }
        | ScanFileRefusal::NotRegular {
            path,
        }
        | ScanFileRefusal::Owner {
            path,
            ..
        }
        | ScanFileRefusal::Mode {
            path,
            ..
        }
        | ScanFileRefusal::TooLong {
            path,
        }
        | ScanFileRefusal::Unreadable {
            path,
            ..
        }
        | ScanFileRefusal::NotAResult {
            path,
            ..
        }
        | ScanFileRefusal::Stale {
            path,
            ..
        } => Some(path.as_path()),
        ScanFileRefusal::NotWhatWasWritten
        | ScanFileRefusal::Writing {
            ..
        } => None,
    };
}

/// What:
///  The reason one unreadable refusal gives,
///  as the sentence beside the path.
/// Why:
///  A person learns which rule refused the file,
///  owner,
///  mode,
///  length or its text,
///  and the reader's own words say which.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theUnreadableReason(refusal: ScanFileRefusal): string
/// ```
fn the_unreadable_reason(refusal: &ScanFileRefusal) -> String {
    return match refusal {
        ScanFileRefusal::Folder {
            reason,
            ..
        } => String::from(reason.as_str()),
        ScanFileRefusal::NotRegular {
            ..
        } => String::from("it is not a regular file"),
        ScanFileRefusal::Owner {
            found,
            wanted,
            ..
        } => format!("it is owned by account {found} and the route requires {wanted}"),
        ScanFileRefusal::Mode {
            found,
            wanted,
            ..
        } => format!("its mode is {found:o} and the route requires {wanted:o}"),
        ScanFileRefusal::TooLong {
            ..
        } => String::from("it is longer than a holder scan result may be"),
        ScanFileRefusal::Unreadable {
            reason,
            ..
        } => String::from(reason.as_str()),
        ScanFileRefusal::NotAResult {
            refusal: scan_refusal,
            ..
        } => format!("its text is not a holder scan result ({scan_refusal:?})"),
        ScanFileRefusal::NotWhatWasWritten
        | ScanFileRefusal::Writing {
            ..
        } => format!("the file could not be written ({refusal:?})"),
        ScanFileRefusal::Absent {
            ..
        }
        | ScanFileRefusal::Stale {
            ..
        } => String::from("it answered nothing"),
    };
}

/// What:
///  The words one scan file refusal is said in,
///  naming absence,
///  unreadability or an older answer explicitly.
/// Why:
///  The report of a removal and `doctor` must say the file is absent,
///  unreadable or older,
///  so a person never reads a missing file as a clear scan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const words = theWordsOfAScanFileRefusal(refusal);
/// ```
pub(crate) fn the_words_of_a_scan_file_refusal(refusal: &ScanFileRefusal) -> String {
    return match refusal {
        ScanFileRefusal::Absent {
            path,
        } => format!(
            "the root holder scan file at `{}` is absent",
            escape_path(path.as_path())
        ),
        ScanFileRefusal::Stale {
            path,
            stale,
        } => match stale {
            StaleResult::AnotherNonce {
                ..
            } => format!(
                "the root holder scan file at `{}` is older than the request at hand: {}",
                escape_path(path.as_path()),
                stale.message()
            ),
            StaleResult::ForeignDataset {
                ..
            } => format!(
                "the root holder scan file at `{}` is unreadable for this clone: {}",
                escape_path(path.as_path()),
                stale.message()
            ),
        },
        ScanFileRefusal::Folder {
            path,
            reason,
        } if reason.contains("No such file or directory") => format!(
            "the root holder scan folder at `{}` is absent",
            escape_path(path.as_path())
        ),
        ScanFileRefusal::NotWhatWasWritten
        | ScanFileRefusal::Writing {
            ..
        } => the_unreadable_reason(refusal),
        other => {
            let Some(path) = the_refused_path(other) else {
                return the_unreadable_reason(other);
            };
            return format!(
                "the root holder scan file at `{}` is unreadable: {}",
                escape_path(path),
                the_unreadable_reason(other)
            );
        }
    };
}
