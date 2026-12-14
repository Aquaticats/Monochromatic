//! What:
//! The path one line of a process's map table names,
//! and that path without the text the kernel appends to a file already unlinked.
//! Why:
//! A library a version installed is mapped into a program's memory without a descriptor naming it,
//! so the map table is the only place that use shows;
//! the kernel writes five fields and then the path,
//! and a path whose file was already unlinked ends with a suffix the directory it stood in must not be judged by.
//! A caller imports from `what_the_running_processes_hold` and never from this file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-path-a-map-line-names.ts
//! function thePathAMappedLineNames(line: string): string | undefined;
//! function withoutTheDeletedSuffix(target: string): string;
//! ```

/// Imports the borrowed path type both functions answer and take.
/// Why:
/// The path a line names is borrowed from the text the read took,
/// so nothing here copies a line the machine prints.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string;
/// ```
use std::path::Path;

/// What:
/// The text the kernel appends to a path whose file has already been unlinked.
/// Why:
/// A program reading a file the version no longer holds still stands in its directory,
/// and the directory is what a removal takes,
/// so the suffix is dropped before a path is compared.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_DELETED_SUFFIX = ' (deleted)';
/// ```
pub(super) const THE_DELETED_SUFFIX: &str = " (deleted)";

/// What:
/// The path one line of a process's map table names,
/// or nothing when the line names no file.
/// Why:
/// The kernel writes five fields and then the mapped path,
/// which is the rest of the line and may hold spaces of its own,
/// so the five fields are counted and the rest is taken whole.
/// The inode field is padded to a column (`/proc/self/maps`),
/// so the path begins after whitespace the fields do not account for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function thePathAMappedLineNames(line: string): string | undefined {
///   const rest = line.split(' ').slice(5).join(' ').trim();
///   if (!rest.startsWith('/')) return undefined;
///   return rest;
/// }
/// ```
pub(super) fn the_path_a_mapped_line_names(line: &str) -> Option<&Path> {
    // What: the text after the five fields of the line, which begins with the mapped path or with nothing.
    // Why: `splitn` keeps the sixth piece whole, so a path holding a space is not cut in two.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rest = line.split(' ').slice(5).join(' ').trim();
    // ```
    let rest: &str = line.splitn(6, ' ').nth(5)?.trim();
    // What: whether that text is a path at all.
    // Why: a range nothing was mapped from names `[heap]` or nothing, and a path this tool cares about is absolute.
    if !rest.starts_with('/') {
        return None;
    }
    // What: the path itself, borrowed from the line this read took.
    // Why: the caller drops the kernel's suffix from it and asks whether it lies under the toolchain root.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return rest;
    // ```
    return Some(Path::new(rest));
}

/// What:
/// The path a record names,
/// without the text the kernel appends to a target whose file is already unlinked.
/// Why:
/// A program reading a file the version no longer holds still stands in the version's directory,
/// and the directory is what a removal takes,
/// so the suffix must not decide whether the path is inside it.
/// A target that is not text is used as it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const withoutTheDeletedSuffix = (target: string) => target.endsWith(' (deleted)') ? target.slice(0, -' (deleted)'.length) : target;
/// ```
pub(super) fn without_the_deleted_suffix(target: &Path) -> &Path {
    let Some(text) = target.to_str() else {
        return target;
    };
    return match text.strip_suffix(THE_DELETED_SUFFIX) {
        Some(stripped) => Path::new(stripped),
        None => target,
    };
}
