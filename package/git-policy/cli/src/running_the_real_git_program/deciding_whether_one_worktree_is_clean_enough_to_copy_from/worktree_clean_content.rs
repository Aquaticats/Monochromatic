//! What:
//!  The decision,
//! by content and without a Git process,
//! whether a tracked file that its index entry's stat data cannot vouch for (a racily clean entry,
//! a stale stat) still equals the committed blob:
//! hash the file as a blob and compare it with the entry's object name,
//! refusing where a content conversion could make the two differ.
//! Why:
//!  Git settles those entries by hashing the file;
//! stat data alone cannot tell a modified file from a copied or cloned one
//!  that kept the index's old inode and times.
//! The hash of the raw bytes is conclusive only when Git's own conversion on the way into the index (`filter`,
//! `ident`,
//! `working-tree-encoding`,
//! or a line-ending conversion that strips a carriage return) leaves the bytes alone,
//! so a path such an attribute applies to,
//! and a file with a carriage return,
//! are refused with that reason instead of guessed.
//! A path whose only conversion is `filter=lfs` is the exception:
//! its committed blob is a pointer that names the size and SHA-256 of the content,
//! so the file is compared with those.
//! The file is read through a handle opened below the worktree root without following a link,
//! its type and mode are judged on that handle,
//! and its state is compared before and after the read,
//! so the bytes that were hashed are the bytes of the one file that was judged.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const judge = new ContentJudge({ root, gitDir, commonDir, environment, format });
//! judge.agrees({ directory, parents, name, entry, id, indexSeconds }); // throws the reason the file cannot be proven equal
//! ```

use crate::reading_what_git_saved_on_disk::finding_the_git_folders::repo_read_object_format::ObjectFormat;
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::the_object_database::ObjectDatabase;
use crate::waits_logs_names_and_checksums_used_everywhere::sha_1_and_sha_256_of_bytes::sha_1_and_sha_256::{
    sha1,
    sha256,
};
use crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_content_attribute_sources::ConversionEnvironment;
use crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_content_attribute_sources::{
    AttributeFile,
    FixedSources,
};
use crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_stat_verdicts::{
    CleanRefusal,
    CleanRefusalKind,
    StatEntry,
    file_changed,
};
use std::collections::HashMap;
use std::ffi::{
    OsStr,
    OsString,
};
use std::io::Read;
use std::path::Path;

/// The largest file read into memory to be hashed;
/// a larger one is refused with that reason.
pub const CONTENT_LIMIT: u64 = 32 << 20;

/// The largest attributes file read;
/// Git ignores a larger one,
/// which here is a refusal.
pub const ATTRIBUTES_LIMIT: u64 = 4 << 20;

/// The object name of `data` stored as a blob.
fn blob_name(
    data: &[u8],
    format: ObjectFormat,
) -> Vec<u8> {
    let mut framed: Vec<u8> = format!("blob {}\0", data.len()).into_bytes();
    framed.extend_from_slice(data);
    return match format {
        ObjectFormat::Sha1 => sha1(framed.as_slice()).to_vec(),
        ObjectFormat::Sha256 => sha256(framed.as_slice()).to_vec(),
    };
}

/// What:
///  Everything `reader` yields,
/// or nothing when it yields more than `limit` bytes;
/// it is never asked for more than `limit + 1`.
/// Why:
///   A file can grow after its size was looked at;
/// the bound is on the read,
/// not on an earlier look.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readAtMost(reader: Reader, limit: number): Buffer | undefined;
/// ```
pub fn read_at_most(
    reader: impl Read,
    limit: u64,
) -> std::io::Result<Option<Vec<u8>>> {
    let mut data: Vec<u8> = Vec::new();
    reader.take(limit + 1).read_to_end(&mut data)?;
    return Ok(if data.len() as u64 > limit {
        None
    } else {
        Some(data)
    });
}

/// What:
///  The refusal for attributes Git takes from a tree and not from the files read here,
/// with the reason it does.
/// Why:
///   What such a tree sets cannot be ruled out by reading files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `${reason}, so Git takes its attributes from a tree ...`
/// ```
pub(crate) fn unmodelled(reason: &str) -> String {
    return format!(
        "{reason}, so Git takes its attributes from a tree and not from the files read here, and what it sets cannot be ruled out"
    );
}

/// What:
///  Do nothing;
/// the seams of the content read run this unless a control puts work there.
/// Why:
///   The real read has nothing to do between its steps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const doNothing = () => {};
/// ```
fn do_nothing() {}

