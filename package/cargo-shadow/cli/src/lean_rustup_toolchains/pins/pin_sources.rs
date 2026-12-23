//! What:
//! Which directories `lean run` reads a pin from,
//! and the names they pin.
//! Why:
//! rustup's walk starts at the directory the build runs in,
//! so a pin is read in the root of a registered checkout,
//! in every folder above one,
//! in the workspace a keyed folder's ledger names and in every folder above it,
//! and in rustup's own settings and its fallback settings file
//! (`doc/how-rustup-reads-a-pin-file.md`).
//! It sits in a file of its own because `src/lean_rustup_toolchains/pins.rs` has no code line left (`rust/max-lines`,
//! 300).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function pinsIn(checkout: string, pins: PinScan): void
//! export function pinsInAncestorsOf(checkout: string, pins: PinScan): void
//! export function pinsInWorkspacesOf(base: string, pins: PinScan): void
//! export function pinsOfSettings(text: string, pins: PinScan, file: string): void
//! ```

/// What:
/// `use super::{PinFileReading, PinForm, PinText, PinScan, pin_file_text, reading_of_rust_toolchain};` imports the reading of one
/// pin file and the pin set it fills.
/// Why:
/// Every function here reads one of the two file names or one of the three records and hands what it found to the same set.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PinScan, pinFileText, readingOfRustToolchain } from './pins.ts'
/// ```
use super::{
    PinFileReading,
    PinForm,
    PinScan,
    PinText,
    pin_file_text,
    reading_of_rust_toolchain,
};
/// What:
/// `use crate::constants::{TOOLCHAIN_ENVIRONMENT_NAME, TOOLCHAIN_LOCK_NAME};` imports the name the lock is read under and the name the
/// generated environment record is read under.
/// Why:
/// Every directory the pass reads has the same two files,
/// and each file has one name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TOOLCHAIN_ENVIRONMENT_NAME, TOOLCHAIN_LOCK_NAME } from '../constants.ts'
/// ```
use crate::constants::{
    TOOLCHAIN_ENVIRONMENT_NAME,
    TOOLCHAIN_LOCK_NAME,
};
/// What:
/// `use crate::lean_build_trees::{NotRead, directories_read};` imports the listing of a folder's subfolders that answers a folder it
/// could not list,
/// and that answer.
/// Why:
/// The keyed folders of the base are found by three listings of subfolders,
/// and a folder that is there and cannot be listed may hide the ledger of a workspace whose pin names any dated nightly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NotRead, directoriesRead } from '../lean_build_trees.ts'
/// ```
use crate::lean_build_trees::{
    NotRead,
    directories_read,
};
/// What:
/// `use crate::lean_keyed_folder::{KEYED_DIRECTORY, Ledger, read_ledger_answer};` imports the name of the folder the keyed build folders
/// are under and the answer the record that names their workspace gives.
/// Why:
/// rustup's walk starts at the workspace a keyed folder was made for,
/// and a record that is there and could not be read may hide the pin files of a workspace.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { KEYED_DIRECTORY, readLedgerAnswer } from '../lean_keyed_folder.ts'
/// ```
use crate::lean_keyed_folder::{
    KEYED_DIRECTORY,
    Ledger,
    read_ledger_answer,
};
/// What:
/// `use crate::lean_mounts::{Absence, absence_of};` imports the question whether the folder the ledgers live in may be a mount point
/// whose file system is not mounted.
/// Why:
/// An empty folder where the ledgers were read answers `NotFound` for every one of them,
/// and the nightlies only a ledger names would be retired on no evidence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { absenceOf } from '../lean_mounts.ts'
/// ```
use crate::lean_mounts::{
    Absence,
    absence_of,
    confirmed_gone,
};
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
/// `use crate::lean_rustup_toolchains::TOOLCHAIN_VARIABLE;` imports the variable a checkout's environment file names its toolchain
/// in.
/// Why:
/// The environment file is a pin of the same kind as a pin file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TOOLCHAIN_VARIABLE = 'RUSTUP_TOOLCHAIN'
/// ```
use crate::lean_rustup_toolchains::TOOLCHAIN_VARIABLE;
/// What:
/// `use std::collections::HashSet;` imports the set of workspace roots already read.
/// Why:
/// Every keyed folder of one workspace names the same root;
/// reading a lock,
/// two records and two pin files once per tree,
/// and every folder above that root,
/// were a cost the pass paid for nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const seen = new Set<string>()
/// ```
use std::collections::HashSet;
/// What:
/// `use std::path::{Path, PathBuf};` imports the borrowed and owned path types.
/// Why:
/// A directory that is read and the fallback settings file are both paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// What:
/// `use toml_edit::DocumentMut;` imports the reader of rustup's settings file.
/// Why:
/// rustup reads that file as TOML,
/// so this reader does too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parse } from 'smol-toml'
/// ```
use toml_edit::DocumentMut;

