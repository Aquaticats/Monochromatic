//! What:
//!  The names under a worktree's Git directory that hold the bytes a clean displaced:
//! the lock file's own name,
//! the directory those copies live in,
//! the suffix of a file staged on its way back into the worktree,
//! and how the encoded name a caller builds of one lock's path is split into directory names the file system accepts.
//! Why:
//!   The copies must survive the worktree and stand apart from each other,
//! so one lock's path decides its own directory,
//! written as bytes so the name survives whatever the text encoding,
//! and every step that writes or looks for a copy reads these names and no other rule.
//!  This file encodes no path itself:
//!  the encoded name arrives as the caller's own value (`EncodedNameOfAPath`),
//!  because the plan's rule is that a library takes what it needs from the program as a value its caller hands it,
//!  and the decision for this helper says the same
//!  (`doc/planning/cli-git-source-layout-target-tree.md`,
//!  sections "Round 5's rest:
//!  five questions of the round that wrote its briefs,
//!  decided,
//!  and the rows measured" and "Round 5's rest:
//!  what the split's command counts,
//!  and what closes each part").
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const LOCK_FILE = 'Cargo.lock';
//! const DISPLACED_DIRECTORY = 'monochromatic-git-policy-cli-displaced-locks';
//! const STAGING_SUFFIX = 'restoring';
//! const copiesDirectory = (keptIn: string, encodedName: string) => string;
//! const aFreeStagingName = (copiesDirectory: string) => string;
//! ```

/// Import the borrowed and owned filesystem paths a name is made for.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  One path turned into the name a directory is made from:
///  the encoded name of a lock's path,
///  which the caller builds and this library splits into names the file system accepts.
///  `&Path` lends the path and `String` owns the answer,
///  whose siblings are `&str` (the caller's own text) and `PathBuf`
///  (a name that is a path);
///  the answer here is text,
///  because only the encoded bytes spell a path that is not text.
/// Why:
///  This library may build no hexadecimal text of a path,
///  so a repair is handed its caller's encoder as a value and takes the name from it,
///  the way it is handed the write its caller publishes private files with.
///  A function pointer is not a closure:
///  the caller hands one program's own function and no state of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type EncodedNameOfAPath = (path: string) => string;
/// ```
pub type EncodedNameOfAPath = fn(path: &Path) -> String;

/// The lock file beside a workspace's root manifest.
pub const LOCK_FILE: &str = "Cargo.lock";

/// The directory,
/// under the worktree's Git directory,
/// that holds the bytes a clean displaced.
pub const DISPLACED_DIRECTORY: &str = "monochromatic-git-policy-cli-displaced-locks";

/// The part of a staged file's name that says it is the checked-out lock on its way into the worktree,
/// and not one of the copies a read displaced.
pub(crate) const STAGING_SUFFIX: &str = "restoring";

/// The most bytes of one lock's encoded path that go into one directory name.
/// Why:
///   A file system refuses a name longer than 255 bytes,
/// and a worktree path of ordinary depth is longer than that once it is encoded,
///  so the text is split into names that each fit and that read back as one path when they are joined.
pub(super) const NAME_BYTES: usize = 200;

/// What:
///  The directory that holds the copies of one lock's displaced bytes.
/// Why:
///   The lock's own path decides the directory,
/// so two workspaces of one worktree never write over each other,
///  and the path survives as bytes whatever the text encoding of a name,
///  split into names the file system accepts because its encoded form is longer than one name may be.
///  The encoded name is the caller's,
///  so this file writes no path's bytes itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const dir = chunk(encodedName, 200).reduce((path, piece) => join(path, piece), join(keptIn, DISPLACED_DIRECTORY));
/// ```
pub(crate) fn copies_directory(
    kept_in: &Path,
    encoded_name: &str,
) -> PathBuf {
    let mut directory: PathBuf = kept_in.join(DISPLACED_DIRECTORY);
    for piece in encoded_name.as_bytes().chunks(NAME_BYTES) {
        directory = directory.join(String::from_utf8_lossy(piece).into_owned());
    }
    return directory;
}

/// What:
///  A name in the copies directory that no file holds,
///  for bytes a step stages there before they take the lock's place.
/// Why:
///   The names `Cargo.lock`,
/// `Cargo.lock.1`,
/// ... belong to the copies a reading displaced,
/// and a step that staged its bytes under one of them would hide a copy a person is told about.
///  The directory is the one the caller named,
///  so this file needs no lock's path to find it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (let step = 0; ; step += 1) { const name = step === 0 ? 'Cargo.lock.restoring' : `Cargo.lock.restoring.${step}`; if (!exists(join(copies, name))) return join(copies, name); }
/// ```
pub(super) fn a_free_staging_name(copies: &Path) -> PathBuf {
    for step in 0.. {
        let name: String = if step == 0 {
            format!("{LOCK_FILE}.{STAGING_SUFFIX}")
        } else {
            format!("{LOCK_FILE}.{STAGING_SUFFIX}.{step}")
        };
        let candidate: PathBuf = copies.join(name);
        if std::fs::symlink_metadata(candidate.as_path()).is_err() {
            return candidate;
        }
    }
    return copies.join(format!("{LOCK_FILE}.{STAGING_SUFFIX}"));
}