/// What:
///  Decides,
/// one entry at a time,
/// whether a file equals its committed blob by content.
/// Why:
///   The attributes files are read once,
/// on the first entry that needs them,
/// and the per-directory ones are cached.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ContentJudge { agrees(args: Place & { entry: StatEntry; id: Uint8Array; indexSeconds: number }): void /* throws the reason */ }
/// ```
pub struct ContentJudge<'a> {
    /// The worktree root,
    /// held open.
    pub(crate) root: &'a std::fs::File,
    /// The worktree's Git directory.
    pub(crate) git_dir: &'a Path,
    /// The shared Git directory.
    pub(crate) common_dir: &'a Path,
    /// Which files Git reads in this environment.
    pub(crate) environment: &'a ConversionEnvironment,
    /// The object format of the repository.
    pub(crate) format: ObjectFormat,
    /// The attributes files that do not depend on the path.
    pub(crate) fixed: Option<Result<FixedSources, String>>,
    /// The `.gitattributes` of each directory,
    /// keyed by its path,
    /// read at most once;
    /// `None` when it has none.
    pub(crate) directories: HashMap<Vec<u8>, Option<AttributeFile>>,
    /// The bytes a caller has read so far,
    /// when it bounds what it reads (`CONTENT_LIMIT` shared with the landing),
    /// so the attributes read here are part of that bound.
    pub(crate) budget: Option<&'a std::cell::Cell<u64>>,
    /// The object database,
    /// opened when a large file's pointer blob is first read.
    pub(crate) database: Option<ObjectDatabase>,
    /// The read an attributes file is taken with,
    /// or nothing for the operating system's own;
    /// a control sets one that hands over the bytes of a file that grew under the read.
    pub(crate) attribute_read:
        Option<&'a dyn Fn(&std::fs::File, &mut [u8]) -> std::io::Result<usize>>,
}

/// The moments of a judgment at which a control changes the file under it.
pub struct ReadSeams<'a> {
    /// Called after the file's state was first read and before it is opened.
    pub before_open: &'a mut dyn FnMut(),
    /// Called after the open handle was judged and before the bytes are read.
    pub before_read: &'a mut dyn FnMut(),
    /// Called after the bytes were read and before the state is read again.
    pub after_read: &'a mut dyn FnMut(),
}

/// Where a tracked file is:
/// the held directory that contains it,
/// the names above it and its own name.
pub struct Place<'a> {
    /// The directory holding the file,
    /// opened below the root without following a link.
    pub directory: &'a std::fs::File,
    /// The names of the directories between the root and the file.
    pub parents: &'a [OsString],
    /// The file's own name.
    pub name: &'a OsStr,
}

