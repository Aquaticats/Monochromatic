//! What:
//!  The small text and path tests the evidence about a foreign `index.lock` reads:
//!  whether an error means a path does not exist,
//!  and the bounded first characters of a malformed Git lock PID file.
//! Why:
//!  `read_lock_metadata` and `read_pid_file_evidence` both treat a missing path alike,
//!  and a malformed PID file is quoted only up to a fixed display cap
//!  so a broken record never floods a message.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const isMissing = (e: NodeJS.ErrnoException) => e.code === "ENOENT" || e.code === "ENOTDIR";
//! const quotedPrefix = (text: string) => [...text].slice(0, 64).join("");
//! ```

/// Longest PID file text quoted in evidence,
///  in UTF-16 code units for ASCII text.
///  Exempt from a citation under `LQM` (class:
/// display cap):
/// it limits how much text a message,
/// log field or record names,
/// and no command result or duration depends on it.
/// Classed once in `doc/planning/cli-git-shipped-limits- audit.md`,
/// "Exempt limits";
/// the coordinator's pick under the owner's delegation,
/// open to the owner's veto.
const QUOTED_TEXT_LIMIT: usize = 64;
/// What:
///  Whether an error means the path does not exist.
/// Why:
///   `isMissing`:
///  `ENOENT` and `ENOTDIR`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error.code === 'ENOENT' || error.code === 'ENOTDIR'
/// ```
pub(crate) fn is_missing(error: &std::io::Error) -> bool {
    return matches!(
        error.kind(),
        std::io::ErrorKind::NotFound | std::io::ErrorKind::NotADirectory
    );
}
/// What:
///  The first characters of a text,
///  as `slice(0, 64)` keeps them.
/// Why:
///   A malformed PID file is quoted,
///  not dumped whole.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.slice(0, 64)
/// ```
pub(crate) fn quoted_prefix(text: &str) -> String {
    let mut prefix: String = String::new();
    let mut units: usize = 0;
    for character in text.chars() {
        units += character.len_utf16();
        if units > QUOTED_TEXT_LIMIT {
            break;
        }
        prefix.push(character);
    }
    return prefix;
}
