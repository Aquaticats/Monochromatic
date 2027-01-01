//! The pins of one workspace:
//! read from its folder and written down,
//! or taken from what was written down when the folder cannot be read (issue 7268)

/// What:
///     `PinScan` is what one walk over the pin files has found so far.
/// Why:
///     A workspace is read into one of its own,
///     so what it found can be kept or put aside whole.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PinScan } from '../pin-scan.ts'
/// ```
use super::super::PinScan;
/// What:
///     The three walks over a workspace:
///     its own pin files,
///     those of its members and those of the folders above it.
/// Why:
///     A workspace is read by all three.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { pinsIn, pinsInFoldersAbove, pinsInMemberDirectories } from '../pin-sources.ts'
/// ```
use super::{
    pins_in,
    pins_in_ancestors_of,
    pins_in_folders_above,
    pins_in_member_directories,
};
/// What:
///     `absence_of` says whether a path is there,
///     gone,
///     or possibly on a file system that is not mounted,
///     and `confirmed_gone` whether it is gone for certain.
/// Why:
///     They decide between reading a folder,
///     standing in for it and forgetting it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { absenceOf, confirmedGone } from '../../../lean-mounts.ts'
/// ```
use crate::lean_mounts::{
    absence_of,
    confirmed_gone,
};
/// What:
///     The record of what a workspace pinned:
///     its states,
///     its path,
///     and the calls that read,
///     write and drop it.
/// Why:
///     This file decides when each happens.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { dropPinRecord, readPinRecord, recordFile, writePinRecord } from '../../../lean-remembered-pins.ts'
/// ```
use crate::lean_remembered_pins::{
    PinRecord,
    drop_pin_record,
    read_pin_record,
    record_file,
    write_pin_record,
};
/// What:
///     `read_remembered` is the list of remembered workspaces.
/// Why:
///     A line about a workspace that keeps every nightly names its entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readRemembered } from '../../../lean-remembered-workspaces.ts'
/// ```
use crate::lean_remembered_workspaces::read_remembered;
/// What:
///     `HashSet` is a set,
///     `Path` a borrowed path,
///     `PathBuf` an owned one and `fs` the file system module.
/// Why:
///     Each workspace is read once,
///     and a folder is asked whether it can be listed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as fs from 'node:fs'
/// type Path = string
/// ```
use std::{
    collections::HashSet,
    fs,
    path::{
        Path,
        PathBuf,
    },
};

/// What:
///     `fn pins_of_workspace(root: &Path, seen: &mut HashSet<PathBuf>, pins: &mut PinScan)` takes the pins of one workspace,
///     once for each workspace of a pass.
///     `&mut` arguments are lent so this function may add to them.
/// Why:
///     A workspace is named by the ledgers of its build folders and by the list of remembered workspaces,
///     and a checkout with forty keyed folders would otherwise have its lock read forty times.
///     A read without a failure is written down.
///     A folder that cannot be read is stood in for by what was written down,
///     and by nothing else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pinsOfWorkspace(root: string, seen: Set<string>, pins: PinScan): void
/// ```
pub(super) fn pins_of_workspace(
    root: &Path,
    seen: &mut HashSet<PathBuf>,
    pins: &mut PinScan,
) {
    if !seen.insert(root.to_path_buf()) {
        return;
    }
    // What:
    //     `apart()` answers an empty scan with the same deadline and state directory.
    //     `mut` says the next call adds to it.
    // Why:
    //     What this workspace gives, failures included, is judged before it joins the pass.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const own = pins.apart()
    // ```
    let mut own: PinScan = pins.apart();
    read_the_workspace(root, &mut own);
    settle(root, own, pins);
}

