//! What:
//!  The receipt a forced removal files for its own answer,
//!  and the filing itself beside the scan file and the progress file.
//! Why:
//!  The wrapper waits on a receipt,
//!  and the forced arm's answer travels in the receipt's own fixed grammar:
//!  the outcome word and,
//!  for a refusal or a failed step,
//!  one bounded failed-step word
//!  (`doc/planning/cli-git-zfs-forced-removal-holders-ended-and-caller-spared-design.md`,
//!  "The refusal,
//!  and what it leaves",
//!  and F24).
//!  This design adds no key,
//!  so the words are the whole answer of the receipt,
//!  and the holders the act ended,
//!  and the units it stopped,
//!  are the lines of its report,
//!  or the lines file the child files beside this receipt,
//!  and one journal entry each as well
//!  (`the_journal_entry_of_one_ending.rs`).
//!  The filing is the record home's own:
//!  a file of mode `0600` in the account's own `0700` folder,
//!  under `forced-acts/`,
//!  staged beside the dataset's name and published over it by one rename,
//!  so a file under the clone's name is one whole answer and a filing that
//!  stops before its bytes land leaves the answer that stood there.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const receipt = receiptOf(answer, bootId(), nowIso());   // the whole file's text
//! folder.publish(receipt);
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_or_folder_the_account_alone_may_read_and_write::create_private_directory_all;
use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::utc_time_stamps_like_javascript::now_iso;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::private_storage_replacing_a_record::replace_private_file;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::the_holders_a_forced_removal_hands_over::TheForcedActsTrace;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::forced_removal_words::{
    FAILED_STEP_MAXIMUM_BYTES,
    RefusalWord,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_intent::MountOperation;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipt::{
    CloneMountReceipt,
    ReceiptOutcome,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staging_calls_the_handles::BOOT_ID_PATH;

/// What:
///  What one forced act answers,
///  in the receipt's own two words.
/// Why:
///  The outcome says whether the effect was observed and the failed step names
///  which refusal stopped it,
///  and the wrapper reads exactly those two to decide what it prints.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheActsAnswer = { dataset; nonce; outcome: 'done' | 'refused' | 'failed'; failedStep?: RefusalWord; errno?: number };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TheActsAnswer {
    /// The clone's dataset GUID,
    /// which names the receipt's file.
    pub dataset: DatasetGuid,
    /// The request's nonce.
    pub nonce: RequestNonce,
    /// What the act came to.
    pub outcome: ReceiptOutcome,
    /// The word a refusal or a failed step carries,
    /// which a finished act carries none of.
    pub failed_step: Option<RefusalWord>,
    /// The errno the stopping call answered,
    /// where it answered one.
    pub errno: Option<i32>,
}

/// What:
///  Why no receipt was filed.
/// Why:
///  A word longer than the receipt's own bound,
///  a boot the machine would not name and the folder's own refusal are three different things,
///  and a wrapper waiting on a receipt must be told which one stopped the answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FilingRefusal = { said: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum FilingRefusal {
    /// The word the answer names is longer than the receipt's field allows.
    WordTooLong {
        /// The word.
        word: &'static str,
    },
    /// The machine's boot identifier could not be read.
    Boot {
        /// The path that was read.
        path: &'static str,
        /// What the read answered.
        said: String,
    },
    /// The file the answer is filed in could not be written.
    Folder(String),
}

impl std::fmt::Display for FilingRefusal {
    /// One sentence naming what refused.
    fn fmt(
        &self,
        formatter: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        return match self {
            FilingRefusal::WordTooLong {
                word,
            } => {
                write!(
                    formatter,
                    "the failed step `{word}` is longer than the receipt's {FAILED_STEP_MAXIMUM_BYTES} bytes"
                )
            }
            FilingRefusal::Boot {
                path,
                said,
            } => write!(
                formatter,
                "the boot identifier at {path} could not be read: {said}"
            ),
            FilingRefusal::Folder(refusal) => write!(
                formatter,
                "the receipts folder refused the answer: {refusal:?}"
            ),
        };
    }
}

fn an_errno_text(number: i32) -> String {
    return number.to_string();
}

/// What:
///  The receipt one answer becomes.
/// Why:
///  The text is what the waiter parses,
///  so the answer's own fields are the only thing built here and the boot and the time are passed in,
///  which is what lets a control read the exact file the child files.
///
/// # Errors
/// The answer's failed step is longer than the receipt's field.
pub fn receipt_of(
    answer: &TheActsAnswer,
    boot: &str,
    time: &str,
) -> Result<CloneMountReceipt, FilingRefusal> {
    let failed_step: Option<String> = match answer.failed_step {
        Some(word) => {
            let text: &'static str = word.word();
            if text.len() > FAILED_STEP_MAXIMUM_BYTES {
                return Err(FilingRefusal::WordTooLong {
                    word: text,
                });
            }
            Some(String::from(text))
        }
        None => None,
    };
    let errno: Option<String> = answer.errno.map(an_errno_text);
    return Ok(CloneMountReceipt {
        dataset: answer.dataset,
        // The forced act runs under the standing unmount intent, which is the request whose nonce it answers.
        operation: MountOperation::Unmount,
        nonce: answer.nonce.clone(),
        outcome: answer.outcome,
        mount: None,
        failed_step,
        errno,
        said: None,
        boot: String::from(boot),
        time: String::from(time),
    });
}

