//! What:
//! The repository paths one staged copy left out,
//! recorded inside its own stage container beside the payload and the registration it was made for.
//! Why:
//! The staging step knows which ignored entries it could not read,
//! which no worktree can hold,
//! which kept changing,
//! which stand on another file system,
//! and which the walk could not place because the mount table could not be read;
//! the command that staged prints one line about each set,
//! and a copy that a kill cut off is finished by a later command,
//! which reads the stage the journal names and would otherwise install it without a word.
//! The container is private,
//! it stands exactly as long as the copy it belongs to,
//! and it already holds the registration record for the same reason,
//! so nothing new outlives the copy.
//! A stage an earlier release filled holds no such record,
//! and nothing here fails for that:
//! the resumed copy says nothing about what it left out,
//! which is what every release before this one did.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await recordLeftOut(container, snapshot); const left = await stagedLeftOutOf(container); // every list empty for an older stage
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::compact_json_records::quote;
use crate::waits_logs_names_and_checksums_used_everywhere::the_fields_of_a_record_with_a_path_as_hexadecimal_bytes::path_bytes_in_records::{
    list_fragment,
    read_path_list,
};
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_file;
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_atomic_write::write_atomic_unsynced;
use crate::waits_logs_names_and_checksums_used_everywhere::the_failure_and_the_item_names_of_ignored_file_copies::worktree_copy_error::{
    WorktreeCopyError,
    failure_with_cause,
};
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_stage_snapshot::StagedSnapshot;
use std::path::{
    Path,
    PathBuf,
};

/// What:
/// The name of the record inside a stage container.
/// Why:
/// It sits beside the payload,
/// which installation reads alone,
/// so a file of the container is never installed into a worktree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STAGE_LEFT_OUT_NAME = 'left-out';
/// ```
pub(crate) const STAGE_LEFT_OUT_NAME: &str = "left-out";

/// What:
/// How many bytes of one stage's left-out record are read.
/// Why:
/// The record holds five lists of repository paths,
/// and each list is one a notice names three of and counts the rest of;
/// a bound keeps a planted file from being read into this process whole.
///  The measurement beside the value,
/// over the paths of this repository's own snapshot on 2026-12-01,
/// which `git ls-files` counted and measured:
/// 33,409 tracked paths with a median of 70 bytes and a longest of 249,
/// and the record writes a path as its bytes plus a quote at each end and a comma
/// (`waits_logs_names_and_checksums_used_everywhere/the_fields_of_a_record_with_a_path_as_hexadecimal_bytes/path_bytes_in_records.rs`,
/// `list_fragment`),
/// which one list of a path that is not text writes as twice its length in hexadecimal digits instead.
/// One mebibyte therefore holds 14,364 paths of that median length and 4,161 of that longest,
/// so a copy fits this record with thousands of entries it could not settle.
///  A path reaches the record only when a copy could not read it,
/// could not hold it,
/// could not settle it,
/// or proved it another file system's,
/// and a directory of another file system is left out whole,
/// so it is one path in the record and never a walk below it
/// (`README.md`,
/// "What a copy leaves out because it stands on another file system"),
/// which is why a checkout fills this record with the entries that went wrong and not with the size of its ignored tree.
///  A record past this bound is refused with the bound and its own path named,
/// and that refusal ends the copy it belongs to
/// (`left_out_of`).
///  That refusal is the owner's answer of 2026-12-02T00:06:48-05:00,
/// "Keep the refusal (Recommended)",
/// in `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
/// "The bound of the list a cut-off copy keeps",
/// which issue 6808 was open for.
///  What it keeps,
/// in the record's own words:
/// "a list past the bound is refused by a line that names the bound,
/// the file and the command that removes it",
/// rather than a list capped when it is written.
///  What it gives up,
/// in the record's own words:
/// "a copy whose list is past the bound stays unfinished until that command is run,
/// and the lines about what was left out are lost then."
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LEFT_OUT_RECORD_LIMIT = 1024 * 1024;
/// ```
const LEFT_OUT_RECORD_LIMIT: u64 = 1024 * 1024;

