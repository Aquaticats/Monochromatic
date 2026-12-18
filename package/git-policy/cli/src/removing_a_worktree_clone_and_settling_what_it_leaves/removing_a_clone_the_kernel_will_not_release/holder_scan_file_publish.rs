//! What:
//!  The write of one holder scan's own text beside the receipt:
//!  the staging name it is written under,
//!  the bytes,
//!  the rename over the dataset's own name,
//!  and the sibling's removal on every way out.
//! Why:
//!  The design fixes the write as a staging name and then a rename (A5),
//!  so a reader meets the whole earlier answer or the whole new one,
//!  and the text is proved back through the route's own parser before a byte is written,
//!  so the file the wrapper reads is one its reader accepts.
//!  The write is apart from the reader it serves,
//!  because a record is published only when the route's own reader reads it back,
//!  and that sentence sits beside the bytes it is about.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! scanFile.publishTheScanFile(scan);   // throws ScanFileRefusal
//! ```

use super::ScanFile;
use super::ScanFileRefusal;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::scanning_for_holders_and_reading_the_answer_back::holder_scan::HolderScan;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::scanning_for_holders_and_reading_the_answer_back::holder_scan_parse::parse_holder_scan;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipts_folder_calls::{
    create_at,
    rename_at,
    sync_directory,
    unlink_at,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipts_folder_refusals::{
    DIRECTORY_MODE,
    RECEIPT_MODE,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::root_owned_directory::make_and_prove;
use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::sync::atomic::{
    AtomicU64,
    Ordering,
};

/// The sibling one publish of a scan is staged under before its rename.
/// Why:
///  The design fixes the write as a staging name and then a rename (A5),
///  so a reader meets the whole earlier answer or the whole new one and never a file the write stopped in.
///  The name carries this process's id and a counter of this process's own attempts,
///  so two publishes in one process never share a staging name,
///  and a writer killed before its rename leaves a name no later attempt reuses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const staging = `${name}.staging.${process.pid}.${nextAttempt()}`;
/// ```
pub(super) fn the_staging_name(name: &str) -> String {
    let attempt: u64 = STAGING_COUNTER.fetch_add(1, Ordering::Relaxed);
    return format!("{name}.staging.{}.{attempt}", std::process::id());
}

/// Distinguishes the staging names of two publishes one process makes,
/// so no publish ever shares another's sibling.
static STAGING_COUNTER: AtomicU64 = AtomicU64::new(0);

/// What:
///  Write one staged scan file and rename it under its final name.
/// Why:
///  The body is one fallible sequence of file calls,
///  and a named function lets its error travel to the caller without a closure.
///
/// # Errors
/// Any staging write,
/// mode,
/// sync,
/// rename or directory sync the folder answers.
fn write_the_staged_file(
    directory: &std::fs::File,
    staging: &str,
    name: &str,
    text: &str,
) -> std::io::Result<()> {
    let mut file: std::fs::File = create_at(directory, staging, RECEIPT_MODE)?;
    file.set_permissions(std::fs::Permissions::from_mode(RECEIPT_MODE))?;
    file.write_all(text.as_bytes())?;
    file.sync_all()?;
    rename_at(directory, staging, name)?;
    return sync_directory(directory);
}

impl ScanFile {
    /// What:
    ///  Publish one scan's own text beside the receipt,
    ///  under the dataset's own name,
    ///  by a staging sibling and a rename.
    /// Why:
    ///  Root publishes the scan before the receipt,
    ///  so a receipt that says a scan happened is never read beside an older scan,
    ///  and the text is proved back through this route's own parser before a byte is written,
    ///  so the file the wrapper reads is one its reader accepts.
    ///  The folder is made and proved root-owned `0755`,
    ///  the file is root-owned `0644`,
    ///  and both are the design's own carrier.
    ///
    /// # Errors
    /// The text is not one this route's reader reads back as the same scan,
    /// or the folder,
    /// the staging write,
    /// its sync or the rename answered an error.
    pub(crate) fn publish_the_scan_file(
        &self,
        scan: &HolderScan,
    ) -> Result<PathBuf, ScanFileRefusal> {
        let name: String = self.entry_name(scan.dataset);
        let path: PathBuf = self.folder.join(name.as_str());
        let text: String = scan.text();
        match parse_holder_scan(text.as_str()) {
            Ok(parsed) if parsed == *scan => {}
            Ok(_other) => return Err(ScanFileRefusal::NotWhatWasWritten),
            Err(refusal) => {
                return Err(ScanFileRefusal::NotAResult {
                    path,
                    refusal,
                });
            }
        }
        let directory: std::fs::File =
            match make_and_prove(self.folder.as_path(), self.owner, DIRECTORY_MODE) {
                Ok(directory) => directory,
                Err(refusal) => {
                    return Err(ScanFileRefusal::Folder {
                        path: self.folder.clone(),
                        reason: format!("{refusal:?}"),
                    });
                }
            };
        let staging: String = the_staging_name(name.as_str());
        let staged: Result<(), std::io::Error> =
            write_the_staged_file(&directory, staging.as_str(), name.as_str(), text.as_str());
        if let Err(error) = staged {
            // A rename may have completed before a failed directory sync, and then there is no sibling to remove.
            let _removed: std::io::Result<()> = unlink_at(&directory, staging.as_str());
            return Err(ScanFileRefusal::Writing {
                path: self.folder.join(name),
                reason: error.to_string(),
            });
        }
        return Ok(path);
    }
}
