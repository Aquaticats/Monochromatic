//! What:
//!  The guarded read of one tracked file for the content decision,
//!  and the large-file pointer comparison that uses the same guarded read.
//! Why:
//!  A swap,
//!  a mode change,
//!  a write while the file is read,
//!  or a conversion may make bytes inconclusive;
//!  keeping the stable read and the pointer proof together leaves the judge itself short.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const data = judge.readStable(place, entry, indexSeconds); // throws the reason
//! judge.agreesWithPointer(place, entry, id, indexSeconds, shown, label, seams);
//! ```

use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_entries::{
    entry_metadata_at,
    read_link_at,
};
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_open::open_file_at;
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::object_shapes_and_zlib::to_hex;
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::reading_no_further_than_a_short_object::ShortObject;
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::the_object_database::ObjectDatabase;
use crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_content::{
    CONTENT_LIMIT,
    ContentJudge,
    Place,
    ReadSeams,
    content_unproven,
    read_at_most,
};
use crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_content_file_helpers::{
    changed_while_examined,
    same_state,
    sha256_of_open_file,
};
use crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_stat_verdicts::{
    CleanRefusal,
    StatEntry,
    StatVerdict,
    file_changed,
    metadata_verdict,
};
use crate::waits_logs_names_and_checksums_used_everywhere::lines_about_worktrees_and_large_files::large_file_pointer::{
    BLOB_SIZE_CUTOFF,
    PlainPointer,
    plain_pointer,
};
use crate::waits_logs_names_and_checksums_used_everywhere::lines_about_worktrees_and_large_files::message_when_a_step_on_a_path_fails::subject_failure;
use crate::waits_logs_names_and_checksums_used_everywhere::sha_1_and_sha_256_of_bytes::sha_1_and_sha_256::sha256;
use std::os::unix::ffi::OsStringExt;
use std::os::unix::fs::MetadataExt;
use std::path::PathBuf;

/// What:
///  The refusal for a file larger than the content check reads.
/// Why:
///   A bound on the bytes read keeps one huge file from holding the add.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `${shown} is larger than ${CONTENT_LIMIT} bytes, ...`
/// ```
fn too_large_to_compare(shown: &str) -> String {
    return format!(
        "{shown} is larger than {CONTENT_LIMIT} bytes, which is more than is read to compare it by content"
    );
}

impl<'a> ContentJudge<'a> {
    /// What:
    ///  The bytes of the file at `place`,
    /// judged to be the one file its entry describes:
    /// opened below the held directory without following a link,
    /// its type and mode judged on the open handle,
    /// and its state the same before and after.
    /// Why:
    ///   A swap,
    /// a `chmod` or a write while the file is read must refuse instead of passing,
    /// and the read is bounded.
    /// Gotcha:
    ///  the comparison sees a write whose stamps differ from the state read before it,
    /// and the kernel stamps the times from the coarse clock,
    /// so a rewrite in place that keeps the size and lands in the same tick as the state compared
    /// changes no field it reads and is not seen (issue 6483);
    /// the bytes read were still this file's own,
    /// and its content is what settles the entry,
    /// as Git settles a racily clean one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function readStable(place: Place, entry: StatEntry, indexSeconds: number): Buffer; // throws the reason
    /// ```
    pub(super) fn read_stable(
        place: &Place<'_>,
        entry: &StatEntry,
        index_seconds: u32,
        shown: &str,
        seams: &mut ReadSeams<'_>,
    ) -> Result<Vec<u8>, String> {
        let named: std::fs::Metadata = subject_failure(
            entry_metadata_at(place.directory, place.name),
            &shown,
            "cannot be examined",
        )?;
        if let StatVerdict::Differs(refusal) = metadata_verdict(entry, &named, index_seconds) {
            return Err(refusal.reason);
        }
        if named.file_type().is_symlink() {
            let target: PathBuf = subject_failure(
                read_link_at(place.directory, place.name),
                &shown,
                "cannot be read",
            )?;
            let Ok(again) = entry_metadata_at(place.directory, place.name) else {
                return Err(changed_while_examined(shown));
            };
            if !same_state(&named, &again) {
                return Err(changed_while_examined(shown));
            }
            return Ok(target.into_os_string().into_vec());
        }
        return Self::stable_regular(
            place,
            entry,
            index_seconds,
            shown,
            seams,
            |file: &std::fs::File, held: &std::fs::Metadata| {
                if held.len() > CONTENT_LIMIT {
                    return Err(too_large_to_compare(shown));
                }
                let Some(data) =
                    subject_failure(read_at_most(file, CONTENT_LIMIT), &shown, "cannot be read")?
                else {
                    return Err(too_large_to_compare(shown));
                };
                return Ok(data);
            },
        );
    }

