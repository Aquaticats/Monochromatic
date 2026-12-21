//! What:
//! The folders above a workspace,
//! and the pins rustup and this repository's own tooling read in them.
//! Why:
//! rustup walks from the directory a build runs in up to the root,
//! so a `rust-toolchain` file above a workspace selects the toolchain of every build under it,
//! and this repository's tooling takes the toolchain from the toolchain lock beside the `BUILD` the launcher
//! found,
//! which for a build in `package/<category>/<name>` is the copy's own root and not the folder a keyed folder's ledger names
//! (High 1 of the second-pass read of `0.1.5-alpha.25`),
//! and which is `chromapm.lock.json`,
//! the one name the tool writes it under.
//! It sits in a file of its own because `src/lean_rustup_toolchains/pins/pin_sources.rs` has no code line left (`rust/max-lines`,
//! 300).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function pinsInAncestorsOf(checkout: string, pins: PinScan): void
//! export function pinsInFoldersAbove(root: string, pins: PinScan): void
//! ```

/// What:
/// `use super::{PinScan, pins_in, pins_in_directory};` imports the pin set,
/// the four pin files of one folder,
/// and the two file names of one folder.
/// Why:
/// A folder above a workspace is read either with the two `rust-toolchain` names or with the same four pin files a checkout's root
/// has.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PinScan, pinsIn, pinsInDirectory } from './pin_sources.ts'
/// ```
use super::{
    PinScan,
    pins_in,
    pins_in_directory,
};
/// What:
/// `use std::path::{Path, PathBuf};` imports the borrowed and owned path types.
/// Why:
/// A workspace root is read as a borrowed path and the folders above it are owned.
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
/// `pub(in crate::lean_rustup_toolchains) fn pins_in_ancestors_of(checkout: &Path, pins: &mut PinScan)` reads the two pin file names of every folder above a
/// checkout,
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
/// function pinsInAncestorsOf(checkout: string, pins: PinScan): void
/// ```
pub(in crate::lean_rustup_toolchains) fn pins_in_ancestors_of(
    checkout: &Path,
    pins: &mut PinScan,
) {
    // What: `checkout.ancestors().skip(1)` walks from the checkout's parent to `/`, which is the part of rustup's walk the
    // checkout's own root does not cover.
    // Why: the root itself is read by `pins_in`, and reading it twice would put its unreadable files in the answer twice.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const above of ancestorsOf(checkout).slice(1)) pinsInDirectory(above, pins);
    // ```
    for above in checkout.ancestors().skip(1) {
        if pins.out_of_time() {
            return;
        }
        pins_in_directory(above, pins);
    }
}

/// What:
/// `pub(in crate::lean_rustup_toolchains) fn pins_in_folders_above(root: &Path, pins: &mut PinScan)` reads every pin file of every folder above the workspace a
/// keyed folder's ledger names,
/// up to the folder that holds the project's `.git`.
/// Why:
/// This repository has no `Cargo.toml` at its root and every Rust package is its own workspace,
/// so the ledger of a build in a copy names `<copy>/package/<category>/<name>`
/// while the copy's toolchain lock and `.cache` environment record sit at `<copy>`,
/// and this repository's tooling sets `RUSTUP_TOOLCHAIN` from that lock
/// (`tools.rust.env` in the lock,
/// and `apply_keyed_build_dir` in `src/lean_keyed_folder.rs`,
/// where the shim is handed the variable a launcher exported).
/// A pass that read only the two `rust-toolchain` names above the ledger's workspace retired the copy's nightly and removed its
/// trees on a line that said the workspace exists
/// (High 1 of the second-pass read of `0.1.5-alpha.25`).
/// The walk stops at the folder that holds a `.git`,
/// which is the root of the project a build belongs to and the folder this repository's launcher finds its lock in,
/// so a record of another project above it is read neither as a pin nor as a file that keeps every dated nightly.
/// A copy whose `.git` was left behind by whatever copied it has none,
/// and the walk then reaches `/`:
/// that reads one or two more files a folder and can keep a nightly for a record of an unrelated project above,
/// which is the direction that keeps rather than the one that retires.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pinsInFoldersAbove(root: string, pins: PinScan): void { for (const above of foldersAbove(root)) pinsIn(above, pins); }
/// ```
pub(in crate::lean_rustup_toolchains) fn pins_in_folders_above(
    root: &Path,
    pins: &mut PinScan,
) {
    for above in folders_above(root) {
        if pins.out_of_time() {
            return;
        }
        pins_in(&above, pins);
    }
}

/// What:
/// `fn folders_above(root: &Path) -> Vec<PathBuf>` is every folder above a workspace root,
/// from the root's parent up to and including the first one that holds a `.git`.
/// Why:
/// The walk is bounded by the project a build belongs to,
/// so the records of another project above it are read neither as pins nor as files that keep every dated nightly.
/// A workspace root that holds a `.git` is the project's root itself,
/// and read as a checkout already,
/// so no folder above it is read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const foldersAbove = (root: string): string[] => { if (holdsARepository(root)) return []; const found: string[] = []; for (const above of ancestorsOf(root).slice(1)) { found.push(above); if (holdsARepository(above)) break; } return found; }
/// ```
fn folders_above(root: &Path) -> Vec<PathBuf> {
    // What: `holds_a_repository(root)` is the workspace root's own `.git`, which makes the root the project's root.
    // Why: its own four pin files are read by the caller, so the folders above it hold nothing a build there took its toolchain
    // from.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (holdsARepository(root)) return [];
    // ```
    if holds_a_repository(root) {
        return Vec::new();
    }
    let mut found: Vec<PathBuf> = Vec::new();
    // What: `root.ancestors().skip(1)` walks from the root's parent to `/`.
    // Why: the root itself is read with its own four pin files, and reading it twice would put its unreadable files in the answer
    // twice.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const above of ancestorsOf(root).slice(1)) { found.push(above); if (holdsARepository(above)) break; }
    // ```
    for above in root.ancestors().skip(1) {
        found.push(above.to_path_buf());
        if holds_a_repository(above) {
            break;
        }
    }
    return found;
}

/// What:
/// `fn holds_a_repository(directory: &Path) -> bool` says whether a folder holds a `.git`.
/// Why:
/// The folder that does is the root of the project a build belongs to,
/// and it is a file in a linked worktree and a folder in a plain clone,
/// so the name alone is asked for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const holdsARepository = (directory: string): boolean => existsSync(join(directory, '.git'));
/// ```
fn holds_a_repository(directory: &Path) -> bool {
    return directory.join(".git").exists();
}
