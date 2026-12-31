//! What:
//!  Node's `path.posix.resolve` rule against an explicit working directory.
//!  An absolute path replaces the working directory,
//!  a relative one is joined after it,
//!  and the result is normalized without a trailing slash except for the root.
//! Why:
//!  Callers that resolve option paths without reading the process's directory need Node's spelling.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { posix } from 'node:path';
//! posix.resolve(workingDirectory, path);
//! ```

/// What:
///  `normalize` folds the combined path before the trailing slash is removed.
/// Why:
///  Node's resolve normalizes its result with the same dot and parent rule as normalize.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { normalize } from './normalize.ts';
/// ```
use crate::normalize::normalize;

/// What:
///  `resolve` resolves `path` against `working_directory` as Node's `path.posix.resolve` does.
///  A `path` beginning with `/` replaces the working directory,
///  a relative one follows it,
///  and every trailing slash but the root's is removed.
/// Why:
///  The caller supplies the working directory so the answer is deterministic and reads no process state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { posix } from 'node:path';
/// posix.resolve('/foo', '../a'); // '/a'
/// ```
pub fn resolve(
    working_directory: &str,
    path: &str,
) -> String {
    // What: `combined` is the path text to normalize: the absolute path itself or cwd plus path.
    // Why:  Node's resolve replaces the base when the value starts with `/`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const combined = path.startsWith('/') ? path : `${workingDirectory}/${path}`;
    // ```
    let combined: String = if path.starts_with('/') {
        // What: `String::from(path)` copies the absolute path into an owned string.
        // Why:  The path is normalized from this owned text and borrows no caller string.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // String(path);
        // ```
        String::from(path)
    } else {
        // What: `String::from(working_directory)` starts the combined text from the base.
        // Why:  A relative path is resolved under the supplied working directory.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let joined = String(workingDirectory);
        // ```
        let mut joined: String = String::from(working_directory);
        // What: `joined.push('/')` puts one separator between the base and the path.
        // Why:  The normalization removes a duplicate separator either side already holds.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // joined += '/';
        // ```
        joined.push('/');
        // What: `joined.push_str(path)` appends the relative path text.
        // Why:  The base and the relative part form one path to normalize.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // joined += path;
        // ```
        joined.push_str(path);
        joined
    };
    // What: `normalized` is the folded path text.
    // Why:  Node's resolve normalizes the combined path before its trailing slash rule.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let normalized = normalize(combined);
    // ```
    let mut normalized: String = normalize(combined.as_str());
    // What: `normalized.len() > 1` keeps the root's own slash while more text remains.
    // Why:  Node's resolve removes every trailing slash except the one at `/`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (normalized.length > 1 && normalized.endsWith('/')) normalized = normalized.slice(0, -1);
    // ```
    while normalized.len() > 1 && normalized.ends_with('/') {
        // What: `normalized.pop()` drops the last character, which is a slash here.
        // Why:  Node answers a resolved path without its trailing separator.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // normalized = normalized.slice(0, -1);
        // ```
        normalized.pop();
    }
    return normalized;
}
