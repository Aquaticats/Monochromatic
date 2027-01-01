//! One of this installation's numbered files as the writers know it.

/// Import the kind of a record file.
/// What:
///     `FileKind` says facts or listening state.
/// Why:
///     A slot tracks one kind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type FileKind } from "../appended_records";
/// ```
use crate::appended_records::FileKind;
/// Import the owned file name type.
/// What:
///     `OsString` is an owned file name in the system's own bytes;
/// its borrowed sibling is `&OsStr`.
/// Why:
///     A slot keeps the names it was told.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: string
/// ```
use std::ffi::OsString;

/// What:
/// `OwnFileSlot` is one of this installation's numbered files as opening found it.
/// Why:
/// later writes compare against its length and last record and choose its next number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OwnFileSlot = { kind: FileKind; fileNumber: bigint; nextFileNumber: bigint; length: bigint; lastRecord: Uint8Array; exists: boolean; forceRewrite: boolean; recordCount: bigint; protectedFiles: string[] };
/// ```
pub(crate) struct OwnFileSlot {
    /// Which kind of file this slot tracks.
    pub(crate) kind: FileKind,
    /// Number of the chosen current file,
    /// or zero when none exists.
    pub(crate) file_number: u64,
    /// Number the next new file of this kind will use.
    pub(crate) next_file_number: u64,
    /// Byte length of the current file.
    pub(crate) length: u64,
    /// Raw bytes of the current file's last record.
    pub(crate) last_record: Vec<u8>,
    /// Whether a readable current file exists.
    pub(crate) exists: bool,
    /// Whether the next write must create a new file instead of appending.
    pub(crate) force_rewrite: bool,
    /// Count of valid records in the current file.
    pub(crate) record_count: u64,
    /// Unreadable or newer own files that must be left in place.
    pub(crate) protected_files: Vec<OsString>,
    /// Name of the current file,
    /// when one exists.
    pub(crate) current_name: Option<OsString>,
    /// Whether this folder refused an addition that a whole new file then got through,
    /// so that every later write makes the file anew.
    pub(crate) takes_no_additions: bool,
}

/// What:
/// `fn empty_slot(kind: FileKind, next_file_number: u64) -> OwnFileSlot` builds a slot for no file.
/// Why:
/// a library without a cache starts with an absent slot and creates nothing by opening.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const emptySlot = (kind, next) => ({ kind, fileNumber: 0n, nextFileNumber: next, length: 0n, lastRecord: new Uint8Array(), exists: false, forceRewrite: false, recordCount: 0n, protectedFiles: [], currentName: undefined });
/// ```
pub(crate) fn empty_slot(
    kind: FileKind,
    next_file_number: u64,
) -> OwnFileSlot {
    return OwnFileSlot {
        kind,
        file_number: 0,
        next_file_number,
        length: 0,
        last_record: Vec::new(),
        exists: false,
        force_rewrite: false,
        record_count: 0,
        protected_files: Vec::new(),
        current_name: None,
        takes_no_additions: false,
    };
}
