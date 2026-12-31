//! What:
//!  Node POSIX `path.join` and `path.relative` results for the mover's path helpers.
//! Why:
//!  The TypeScript path rules call `node:path`,
//!  and the shared crate `monochromatic-fs-path` holds the one rule for `.` and `..`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { dirname, join, relative } from 'node:path';
//! ```

/// What:
///  `join` concatenates path parts and normalizes the result as Node's `path.posix.join` does.
/// Why:
///  The mover's path helpers build paths from a root and fixed segments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'monochromatic-fs-path';
/// ```
use monochromatic_fs_path::join;

/// What:
///  `relative` names the path from one path to another as Node's `path.posix.relative` does.
/// Why:
///  The mover's path helpers compare paths relative to a folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { relative } from 'monochromatic-fs-path';
/// ```
use monochromatic_fs_path::relative;

/// Join path parts with Node's POSIX `path.join` rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join('/repo/package/git-policy/cli', 'src', 'native');
/// ```
pub fn node_join(parts: &[&str]) -> String {
    // What: `join(parts)` delegates the Node join rule to the shared crate.
    // Why:  One definition keeps a trailing slash the way Node keeps it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return join(...parts);
    // ```
    return join(parts);
}

/// Compute Node's POSIX `path.relative` result between two paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// relative('/repo/package/git-policy/cli/src/a/uses', '/repo/package/git-policy/cli/src/b');
/// relative('native/parent', 'native/parent/child');
/// ```
pub fn node_relative(
    from: &str,
    to: &str,
) -> String {
    // What: `from_absolute` records whether the starting path begins with a slash.
    // Why:  The mixed-kind branch below compares it with the destination's kind.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fromAbsolute = from.startsWith('/');
    // ```
    let from_absolute: bool = from.starts_with('/');
    // What: `to_absolute` records whether the destination path begins with a slash.
    // Why:  A mixed absolute and relative pair is handled before the shared rule.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const toAbsolute = to.startsWith('/');
    // ```
    let to_absolute: bool = to.starts_with('/');
    // What: When one path is absolute and the other is not, Node resolves the
    // relative one against the process directory, which this pure helper
    // cannot know; the mover's own calls always share the same kind.
    // Why:  The existing answer stays for the mixed pair.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (fromAbsolute !== toAbsolute) return to;
    // ```
    if from_absolute != to_absolute {
        // What: `to.to_owned()` copies the destination text into an owned string.
        // Why:  The pure helper answers the destination unchanged for a mixed pair.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return to;
        // ```
        return to.to_owned();
    }
    // What: `relative(from, to)` delegates the same-kind Node relative rule to the shared crate.
    // Why:  One definition folds both paths before comparing their segments.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return relative(from, to);
    // ```
    return relative(from, to);
}
