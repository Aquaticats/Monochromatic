//! What:
//! Remembers that `cargo fetch` or `cargo metadata --offline` ran as typed after an install step that did not
//! complete,
//! so that what Cargo wrote into the lockfile is not built before the policy has checked it.
//! Why:
//! Those two commands get no `--locked` (`verb.rs`,
//! `runs_without_added_lock`),
//! so they can lock a release the policy
//! never saw.
//! A later build whose own check also cannot be made (`--offline`,
//! or crates.io not answering) would
//! otherwise run with `--locked` on that lockfile and build the release (issue 7213).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // lockfile-written-without-a-check.ts
//! export function settle(crateRoot: CrateRoot, typed: string[], preflight?: Preflight): Preflight | undefined
//! ```

/// What:
/// `use std::ffi::OsString;` imports the operating system's own text type,
/// which need not be valid UTF-8.
/// Why:
/// The typed command line arrives as a list of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: string
/// ```
use std::ffi::OsString;
/// What:
/// `use std::fs;` imports the standard library's file calls.
/// Why:
/// The note is one small file that is written,
/// read and removed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as fs from 'node:fs';
/// ```
use std::fs;
/// What:
/// `Path` is a borrowed file path and `PathBuf` an owned one.
/// Why:
/// The lockfile's and the note's paths are built from the catalog root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// The lockfile's name,
/// from this crate's own constants.
use crate::constants::LOCKFILE_NAME;
/// The two questions about the typed command line:
/// may it run without the added `--locked`.
use crate::options::asserts_lock;
/// What the shim is told to do with the typed command.
use crate::shadow_step::Preflight;
/// The path of the crate root's stamp,
/// whose name the note's name is made from.
use crate::stamp::stamp_file;
/// Which commands run as typed.
use crate::verb::runs_without_added_lock;

/// What follows the stamp's file name in the note's name.
const NOTE_SUFFIX: &str = ".written-without-a-check";

/// What:
/// `fn note_path(catalog_root, crate_dir) -> PathBuf` is where the note of one crate root lives:
/// beside its freshness stamp.
/// Why:
/// The stamp's name is already unique for every crate root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const notePath = (root: string, dir: string) => stampFile(root, dir) + NOTE_SUFFIX;
/// ```
fn note_path(
    catalog_root: &Path,
    crate_dir: &str,
) -> PathBuf {
    // `into_os_string`: the path as growable text, so the suffix can be appended to the file name.
    let mut name: OsString = stamp_file(catalog_root, crate_dir).into_os_string();
    name.push(NOTE_SUFFIX);
    return PathBuf::from(name);
}

/// What:
/// `pub fn settle(catalog_root, crate_dir, arguments, preflight) -> Option<Preflight>` takes what the install step
/// answered and gives back what the shim must do.
/// The note holds the lockfile's bytes from before the first command that ran unchecked.
/// Why:
/// A completed step has checked the lockfile,
/// so the note goes.
/// A failed step ahead of `cargo fetch` or `cargo metadata --offline` leaves the note.
/// A failed step ahead of any other command,
/// while the lockfile differs from the note,
/// stops that command:
/// `--locked` would keep the lockfile as it is and still build from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function settle(root: string, dir: string, typed: string[], preflight?: Preflight): Preflight | undefined
/// ```
pub fn settle(
    catalog_root: &Path,
    crate_dir: &str,
    arguments: &[OsString],
    preflight: Option<Preflight>,
) -> Option<Preflight> {
    let note: PathBuf = note_path(catalog_root, crate_dir);
    // What: `match` takes the arm whose pattern fits: nothing to say, a refusal, or a failure with its message.
    let message: String = match preflight {
        None => {
            // What: `let _ignored =` drops the answer; there is usually no note to remove.
            // Why: a note that stays is only asked about when a later check fails.
            let _ignored: std::io::Result<()> = fs::remove_file(&note);
            return None;
        }
        Some(Preflight::Locked) => {
            let _ignored: std::io::Result<()> = fs::remove_file(&note);
            return Some(Preflight::Locked);
        }
        Some(Preflight::Refused(text)) => return Some(Preflight::Refused(text)),
        Some(Preflight::Failed(text)) => text,
    };
    // What: `.unwrap_or_default()` reads an absent or unreadable lockfile as no bytes.
    let lockfile: Vec<u8> =
        fs::read(catalog_root.join(crate_dir).join(LOCKFILE_NAME)).unwrap_or_default();
    // What: `.ok()` turns "the note could not be read" into the absent value: there is none.
    let noted: Option<Vec<u8>> = fs::read(&note).ok();
    if runs_without_added_lock(arguments) && !asserts_lock(arguments) {
        // The first note stays: it holds the bytes from before anything unchecked was written.
        if noted.is_none()
            && let Err(error) = write_note(&note, &lockfile)
        {
            return Some(Preflight::Refused(format!(
                "{message}\ncargo-shadow: {} could not be written ({error}), so what this command would write into Cargo.lock could not be held back from a later build",
                note.display()
            )));
        }
        return Some(Preflight::Failed(message));
    }
    // What: `if let Some(before) = noted && ..` runs the block when there is a note and its bytes differ.
    if let Some(before) = noted
        && before != lockfile
    {
        return Some(Preflight::Refused(format!(
            "{message}\ncargo-shadow: {crate_dir}/Cargo.lock was written by `cargo fetch` or `cargo metadata --offline` while the policy could not be checked, and it still cannot be; run the command again once the check above can be made (with network access, without `--offline`)"
        )));
    }
    return Some(Preflight::Failed(message));
}

/// What:
/// `fn write_note(note, lockfile)` creates the note's folder and writes the bytes.
/// `std::io::Result<()>` is success with nothing,
/// or the file system's error.
/// Why:
/// The folder of the stamps may not exist yet in a fresh checkout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeNote(note: string, lockfile: Uint8Array): void  // throws
/// ```
fn write_note(
    note: &Path,
    lockfile: &[u8],
) -> std::io::Result<()> {
    if let Some(folder) = note.parent() {
        // What: `?` hands a failure to the caller at once.
        fs::create_dir_all(folder)?;
    }
    return fs::write(note, lockfile);
}
