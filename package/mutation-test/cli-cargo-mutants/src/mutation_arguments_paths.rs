//! What:
//!  Pure POSIX lexical path joining and resolution matching Node's `path.posix`.
//! Why:
//!  The launcher resolves its default locations and flag paths without touching the filesystem,
//!  and the Rust port keeps the working directory an explicit input.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { join, resolve } from 'node:path';
//! ```

/// What:
///  Join path parts with `/` and normalize the result.
///  `parts` is a borrowed slice (`&[&str]`,
///  sibling of `Vec<String>`);
///  empty parts are skipped as Node's `path.join` skips them.
/// Why:
///  Default log,
///  temporary and limiter paths are built from a base directory and fixed segments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(...parts)
/// ```
pub fn join_posix(parts: &[&str]) -> String {
    // What: `Option<String>` holds the combined text once at least one part was non-empty.
    // Why: Node's join skips empty arguments and returns `.` when every part is empty.
    let mut combined: Option<String> = None;
    // What: `*part` dereferences the borrowed string slice reference back to `&str`.
    // Why: The loop reads each part without taking ownership of the caller's slice.
    for part in parts {
        if part.is_empty() {
            continue;
        }
        // What: Match the optional accumulator to append with a slash or start fresh.
        // Why: The first non-empty part has no leading separator.
        match combined.as_mut() {
            Some(text) => {
                text.push('/');
                text.push_str(part);
            }
            None => {
                combined = Some(String::from(*part));
            }
        }
    }
    // What: `let Some(...) = ... else { ... }` binds the present value or runs the fallback.
    // Why: An all-empty join returns `.` just like Node's `path.join`.
    let Some(path_text) = combined else {
        return String::from(".");
    };
    return normalize_posix(path_text.as_str());
}

/// What:
///  Resolve one path against an explicit working directory and normalize it.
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
    // What: Start from the path itself when absolute, or from the injected working directory.
    // Why: Node's resolve replaces the base when the path begins with `/`.
    let combined: String = if path.starts_with('/') {
        String::from(path)
    } else {
        // What: Build `<working_directory>/<path>` in a new owned string.
        // Why: Normalization handles duplicate and trailing separators afterwards.
        let mut joined = String::from(working_directory);
        joined.push('/');
        joined.push_str(path);
        joined
    };
    let mut normalized: String = normalize_posix(combined.as_str());
    // What: `.pop()` removes a trailing separator while more than one character remains.
    // Why: Node's resolve removes a trailing slash except for the root `/`.
    while normalized.len() > 1 && normalized.ends_with('/') {
        normalized.pop();
    }
    return normalized;
}

/// What:
///  Collapse duplicate slashes,
///  drop `.` segments and fold `..` segments lexically.
/// Why:
///  Both join and resolve share Node's normalization rules for the recorded path outputs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// normalize(path)
/// ```
fn normalize_posix(path: &str) -> String {
    if path.is_empty() {
        return String::from(".");
    }
    let is_absolute: bool = path.starts_with('/');
    let trailing_separator: bool = path.ends_with('/');
    // What: `Vec<&str>` stores borrowed path segments (sibling of `Vec<String>`).
    // Why: It acts as the stack that pops a segment for each `..`.
    let mut segments: Vec<&str> = Vec::new();
    for part in path.split('/') {
        if part.is_empty() || part == "." {
            continue;
        }
        if part == ".." {
            // What: Look at the last kept segment to decide whether `..` can pop it.
            // Why: Relative paths keep leading `..` segments instead of escaping above the root.
            let can_pop: bool = match segments.last() {
                Some(last) => *last != "..",
                None => false,
            };
            if can_pop {
                segments.pop();
            } else if !is_absolute {
                segments.push("..");
            }
            continue;
        }
        segments.push(part);
    }
    // What: `.join("/")` reconnects the normalized segments with single slashes.
    // Why: Node's normalize output always uses one separator between segments.
    let joined: String = segments.join("/");
    if is_absolute {
        if joined.is_empty() {
            return String::from("/");
        }
        let mut absolute: String = format!("/{joined}");
        if trailing_separator {
            absolute.push('/');
        }
        return absolute;
    }
    if joined.is_empty() {
        if trailing_separator {
            return String::from("./");
        }
        return String::from(".");
    }
    let mut relative: String = joined;
    if trailing_separator {
        relative.push('/');
    }
    return relative;
}
