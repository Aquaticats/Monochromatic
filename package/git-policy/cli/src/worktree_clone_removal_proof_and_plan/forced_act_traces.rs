//! What:
//!  Where a forced removal's detached child files its answer and the lines its own steps made,
//!  and the reads the next command answers with.
//! Why:
//!  The receipts folder the mount handler writes is `/run/git-worktree-clone-mount-results`,
//!  which is root's and mode `0755`,
//!  so an account without privilege can neither make it nor write in it:
//!  every filing of the child failed there and its result was dropped
//!  (the alpha.58 read's finding 5).
//!  The child is the command's own copy and runs as the account that typed the command,
//!  so its trace lives where that account already writes its records:
//!  the wrapper's record home under the repository's common Git directory,
//!  which is mode `0700` and holds the add's binding and the removal's plan already,
//!  in a folder of its own under that home,
//!  so the record readers that list the home by name read the same names they always read.
//!  Two files stand there per clone,
//!  both named by the clone's GUID:
//!  the answer,
//!  in the receipt's own grammar so one reader serves both folders,
//!  and the lines the act's own steps made,
//!  which the receipt's fixed fields have no room for.
//!  This file holds where they are and how they are read;
//!  the child writes them through `removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::forced_receipt`,
//!  and the sentence a person reads is `the_failed_acts_receipt_sentence.rs`'s.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const traces = ForcedActTraces.home(commonDir);
//! const receipt = traces.readReceipt(guid);      // CloneMountReceipt | undefined
//! const lines = traces.readLines(guid);          // string[] | undefined
//! ```

use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::home_folder;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipt::CloneMountReceipt;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipt_parse::parse_receipt;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The folder under the wrapper's record home that a forced act's trace is filed in.
/// Why:
///  The home itself is read by name by the add's record reader,
///  the prune's pointer pass and the managed lock's finder,
///  and a file of another form there is a name those readers must learn to skip;
///  a folder of its own keeps every one of them reading the same names it always read.
pub(crate) const FORCED_ACTS_FOLDER: &str = "forced-acts";

/// The suffix of the file a forced act's answer is filed under,
/// after the clone's GUID.
pub(crate) const RECEIPT_SUFFIX: &str = ".forced-act-receipt";

/// The suffix of the file the lines of a forced act's own steps are filed under.
pub(crate) const LINES_SUFFIX: &str = ".forced-act-lines";

/// The most bytes of an answer this folder reads back,
/// which is the bound the receipt's own reader holds.
const RECEIPT_LIMIT: u64 = 64 * 1024;

/// What:
///  The most bytes of a forced act's own lines this folder reads back.
/// Why:
///  A bound keeps a file a person or a broken writer left from being read into memory,
///  and the file the act itself files is three things:
///  two lines for every holder it ended,
///  the sentence a person reads and the `blocker-ended` line,
///  which `the_acts_shapes_and_endings.rs:340` and `:368` push one after the other;
///  one more for the step that stopped the rest (`the_childs_act.rs:452`);
///  and the report of what a removal that finished destroyed,
///  which `the_childs_act.rs:493` appends to the same file,
///  one line per thing the plan records,
///  and which nothing measured.
///  Measured on this workstation on 2026-12-01:
///  one ending's two lines are 341 and 256 bytes at a slot path of 163 bytes,
///  so 597 bytes an ending,
///  and the 1,024 endings `MOST_BLOCKERS_ONE_ACT_HOLDS` allows file 611,328 bytes,
///  which is 2.33 times this bound before the report is counted;
///  the bound holds 439 endings,
///  and not the "few thousand holders" an earlier reason claimed.
///  A file past it is not read at all,
///  and the command that would count its lines says the act filed none
///  (`the_failed_acts_receipt_line.rs:129-130`),
///  so an act of 440 endings or more leaves a record a person cannot read,
///  and a finished removal's report puts a smaller act in the same state.
///  No record decides the value,
///  and raising it reads more of a file and refuses less than this command does today,
///  which is the owner's choice and not a round's.
pub(crate) const LINES_LIMIT: u64 = 256 * 1024;

/// What:
///  The folder one clone's forced act files its trace in,
///  which is the wrapper's own record home.
/// Why:
///  The home is the account's and already holds the binding and the plan,
///  so a reader that found the plan finds the trace beside it,
///  and no folder outside the repository is made by a command of the account.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const folder = homeFolder(commonDir);
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct ForcedActTraces {
    /// The wrapper's record home for this repository.
    folder: PathBuf,
}

