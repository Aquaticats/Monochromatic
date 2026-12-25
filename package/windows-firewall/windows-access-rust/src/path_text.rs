//! What:
//!     Plain-text conversion between ordinary Windows paths and the `\\?\` verbatim form.
//! Why:
//!     Long paths on Windows need the verbatim prefix for filesystem calls,
//!     while a firewall rule's program path must never carry that prefix.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function verbatimPathText(path: string): string
//! export function plainPathText(path: string): string
//! ```

/// What:
///     `VERBATIM_PREFIX` is the four characters `\\?\` that tell Windows to skip path parsing.
///     `&str` is borrowed text baked into the program;
///     `String` would allocate a copy each time.
/// Why:
///     Both conversions compare against this documented prefix instead of repeating it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const VERBATIM_PREFIX = "\\\\?\\";
/// ```
const VERBATIM_PREFIX: &str = r"\\?\";

/// What:
///     `VERBATIM_UNC_PREFIX` is `\\?\UNC\`,
///     the verbatim spelling of a network path.
///     Its sibling `VERBATIM_PREFIX` covers drive-letter paths.
/// Why:
///     A network path needs `\\server\share` put back,
///     not a relative path starting with `UNC`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const VERBATIM_UNC_PREFIX = "\\\\?\\UNC\\";
/// ```
const VERBATIM_UNC_PREFIX: &str = r"\\?\UNC\";

/// What:
///     `is_absolute_windows_path` says whether text starts with a drive letter and slash
///     or with two backslashes.
///     `bool` has only true and false;
///     its sibling `Option` would need a reason for absence.
/// Why:
///     The verbatim prefix is valid only on an absolute path,
///     because skipping path parsing leaves nothing to resolve a relative path against.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isAbsoluteWindowsPath(text: string): boolean
/// ```
pub fn is_absolute_windows_path(text: &str) -> bool {
    if text.starts_with(r"\\") {
        return true;
    }
    // `as_bytes()` borrows the text as bytes so the drive-letter check touches ASCII only.
    let bytes: &[u8] = text.as_bytes();
    if bytes.len() < 3 {
        return false;
    }
    let has_drive: bool = bytes[0].is_ascii_alphabetic() && bytes[1] == b':';
    let has_slash: bool = bytes[2] == b'\\' || bytes[2] == b'/';
    return has_drive && has_slash;
}

/// What:
///     `verbatim_path_text` adds the `\\?\` prefix to an absolute Windows path
///     and writes its forward slashes as backslashes,
///     or returns it unchanged when it is relative or already verbatim.
///     It returns owned `String` rather than `&str` because the prefix makes a new value.
/// Why:
///     Filesystem calls on a deep tree need the verbatim form to pass the 260-character limit.
///     Windows takes `/` for a separator in an ordinary path,
///     but looks for a file with that character in its name behind the prefix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function verbatimPathText(path: string): string
/// ```
pub fn verbatim_path_text(path: &str) -> String {
    if path.starts_with(VERBATIM_PREFIX) {
        return path.to_string();
    }
    if !is_absolute_windows_path(path) {
        return path.to_string();
    }
    // `replace` returns a new owned String; no Windows file name can hold a `/`, so none is lost.
    let backslashes: String = path.replace('/', r"\");
    if let Some(rest) = backslashes.strip_prefix(r"\\") {
        // `format!` builds the UNC verbatim spelling in an owned String.
        return format!("{VERBATIM_UNC_PREFIX}{rest}");
    }
    return format!("{VERBATIM_PREFIX}{backslashes}");
}

/// What:
///     `plain_path_text` removes a `\\?\` or `\\?\UNC\` prefix,
///     giving the ordinary Win32 path a person sees and a firewall rule stores.
/// Why:
///     A firewall rule naming a verbatim path looks right in Windows and never matches traffic.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function plainPathText(path: string): string
/// ```
pub fn plain_path_text(path: &str) -> String {
    if let Some(rest) = path.strip_prefix(VERBATIM_UNC_PREFIX) {
        // `format!` puts the two leading backslashes of a network path back.
        return format!(r"\\{rest}");
    }
    if let Some(rest) = path.strip_prefix(VERBATIM_PREFIX) {
        return rest.to_string();
    }
    return path.to_string();
}

/// What:
///     `mod tests` declares `src/path_text_tests.rs` as this file's sidecar test module,
///     wired in only while tests are built through `#[cfg(test)]`.
/// Why:
///     Its controls round-trip drive and network paths through verbatim form and leave relative and already-verbatim paths unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `path_text_tests.rs` beside `path_text.rs`.
/// ```
#[cfg(test)]
#[path = "path_text_tests.rs"]
mod tests;