/// What:
/// `mod folders_above;` declares the two walks above a checkout and above a workspace a ledger names.
/// Why:
/// A folder above a workspace holds a pin file only in some of the walks,
/// and which ones is a subject of its own (`rust/max-lines`,
/// 300).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as foldersAbove from './pin_sources/folders_above.ts'
/// ```
mod folders_above;
/// Imports the two walks above a checkout and above a workspace a ledger names.
pub(in crate::lean_rustup_toolchains) use self::folders_above::{
    pins_in_ancestors_of,
    pins_in_folders_above,
};
/// What:
/// `mod workspace_members;` declares the reading of the directories a workspace's manifest names as members.
/// Why:
/// A build of a member runs in the member's directory,
/// so the pin files there are ones rustup reads and this pass must read too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as workspaceMembers from './workspace_members.ts'
/// ```
mod workspace_members;
/// Imports the pin reading of a workspace's member directories.
/// What:
/// `pub(crate) use self::workspace_members::pins_in_member_directories;` re-exports the member reading,
/// so `pins.rs` reads the member directories of a registered checkout too.
/// Why:
/// A registered checkout's own root is read for its four pin files,
/// and a build of one of its members runs in the member's directory,
/// which the pass reached only when a keyed folder's ledger named the checkout
/// (Medium 1 of the second-pass read of `0.1.5-alpha.25`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { pinsInMemberDirectories } from './workspace_members.ts'
/// ```
pub(crate) use self::workspace_members::pins_in_member_directories;

