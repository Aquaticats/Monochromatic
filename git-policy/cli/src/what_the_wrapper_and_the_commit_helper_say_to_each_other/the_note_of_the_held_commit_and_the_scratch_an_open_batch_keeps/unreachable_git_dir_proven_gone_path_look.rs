//! What:
//!  What one question about a path answered,
//!  the nearest directory above a path that is there,
//!  and whether a directory holds nothing at all.
//! Why:
//!  The proof that a Git directory is gone reads what a missing path still shows,
//!  and these are the path questions it asks.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const nearest = nearestLookedAt(gitDir);
//! const empty = isEmptyDirectory(nearest.at);
//! ```

use std::path::{
    Path,
    PathBuf,
};

/// What:
///  What one question about a path answered.
/// Why:
///   Only a name that is not there says the path is gone.
/// A directory this process may not search answers every question below it with an access error,
/// and the repository behind it is then invisible,
/// not absent:
/// reading that answer as absence would delete a live repository's plans.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Look = { there: { directory: boolean } } | { absent: true } | { unknown: true };
/// ```
pub(super) enum Look {
    /// The path is there,
    /// and whether it is a directory.
    There {
        /// Whether the filesystem said the path is a directory.
        directory: bool,
    },
    /// Nothing is there under that name.
    Absent,
    /// The filesystem answered with nothing about whether the name is there.
    Unknown,
}

/// What one question about `path` answered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const look = (p) => { try { return { there: { directory: statSync(p).isDirectory() } }; } catch (e) { return e.code === 'ENOENT' ? { absent: true } : { unknown: true }; } };
/// ```
pub(super) fn look(path: &Path) -> Look {
    return match std::fs::metadata(path) {
        Ok(found) => Look::There {
            directory: found.is_dir(),
        },
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Look::Absent,
        Err(_unanswered) => Look::Unknown,
    };
}

/// What:
///  What the walk up from a path found:
///  the nearest directory that is there,
///  that nothing above the path is,
///  or that a question on the way was not answered.
/// Why:
///   The proof reads the first directory above the missing part that is there,
/// and which one it is decides the answer;
/// a walk that was not answered at one step has not seen the whole path,
/// so it says nothing about what the path was.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Nearest = { at: string } | { nothing: true } | { unknown: true };
/// ```
pub(super) enum Nearest {
    /// The nearest directory that is there.
    At(PathBuf),
    /// Nothing above the path is there.
    Nothing,
    /// A question on the way was not answered.
    Unknown,
}

/// What:
///  The nearest directory above `path`,
///  and `path` itself,
///  that is there.
/// Why:
///   A question that was not answered stops the walk:
/// a directory above it that refused the search hides everything below it,
/// and reading past that refusal would name a directory the path is not under.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const nearestLookedAt = (p) => [p, ...ancestors(p)].reduce(...) // { at } | { nothing } | { unknown }
/// ```
pub(super) fn nearest_looked_at(path: &Path) -> Nearest {
    for candidate in path.ancestors() {
        match look(candidate) {
            Look::There {
                directory: true,
            } => return Nearest::At(candidate.to_path_buf()),
            Look::Unknown => return Nearest::Unknown,
            Look::There {
                directory: false,
            }
            | Look::Absent => {}
        }
    }
    return Nearest::Nothing;
}

/// What:
///  Whether a directory holds nothing at all,
///  and why the question was not answered.
/// Why:
///   An empty directory may be a mount point waiting for its drive,
/// and one whose entries could not be listed is not known to hold the other entries of a directory a repository
///  was deleted from.
///   The error is given back rather than taken for "holds something".
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isEmpty = (dir) => readdirSync(dir).length === 0; // throws when it cannot be read
/// ```
pub(super) fn is_empty_directory(path: &Path) -> std::io::Result<bool> {
    let mut listing: std::fs::ReadDir = std::fs::read_dir(path)?;
    return Ok(listing.next().is_none());
}
