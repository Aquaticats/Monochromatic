//! What:
//!     how a message of a tree removal names an entry,
//!     and a step's failure worded with that name.
//! Why:
//!     The walk names a path only when it has something to say about it,
//!     so a removal that succeeds builds none.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export class Describe { path(): string }
//! export function failedAt<T>(outcome: () => T, shown: Describe, what: string): T
//! ```

/// Import the borrowed and owned spellings of a name.
/// What:
///     `OsStr` is a borrowed name and `OsString` an owned one,
/// each as the operating system spells it,
/// which need not be text
///     (the siblings are `&str` and `String`).
/// Why:
///     File names are what a removal is about.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a name is a string
/// ```
use std::ffi::{
    OsStr,
    OsString,
};
/// Import the two path types.
/// What:
///     `Path` is a borrowed path and `PathBuf` an owned,
/// growable one.
/// Why:
///     A message names a path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// How a message names an entry:
/// built only when a message is made,
/// so a removal that succeeds builds no path.
#[derive(Clone, Copy)]
pub(super) struct Describe<'a> {
    /// The path of the top of the tree being removed.
    top: &'a Path,
    /// The names below the top that lead to the directory the message is about.
    names: &'a [OsString],
    /// One more name below those,
    /// when the message is about an entry of that directory.
    entry: Option<&'a OsStr>,
}

impl<'a> Describe<'a> {
    /// The description of the directory reached from `top` by `names`.
    pub(super) fn new(
        top: &'a Path,
        names: &'a [OsString],
    ) -> Self {
        return Self {
            top,
            names,
            entry: None,
        };
    }

    /// The description of the entry `entry` of the directory this one names.
    pub(super) fn with_entry(
        self,
        entry: &'a OsStr,
    ) -> Self {
        return Self {
            entry: Some(entry),
            ..self
        };
    }

    /// The path the message names;
    /// it is joined only when a message is made.
    pub(super) fn path(&self) -> PathBuf {
        let mut path: PathBuf = self.top.to_path_buf();
        for part in self.names {
            path.push(part);
        }
        if let Some(entry) = self.entry {
            path.push(entry);
        }
        return path;
    }
}

/// What:
///  A step's outcome with a failure turned into the message `<path> <what> (<error>)`,
/// the path made only on a failure.
/// Why:
///   Every step of the removal words its refusal this way,
/// and a named function stands where a closure would capture the path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function failedAt<T>(outcome: () => T, shown: Describe, what: string): T { try { return outcome(); } catch (error) { throw `${shown.path()} ${what} (${error})`; } }
/// ```
pub(super) fn failed_at<T>(
    outcome: std::io::Result<T>,
    shown: &Describe<'_>,
    what: &str,
) -> Result<T, String> {
    return match outcome {
        Ok(value) => Ok(value),
        Err(error) => Err(format!("{} {what} ({error})", shown.path().display())),
    };
}
