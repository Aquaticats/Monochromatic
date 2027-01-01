//! What:
//!     Turns bytes of a Linux or macOS record into the operating system's text.
//! Why:
//!     Both readers need it,
//!     and it differs on the computer a test runs on.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const osText = (bytes: Uint8Array): Buffer => Buffer.from(bytes);
//! ```

/// What:
///     `OsString` is owned text in the operating system's form.
/// Why:
///     It is what the records hold.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A `Buffer`.
/// ```
use std::ffi::OsString;

/// What:
///     `Vec<u8>` is an owned list of bytes,
///     like `Uint8Array`;
///     `from_vec` takes it over without looking at it.
///     `OsStringExt` is the trait that adds `from_vec`,
///     on Unix only.
/// Why:
///     Every byte of a path must survive.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return Buffer.from(bytes);
/// ```
#[cfg(unix)]
pub(crate) fn os_text(bytes: Vec<u8>) -> OsString {
    return std::os::unix::ffi::OsStringExt::from_vec(bytes);
}

/// Windows holds 16-bit text,
/// so bytes that are not UTF-8 are replaced.
/// Only a test that plays Linux or macOS on Windows comes here.
#[cfg(not(unix))]
pub(crate) fn os_text(bytes: Vec<u8>) -> OsString {
    // `from_utf8_lossy` puts a replacement mark where the bytes are not Unicode;
    // `&` lends the bytes to it, and `into_owned` gives a text of its own.
    return OsString::from(String::from_utf8_lossy(&bytes).into_owned());
}
