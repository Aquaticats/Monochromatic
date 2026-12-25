//! The server's file page keeper record and the outcome of one pass.
//!
//! The record holds the server's paths,
//! the running helpers,
//! the intervals helpers hold or could not hold,
//! the files that cannot be held,
//! and the lines already written.

/// An ordered map.
/// What:
///     `BTreeMap` is Rust's ordered map from a key to a value.
///     Its sibling `HashMap` keeps no order.
/// Why:
///     Held and left-out ranges are looked up by file,
///     and ranges are yielded in priority order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `new Map()`.
/// ```
use std::collections::BTreeMap;
/// An ordered set.
/// What:
///     `BTreeSet` is Rust's ordered set.
/// Why:
///     Files that cannot be held and files already named in the log are remembered once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `new Set()`.
/// ```
use std::collections::BTreeSet;
/// An owned path.
/// What:
///     `PathBuf` owns its text.
///     Its sibling `Path` only borrows a path.
/// Why:
///     The keeper owns the helper program's path for the server's whole life.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a `string`.
/// ```
use std::path::PathBuf;
/// One started helper program and its pipes.
/// What:
///     `Helper` is a helper process the keeper started,
///     with its pipes and its remaining lock room.
/// Why:
///     The keeper record keeps the running helpers and drops them when the pass restarts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Helper } from './file_pages_helper_on_linux.ts';
/// ```
use crate::file_pages_helper::Helper;

/// What:
///     What one pass of the file page keeper did:
///     how many bytes this pass newly got held,
///     how many bytes helpers hold in all,
///     and how many helpers are running.
/// Why:
///     The pass summary line in the log states the helpers' answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HeldFilePagesOutcome = { newlyHeldBytes: number; totalHeldBytes: number; helperCount: number };
/// ```
pub(crate) struct HeldFilePagesOutcome {
    /// The bytes this pass got newly held.
    pub(crate) newly_held_bytes: u64,
    /// The bytes all helpers hold now.
    pub(crate) total_held_bytes: u64,
    /// The number of running helpers.
    pub(crate) helper_count: usize,
}

/// What:
///     The server's file page keeper:
///     the paths it finds files by,
///     its running helpers,
///     the ranges helpers already hold,
///     the ranges left out because a helper with room could not hold them,
///     the files that cannot be held,
///     and the lines it already wrote.
/// Why:
///     One record lives for the server's whole life and follows each closed window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class HeldFilePages { serverPid: number; serverProgram: string; clientProgram: string; helperProgram: string; helpers: Helper[]; held: Map<string, [number, number][]>; leftOut: Map<string, [number, number][]>; unholdable: Set<string>; reportedPaths: Set<string>; reportedShortfall: boolean; helperUnavailable: boolean; helperCapacity: number; }
/// ```
pub(crate) struct HeldFilePages {
    /// The server's process number,
    /// which names `/proc/<pid>/exe` for the server's own program file.
    pub(crate) server_pid: u32,
    /// The server program's path as `/proc/self/maps` writes it.
    pub(crate) server_program_path: String,
    /// The client program's path beside it.
    pub(crate) client_program_path: String,
    /// The helper program's path beside the server.
    pub(crate) helper_program: PathBuf,
    /// The running helpers.
    pub(crate) helpers: Vec<Helper>,
    /// The file offsets helpers hold,
    /// by the file's device and inode,
    /// as sorted non-overlapping intervals.
    pub(crate) held_intervals: BTreeMap<(u64, u64), Vec<(u64, u64)>>,
    /// File offsets a helper with room could not hold at all,
    /// by the file's device and inode,
    /// as sorted non-overlapping intervals.
    pub(crate) left_out_intervals: BTreeMap<(u64, u64), Vec<(u64, u64)>>,
    /// Files whose pages cannot be held because the path now names another file.
    pub(crate) unholdable: BTreeSet<(u64, u64)>,
    /// Paths already named in a log line about left-out pages.
    pub(crate) reported_paths: BTreeSet<String>,
    /// Whether the one shortfall line was written.
    pub(crate) reported_shortfall: bool,
    /// Whether the helper program was missing and no more starts are tried.
    pub(crate) helpers_unavailable: bool,
    /// How many bytes one helper can lock,
    /// read with `getrlimit`.
    pub(crate) helper_capacity: u64,
}