/// What:
/// The five sets of repository paths one staged copy did not install.
/// Why:
/// Each set has its own reason and its own sentence,
/// and a resumed copy prints the sentences the command that staged would have printed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StagedLeftOut = { unreadable: Uint8Array[]; uncopiable: Uint8Array[]; unsettled: Uint8Array[]; otherFileSystem: Uint8Array[]; mountTableUnreadable: Uint8Array[] };
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(crate) struct StagedLeftOut {
    /// Repository paths the person could not read,
    /// left out of the stage.
    pub(crate) unreadable: Vec<Vec<u8>>,
    /// Repository paths no worktree can hold:
    /// sockets,
    /// named pipes and device nodes.
    pub(crate) uncopiable: Vec<Vec<u8>>,
    /// Repository paths that kept changing under the copy and were left in their source.
    pub(crate) unsettled: Vec<Vec<u8>>,
    /// Repository paths that stand on a file system other than the source's own.
    pub(crate) other_file_system: Vec<Vec<u8>>,
    /// Repository paths the walk could not place,
    /// because the mount table could not be read:
    /// said as entries the copy could not tell about,
    /// never as ones it proved foreign.
    pub(crate) mount_table_unreadable: Vec<Vec<u8>>,
}

impl StagedLeftOut {
    /// What:
    ///  Whether the copy installed everything it walked.
    /// Why:
    ///   A copy that left nothing out prints no line,
    ///  so the caller asks once instead of four times.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const nothingLeftOut = (left: StagedLeftOut): boolean => [left.unreadable, left.uncopiable, left.unsettled, left.otherFileSystem, left.mountTableUnreadable].every((list) => list.length === 0);
    /// ```
    pub(crate) fn is_empty(&self) -> bool {
        return self.unreadable.is_empty()
            && self.uncopiable.is_empty()
            && self.unsettled.is_empty()
            && self.other_file_system.is_empty()
            && self.mount_table_unreadable.is_empty();
    }

    /// What:
    ///  The five sets as the one JSON object the record holds.
    /// Why:
    ///   Every list is a list of repository paths,
    ///  which the journal's own helpers write in either their text or their bytes,
    ///  so a name that is not text loses nothing.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// `{${listFragment('mountTableUnreadable', left.mountTableUnreadable)},${listFragment('otherFileSystem', left.otherFileSystem)},${listFragment('uncopiable', left.uncopiable)},${listFragment('unreadable', left.unreadable)},${listFragment('unsettled', left.unsettled)}}\n`
    /// ```
    fn encode(&self) -> String {
        let fields: Vec<String> = vec![
            list_fragment(
                "mountTableUnreadable",
                self.mount_table_unreadable.as_slice(),
            ),
            list_fragment("otherFileSystem", self.other_file_system.as_slice()),
            list_fragment("uncopiable", self.uncopiable.as_slice()),
            list_fragment("unreadable", self.unreadable.as_slice()),
            list_fragment("unsettled", self.unsettled.as_slice()),
        ];
        return format!("{{{}}}\n", fields.join(","));
    }
}

/// What:
/// Writes the sets one staged copy left out into its stage container.
/// Why:
/// The command that staged prints them,
/// and the command that finishes a copy a kill cut off reads them from here and prints the same lines,
/// so a resumed copy is never silent about a file it did not install.
/// It is published whole by its rename and flushed by nobody,
/// for the reason `SPEC.md` gives under "The records an add writes for itself":
/// a power cut that loses it loses a notice,
/// never a byte of the copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await writeAtomicUnsynced(join(container, STAGE_LEFT_OUT_NAME), leftOutOf(snapshot).encode(), 'stage left-out record');
/// ```
pub(crate) fn record_stage_left_out(
    container: &Path,
    snapshot: &StagedSnapshot,
) -> Result<(), WorktreeCopyError> {
    let left: StagedLeftOut = StagedLeftOut {
        unreadable: snapshot.unreadable.clone(),
        uncopiable: snapshot.uncopiable.clone(),
        unsettled: snapshot.unsettled.clone(),
        other_file_system: snapshot.other_file_system.clone(),
        mount_table_unreadable: snapshot.mount_table_unreadable.clone(),
    };
    // A copy that left nothing out writes nothing: the record would only say "nothing".
    if left.is_empty() {
        return Ok(());
    }
    let path: PathBuf = container.join(STAGE_LEFT_OUT_NAME);
    return write_atomic_unsynced(
        path.as_path(),
        left.encode().as_bytes(),
        "stage left-out record",
    );
}