/// What:
///     `fn pins_of_checkout(checkout, seen, pins)` takes the pins of one registered checkout:
///     its own,
///     those of its members and the `rust-toolchain` files of every folder above it.
///     `&mut` arguments are lent so this function may add to them.
/// Why:
///     A registered checkout that cannot be read,
///     such as a worktree removed while a run judges,
///     is stood in for by its record as any other workspace is,
///     so the folders above it are read here and not apart from it.
///     It claims its place in `seen`,
///     so a ledger or an entry that names it reads it no second time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pinsOfCheckout(checkout: string, seen: Set<string>, pins: PinScan): void
/// ```
pub(in crate::lean_rustup_toolchains) fn pins_of_checkout(
    checkout: &Path,
    seen: &mut HashSet<PathBuf>,
    pins: &mut PinScan,
) {
    // `insert` answers false for a path the set already holds.
    if !seen.insert(checkout.to_path_buf()) {
        return;
    }
    let mut own: PinScan = pins.apart();
    pins_in(checkout, &mut own);
    if !own.out_of_time() {
        pins_in_member_directories(checkout, &mut own);
    }
    if !own.out_of_time() {
        pins_in_ancestors_of(checkout, &mut own);
    }
    settle(checkout, own, pins);
}

/// What:
///     `settle` decides what becomes of what one workspace or checkout gave.
///     `own: PinScan` is handed over for good.
/// Why:
///     A gone one loses its record,
///     a whole read is written down,
///     and a failed one may be stood in for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function settle(root: string, own: PinScan, pins: PinScan): void
/// ```
fn settle(
    root: &Path,
    mut own: PinScan,
    pins: &mut PinScan,
) {
    // A workspace confirmed gone pins nothing: its record ends, and what the folders above it gave stays in the pass.
    if confirmed_gone(root) {
        if let (Some(state), true) = (&pins.state, pins.writes_records) {
            drop_pin_record(state, root);
        }
        pins.absorb(own);
        return;
    }
    // Only a read with no failure and no deadline is what the workspace pins. A partial one is never written down.
    if own.is_whole() {
        remember(root, &mut own);
        pins.absorb(own);
        return;
    }
    stand_in(root, own, pins);
}

/// What:
///     Reads every pin file a build in one workspace could have read.
///     `pins_in` reads the lock,
///     the environment record and the two `rust-toolchain` names,
///     which are the four pins a registered checkout has.
/// Why:
///     The only pin of an unregistered clone is its lock or its environment record,
///     and reading only the two file names
///     retired its nightly and removed its tree (High 2 of the second-pass read of `0.1.5-alpha.24`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readTheWorkspace(root: string, pins: PinScan): void
/// ```
fn read_the_workspace(
    root: &Path,
    pins: &mut PinScan,
) {
    pins_in(root, pins);
    if pins.out_of_time() {
        return;
    }
    pins_in_member_directories(root, pins);
    if pins.out_of_time() {
        return;
    }
    pins_in_folders_above(root, pins);
}

/// What:
///     Writes down what a whole read of a workspace found.
/// Why:
///     A dry run writes nothing,
///     and a record that cannot be written is counted for one line of the pass.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function remember(root: string, own: PinScan): void
/// ```
fn remember(
    root: &Path,
    own: &mut PinScan,
) {
    // What:
    //     `let (Some(state), true) = (...) else` goes on only when there is a state directory and the pass may write.
    //     `&own.state` lends it.
    // Why:
    //     Without either there is nothing to write.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (own.state === undefined || !own.writesRecords) return
    // ```
    let (Some(state), true) = (&own.state, own.writes_records) else {
        return;
    };
    // What:
    //     `iter().cloned().collect()` copies the names out of the set into a list.
    // Why:
    //     The record takes a list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const names = [...own.result.names]
    // ```
    let names: Vec<String> = own.result.names.iter().cloned().collect();
    if let Err(why) = write_pin_record(state, root, &names) {
        own.unwritten.push(format!("{}: {why}", root.display()));
    }
}