impl<'a> ContentJudge<'a> {
    /// A judge for the worktree held open as `root`.
    pub fn new(
        root: &'a std::fs::File,
        git_dir: &'a Path,
        common_dir: &'a Path,
        environment: &'a ConversionEnvironment,
        format: ObjectFormat,
    ) -> ContentJudge<'a> {
        return ContentJudge {
            root,
            git_dir,
            common_dir,
            environment,
            format,
            fixed: None,
            directories: HashMap::new(),
            budget: None,
            database: None,
            attribute_read: None,
        };
    }

    /// What:
    ///  Charge the attributes this judge reads to `spent`,
    /// and hold them inside what is left of `CONTENT_LIMIT`.
    /// Why:
    ///  The attributes of a worktree are read under the landing's index lock,
    /// so a landing bounds them with the files it proves;
    /// a worktree check that reads no files passes nothing and keeps the per-file bound.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// judge.chargeAttributesTo(spent);
    /// ```
    pub fn charge_attributes_to(
        &mut self,
        spent: &'a std::cell::Cell<u64>,
    ) {
        self.budget = Some(spent);
    }

    /// What:
    ///  Whether Git's conversion of the file at `path` is the identity on its bytes:
    /// no attribute that converts anything applies,
    /// and the attributes files could be read.
    /// Why:
    ///   A caller that records a file's stat data must be sure a later reader's trust in that data cannot hide a
    /// difference between the file and the committed bytes;
    /// a clean filter,
    /// `ident` or a `working-tree-encoding` can make those differ while the raw bytes look equal,
    /// so such a path is refused here.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// judge.conversionIsTheIdentity(path, parents); // throws the reason the conversion may change the bytes
    /// ```
    ///
    /// # Errors
    ///
    /// The reason a conversion may change these bytes,
    /// or the files it would be read from could not be.
    pub fn conversion_is_the_identity(
        &mut self,
        path: &[u8],
        parents: &[OsString],
    ) -> Result<(), String> {
        let shown: String = String::from_utf8_lossy(path).into_owned();
        // What: the converting attributes that may apply to this path.
        // Why:  any one of them may change the bytes Git stores.
        let found: Vec<(String, String)> = self.converting_attributes(path, parents)?;
        if found.is_empty() {
            return Ok(());
        }
        let (token, label): &(String, String) = &found[0];
        return match token.as_str() {
            "a quoted line" => Err(format!(
                "{shown} cannot be proven unconverted: {label} has a quoted line, whose pattern and attributes are not modelled"
            )),
            _ => Err(format!(
                "{shown} cannot be proven unconverted: the attribute {token} from {label} may change its bytes on the way into the index"
            )),
        };
    }

    /// What:
    ///  Whether the file at `place` equals the blob named `id`;
    /// the reason it cannot be proven so when it does not.
    /// Why:
    ///   Where a conversion applies,
    /// or the file has a carriage return,
    /// the bytes alone prove nothing and the answer is a refusal that says so;
    /// a file that really differs says it differs.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// judge.agrees(place, entry, id, indexSeconds); // throws the reason
    /// ```
    pub fn agrees(
        &mut self,
        place: &Place<'_>,
        entry: &StatEntry,
        id: &[u8],
        index_seconds: u32,
    ) -> Result<(), CleanRefusal> {
        return self.agrees_seamed(
            place,
            entry,
            id,
            index_seconds,
            &mut ReadSeams {
                before_open: &mut do_nothing,
                before_read: &mut do_nothing,
                after_read: &mut do_nothing,
            },
        );
    }

    /// `agrees` with the moments at which a control may change the file.
    pub fn agrees_seamed(
        &mut self,
        place: &Place<'_>,
        entry: &StatEntry,
        id: &[u8],
        index_seconds: u32,
        seams: &mut ReadSeams<'_>,
    ) -> Result<(), CleanRefusal> {
        // A filter can make a clean file differ from the stored bytes. Keep uncertainty
        // distinct from a confirmed edit all the way to the removal message.
        let shown: String = String::from_utf8_lossy(entry.path.as_slice()).into_owned();
        // What: every converting attribute that may apply to this path.
        // Why:  only `filter=lfs` has a proof that needs no filter to run.
        let found: Vec<(String, String)> = self
            .converting_attributes(entry.path.as_slice(), place.parents)
            .map_err(content_unproven)?;
        if !found.is_empty() {
            if found
                .iter()
                .all(|(token, _label)| return token == "filter=lfs")
            {
                let label: &str = found[0].1.as_str();
                return self.agrees_with_pointer(
                    place,
                    entry,
                    id,
                    index_seconds,
                    shown.as_str(),
                    label,
                    seams,
                );
            }
            let (token, label): &(String, String) = &found[0];
            return Err(content_unproven(if token == "a quoted line" {
                format!(
                    "{shown} cannot be compared by content: {label} has a quoted line, whose pattern and attributes are not modelled, so what it sets cannot be ruled out"
                )
            } else {
                format!(
                    "{shown} cannot be compared by content: the attribute {token} from {label} may change its bytes on the way into the index"
                )
            }));
        }
        let data: Vec<u8> = Self::read_stable(place, entry, index_seconds, shown.as_str(), seams)
            .map_err(content_unproven)?;
        if blob_name(data.as_slice(), self.format) != id {
            return Err(file_changed(format!(
                "{shown} differs from the committed content (its recorded size and times could not vouch for it, so its content was compared)"
            )));
        }
        if data.contains(&b'\r') {
            return Err(content_unproven(format!(
                "{shown} cannot be compared by content: it contains a carriage return, so a line-ending conversion may change its bytes on the way into the index"
            )));
        }
        return Ok(());
    }
}

#[cfg(test)]
#[path = "worktree_clean_content_tests.rs"]
mod tests;

/// What:
///  A refusal saying the bytes of one entry could not be compared by content.
/// Why:
///  Every content decision failure names the reason in the same refusal kind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function contentUnproven(why: string): CleanRefusal {
///   return new CleanRefusal(CleanRefusalKind.ContentUnproven, why);
/// }
/// ```
pub(super) fn content_unproven(why: String) -> CleanRefusal {
    return CleanRefusal::new(CleanRefusalKind::ContentUnproven, why);
}

/// Controls for the findings of the review of the content decision,
/// on real Git repositories.
#[cfg(test)]
#[path = "worktree_clean_content_safety_tests.rs"]
mod safety_tests;
