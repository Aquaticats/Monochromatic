//! What:
//!  Proof,
//! without a Git process,
//! that a sequencer marker such as `MERGE_HEAD` names nothing.
//! Why:
//!  A commit asks `git rev-parse --verify --quiet <marker>` for each of three markers,
//!  and in almost every commit none exists.
//!  On the files ref storage that question reads a fixed list of places,
//!  so when every one of them is empty the answer is "absent" without a process;
//!  any entry in any place,
//! of any kind or content,
//!  says "maybe present" and the caller asks Git,
//!  which alone decides whether the entry resolves (a dangling marker still counts as a conclusion).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const maybePresent = names.map((name) => lookupPlaces(layout, name).some(exists) || packedRefs.includes(name));
//! ```

/// Import the question whether the environment names another store for references or objects.
/// What:
///  A function of this package;
///  it reads three variables of Git's.
/// Why:
///  Markers of a moved ref store are not under these folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { environmentNamesAnotherStore } from './whether-the-refs-or-objects-are-kept-elsewhere';
/// ```
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::whether_the_refs_or_objects_are_kept_elsewhere::environment_names_another_store;
/// The path of a name Git printed,
/// read as a path this process can hand to the file system.
use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::git_metadata::path_from_git_bytes;
/// Where one worktree's ref files live and what format they are in.
use crate::reading_what_git_saved_on_disk::reading_branches_tags_and_markers::ref_file_answers::RefFilesLayout;
/// The ref storage backend.
use crate::reading_what_git_saved_on_disk::what_preparing_and_landing_a_commit_agree_on_and_when_it_was_captured::transaction_journal::RefFormat;
/// Borrowed and owned filesystem paths.
use std::path::{
    Path,
    PathBuf,
};

/// The most `packed-refs` bytes this check reads;
///  a bigger file is left to Git.
///  Exempt from a citation under `LQM` (class:
/// reader fallback):
/// a file,
/// chain or count past this bound makes the reader decline and real Git answer,
/// so a Git start is added and no result changes.
/// Classed once in `doc/planning/cli-git-shipped-limits-audit.md`,
/// "Exempt limits";
/// the coordinator's pick under the owner's delegation,
///  open to the owner's veto.
const PACKED_REFS_LIMIT: u64 = 64 * 1024 * 1024;

/// What:
///  The paths `git rev-parse --verify <name>` looks at for a loose entry,
///  in Git's order.
/// Why:
///   Git's lookup rules try the name itself (a pseudoref in the worktree's Git directory),
///  then `refs/`,
/// `refs/tags/`,
/// `refs/heads/`,
/// `refs/remotes/` and `refs/remotes/<name>/HEAD` in the common directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// [join(gitDir, name), join(commonDir, 'refs', name), join(commonDir, 'refs/tags', name), ...]
/// ```
fn lookup_paths(
    layout: &RefFilesLayout<'_>,
    name: &str,
) -> Vec<PathBuf> {
    return vec![
        layout.git_dir.join(name),
        layout.common_dir.join(format!("refs/{name}")),
        layout.common_dir.join(format!("refs/tags/{name}")),
        layout.common_dir.join(format!("refs/heads/{name}")),
        layout.common_dir.join(format!("refs/remotes/{name}")),
        layout.common_dir.join(format!("refs/remotes/{name}/HEAD")),
    ];
}

/// What:
///  Whether something exists at `path`,
///  where anything but a clean "nothing here" counts as existing.
/// Why:
///   A link,
/// a directory,
/// a file of any content and an unreadable parent all send the caller to Git.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await lstat(path).then(() => true, (error) => error.code !== 'ENOENT')
/// ```
pub(super) fn something_is_at(path: &Path) -> bool {
    return match std::fs::symlink_metadata(path) {
        Ok(_) => true,
        Err(error) => error.kind() != std::io::ErrorKind::NotFound,
    };
}

/// What:
///  Whether the file at the path Git printed exists,
///  without following a final link.
///       `&[u8]` borrows the path bytes.
/// Why:
///   Git itself tests these head files with `lstat`,
///  so a dangling link counts as present here too,
///  and the ref-storage reader already answers the same question one `Path` at a time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const exists = (path: Buffer) => { const found = pathFromGitBytes(path); return found !== undefined && somethingIsAt(found); };
/// ```
pub(crate) fn head_file_exists(path: &[u8]) -> bool {
    // `match` unpacks "a path or nothing": empty bytes are not a path.
    return match path_from_git_bytes(path) {
        Some(found) => something_is_at(found.as_path()),
        None => false,
    };
}

/// What:
///  The bytes of `packed-refs`,
///  nothing when there is no such file,
///  or `None` when the file cannot be read as a whole.
/// Why:
///   A missing `packed-refs` holds no ref;
///  an unreadable or oversized one is not proof of anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await readFile(join(commonDir, 'packed-refs')).catch((e) => (e.code === 'ENOENT' ? Buffer.alloc(0) : undefined))
/// ```
fn packed_refs_bytes(common_dir: &Path) -> Option<Vec<u8>> {
    let path: PathBuf = common_dir.join("packed-refs");
    let metadata: std::fs::Metadata = match std::fs::metadata(&path) {
        Ok(found) => found,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Some(Vec::new()),
        Err(_) => return None,
    };
    if !metadata.is_file() || metadata.len() > PACKED_REFS_LIMIT {
        return None;
    }
    return match std::fs::read(&path) {
        Ok(bytes) => Some(bytes),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Some(Vec::new()),
        Err(_) => None,
    };
}

/// What:
///  Whether `needle` occurs anywhere in `haystack`.
/// Why:
///   Any occurrence of the marker's name in `packed-refs` is a hit,
///  a superset of the lines that name one of the lookup spellings;
///  the extra hits only cost a Git process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// haystack.includes(needle)
/// ```
fn contains_bytes(
    haystack: &[u8],
    needle: &[u8],
) -> bool {
    if needle.is_empty() {
        return true;
    }
    for window in haystack.windows(needle.len()) {
        if window == needle {
            return true;
        }
    }
    return false;
}

/// What:
///  For each name,
/// whether a marker of that name may exist:
///  `false` is proof that `git rev-parse --verify --quiet <name>` exits non-zero.
/// Why:
///   The files backend resolves a name only through a loose entry at one of six paths
///  or a line of `packed-refs`;
/// reftable storage and anything unreadable answer "maybe".
///
/// In TS you'd write (pseudocode):
/// ```ts
/// names.map((name) => layout.refFormat !== 'files' || maybePresent(layout, name))
/// ```
pub fn markers_maybe_present(
    layout: &RefFilesLayout<'_>,
    names: &[&str],
) -> Vec<bool> {
    // A `files://<folder>` store is still the files format, so the variable is asked beside the format.
    if layout.ref_format != RefFormat::Files || environment_names_another_store() {
        return vec![true; names.len()];
    }
    let packed: Option<Vec<u8>> = packed_refs_bytes(layout.common_dir);
    let mut answers: Vec<bool> = Vec::with_capacity(names.len());
    for name in names {
        let mut loose: bool = false;
        for path in lookup_paths(layout, name) {
            if something_is_at(path.as_path()) {
                loose = true;
                break;
            }
        }
        let packed_hit: bool = match &packed {
            Some(bytes) => contains_bytes(bytes.as_slice(), name.as_bytes()),
            None => true,
        };
        answers.push(loose || packed_hit);
    }
    return answers;
}

/// Sequencer marker controls stay out of the release executable.
#[cfg(test)]
#[path = "sequencer_marker_tests.rs"]
mod tests;
