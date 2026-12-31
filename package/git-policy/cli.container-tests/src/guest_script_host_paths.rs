//! What:
//!  Node POSIX path joining and base-name lookup for host-side guest logs.
//! Why:
//!  The TypeScript helpers build host log paths with `node:path` `join` and `basename`;
//!  Rust's `Path::join` replaces the path on an absolute second part and keeps `..`,
//!  so the captured host paths need the POSIX rules.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! path.posix.join(...parts);
//! path.posix.basename(value);
//! ```

/// What:
///  `join` concatenates path parts and normalizes the result as Node's `path.posix.join` does.
/// Why:
///  The guest script host paths are built with `node:path.join`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'monochromatic-fs-path';
/// ```
use monochromatic_fs_path::join;

/// What:
///  `basename` takes the last component of a path as Node's `path.posix.basename` does.
/// Why:
///  The guest script host paths take a host file's last component as Node spells it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { basename } from 'monochromatic-fs-path';
/// ```
use monochromatic_fs_path::basename;

/// Join parts with POSIX `node:path` rules.
///
/// Empty parts are ignored,
/// a leading slash makes the result absolute,
/// `.` and `..` segments are resolved,
/// an empty result is `.` for a relative path,
/// and a trailing slash is kept as Node keeps it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { posix } from 'node:path';
/// posix.join(...parts);
/// ```
pub fn join_posix(parts: &[String]) -> String {
    // What: `borrowed_parts` holds a borrowed `&str` view of each owned input part.
    // Why:  The shared crate joins borrowed text slices without taking ownership.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const borrowed = parts.map((part) => String(part));
    // ```
    let mut borrowed_parts: Vec<&str> = Vec::new();
    for part in parts {
        // What: `part.as_str()` borrows one owned part as `&str`.
        // Why:  The shared join accepts a slice of borrowed text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // borrowed.push(part);
        // ```
        borrowed_parts.push(part.as_str());
    }
    // What: `join(borrowed_parts.as_slice())` delegates the Node join rule to the shared crate.
    // Why:  One definition keeps the trailing slash and dot-segment answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return join(...borrowed);
    // ```
    return join(borrowed_parts.as_slice());
}

/// The last POSIX path component,
/// or empty text for a root or empty path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { posix } from 'node:path';
/// posix.basename(value);
/// ```
pub fn basename_posix(value: &str) -> String {
    return basename(value).to_owned();
}
