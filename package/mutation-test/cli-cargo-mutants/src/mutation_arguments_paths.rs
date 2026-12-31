//! What:
//!  Node's POSIX path joining and resolution,
//!  matching Node's `path.posix`.
//! Why:
//!  The launcher resolves its default locations and flag paths without touching the filesystem,
//!  and the shared crate `monochromatic-fs-path` holds the one rule for `.` and `..`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { join, resolve } from 'node:path';
//! ```

/// What:
///  `join` concatenates path parts and normalizes the result as Node's `path.posix.join` does.
/// Why:
///  Launcher paths are built from a base directory and fixed segments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'monochromatic-fs-path';
/// ```
use monochromatic_fs_path::join;

/// What:
///  `resolve` resolves a path against an explicit working directory.
/// Why:
///  Launcher options resolve relative flag values without reading the process's current directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { resolve } from 'monochromatic-fs-path';
/// ```
use monochromatic_fs_path::resolve;

/// What:
///  `join_posix` joins path parts with `/` and normalizes the result as `path.posix.join` does.
///  Empty parts are skipped,
///  an all-empty call answers `.`,
///  and a trailing slash is kept as Node keeps it.
/// Why:
///  Default log,
///  temporary and limiter paths are built from a base directory and fixed segments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(...parts)
/// ```
pub fn join_posix(parts: &[&str]) -> String {
    // What: `join(parts)` delegates the whole Node join rule to the shared crate.
    // Why:  One definition of the dot and parent rule serves every Rust caller.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return join(...parts);
    // ```
    return join(parts);
}

/// What:
///  `resolve_posix` resolves one path against an explicit working directory,
///  as Node's `path.posix.resolve` does.
///  The result is an absolute path unless the working directory is relative.
/// Why:
///  Launcher options resolve relative flag values without reading the process's current directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// resolve(path)
/// ```
pub fn resolve_posix(
    working_directory: &str,
    path: &str,
) -> String {
    // What: `resolve(working_directory, path)` runs the shared Node resolve rule.
    // Why:  The shared crate holds the trailing slash and dot-segment answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return resolve(path);
    // ```
    return resolve(working_directory, path);
}
