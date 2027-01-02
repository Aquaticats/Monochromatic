//! What:
//!  Exact repository path bytes as the operating system takes them,
//!  and as text for messages.
//! Why:
//!  Git allows any bytes in a file name.
//!  The commit path keeps a path as `Vec<u8>` from Git's listing to Git's next argument,
//!  so a name that is not UTF-8 reaches Git unchanged;
//!  only a message for a person shows the text with replacement characters.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const argument = Buffer.from(bytes); const shown = bytes.toString('utf8');
//! ```

/// Operating-system strings that carry raw path bytes to and from commands.
use std::ffi::{
    OsStr,
    OsString,
};
/// A path whose bytes a check reads without turning it into text.
use std::path::Path;

/// What:
///  Raw path bytes as an operating-system string for a command line or a file name.
///  `&[u8]` borrows the bytes;
///  the result owns a copy.
/// Why:
///   A Git path is bytes,
///  and only the platform decides how to pass them on:
///  Unix takes them as they are,
///  other platforms have text names,
/// so the text with replacement characters is the closest name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Buffer.from(bytes)
/// ```
pub fn os_from_path_bytes(bytes: &[u8]) -> OsString {
    #[cfg(unix)]
    {
        /// The Unix conversion from raw bytes.
        use std::os::unix::ffi::OsStringExt;
        return OsString::from_vec(bytes.to_vec());
    }
    // UNTESTED ON WINDOWS: no gate compiles or runs this branch (the crate does not build for Windows; README, Requirements).
    #[cfg(not(unix))]
    {
        return OsString::from(String::from_utf8_lossy(bytes).into_owned());
    }
}

/// What:
///  The bytes of an operating-system path,
/// so a check or a writer can look at the name Git listed instead of a spelling of it.
///  `&[u8]` borrows from `path`.
/// Why:
///   A file name is bytes,
/// and only the properties of those bytes say whether a name is plain or where it leads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Buffer.from(path)
/// ```
pub fn path_bytes_of(path: &Path) -> &[u8] {
    /// The Unix extension that lends a path its raw bytes.
    use std::os::unix::ffi::OsStrExt;
    return path.as_os_str().as_bytes();
}

/// What:
///  The bytes of one command-line argument,
/// so a token that is a value (a message,
/// a message file's name) reaches Git as it was typed.
///  `&[u8]` borrows from `argument`.
/// Why:
///   An argument is bytes and not text:
/// a commit message or a file name the person typed may hold a byte that is not UTF-8,
///  and a spelling with replacement characters names another message and another file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Buffer.from(argument)
/// ```
pub fn argument_bytes(argument: &OsStr) -> &[u8] {
    // The encoded form is the operating system's own bytes on Unix and the one reversible form elsewhere.
    return argument.as_encoded_bytes();
}

/// What:
///  Whether Git writes one byte of a path as an escape rather than as itself:
///  a control byte,
///  the delete character,
///  a double quote,
///  a backslash,
///  or a byte above 0x7f.
/// Why:
///   Git quotes a path that holds one of these and leaves every other byte alone
///  (`quote_c_style_counted` in `quote.c` of Git 2.56.1),
///  so this is the question the quoting below asks of each byte.
///  The siblings a reader might expect are the characters Git lets through:
///  a space,
///  a colon,
///  `#`,
///  `~` and the rest of printable ASCII,
///  which no escape covers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const needsQuoting = (byte: number): boolean => byte < 0x20 || byte === 0x7f || byte === 0x22 || byte === 0x5c || byte >= 0x80;
/// ```
fn an_escape_is_needed(byte: u8) -> bool {
    return byte < 0x20 || byte == 0x7f || byte == b'"' || byte == b'\\' || !byte.is_ascii();
}

/// What:
///  A path's bytes as Git writes a path into a message that is read by line:
///  the bytes themselves when nothing needs an escape,
///  otherwise inside double quotes with Git's own C escapes.
/// Why:
///   A commit message is read by line and cleaned by a mode that drops commentary,
///  so a name holding a line feed would split the line it sits in and a part of the name would then read as a
///  comment or as the scissors line;
///  Git's quoting is the form a reader already knows from `git ls-tree` and `git diff`,
///  and it keeps every path on the line that names it.
///  `core.quotePath` is taken as on,
///  which is Git's default,
///  and never from the person's configuration:
///  the same merge then writes the same bytes into its message wherever it runs.
///  A `String` is the destination because a message is text;
///  its sibling `Vec<u8>` would hold the path's own bytes,
///  which cannot be shown to a reader at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const quotedPathText = (bytes: Buffer): string => bytes.some(needsQuoting) ? `"${bytes.map(escape_one).join('')}"` : bytes.toString('ascii');
/// ```
pub fn quoted_path_text(bytes: &[u8]) -> String {
    let mut quoting_needed: bool = false;
    for byte in bytes {
        if an_escape_is_needed(*byte) {
            quoting_needed = true;
            break;
        }
    }
    if !quoting_needed {
        // `.into_owned()` copies the borrowed text only when a byte was replaced, and here none was.
        return String::from_utf8_lossy(bytes).into_owned();
    }
    // The quoted form, built one byte at a time.
    let mut quoted: String = String::with_capacity(bytes.len() + 2);
    quoted.push('"');
    for byte in bytes {
        // What: the escape Git writes for this byte, when it writes one at all.
        // Why:  The seven named escapes are the control bytes Git names, and every other byte it escapes is written
        //       as three octal digits.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const escape = byte === 0x0a ? '\\n' : needsQuoting(byte) ? `\\${byte.toString(8).padStart(3, '0')}` : String.fromCharCode(byte);
        // ```
        let escape: Option<&'static str> = match byte {
            0x07 => Some("\\a"),
            0x08 => Some("\\b"),
            b'\t' => Some("\\t"),
            b'\n' => Some("\\n"),
            0x0b => Some("\\v"),
            0x0c => Some("\\f"),
            b'\r' => Some("\\r"),
            b'"' => Some("\\\""),
            b'\\' => Some("\\\\"),
            _ => None,
        };
        if let Some(written) = escape {
            quoted.push_str(written);
        } else if an_escape_is_needed(*byte) {
            quoted.push_str(format!("\\{value:03o}", value = byte).as_str());
        } else {
            quoted.push(char::from(*byte));
        }
    }
    quoted.push('"');
    return quoted;
}

/// What:
///  The readable text of path bytes for a message,
///  with each invalid sequence replaced by U+FFFD.
/// Why:
///   Messages are text,
///  and the exact bytes travel in the field next to them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// bytes.toString('utf8')
/// ```
pub fn path_message_text(bytes: &[u8]) -> String {
    // `.into_owned()` copies the borrowed text only when no replacement was needed.
    return String::from_utf8_lossy(bytes).into_owned();
}

/// Conversion controls stay out of the release executable.
#[cfg(test)]
#[path = "paths_as_exact_bytes_tests.rs"]
mod tests;
