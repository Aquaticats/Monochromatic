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
//! export function pinsIn(checkout: string, pins: Pins): void
//! export function pinsInAncestorsOf(checkout: string, pins: Pins): void
//! export function pinsInWorkspacesOf(base: string, pins: Pins): void
//! export function pinsOfSettings(text: string, pins: Pins, file: string): void
//! ```

/// What:
/// `use super::{PinFileReading, PinForm, PinText, Pins, pin_file_text, reading_of_rust_toolchain};` imports the reading of one
/// pin file and the pin set it fills.
/// Why:
/// Every function here reads one of the two file names or one of the three records and hands what it found to the same set.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Pins, pinFileText, readingOfRustToolchain } from './pins.ts'
/// ```
use super::{
    PinFileReading,
    PinForm,
    PinText,
    Pins,
    pin_file_text,
    reading_of_rust_toolchain,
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
/// `use crate::lean_build_trees::directories_of;` imports the listing of a folder's subfolders.
/// Why:
/// The keyed folders of the base are found by three listings of subfolders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { directoriesOf } from '../lean_build_trees.ts'
/// ```
use crate::lean_build_trees::directories_of;
/// What:
/// `use crate::lean_keyed_folder::{KEYED_DIRECTORY, read_ledger};` imports the name of the folder the keyed build folders are under
/// and the read of the record that names their workspace.
/// Why:
/// rustup's walk starts at the workspace a keyed folder was made for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { KEYED_DIRECTORY, readLedger } from '../lean_keyed_folder.ts'
/// ```
use crate::lean_keyed_folder::{
    KEYED_DIRECTORY,
    read_ledger,
};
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
/// `fn pins_in(checkout: &Path, pins: &mut Pins)` adds the toolchain names a checkout pins,
/// and names every pin file it could not read.
/// Why:
/// A checkout that has not re-run the install still uses the older nightly its environment file names,
/// and a pin file that is there and cannot be read may name any nightly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pinsIn(checkout: string, pins: Pins): void
/// ```
pub(super) fn pins_in(
    checkout: &Path,
    pins: &mut Pins,
) {
    let lock: PathBuf = checkout.join("toolchain.lock.json");
    match pin_file_text(&lock) {
        PinText::Absent => {}
        PinText::NotRead(why) => pins.not_read(&lock, &why),
        PinText::Text(text) => match serde_json::from_str::<serde_json::Value>(&text) {
            Ok(value) => {
                if let Some(version) = value
                    .pointer("/tools/rust/version")
                    .and_then(serde_json::Value::as_str)
                {
                    pins.add(version);
                }
            }
            Err(error) => pins.not_read(&lock, &error.to_string()),
        },
    }
    let environment_file: PathBuf = checkout.join(".cache").join("toolchain.env.json");
    match pin_file_text(&environment_file) {
        PinText::Absent => {}
        PinText::NotRead(why) => pins.not_read(&environment_file, &why),
        PinText::Text(text) => match serde_json::from_str::<serde_json::Value>(&text) {
            Ok(value) => {
                if let Some(name) = value
                    .get(TOOLCHAIN_VARIABLE)
                    .and_then(serde_json::Value::as_str)
                {
                    pins.add(name);
                }
            }
            Err(error) => pins.not_read(&environment_file, &error.to_string()),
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
/// `fn pins_in_ancestors_of(checkout: &Path, pins: &mut Pins)` reads the two pin file names of every folder above a checkout,
/// up to the root,
/// and adds the names they pin.
/// Why:
/// rustup walks from the directory the build runs in up to the root
/// (`src/config.rs:694-808` of `rustup` `c2a1d19eb11d`),
/// so a `rust-toolchain` file in a folder above a checkout selects the toolchain for every build under it,
/// and a pass that read only the checkout's own root retired the nightly it names
/// (Medium 1 of the alpha.23 read).
/// What it cannot reach is said where the pin set is described.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pinsInAncestorsOf(checkout: string, pins: Pins): void
/// ```
pub(super) fn pins_in_ancestors_of(
    checkout: &Path,
    pins: &mut Pins,
) {
    // What: `checkout.ancestors().skip(1)` walks from the checkout's parent to `/`, which is the part of rustup's walk the
    // checkout's own root does not cover.
    // Why: the root itself is read by `pins_in`, and reading it twice would put its unreadable files in the answer twice.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const above of ancestorsOf(checkout).slice(1)) pinsInDirectory(above, pins, ['rust-toolchain', 'rust-toolchain.toml']);
    // ```
    for above in checkout.ancestors().skip(1) {
        pins_in_directory(above, pins);
    }
}

/// What:
/// `fn pins_in_workspaces_of(base: &Path, pins: &mut Pins)` reads the pin files of the workspace every keyed folder of the base
/// records,
/// and of every folder above it.
/// Why:
/// The build that wrote a keyed folder ran in the workspace its ledger names,
/// and rustup read that folder and its ancestors when it did,
/// so a pin in the workspace's own folder is one this pass could not otherwise know of.
/// An unreadable ledger leaves a workspace nothing names,
/// which is the state the trees pass keeps for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pinsInWorkspacesOf(base: string, pins: Pins): void
/// ```
pub(super) fn pins_in_workspaces_of(
    base: &Path,
    pins: &mut Pins,
) {
    // What: `directories_of(base.join(KEYED_DIRECTORY))` lists one folder per toolchain, and the loop below stops at the shard and
    // the key, which is where a keyed folder is.
    // Why: walking the base any deeper would read every tree's files, and a keyed folder's ledger is at its root.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const toolchain of directoriesOf(join(base, KEYED_DIRECTORY))) for (const shard of directoriesOf(toolchain)) for (const tree of directoriesOf(shard)) pinsInDirectory(tree, pins);
    // ```
    for toolchain in directories_of(&base.join(KEYED_DIRECTORY)) {
        for shard in directories_of(&toolchain) {
            for tree in directories_of(&shard) {
                // What: `read_ledger(tree)` is the workspace root the folder was made for, and a folder with no readable record names
                // none.
                // Why: the pin files are read where the build ran, which the record is the only evidence of.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const root = readLedger(tree); if (root === undefined) continue; pinsInDirectory(root, pins); for (const above of ancestorsOf(root).slice(1)) pinsInDirectory(above, pins);
                // ```
                let Some(root) = read_ledger(&tree) else {
                    continue;
                };
                pins_in_directory(&root, pins);
                pins_in_ancestors_of(&root, pins);
            }
        }
    }
}

/// What:
/// `fn pins_in_directory(directory: &Path, pins: &mut Pins)` reads the two pin file names of one folder,
/// and names every one it could not read.
/// Why:
/// The two names are read the same way in the three places rustup's walk reaches them,
/// so the reading is written once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pinsInDirectory(directory: string, pins: Pins): void
/// ```
fn pins_in_directory(
    directory: &Path,
    pins: &mut Pins,
) {
    for (name, form) in [
        ("rust-toolchain", PinForm::Both),
        ("rust-toolchain.toml", PinForm::Toml),
    ] {
        let path: PathBuf = directory.join(name);
        let text: String = match pin_file_text(&path) {
            PinText::Absent => continue,
            PinText::NotRead(why) => {
                pins.not_read(&path, &why);
                continue;
            }
            PinText::Text(found) => found,
        };
        match reading_of_rust_toolchain(&text, form) {
            PinFileReading::Pinned(channel) => pins.add(&channel),
            PinFileReading::Nothing => {}
            PinFileReading::NotRead {
                why,
            } => pins.not_read(&path, &why),
        }
    }
}

/// What:
/// `fn pins_of_settings(text: &str, pins: &mut Pins, file: &Path)` adds what rustup's own settings file pins:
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
/// function pinsOfSettings(text: string, pins: Pins, file: string): void
/// ```
pub(super) fn pins_of_settings(
    text: &str,
    pins: &mut Pins,
    file: &Path,
) {
    let Ok(document) = text.parse::<DocumentMut>() else {
        pins.not_read(file, "it is not the TOML rustup reads its settings as");
        return;
    };
    if let Some(default) = document
        .get("default_toolchain")
        .and_then(toml_edit::Item::as_str)
    {
        pins.add(default);
    }
    let Some(overrides) = document.get("overrides").and_then(toml_edit::Item::as_table_like) else {
        return;
    };
    for (_, value) in overrides.iter() {
        if let Some(name) = value.as_str() {
            pins.add(name);
        }
    }
}
