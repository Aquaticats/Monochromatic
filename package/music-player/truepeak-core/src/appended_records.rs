//! A file of appended records shared by the two music players (behind `service`).
//!
//! The file holds either facts about tracks or the listening state,
//!  each record carries its own XXH3-64 checksum,
//!  and the start carries the format version.

/// Import the operating system string type for exact file-name parsing.
/// What:
///     `OsStr` is the borrowed operating-system file-name type,
///     whose bytes on Unix need not be valid UTF-8.
/// Why:
///     A directory listing hands file names as `OsStr`,
///     and the parser must refuse non-UTF-8 names rather than panic.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { OsStr } from "node:os";
/// ```
use std::ffi::OsStr;

/// The two kinds of file the module names.
/// What:
///     `This` names the two files one installation writes:
///     `Facts` for track facts and `ListeningState` for the last track and position.
/// Why:
///     The same format carries both files,
/// and each name must identify its kind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FileKind = "facts" | "listeningState";
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileKind {
    /// The file holding facts about the tracks.
    Facts,
    /// The file holding the last track and its position.
    ListeningState,
}

/// The three fields a valid file name carries.
/// What:
///     `ParsedFileName` holds the kind,
/// the installation's random number,
///     and the file's number read from an exact file name.
/// Why:
///     The caller gets all three values in one result without parsing the name twice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ParsedFileName = { kind: FileKind; installationNumber: bigint; fileNumber: bigint };
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ParsedFileName {
    /// The kind the name's token spells.
    pub kind: FileKind,
    /// The installation's random number.
    pub installation_number: u64,
    /// The file's own number.
    pub file_number: u64,
}

/// What:
///     `pub fn file_name(...) -> String` builds the exact final name of one cache file.
/// Why:
///     Both apps must agree on one spelling so each reads the other's files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fileName(kind: FileKind, installationNumber: bigint, fileNumber: bigint): string { ... }
/// ```
pub fn file_name(
    _kind: FileKind,
    _installation_number: u64,
    _file_number: u64,
) -> String {
    return String::new();
}

/// What:
///     `pub fn parse_file_name(...) -> Option<ParsedFileName>` reads an exact final name.
/// Why:
///     Sync conflict copies and temporary names must be ignored rather than mistaken for cache files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseFileName(name: OsStr): ParsedFileName | undefined { ... }
/// ```
pub fn parse_file_name(_name: &OsStr) -> Option<ParsedFileName> {
    return None;
}

/// The unit tests of the appended-record file.
#[cfg(test)]
#[path = "appended_records_tests.rs"]
mod tests;