/// What:
/// The sets one stage's record holds,
/// every list empty when the stage holds no record or its bytes are not this release's,
/// and the two failures that keep a record:
/// one this account may not read,
/// and one longer than [`LEFT_OUT_RECORD_LIMIT`].
/// Why:
/// Only a notice rests on this record,
/// so damage to it costs the person its sentences and never the copy:
/// a stage an earlier release filled,
/// or one whose record a crash cut short,
/// installs as it would have without this record.
/// A refusal to read it is different from its absence,
/// and a reader that took damage for absence would hide a permission problem.
/// The one problem with the record that does cost the copy is its length:
/// a record past [`LEFT_OUT_RECORD_LIMIT`] is refused,
/// and the refusal names the bound,
/// the record,
/// and the line that lets the copy finish without those sentences,
/// because nothing else this command says would tell the person which of the two stood in the way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const left = await leftOutOf(container); // every list empty for a missing or unreadable record
/// ```
pub(crate) fn left_out_of(container: &Path) -> Result<StagedLeftOut, WorktreeCopyError> {
    let path: PathBuf = container.join(STAGE_LEFT_OUT_NAME);
    // What: the record's bytes, read through the crate's reader that cannot block on a named pipe.
    // Why: nothing here opens a path whose type it has not checked, and a record a crash left holds no more weight than
    // its four notice lines.
    let bytes: Vec<u8> = match read_plain_file(path.as_path(), LEFT_OUT_RECORD_LIMIT) {
        Ok(read) => read,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Ok(StagedLeftOut::default());
        }
        // What: the reader's own refusal of a record past the bound, told apart by the kind only it answers with.
        // Why: this is the one read failure the person can clear without a permission of the directory's, so the words
        // name the bound and the record rather than leaving them to a reader's sentence about a limit of its own; the
        // crate's reader of a plain file answers `InvalidData` for this bound alone, and a refusal the kernel gives a
        // read arrives as another kind.
        Err(error) if error.kind() == std::io::ErrorKind::InvalidData => {
            let message: String = format!(
                "monochromatic-git-policy-cli: the record {} of what one staged copy left out is longer than the \
                 {bound} bytes this command reads of it. That record holds the lines a copy prints about the \
                 ignored entries it left out, so this copy was not finished and those lines are not printed. \
                 Removing that record file leaves the next command to finish the copy without them.",
                quote(path.to_string_lossy().as_ref()),
                bound = LEFT_OUT_RECORD_LIMIT
            );
            return Err(failure_with_cause(message.as_str(), None));
        }
        Err(error) => {
            let message: String = format!(
                "monochromatic-git-policy-cli: could not read the record {} of what one staged copy left out.",
                quote(path.to_string_lossy().as_ref())
            );
            return Err(failure_with_cause(message.as_str(), Some(&error)));
        }
    };
    let Ok(text) = String::from_utf8(bytes) else {
        return Ok(StagedLeftOut::default());
    };
    let Ok(value) = serde_json::from_str::<serde_json::Value>(text.as_str()) else {
        return Ok(StagedLeftOut::default());
    };
    return Ok(StagedLeftOut {
        unreadable: read_path_list(&value, "unreadable").unwrap_or_default(),
        uncopiable: read_path_list(&value, "uncopiable").unwrap_or_default(),
        unsettled: read_path_list(&value, "unsettled").unwrap_or_default(),
        other_file_system: read_path_list(&value, "otherFileSystem").unwrap_or_default(),
        mount_table_unreadable: read_path_list(&value, "mountTableUnreadable").unwrap_or_default(),
    });
}

/// The left-out record's controls stay out of the release executable.
#[cfg(test)]
#[path = "worktree_copy_stage_left_out_tests.rs"]
mod tests;