impl ForcedActTraces {
    /// The folder under one repository's common Git directory.
    pub(crate) fn home(common_dir: &Path) -> ForcedActTraces {
        return ForcedActTraces {
            folder: home_folder(common_dir).join(FORCED_ACTS_FOLDER),
        };
    }

    /// What:
    ///  The folder itself,
    ///  which one rule names for the record a handed-on removal leaves beside the two files of this folder.
    /// Why:
    ///  The record of a handed-on removal is keyed by its slot's name and stands where a command already reads a slot's traces,
    ///  so the folder's own name is read here once rather than joined at each call.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const folder = traces.folder();
    /// ```
    pub(crate) fn folder(&self) -> &Path {
        return self.folder.as_path();
    }

    /// The folder itself,
    /// which a control makes under its fixture before it files an answer there.
    /// Why:
    ///  No release caller needs the folder's own name,
    ///  because every write and read goes through one of the two file names,
    ///  and a control that made the folder somewhere else would read a path the release never writes.
    #[cfg(test)]
    pub(crate) fn directory(&self) -> &Path {
        return self.folder();
    }

    /// The file one clone's answer is filed under.
    pub(crate) fn receipt_path(
        &self,
        dataset: DatasetGuid,
    ) -> PathBuf {
        return self
            .folder
            .join(format!("{}{RECEIPT_SUFFIX}", dataset.file_name()));
    }

    /// The file one clone's own lines are filed under.
    pub(crate) fn lines_path(
        &self,
        dataset: DatasetGuid,
    ) -> PathBuf {
        return self
            .folder
            .join(format!("{}{LINES_SUFFIX}", dataset.file_name()));
    }

    /// What:
    ///  Read this clone's answer,
    ///  or nothing when it filed none.
    /// Why:
    ///  The next command prints its line from this file and from nothing else,
    ///  and a file the answer's own reader refuses is said to be so rather than read as an act that
    ///  finished.
    ///
    /// # Errors
    /// The file cannot be read,
    /// or it is not an answer this crate's reader accepts.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const receipt = traces.readReceipt(guid);   // CloneMountReceipt | undefined
    /// ```
    pub(crate) fn read_receipt(
        &self,
        dataset: DatasetGuid,
    ) -> Result<Option<CloneMountReceipt>, String> {
        let path: PathBuf = self.receipt_path(dataset);
        // What: the file's text, which is nothing when the clone has filed no answer.
        // Why:  every slot a forced act never touched has no file here, which is the ordinary answer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const text = readOrUndefined(path);
        // ```
        let text: String = match crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text_at(
            path.as_path(),
            RECEIPT_LIMIT,
        ) {
            Ok(text) => text,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(error) => {
                return Err(format!(
                    "the forced act's answer at {} could not be read ({error})",
                    path.display()
                ));
            }
        };
        return match parse_receipt(text.as_str()) {
            Ok(receipt) => Ok(Some(receipt)),
            Err(refusal) => Err(format!(
                "the file at {} is not a forced act's answer ({refusal:?})",
                path.display()
            )),
        };
    }

    /// What:
    ///  Read the lines this clone's forced act filed,
    ///  or nothing when it filed none.
    /// Why:
    ///  The sentence a next command prints names this file,
    ///  and a person who opens it reads which holders the act ended and which step stopped the rest.
    ///
    /// # Errors
    /// The file cannot be read.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const lines = traces.readLines(guid);   // string[] | undefined
    /// ```
    pub(crate) fn read_lines(
        &self,
        dataset: DatasetGuid,
    ) -> Result<Option<Vec<String>>, String> {
        let path: PathBuf = self.lines_path(dataset);
        let text: String =
            match crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text_at(path.as_path(), LINES_LIMIT) {
                Ok(text) => text,
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
                Err(error) => {
                    return Err(format!(
                        "the forced act's lines at {} could not be read ({error})",
                        path.display()
                    ));
                }
            };
        // What: the lines the file holds, with the empty tail a trailing newline leaves taken away.
        // Why:  the writer ends every line with its own newline, so the split leaves one empty entry
        //  at the end that is no line the act made.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const lines = text.split('\n'); if (lines.at(-1) === '') lines.pop(); return lines;
        // ```
        let mut lines: Vec<String> = Vec::new();
        for line in text.split('\n') {
            lines.push(String::from(line));
        }
        if lines.last().is_some_and(|last| return last.is_empty()) {
            lines.pop();
        }
        return Ok(Some(lines));
    }
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "forced_act_traces_tests.rs"]
mod tests;