    /// What:
    ///  Runs `read` on the file at `place` after judging the entry's stat data and its open handle,
    /// and checks the file's state again after the read.
    /// Why:
    ///   Both the whole-file comparison and the large-file comparison need the same proof
    /// that the bytes read belong to the one file the entry describes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function stableRegular<T>(place, entry, indexSeconds, read: (file, metadata) => T): T;
    /// ```
    fn stable_regular<T>(
        place: &Place<'_>,
        entry: &StatEntry,
        index_seconds: u32,
        shown: &str,
        seams: &mut ReadSeams<'_>,
        read: impl FnOnce(&std::fs::File, &std::fs::Metadata) -> Result<T, String>,
    ) -> Result<T, String> {
        let named: std::fs::Metadata = subject_failure(
            entry_metadata_at(place.directory, place.name),
            &shown,
            "cannot be examined",
        )?;
        if let StatVerdict::Differs(refusal) = metadata_verdict(entry, &named, index_seconds) {
            return Err(refusal.reason);
        }
        (seams.before_open)();
        let file: std::fs::File = subject_failure(
            open_file_at(place.directory, place.name),
            &shown,
            "cannot be opened without following a link",
        )?;
        let held: std::fs::Metadata =
            subject_failure(file.metadata(), &shown, "cannot be examined")?;
        if held.dev() != named.dev() || held.ino() != named.ino() {
            return Err(changed_while_examined(shown));
        }
        if let StatVerdict::Differs(refusal) = metadata_verdict(entry, &held, index_seconds) {
            return Err(refusal.reason);
        }
        (seams.before_read)();
        let value: T = read(&file, &held)?;
        (seams.after_read)();
        let Ok(after) = file.metadata() else {
            return Err(changed_while_examined(shown));
        };
        let Ok(by_name) = entry_metadata_at(place.directory, place.name) else {
            return Err(changed_while_examined(shown));
        };
        if !same_state(&held, &after) || !same_state(&held, &by_name) {
            return Err(changed_while_examined(shown));
        }
        return Ok(value);
    }

    /// What:
    ///  Whether the file at `place` equals the content its index's large-file pointer names,
    /// refusing when the index blob is no plain pointer or the bytes differ.
    /// Why:
    ///  A `filter=lfs` file on disk holds the content the pointer blob names,
    /// so its size and SHA-256 prove it without running any filter.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function agreesWithPointer(place, entry, id, indexSeconds, shown, label, seams): void;
    /// ```
    pub(super) fn agrees_with_pointer(
        &mut self,
        place: &Place<'_>,
        entry: &StatEntry,
        id: &[u8],
        index_seconds: u32,
        shown: &str,
        label: &str,
        seams: &mut ReadSeams<'_>,
    ) -> Result<(), CleanRefusal> {
        if self.database.is_none() {
            self.database =
                ObjectDatabase::open_of_the_repository_alone(self.common_dir, None, self.format);
        }
        // What: the pointer and the blob bytes that hold it, when the index blob is a plain pointer.
        // Why:  both the named size and digest and the pointer's own bytes settle an unchanged file.
        let found_pointer: Option<(PlainPointer, Vec<u8>)> = match self.database.as_ref() {
            None => None,
            Some(database) => match database.read_no_longer_than(id, BLOB_SIZE_CUTOFF - 1) {
                Some(ShortObject::Whole(object)) => match plain_pointer(object.bytes.as_slice()) {
                    Some(pointer) => Some((pointer, object.bytes)),
                    None => None,
                },
                _ => None,
            },
        };
        let Some((pointer, blob)) = found_pointer else {
            return Err(content_unproven(format!(
                "{shown} cannot be compared by content: the attribute filter=lfs from {label} may change its bytes on the way into the index"
            )));
        };
        // What: whether the file holds the content or the pointer text the index blob names.
        // Why:  a file still holding the pointer text is the untouched checkout Git wrote.
        let unchanged: bool = Self::stable_regular(
            place,
            entry,
            index_seconds,
            shown,
            seams,
            |file: &std::fs::File, held: &std::fs::Metadata| {
                if held.len() == blob.len() as u64 {
                    let Some(bytes) = subject_failure(
                        read_at_most(file, blob.len() as u64),
                        &shown,
                        "cannot be read",
                    )?
                    else {
                        return Ok(false);
                    };
                    if bytes == blob {
                        return Ok(true);
                    }
                    if held.len() == pointer.size
                        && to_hex(sha256(bytes.as_slice()).as_slice()) == pointer.oid
                    {
                        return Ok(true);
                    }
                    return Ok(false);
                }
                if held.len() != pointer.size {
                    return Ok(false);
                }
                let Some(digest) = subject_failure(
                    sha256_of_open_file(file, pointer.size),
                    &shown,
                    "cannot be read",
                )?
                else {
                    return Ok(false);
                };
                return Ok(to_hex(digest.as_slice()) == pointer.oid);
            },
        )
        .map_err(content_unproven)?;
        if !unchanged {
            return Err(file_changed(format!(
                "{shown} differs from the committed content (its recorded size and times could not vouch for it, so its content was compared)"
            )));
        }
        return Ok(());
    }
}