/// What:
/// `fn pins_in(checkout: &Path, pins: &mut PinScan)` adds the toolchain names a checkout pins,
/// and names every pin file it could not read.
/// Why:
/// A pin file that is there and cannot be read may name any nightly.
/// The lock and the environment record are each read under their one name,
/// so a checkout whose install wrote them keeps its pin and a file of any other name in the same folder names no toolchain.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pinsIn(checkout: string, pins: PinScan): void
/// ```
pub(super) fn pins_in(
    checkout: &Path,
    pins: &mut PinScan,
) {
    if pins.out_of_time() {
        return;
    }
    // What: a checkout whose whole folder is not confirmed gone is read before any of its pin files,
    // and the answer keeps every dated nightly.
    // Why: a checkout on a file system that is not mounted answers `NotFound` for its folder and for every pin file in it, so its lock
    // read as absent and the nightly it pins was retired
    // (Medium 2 of the second-pass read of `0.1.5-alpha.25`).
    // A file that is absent inside a folder that is there is read as absent, which is what a workspace with no pin of that kind is.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const absence = absenceOf(checkout); if (absence.kind === 'maybe-not-mounted') { pins.notRead(checkout, `the checkout is not confirmed gone, so its pin files were not read: ${whyNotConfirmed(absence)}`); return; }
    // ```
    if let not_confirmed @ Absence::MaybeNotMounted {
        ..
    } = absence_of(checkout)
    {
        let reason: String = pins.explain(&not_confirmed);
        pins.result.not_read(
            checkout,
            &format!(
                "the folder of this checkout is not confirmed gone, so the pin files in it were not read: {reason}"
            ),
        );
        return;
    }
    // What: `checkout.join(TOOLCHAIN_LOCK_NAME)` is the lock this checkout's install wrote.
    // Why: the lock has one name, so a file of another name in the same folder is not this repository's pin.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lock = join(checkout, TOOLCHAIN_LOCK_NAME);
    // ```
    let lock: PathBuf = checkout.join(TOOLCHAIN_LOCK_NAME);
    match pin_file_text(&lock, pins) {
        PinText::Absent => {}
        PinText::NotRead(why) => pins.result.not_read(&lock, &why),
        PinText::Text(text) => match serde_json::from_str::<serde_json::Value>(&text) {
            Ok(value) => {
                if let Some(version) = value
                    .pointer("/tools/rust/version")
                    .and_then(serde_json::Value::as_str)
                {
                    pins.result.add_from(version, &lock);
                }
            }
            Err(error) => pins.result.not_read(&lock, &error.to_string()),
        },
    }
    // What: `checkout.join(".cache").join(TOOLCHAIN_ENVIRONMENT_NAME)` is the generated environment record, read the same way.
    // Why: the record names the toolchain the checkout's own builds run under, and a half-written one is a file this pass could not
    // read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const environmentFile = join(checkout, '.cache', TOOLCHAIN_ENVIRONMENT_NAME);
    // ```
    if pins.out_of_time() {
        return;
    }
    let environment_file: PathBuf = checkout.join(".cache").join(TOOLCHAIN_ENVIRONMENT_NAME);
    match pin_file_text(&environment_file, pins) {
        PinText::Absent => {}
        PinText::NotRead(why) => pins.result.not_read(&environment_file, &why),
        PinText::Text(text) => match serde_json::from_str::<serde_json::Value>(&text) {
            Ok(value) => {
                if let Some(named) = value
                    .get(TOOLCHAIN_VARIABLE)
                    .and_then(serde_json::Value::as_str)
                {
                    pins.result.add_from(named, &environment_file);
                }
            }
            Err(error) => pins.result.not_read(&environment_file, &error.to_string()),
        },
    }
    pins_in_directory(checkout, pins);
}

/// What:
/// `fn fallback_settings_path() -> PathBuf` is where rustup looks for the settings file it falls back to.
/// Why:
/// rustup reads `RUSTUP_OVERRIDE_UNIX_FALLBACK_SETTINGS` when it is set and `/etc/rustup/settings.toml` otherwise
/// (`src/config.rs:322` and `:376-386` of `rustup` `c2a1d19eb11d`),
/// so the pass reads the same name rather than a copy of the rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fallbackSettingsPath = (): string => process.env.RUSTUP_OVERRIDE_UNIX_FALLBACK_SETTINGS ?? '/etc/rustup/settings.toml';
/// ```
pub(crate) fn fallback_settings_path() -> PathBuf {
    return std::env::var_os("RUSTUP_OVERRIDE_UNIX_FALLBACK_SETTINGS")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            return PathBuf::from("/etc/rustup/settings.toml");
        });
}