/// What:
///  File one answer in the file the removal handed the child,
///  which is the wrapper's own record folder and not the handler's `/run` one.
/// Why:
///  The handler's folder is root's and mode `0755`,
///  so a child of the account that typed the command could not file there,
///  and its answer was dropped;
///  the account's own record home is where every record of a removal already stands,
///  and the next command reads the answer from the file this answer names.
///  The answer is built by the receipt's own grammar before a byte is written,
///  and it is published whole:
///  the text is staged beside the name and renamed over it,
///  so a reader meets the answer that stood there or this one and never a file the write stopped in.
///
/// # Errors
/// The boot identifier could not be read,
/// the word is too long for the receipts field,
/// or the file could not be written.
pub(crate) fn file_the_receipt(
    trace: TheForcedActsTrace<'_>,
    answer: &TheActsAnswer,
) -> Result<(), FilingRefusal> {
    let boot: String = match crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text(std::path::Path::new(BOOT_ID_PATH)) {
        Ok(text) => text.trim().to_string(),
        Err(error) => {
            return Err(FilingRefusal::Boot {
                path: BOOT_ID_PATH,
                said: error.to_string(),
            });
        }
    };
    let receipt: CloneMountReceipt = receipt_of(answer, boot.as_str(), now_iso().as_str())?;
    // What: the answer's text published over the file the removal named, which the next command reads.
    // Why:  the account owns that folder, so no other account reads it, and a kill or a full disk between the
    //  bytes and the rename leaves the answer that stood there rather than an empty file the next command
    //  reports as an answer it cannot read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeTheWholeFile(trace.receipt, receipt.text());   // throws
    // ```
    return match write_the_whole_file(trace.receipt, receipt.text().as_str()) {
        Ok(()) => Ok(()),
        Err(said) => Err(FilingRefusal::Folder(said)),
    };
}

/// What:
///  Write the lines one forced act's own steps made,
///  one to a line,
///  published whole over the file the removal named.
/// Why:
///  The answer names one bounded word,
///  and the lines say which holders were ended and which step stopped the rest,
///  so the two files are what a person reads once the terminal is gone,
///  and lines a write stopped in would report fewer holders than the act ended.
///
/// # Errors
/// The file could not be written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeTheLines(trace.lines, lines);
/// ```
pub(crate) fn write_the_lines(
    path: &std::path::Path,
    lines: &[String],
) -> Result<(), String> {
    // What: the lines as one text, one line each, and nothing where the act made none.
    // Why:  a reader lists them back one by one, and a line's own end is the only separator the
    //  act's sentences use.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = lines.length === 0 ? '' : lines.join('\n') + '\n';
    // ```
    let text: String = match lines.is_empty() {
        true => String::new(),
        false => format!("{}\n", lines.join("\n")),
    };
    return write_the_whole_file(path, text.as_str());
}

/// What:
///  Publish one text at one file whole,
///  mode `0600`,
///  in a folder of the account's own,
///  and make it durable.
/// Why:
///  The wrapper's record folder is the account's own and `0700`,
///  so no other account reads it,
///  and a file written here belongs to the account that wrote it.
///  A write into the file itself empties it before the new bytes land,
///  and the next command prints its line from this file and from nothing else,
///  so the bytes are staged beside the name and published by one rename:
///  a kill or a full disk leaves the text that stood there or the whole new one.
///
/// # Errors
/// The folder cannot be made,
/// or the file cannot be written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeTheWholeFile(path, text);   // stages beside the name, syncs, renames over it
/// ```
fn write_the_whole_file(
    path: &std::path::Path,
    text: &str,
) -> Result<(), String> {
    // What: the folder the record stands in, made when the act is the first to write there,
    //       with the mode every folder of the wrapper's record home carries.
    // Why:  the trace's own folder under the record home is made by the act that files into it,
    //  so a removal that never detaches leaves no folder behind;
    //  a folder made with the account's ordinary mode would let another account read the names of the
    //  clones a forced act answered for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mkdirSync(dirname(path), { recursive: true, mode: 0o700 });
    // ```
    if let Some(folder) = path.parent()
        && !folder.as_os_str().is_empty()
    {
        match create_private_directory_all(folder) {
            Ok(()) => {}
            Err(error) => {
                return Err(format!(
                    "the folder at {} could not be made ({error})",
                    folder.display()
                ));
            }
        }
    }
    return match replace_private_file(path, text.as_bytes()) {
        Ok(()) => Ok(()),
        Err(error) => Err(format!(
            "the file at {} could not be written ({error})",
            path.display()
        )),
    };
}

/// What:
///  The outcome word and the failed step a refusal is filed with.
/// Why:
///  Every refusal the design names is a `refused` answer with its word,
///  and one place makes that pair so no caller files a refusal as `failed`.
pub fn refusal_answer(
    dataset: DatasetGuid,
    nonce: RequestNonce,
    word: RefusalWord,
    errno: Option<i32>,
) -> TheActsAnswer {
    return TheActsAnswer {
        dataset,
        nonce,
        outcome: ReceiptOutcome::Refused,
        failed_step: Some(word),
        errno,
    };
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "forced_receipt_tests.rs"]
mod tests;
