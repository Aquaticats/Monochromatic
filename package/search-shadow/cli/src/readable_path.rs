//! What:
//! One path written as text for a person to read,
//! with every byte that is not valid UTF-8 kept as its own `\xHH` escape.
//! Why:
//! `Path::display` writes each byte that is not valid UTF-8 as the replacement character,
//! so a line built from it names a different file than the one the program handled
//! (issue 6783:
//! the line said the links went into `linkdir` plus a replacement character).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // readable-path.ts
//! export function readablePath(path: Buffer): string { ... }
//! ```

/// Imports `Path`,
/// the borrowed path type that holds a list of bytes (its sibling `PathBuf` owns them).
use std::path::Path;

/// What:
/// `pub fn readable_path(path: &Path) -> String` takes a borrowed path and returns owned text that names the same
/// file.
/// A path whose bytes are all valid UTF-8 is written exactly as `Path::display` writes it (no quotes,
/// no escapes),
/// so a message about an ordinary directory reads as it always did.
/// Any other path is written the way Rust prints a value for a programmer:
/// surrounded by quotes,
/// with each byte that is not valid UTF-8 as `\xHH` and each backslash doubled,
/// which is what the standard library's own debug form does.
/// `String` and not `&str` because the escaped form is built at run time (its sibling `&str` would have to be
/// borrowed from something that already exists).
/// Why:
/// The `link` command must name the directory argument it could not use in a way that says which bytes it meant,
/// so the person can see whether the byte or a different name is the problem.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function readablePath(path: Buffer): string {
///   if (isValidUtf8(path)) return path.toString('utf8');
///   return quoteAndEscapeBytes(path);
/// }
/// ```
pub fn readable_path(path: &Path) -> String {
    // What:     `path.to_str()` answers `Some(text)` when every byte of the path is valid UTF-8 and `None` when at
    // least one is not.
    // Why:      An ordinary path keeps exactly the text it had before this function existed; only a path that cannot
    // be written as text takes the quoted, escaped form.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (isValidUtf8(path)) { return path.toString('utf8'); }
    // ```
    if path.to_str().is_some() {
        // What:     `path.display().to_string()` renders the path with the standard library's display form and
        // `.to_string()` makes an owned copy of that text.
        // Why:      That is the text every other message in this crate already uses for an ordinary path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return path.toString('utf8');
        // ```
        return path.display().to_string();
    }

    // What:     `format!("{path:?}")` builds the text with the path's debug form: quotes around it, `\xHH` for a byte
    // that is not valid UTF-8, and `\\` where the name really holds a backslash.
    // Why:      The quotes and the doubled backslash make the text unambiguous, so a reader can tell the byte `0xFF`
    // from a name that literally spells `\xFF`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `"${path.toString('latin1').replace(/[\\"]/g, (c) => `\\${c}`)}"`; // each byte the same way
    // ```
    return format!("{path:?}");
}
