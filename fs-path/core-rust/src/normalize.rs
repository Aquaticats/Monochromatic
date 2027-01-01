//! What:
//!  Node's `path.posix.normalize` rule,
//!  on bytes and on text.
//! Why:
//!  Rust's `Path` keeps `..` and drops a trailing slash that Node keeps.
//!  A slash is one byte in UTF-8 and never part of another character,
//!  so the rule stands once,
//!  over bytes,
//!  and text goes through it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { posix } from 'node:path';
//! posix.normalize(path);
//! ```

/// What:
///  The segments of a path that are left when `.` vanishes and `..` removes the segment before it.
///  `'path` says that the segments are borrowed from the path.
/// Why:
///  A leading `..` of a relative path stays,
///  and one of an absolute path is dropped,
///  because nothing stands above the root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function keptSegments(path: string, isAbsolute: boolean): string[];
/// ```
fn kept_segments(
    path: &[u8],
    is_absolute: bool,
) -> Vec<&[u8]> {
    let mut kept: Vec<&[u8]> = Vec::new();
    for segment in path.split(is_slash) {
        if segment.is_empty() || segment == b"." {
            continue;
        }
        if segment != b".." {
            kept.push(segment);
        } else if kept.last().is_some_and(is_a_name) {
            kept.pop();
        } else if !is_absolute {
            kept.push(segment);
        }
    }
    return kept;
}

/// Whether one byte separates two segments,
/// in the form a split over bytes asks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isSlash = (byte: number) => byte === 47;
/// ```
fn is_slash(byte: &u8) -> bool {
    return *byte == b'/';
}

/// Whether a kept segment is a name,
/// which a following `..` removes,
/// and no `..` itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isAName = (segment: string) => segment !== '..';
/// ```
fn is_a_name(segment: &&[u8]) -> bool {
    return *segment != b"..";
}

/// What:
///  Fold a path given as bytes as `path.posix.normalize` folds text:
///  repeated slashes collapse,
///  one trailing slash stays when the path had one,
///  and a path that folds to nothing is `.`.
/// Why:
///  A name on Linux need not be UTF-8,
///  and every byte of it is kept.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node refuses a Buffer here with ERR_INVALID_ARG_TYPE.
/// posix.normalize(path);
/// ```
pub fn normalize_bytes(path: &[u8]) -> Vec<u8> {
    let is_absolute: bool = path.starts_with(b"/");
    let body: Vec<u8> = kept_segments(path, is_absolute).join(&b'/');
    let mut normal: Vec<u8> = Vec::with_capacity(path.len() + 1);
    if is_absolute {
        normal.push(b'/');
    } else if body.is_empty() {
        normal.push(b'.');
    }
    normal.extend_from_slice(body.as_slice());
    if path.ends_with(b"/") && normal != b"/" {
        normal.push(b'/');
    }
    return normal;
}

/// What:
///  Fold a path given as text as `path.posix.normalize` does.
/// Why:
///  The kept segments are whole pieces of valid text,
///  so the bytes the rule gives back are text again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// posix.normalize(path);
/// ```
pub fn normalize(path: &str) -> String {
    return String::from_utf8_lossy(normalize_bytes(path.as_bytes()).as_slice()).into_owned();
}
