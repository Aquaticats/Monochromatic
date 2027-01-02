#![allow(dead_code)]
//! What:
//!     Snapshots a host sandbox's state folder without the call log.
//! Why:
//!     These helpers stood as copies in the tests of this package and are kept here once.

/// Import a type the helpers in this module use.
use crate::Sandbox;
/// Import a type the helpers in this module use.
use crate::snapshotting_a_folder::walk_entries;

/// Snapshot the stand-in state folder without the call log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stateSnapshot = (sandbox) => folderSnapshot(sandbox.state).filter(([path]) => path !== 'calls.jsonl');
/// ```
pub(crate) fn state_snapshot(sandbox: &Sandbox) -> Vec<(String, bool, Vec<u8>)> {
    let mut entries: Vec<(String, bool, Vec<u8>)> = Vec::new();
    walk_entries(
        sandbox.state.as_path(),
        sandbox.state.as_path(),
        &mut entries,
    );
    entries.retain(|(path, _, _)| return path != "calls.jsonl");
    return entries;
}