/// What:
/// `fn pins_in_workspaces_of(base: &Path, pins: &mut PinScan)` reads the pin files of the workspace every keyed folder of the base
/// records,
/// of every member directory its manifest names,
/// and of every folder above it.
/// Why:
/// The build that wrote a keyed folder ran in the workspace its ledger names,
/// so rustup read that folder and its ancestors when it did,
/// and a workspace that no `git worktree add` registered is known only this way:
/// its own toolchain lock and its own `.cache` environment record are the pins of an unregistered clone,
/// and a past release read only the two `rust-toolchain` names here,
/// retired the clone's nightly and removed its tree
/// (High 2 of the second-pass read of `0.1.5-alpha.24`).
/// A ledger that is there and could not be read hides the workspace's own pin files,
/// so every dated nightly is kept for it and the line names the ledger
/// (Medium 2 of the same read).
/// Each workspace root is read once for the whole base.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pinsInWorkspacesOf(base: string, pins: PinScan): void
/// ```
pub(super) fn pins_in_workspaces_of(
    base: &Path,
    seen: &mut HashSet<PathBuf>,
    pins: &mut PinScan,
) {
    if pins.out_of_time() {
        return;
    }
    // What: `absent_file_system_at(base)` asks whether the base itself, or a folder above it, is a mount point a register or a pass
    // names and no file system is mounted at now, and that is asked before the folder the ledgers live in.
    // Why: a bare mount point is an ordinary folder that is there, and whatever a build wrote into it while its file system was away
    // stands in it, so `absence_of(base/toolchain)` answers `Present` about a recreated `toolchain` folder and every ledger on the
    // dataset that is away reads as absent:
    // the nightly such a ledger pins was retired with no line about the base
    // (Medium 1 of the second-pass read of `0.1.5-alpha.27`).
    // The question about the base is a different question from the one about the folder the ledgers live in, and it is the one a
    // base that anything has been written into leaves answerable.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const baseAbsent = absentFileSystemAt(base); if (baseAbsent) pins.notRead(base, `no ledger was read, so no pin file a ledger leads to was read: ${whyNotConfirmed(baseAbsent)}`);
    // ```
    let base_absent: Option<Absence> = crate::lean_mounts::absent_file_system_at(base);
    if let Some(absence) = &base_absent {
        let reason: String = pins.explain(absence);
        pins.result.not_read(
            base,
            &format!("no ledger was read, so no pin file a ledger leads to was read: {reason}"),
        );
    }
    // What: `absence_of(&base.join(KEYED_DIRECTORY))` asks whether the folder the ledgers live in may be the mount point of a file
    // system that is not mounted.
    // Why: every ledger under such a folder answers `NotFound`, so every pin file a ledger leads to was read as absent and the
    // nightlies they name were retired
    // (Medium 2 of the second-pass read of `0.1.5-alpha.25`,
    // and Medium 1 of the second-pass read of `0.1.5-alpha.26`,
    // where the base's dataset mounted by its own property and no register named it,
    // so a guard that asked only a register never fired there).
    // A folder that holds nothing and that no fact names may be a base nothing was built in yet or a base whose file system is
    // away, and the pass cannot tell the two apart:
    // it keeps what it could not prove unwanted and says in one line which base and why,
    // which is what a person with an unmounted dataset reads before the nightly goes.
    // This question is asked only when the one about the base answered nothing, because both lines say the same thing about the same
    // pass and one is enough.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const keyed = join(base, KEYED_DIRECTORY); const absence = baseAbsent ?? absenceOf(keyed); if (absence?.kind === 'maybe-not-mounted' && !baseAbsent) pins.notRead(keyed, `no ledger was read, so no pin file a ledger leads to was read: ${whyNotConfirmed(absence)}`);
    // ```
    let keyed: PathBuf = base.join(KEYED_DIRECTORY);
    if base_absent.is_none()
        && let absence @ Absence::MaybeNotMounted {
            ..
        } = absence_of(&keyed)
    {
        let reason: String = pins.explain(&absence);
        pins.result.not_read(
            &keyed,
            &format!("no ledger was read, so no pin file a ledger leads to was read: {reason}"),
        );
    }
    // What: `folders_read(base.join(KEYED_DIRECTORY), pins)` lists one folder per toolchain, and the loop below stops at the shard
    // and the key, which is where a keyed folder is.
    // Why: walking the base any deeper would read every tree's files, and a keyed folder's ledger is at its root;
    // and a folder of the base that is there and cannot be listed hides the ledgers behind it,
    // so it is named as a file whose workspace the pass could not see
    // (Medium 3 of the second-pass read of `0.1.5-alpha.25`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const toolchain of foldersRead(join(base, KEYED_DIRECTORY), pins)) for (const shard of foldersRead(toolchain, pins)) for (const tree of foldersRead(shard, pins)) ...
    // ```
    for toolchain in folders_read(&base.join(KEYED_DIRECTORY), pins) {
        if pins.out_of_time() {
            return;
        }
        for shard in folders_read(&toolchain, pins) {
            if pins.out_of_time() {
                return;
            }
            for tree in folders_read(&shard, pins) {
                if pins.out_of_time() {
                    return;
                }
                // What: `read_ledger_answer(tree)` is the workspace root the folder was made for, that no record is there, or that
                // one is there and could not be read.
                // Why: the pin files are read where the build ran, which the record is the only evidence of, and a record nothing
                // could read leaves the workspace's pins unknown rather than absent.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const answer = readLedgerAnswer(tree);
                // ```
                let answer: Ledger = read_ledger_answer(&tree);
                let root: PathBuf = match answer {
                    Ledger::Absent => continue,
                    Ledger::Unread {
                        file,
                        why,
                    } => {
                        // What: a ledger that is there and could not be read is named as a file whose content the pass could not see.
                        // Why: such a file may hide a workspace whose own pin names any dated nightly, and retiring one is what
                        // costs the download and every rebuild of its trees.
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // pins.notRead(file, `the ledger of a keyed folder, so the pin files of its workspace were not read: ${why}`); continue;
                        // ```
                        pins.result.not_read(
                            &file,
                            &format!(
                                "the ledger of a keyed folder, so the pin files of its workspace were not read: {why}"
                            ),
                        );
                        continue;
                    }
                    Ledger::Named(named) => named,
                };
                pins_of_workspace(&root, seen, pins);
                if pins.out_of_time() {
                    return;
                }
            }
        }
    }
}

