//! What:
//!  Whether the worktree a binding record names is gone:
//!  its slot folder and its Git registration both.
//! Why:
//!  The commit service settles a proof-refused clone only then,
//!  and `doctor` words what a person can do by the same answer,
//!  so the two ask one function.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const gone = theWorktreeIsGone(record);
//! ```

/// The record that names the two paths.
use super::binding_record::BindingRecord;
/// Import the types that carry a path's exact bytes.
/// What:
///     `OsStr` is borrowed text as the operating system holds it,
///     the sibling of the always-UTF-8 `str`.
///     `OsStrExt` adds `from_bytes` on Unix,
///     and `as _` brings it in without a name.
/// Why:
///     A recorded path is looked at without decoding it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `fs.lstatSync(buffer)`.
/// ```
use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt as _;
/// Import the borrowed path type.
/// What:
///     `Path` is a borrowed filesystem path;
///     its owned sibling is `PathBuf`.
/// Why:
///     The bytes are viewed as a path for the one look.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: paths are strings.
/// ```
use std::path::Path;

/// What:
///     Whether the path these bytes name is known to be absent.
///     `&[u8]` is a borrowed run of raw bytes,
///     not `&str`,
///     which must be UTF-8 text.
///     `OsStr::from_bytes` views the bytes as the operating system's text without decoding them,
///     and `Path::new` views that text as a path.
/// Why:
///     The record keeps a path's exact bytes,
///     so nothing has to be decoded or guessed.
///     Only `NotFound` is absence:
///     any other error leaves the worktree not known gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function onePathIsGone(bytes: Buffer): boolean
/// ```
fn one_path_is_gone(bytes: &[u8]) -> bool {
    // `symlink_metadata` asks about the name itself and follows no link there.
    // `match` takes each variant of the answer apart.
    return match std::fs::symlink_metadata(Path::new(OsStr::from_bytes(bytes))) {
        Ok(_found) => false,
        Err(error) => error.kind() == std::io::ErrorKind::NotFound,
    };
}

/// What:
///     Whether the slot folder and the Git registration are both gone.
///     `.as_deref()` views `Option<Vec<u8>>` as `Option<&[u8]>`,
///     and `.is_none_or(...)` is true for "none recorded" or when the function answers true.
/// Why:
///     A record with no registration has none left to look for;
///     a recorded one must be seen to be absent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return onePathIsGone(record.slot) && (record.registration === undefined || onePathIsGone(record.registration));
/// ```
pub(crate) fn the_worktree_is_gone(record: &BindingRecord) -> bool {
    // `&` lends the recorded bytes without copying them.
    return one_path_is_gone(&record.slot)
        && record.registration.as_deref().is_none_or(one_path_is_gone);
}
