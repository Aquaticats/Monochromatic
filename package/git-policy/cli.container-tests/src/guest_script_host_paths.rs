//! What:
//!  Node POSIX path joining and base-name lookup for host-side guest logs.
//! Why:
//!  The TypeScript helpers build host log paths with `node:path` `join` and
//!  `basename`;
//!  Rust's `Path::join` replaces the path on an absolute second
//!  part and keeps `..`,
//!  so the captured host paths need the POSIX rules.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! path.posix.join(...parts);
//! path.posix.basename(value);
//! ```

/// Join parts with POSIX `node:path` rules.
///
/// Empty parts are ignored,
/// a leading slash makes the result absolute,
/// `.` and `..` segments are resolved,
/// and an empty result is `.` for a relative path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { posix } from 'node:path';
/// posix.join(...parts);
/// ```
pub fn join_posix(parts: &[String]) -> String {
    let mut joined: String = String::new();
    for part in parts {
        if part.is_empty() {
            continue;
        }
        if !joined.is_empty() {
            joined.push('/');
        }
        joined.push_str(part.as_str());
    }
    let absolute: bool = joined.starts_with('/');
    let mut segments: Vec<&str> = Vec::new();
    for segment in joined.split('/') {
        if segment.is_empty() || segment == "." {
            continue;
        }
        if segment == ".." {
            match segments.last() {
                Some(last) if *last != ".." => {
                    segments.pop();
                }
                Some(_) => {
                    if !absolute {
                        segments.push(segment);
                    }
                }
                None => {
                    if !absolute {
                        segments.push(segment);
                    }
                }
            }
            continue;
        }
        segments.push(segment);
    }
    let body: String = segments.join("/");
    if absolute {
        return format!("/{body}");
    }
    if body.is_empty() {
        return String::from(".");
    }
    return body;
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
    let trimmed: &str = value.trim_end_matches('/');
    if trimmed.is_empty() {
        return String::new();
    }
    match trimmed.rsplit_once('/') {
        Some((_, name)) => return name.to_owned(),
        None => return trimmed.to_owned(),
    }
}
