//! What:
//!     The text of each stdout record and each stderr failure line.
//! Why:
//!     Escaping and column order belong in one place,
//!     so every line is one record and names its path.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function lineFor(path: string, resolution: FsIdResolution): string;
//! export function errorLineFor(path: string, error: FsIdError): string;
//! export function writeErrorLineFor(stream: string, error: Error): string;
//! ```

/// What:
///     The two escaping helpers.
/// Why:
///     Paths and reasons need the same one-line escaping.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { escapedPath, escapedText } from './text_escaping.ts';
/// ```
use crate::text_escaping::{
    escaped_path,
    escaped_text,
};
/// What:
///     The library's answer and error types.
/// Why:
///     The lines print their fields and nothing else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FsIdError, type FsIdResolution } from '@monochromatic-dev/fs-id-core';
/// ```
use monochromatic_fs_id::{
    FsIdError,
    FsIdResolution,
};
/// What:
///     `Error` is the system's write error type.
/// Why:
///     A failed stdout write is reported with its own message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `Error`.
/// ```
use std::io::Error;
/// What:
///     `Path` is a borrowed path.
///     Its sibling `PathBuf` owns one.
/// Why:
///     Each line names the path as the user gave it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A plain string.
/// ```
use std::path::Path;

/// What:
///     One stdout record:
///     the escaped path as given,
///     a tab,
///     the identity,
///     a tab,
///     `stable` or `runtime`,
///     a tab,
///     and the escaped reason or an empty field.
/// Why:
///     A path on every line keeps line N paired with argument N even after a failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lineFor(path: string, resolution: FsIdResolution): string {
///   return `${escapedPath(path)}\t${resolution.value}\t${resolution.isStable ? 'stable' : 'runtime'}\t${escapedText(resolution.reason ?? '')}`;
/// }
/// ```
pub(crate) fn line_for(
    path: &Path,
    resolution: FsIdResolution,
) -> String {
    let escaped: String = escaped_path(path);
    // Whether the identity survives a reboot is read before the fields are moved out.
    let stability: &str = if resolution.is_stable() {
        "stable"
    } else {
        "runtime"
    };
    // `unwrap_or_default` gives an empty text when there is no reason.
    let reason: String = resolution.reason.unwrap_or_default();
    // The reason is escaped too, so its own line breaks stay in one field.
    let escaped_reason: String = escaped_text(&reason);
    return format!(
        "{escaped}\t{}\t{stability}\t{escaped_reason}",
        resolution.value
    );
}

/// What:
///     One stderr failure line naming the path once,
///     with the path and the error text escaped.
/// Why:
///     The library error names the path for some failures already,
///     and a caller must still see exactly one path and one line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function errorLineFor(path: string, error: FsIdError): string {
///   switch (error.kind) { ... } // path is written once for every arm
/// }
/// ```
pub(crate) fn error_line_for(
    path: &Path,
    error: &FsIdError,
) -> String {
    let escaped: String = escaped_path(path);
    // `match` picks the failure kind and names its fields.
    match error {
        FsIdError::Path {
            source,
            ..
        } => {
            // `to_string` prints the system error's own message.
            let detail: String = escaped_text(&source.to_string());
            return format!("fs-id: cannot read the path {escaped}: {detail}");
        }
        FsIdError::UnsupportedOperatingSystem(_) => {
            let detail: String = escaped_text(&error.to_string());
            return format!("fs-id: {escaped}: {detail}");
        }
        FsIdError::Unresolved {
            stable_failure,
            runtime_failure,
            ..
        } => {
            let stable: String = escaped_text(stable_failure);
            let runtime: String = escaped_text(runtime_failure);
            return format!(
                "fs-id: cannot tell which filesystem holds {escaped}: {stable}; {runtime}"
            );
        }
    }
}

/// What:
///     One stderr line for a write error on an output stream,
///     with the stream name and the system message escaped.
/// Why:
///     A full disk or another write failure is reported once with a failing status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeErrorLineFor(stream: string, error: Error): string {
///   return `fs-id: cannot write ${stream}: ${escapedText(String(error))}`;
/// }
/// ```
pub(crate) fn write_error_line_for(
    stream: &str,
    error: &Error,
) -> String {
    let detail: String = escaped_text(&error.to_string());
    return format!("fs-id: cannot write {stream}: {detail}");
}