/// What:
/// `fn pins_of_workspace(root: &Path, seen: &mut HashSet<PathBuf>, pins: &mut PinScan)` reads every pin file a build in one
/// workspace could have read,
/// once for each workspace of a pass.
/// `&mut HashSet<PathBuf>` is the caller's own set,
/// lent so this function may add to it.
/// Why:
/// A workspace is named by the ledgers of its build folders and by the list of remembered workspaces,
/// and a checkout with forty keyed folders would otherwise have its lock read forty times.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pinsOfWorkspace(root: string, seen: Set<string>, pins: PinScan): void
/// ```
fn pins_of_workspace(
    root: &Path,
    seen: &mut HashSet<PathBuf>,
    pins: &mut PinScan,
) {
    if !seen.insert(root.to_path_buf()) {
        return;
    }
    // What: `pins_in` reads the lock, the environment record and the two `rust-toolchain` names, which are the four pins a
    // registered checkout has.
    // Why: an unregistered clone's only pin is its lock or its environment record, and reading only the two file names
    // retired its nightly and removed its tree (High 2 of the second-pass read of `0.1.5-alpha.24`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // pinsIn(root, pins); pinsInMemberDirectories(root, pins); for (const above of ancestorsOf(root).slice(1)) pinsInDirectory(above, pins);
    // ```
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
pub(super) fn pins_in_remembered_workspaces(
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

/// What:
/// `fn pins_in_directory(directory: &Path, pins: &mut PinScan)` reads the two pin file names of one folder,
/// and names every one it could not read.
/// Why:
/// The two names are read the same way in the three places rustup's walk reaches them,
/// so the reading is written once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pinsInDirectory(directory: string, pins: PinScan): void
/// ```
fn pins_in_directory(
    directory: &Path,
    pins: &mut PinScan,
) {
    if pins.out_of_time() {
        return;
    }
    for (name, form) in [
        ("rust-toolchain", PinForm::Both),
        ("rust-toolchain.toml", PinForm::Toml),
    ] {
        if pins.out_of_time() {
            return;
        }
        let path: PathBuf = directory.join(name);
        let text: String = match pin_file_text(&path, pins) {
            PinText::Absent => continue,
            PinText::NotRead(why) => {
                pins.result.not_read(&path, &why);
                continue;
            }
            PinText::Text(found) => found,
        };
        match reading_of_rust_toolchain(&text, form) {
            PinFileReading::Pinned(channel) => pins.result.add_from(&channel, &path),
            PinFileReading::Nothing => {}
            PinFileReading::NotRead {
                why,
            } => pins.result.not_read(&path, &why),
        }
    }
}

/// What:
/// `fn pins_of_settings(text: &str, pins: &mut PinScan, file: &Path)` adds what rustup's own settings file pins:
/// its `default_toolchain` and the toolchain of every directory override.
/// Why:
/// The file is TOML and rustup reads it as TOML,
/// while this reader split each line at its first `=`,
/// so an override keyed by a directory whose name holds `=` was read as the rest of a key and its nightly looked unpinned
/// (Medium 1 of the alpha.23 read).
/// A file that is not TOML is a file the pass could not read,
/// and every dated nightly is kept for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pinsOfSettings(text: string, pins: PinScan, file: string): void
/// ```
pub(super) fn pins_of_settings(
    text: &str,
    pins: &mut PinScan,
    file: &Path,
) {
    if pins.out_of_time() {
        return;
    }
    let Ok(document) = text.parse::<DocumentMut>() else {
        pins.result
            .not_read(file, "it is not the TOML rustup reads its settings as");
        return;
    };
    if let Some(default) = document
        .get("default_toolchain")
        .and_then(toml_edit::Item::as_str)
    {
        pins.result.add_from(default, file);
    }
    let Some(overrides) = document
        .get("overrides")
        .and_then(toml_edit::Item::as_table_like)
    else {
        return;
    };
    for (_, value) in overrides.iter() {
        if let Some(name) = value.as_str() {
            pins.result.add_from(name, file);
        }
    }
}

/// What:
/// `fn folders_read(directory: &Path, pins: &mut PinScan) -> Vec<PathBuf>` lists the subfolders of one folder of the base,
/// and names the folder in the line that keeps every dated nightly when it could not be listed.
/// Why:
/// `directories_of` answers an empty list for a folder it could not list,
/// so a ledger behind a shard or a toolchain folder nothing could list was never read,
/// the pin of its workspace vanished with no line,
/// and a live workspace's nightly was retired
/// (Medium 3 of the second-pass read of `0.1.5-alpha.25`).
/// A folder that is there and may not be searched may hide a pin file,
/// which is the direction the record already takes one folder down,
/// so the keeping direction wins and the line names the folder.
/// Only the file system's own absence is an empty answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const foldersRead = (directory: string, pins: PinScan): string[] => { const read = directoriesRead(directory); if ('notRead' in read) { pins.notRead(read.notRead.folder, read.notRead.why); return []; } return read.directories; };
/// ```
fn folders_read(
    directory: &Path,
    pins: &mut PinScan,
) -> Vec<PathBuf> {
    if pins.out_of_time() {
        return Vec::new();
    }
    // What: `directories_read(directory)` answers the subfolders, or the folder and why it could not be listed.
    // Why: only that answer tells a folder that is gone from one this user may not read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const read = directoriesRead(directory);
    // ```
    let read = directories_read(directory);
    if pins.out_of_time() {
        return Vec::new();
    }
    return match read {
        Ok(found) => found,
        // What: the folder is named as a file whose contents the pass could not see, and the walk goes on with the folders it could
        // read.
        // Why: one folder that cannot be listed must not stop the pass from reading every other workspace's pins.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // Err: pins.notRead(notRead.folder, notRead.why); return [];
        // ```
        Err(not_read) => {
            name_the_folder_the_pass_could_not_list(&not_read, pins);
            Vec::new()
        }
    };
}

/// What:
/// `fn name_the_folder_the_pass_could_not_list(not_read: &NotRead, pins: &mut PinScan)` adds the folder and its reason to the pin set's
/// files that could not be read.
/// Why:
/// The line that keeps every dated nightly is written in one place,
/// and such a folder is a file whose contents the pass could not see:
/// a ledger,
/// a lock or a record inside it may name any dated nightly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const nameTheFolderThePassCouldNotList = (notRead: NotRead, pins: PinScan): void => { pins.notRead(notRead.folder, notRead.why); };
/// ```
fn name_the_folder_the_pass_could_not_list(
    not_read: &NotRead,
    pins: &mut PinScan,
) {
    pins.result.not_read(&not_read.folder, &not_read.why);
}
