//! What:
//! The pin reading of the workspaces written down before their build folder was taken.
//! Why:
//! It sits in a file of its own because `pin_sources.rs` has no code line left (`rust/max-lines`,
//! 300).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function pinsInRememberedWorkspaces(state: string | undefined, seen: Set<string>, pins: PinScan): void
//! ```

/// What:
/// `use super::{PinScan, pins_of_workspace};` imports the pin set and the reading of one workspace.
/// `super` is the file one level up.
/// Why:
/// A remembered workspace is read exactly as one a ledger names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PinScan, pinsOfWorkspace } from '../pin_sources.ts'
/// ```
use super::{
    PinScan,
    pins_of_workspace,
};
/// What:
/// `confirmed_gone` says whether a path that is not there is really gone.
/// Why:
/// Only such a workspace pins nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { confirmedGone } from '../../lean_mounts.ts'
/// ```
use crate::lean_mounts::confirmed_gone;
/// What:
/// `use crate::lean_remembered_workspaces::{Remembered, read_remembered};` imports the list of workspaces whose build folder
/// may have gone.
/// Why:
/// Their pin files are read like those a ledger leads to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Remembered, readRemembered } from '../lean_remembered_workspaces.ts'
/// ```
use crate::lean_remembered_workspaces::{
    Remembered,
    read_remembered,
};
/// What:
/// The set of workspace roots already read,
/// and the borrowed and owned path types.
/// Why:
/// One workspace is read once a pass.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const seen = new Set<string>()
/// ```
use std::{
    collections::HashSet,
    path::{
        Path,
        PathBuf,
    },
};

/// What:
/// `fn pins_in_remembered_workspaces(state: Option<&Path>, seen: &mut HashSet<PathBuf>, pins: &mut PinScan)` reads the pin
/// files of every workspace written down before its build folder was taken.
/// Why:
/// Such a workspace has no ledger left to name it,
/// and its nightly is in use while the workspace is there.
/// One that is confirmed gone pins nothing and is skipped;
/// one that may be on a file system that is not mounted is read,
/// and `pins_in` then keeps every dated nightly.
/// An entry that could not be read may name any workspace.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pinsInRememberedWorkspaces(state: string | undefined, seen: Set<string>, pins: PinScan): void
/// ```
pub(in crate::lean_rustup_toolchains) fn pins_in_remembered_workspaces(
    state: Option<&Path>,
    seen: &mut HashSet<PathBuf>,
    pins: &mut PinScan,
) {
    let remembered: Remembered = read_remembered(state);
    // What: `for (path, why) in &remembered.not_read` walks borrowed pairs.
    // Why: each one is named in the line that keeps every dated nightly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [path, why] of remembered.notRead) pins.notRead(path, why)
    // ```
    for (path, why) in &remembered.not_read {
        pins.result.not_read(
            path,
            &format!("the list of remembered workspaces was not read whole: {why}"),
        );
    }
    for entry in &remembered.entries {
        if pins.out_of_time() {
            return;
        }
        if confirmed_gone(&entry.workspace) {
            continue;
        }
        pins_of_workspace(&entry.workspace, seen, pins);
    }
}