/// What:
///     Why the folder of a workspace cannot be read,
///     or nothing when it can.
///     `Option<String>` is that reason or `None`.
/// Why:
///     A workspace whose folder is there and can be listed is not stood in for:
///     a pin file in it that cannot be read keeps every dated nightly,
///     as it always did.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whyUnreadable(root: string): string | undefined
/// ```
fn why_unreadable(root: &Path) -> Option<String> {
    // What:
    //     `why_not_confirmed()` answers `Some(reason)` when the absence may be a file system that is not mounted.
    // Why:
    //     That is a folder whose files are not the ones a build reads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reason = absenceOf(root).whyNotConfirmed(); if (reason) return reason
    // ```
    if let Some(why) = absence_of(root).why_not_confirmed() {
        return Some(why);
    }
    // `match` answers `None` for a folder that was listed, and the failure as text in `Some(...)` for one that was not.
    // `next().is_none()` asks the listing for its first entry and answers true when there is none.
    // A folder that holds nothing is what an unmounted file system leaves, which is how the pin reader judges it too.
    return match fs::read_dir(root) {
        Ok(mut listing) => match listing.next() {
            None => Some(String::from("it holds nothing")),
            Some(_entry) => None,
        },
        Err(error) => Some(error.to_string()),
    };
}

/// What:
///     Settles a workspace whose read had a failure.
/// Why:
///     With a whole record of a folder that cannot be read,
///     the record is the answer and the failures are put aside.
///     Without one the failures stay,
///     so every dated nightly is kept,
///     and a line names the workspace.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function standIn(root: string, own: PinScan, pins: PinScan): void
/// ```
fn stand_in(
    root: &Path,
    own: PinScan,
    pins: &mut PinScan,
) {
    // `let ... else` takes the reason out of `Some(why)`, and runs the block when the folder can be read.
    // A read the deadline cut needs no case of its own: the pass checks its deadline again after the workspaces and says so then.
    let Some(why) = why_unreadable(root) else {
        pins.absorb(own);
        return;
    };
    // What:
    //     `clone()` copies the path out of `pins`, so `pins` can be changed while it is used.
    // Why:
    //     The record is read from the state directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const state = pins.state
    // ```
    let Some(state) = pins.state.clone() else {
        pins.absorb(own);
        return;
    };
    match read_pin_record(&state, root) {
        PinRecord::Read(names) => {
            let record: PathBuf = record_file(&state, root);
            for name in &names {
                pins.result.add_from(name, &record);
            }
            // What:
            //     `join(", ")` puts the names into one text with commas between them.
            // Why:
            //     One line says which workspace keeps which nightly, and why.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const kept = names.length === 0 ? '...' : names.join(', ')
            // ```
            let held: String = if names.is_empty() {
                String::from("it pinned no dated nightly, so none is kept on its account")
            } else {
                format!("it keeps {}, which it pinned", names.join(", "))
            };
            pins.notes.push(format!(
                "  workspace {} cannot be read: {held} when a pass last read it whole ({}): {why}",
                root.display(),
                record.display()
            ));
        }
        PinRecord::Absent => {
            pins.notes.push(keeps_every_nightly(
                &state,
                root,
                "no pass has written down what it pins",
                &why,
            ));
            pins.absorb(own);
        }
        PinRecord::Damaged(damage) => {
            let what: String = format!(
                "the record of what it pinned, {}, is damaged ({damage})",
                record_file(&state, root).display()
            );
            pins.notes
                .push(keeps_every_nightly(&state, root, &what, &why));
            pins.absorb(own);
        }
    }
}

/// What:
///     The line about a workspace that cannot be read and has no record to stand in for it.
/// Why:
///     It names the workspace and says how the keeping ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function keepsEveryNightly(state: string, root: string, what: string, why: string): string
/// ```
fn keeps_every_nightly(
    state: &Path,
    root: &Path,
    what: &str,
    why: &str,
) -> String {
    // What:
    //     `mut` allows the text to be changed, and `String::new()` is empty text.
    //     `for entry in ...entries` walks the entries of the list, and `push_str` appends to the text.
    // Why:
    //     A person who knows the workspace will not come back removes this file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const entry of entries) if (entry.workspace === root) remove += ...
    // ```
    let mut remove: String = String::new();
    for entry in read_remembered(Some(state)).entries {
        if entry.workspace == root {
            remove.push_str(&format!(
                ", or, if it will never come back, until its entry {} is removed and no build folder names it",
                entry.file.display()
            ));
        }
    }
    return format!(
        "  workspace {} cannot be read and {what}, so every dated nightly is kept until its folder is read again or is confirmed gone{remove}: {why}",
        root.display()
    );
}
