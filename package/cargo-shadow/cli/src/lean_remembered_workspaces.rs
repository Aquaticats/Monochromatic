//! What:
//! The workspaces this tool has seen a build folder of,
//! written down in its state directory before the folder step of `cargo-shadow lean run` takes that folder.
//! Why:
//! A workspace that is no registered checkout is known to the pin reading only through the ledger in its build folder.
//! A folder goes a day after its last build,
//! so without this list the nightly such a workspace pins was retired,
//! in the same run or a later one.
//! Each workspace is one file,
//! named by the SHA-256 of its path and holding the path,
//! so two runs at once never rewrite each other's list and no lock is taken.
//! An entry goes when its workspace is confirmed gone (`crate::lean_mounts::confirmed_gone`),
//! the one test of absence a removal in this tool rests on:
//! a workspace whose file system may not be mounted stays written down.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const REMEMBERED_FOLDER = 'lean-remembered-workspaces'
//! export function rememberBeforeRemoval(state: string | undefined, trees: Tree[], deadline: Deadline): HeldBack
//! export function readRemembered(state: string | undefined): Remembered
//! ```

/// What:
/// `Tree` is one build folder of the base as the listing answers it.
/// Why:
/// The list of folders the step may take is filtered here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Tree } from './lean_build_trees.ts'
/// ```
use crate::lean_build_trees::Tree;
/// What:
/// `Deadline` is the moment the run stops starting work.
/// Why:
/// Reading one ledger per folder is work the deadline bounds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Deadline } from './lean_identity.ts'
/// ```
use crate::lean_identity::Deadline;
/// What:
/// The reading of a build folder's ledger,
/// with its three answers:
/// no ledger,
/// a workspace,
/// or a ledger that is there and unread.
/// Why:
/// The ledger is what names the workspace to write down.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Ledger, readLedgerAnswer } from './lean_keyed_folder.ts'
/// ```
use crate::lean_keyed_folder::{
    Ledger,
    read_ledger_answer,
};
/// What:
/// `confirmed_gone` says whether a path that is not there is really gone,
/// rather than on a file system that is not mounted.
/// Why:
/// Only that answer may make this tool forget a workspace.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { confirmedGone } from './lean_mounts.ts'
/// ```
use crate::lean_mounts::confirmed_gone;
/// What:
/// `save_staged` writes a file under another name,
/// syncs it and renames it into place.
/// Why:
/// An entry is either whole or not there,
/// at whatever instruction the run is killed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { saveStaged } from './lean_progress.ts'
/// ```
use crate::lean_progress::save_staged;
/// What:
/// `read_small_text` reads a file up to a bound and waits on nothing.
/// Why:
/// A pipe at an entry's name must not hold the run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readSmallText } from './lean_text.ts'
/// ```
use crate::lean_text::read_small_text;
/// What:
/// `Digest` and `Sha256` are the hash an entry is named by.
/// Why:
/// A path holds `/` and can be longer than a file name may be.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createHash } from 'node:crypto'
/// ```
use sha2::{
    Digest,
    Sha256,
};
/// What:
/// Files,
/// error kinds and the two path types:
/// `&Path` is borrowed,
/// `PathBuf` is owned.
/// Why:
/// Entries are listed,
/// read and removed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readdirSync, unlinkSync, fsyncSync } from 'node:fs'
/// ```
use std::{
    fs,
    io,
    path::{
        Path,
        PathBuf,
    },
};

/// The folder inside the state directory that holds one file for each remembered workspace.
pub const REMEMBERED_FOLDER: &str = "lean-remembered-workspaces";

/// The most bytes of one entry that are read:
/// the bound a ledger,
/// which it is copied from,
/// is read under.
const ENTRY_BYTES: usize = crate::lean_keyed_folder::LEDGER_BYTES;

/// The ending of the name `save_staged` writes under before its rename.
const STAGING_ENDING: &str = ".new";

/// What:
/// One entry of the list:
/// the file,
/// and the workspace it names.
/// Why:
/// Forgetting removes the file,
/// and the pin reading asks about the workspace.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Entry = { file: string; workspace: string }
/// ```
pub(crate) struct Entry {
    /// The file of the entry.
    pub(crate) file: PathBuf,
    /// The workspace root the file holds.
    pub(crate) workspace: PathBuf,
}

/// What:
/// What the list says:
/// the entries read,
/// and each file or folder that could not be read with its reason.
/// `Vec<T>` is a growable list this value owns.
/// Why:
/// An entry nothing could read may name a workspace that pins any nightly,
/// so the pin reading has to hear of it rather than take a shorter list for the whole one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Remembered = { entries: Entry[]; notRead: [string, string][] }
/// ```
#[derive(Default)]
pub(crate) struct Remembered {
    /// The entries read whole.
    pub(crate) entries: Vec<Entry>,
    /// Each path that could not be read,
    /// with why.
    pub(crate) not_read: Vec<(PathBuf, String)>,
}

/// What:
/// Reads the list.
/// `Option<&Path>` is a borrowed path or nothing:
/// an account with no state directory has no list.
/// Why:
/// The pin reading reads every workspace on it,
/// and the folder step forgets the ones that are gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readRemembered(state: string | undefined): Remembered
/// ```
pub(crate) fn read_remembered(state: Option<&Path>) -> Remembered {
    // What: `Remembered::default()` is the value with both lists empty.
    // Why: it is filled below, and is the whole answer when there is no list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const found: Remembered = { entries: [], notRead: [] }
    // ```
    let mut found: Remembered = Remembered::default();
    // What: `let Some(directory) = state else` takes the path out of the `Option`, or returns.
    // Why: no state directory means nothing was ever written down.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (state === undefined) return found
    // ```
    let Some(directory) = state else {
        return found;
    };
    let folder: PathBuf = directory.join(REMEMBERED_FOLDER);
    // What: `match` on the `Result` of the listing: `Ok` is the listing, `Err` the reason.
    // Why: a folder that is not there is an empty list; any other failure is a list nobody read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { names = readdirSync(folder) } catch (e) { if (e.code !== 'ENOENT') found.notRead.push([folder, String(e)]); return found }
    // ```
    let listing: fs::ReadDir = match fs::read_dir(&folder) {
        Ok(opened) => opened,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return found,
        Err(error) => {
            found.not_read.push((folder, error.to_string()));
            return found;
        }
    };
    for listed in listing {
        let file: PathBuf = match listed {
            Ok(entry) => entry.path(),
            Err(error) => {
                found.not_read.push((folder.clone(), error.to_string()));
                continue;
            }
        };
        // What: a name with the staging ending is a write that has not been renamed into place.
        // Why: its build folder is not taken before the rename, so it stands for nothing yet.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (file.endsWith('.new')) continue
        // ```
        if is_staging(&file) {
            continue;
        }
        match read_small_text(&file, ENTRY_BYTES) {
            // What: `is_absolute()` asks whether the text starts at the root.
            // Why: every workspace root does, so anything else is not an entry this tool wrote.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (isAbsolute(text)) found.entries.push({ file, workspace: text }); else found.notRead.push([file, '...'])
            // ```
            Ok(text) if Path::new(&text).is_absolute() => found.entries.push(Entry {
                file,
                workspace: PathBuf::from(text),
            }),
            Ok(_) => found
                .not_read
                .push((file, String::from("it names no workspace; remove the file"))),
            // Another run forgot the entry between the listing and this read.
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => found.not_read.push((file, error.to_string())),
        }
    }
    return found;
}

/// Says whether a file of the list is a write that was never renamed into place.
fn is_staging(file: &Path) -> bool {
    // What: `to_string_lossy()` reads the name's bytes as text, and `ends_with` is the TS `endsWith`.
    // Why: `Path::ends_with` compares whole path parts, not the end of a name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return file.endsWith(STAGING_ENDING)
    // ```
    return file.to_string_lossy().ends_with(STAGING_ENDING);
}

/// What:
/// Forgets every workspace that is confirmed gone,
/// and removes what a killed write left.
/// Why:
/// Without it the list grows for ever.
/// A staging file of a run that is still writing may go too:
/// that run's rename then fails and it keeps the build folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function forgetGone(folder: string, deadline: Deadline): void
/// ```
fn forget_gone(
    state: &Path,
    deadline: &Deadline,
) {
    for entry in read_remembered(Some(state)).entries {
        if deadline.passed() {
            return;
        }
        if confirmed_gone(&entry.workspace) {
            // What: `let _ =` drops the answer of the removal on purpose.
            // Why: an entry that could not be removed is judged again by the next run.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // try { unlinkSync(entry.file) } catch {}
            // ```
            let _ = fs::remove_file(&entry.file);
        }
    }
    // What: `if let Ok(..)` runs only when the listing opened, and `flatten()` skips entries that failed.
    // Why: leftovers are only tidied, so a failure here costs nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const name of readdirSync(folder)) if (name.endsWith('.new')) unlinkSync(join(folder, name))
    // ```
    if let Ok(listing) = fs::read_dir(state.join(REMEMBERED_FOLDER)) {
        for listed in listing.flatten() {
            if is_staging(&listed.path()) {
                let _ = fs::remove_file(listed.path());
            }
        }
    }
}

/// What:
/// Writes one workspace down,
/// unless it already is.
/// `Result<bool, String>` is success with "a file was written",
/// or a failure with its reason.
/// Why:
/// Most runs find every workspace written and write nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function remember(folder: string, workspace: string): boolean // throws
/// ```
fn remember(
    folder: &Path,
    workspace: &Path,
) -> Result<bool, String> {
    // What: `to_str()` answers the path as text, or nothing when its bytes are not UTF-8; `ok_or_else` turns nothing into
    // the failure, and `?` returns that failure to the caller.
    // Why: the writer takes text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = workspace
    // ```
    let text: &str = workspace
        .to_str()
        .ok_or_else(|| return format!("{} is not UTF-8", workspace.display()))?;
    // What: `Sha256::digest` hashes the bytes of the text, and `hex` spells the hash in hex digits.
    // Why: one workspace always lands on one file name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const name = createHash('sha256').update(text).digest('hex')
    // ```
    let name: String = crate::verify::hex(&Sha256::digest(text.as_bytes()));
    // What: `is_ok_and` asks the closure only when the read succeeded.
    // Why: an entry that already says this needs no write.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (tryRead(join(folder, name)) === text) return false
    // ```
    if read_small_text(&folder.join(&name), ENTRY_BYTES).is_ok_and(|held| return held == text) {
        return Ok(false);
    }
    save_staged(folder, &name, text)?;
    return Ok(true);
}

/// What:
/// Asks the kernel to put the names inside one folder on the disk.
/// Why:
/// A rename is not on the disk until its folder is,
/// and the build folder is taken right after.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// fsyncSync(openSync(folder, 'r'))
/// ```
fn sync_folder(folder: &Path) -> io::Result<()> {
    // What: `File::open(folder)?` opens the folder itself, `?` returning the failure; `sync_all()` is `fsync`.
    // Why: the value of the call is the answer of this function.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // fsyncSync(openSync(folder, 'r'))
    // ```
    return fs::File::open(folder)?.sync_all();
}

/// What:
/// The build folders the step must leave:
/// each folder and why.
/// Why:
/// The step takes every other folder,
/// and names these.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HeldBack = [folder: string, why: string][]
/// ```
pub(crate) type HeldBack = Vec<(PathBuf, String)>;

/// What:
/// Forgets the workspaces that are gone,
/// then writes down the workspace of every listed build folder.
/// It answers the folders that may not be taken:
/// those whose ledger could not be read and those whose workspace could not be written.
/// A folder the deadline left unasked is in that answer too.
/// Why:
/// All of it is on the disk before the step takes its first folder,
/// so a run killed at any instruction has either the ledger or the entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rememberBeforeRemoval(state: string | undefined, trees: Tree[], deadline: Deadline): HeldBack
/// ```
pub(crate) fn remember_before_removal(
    state: Option<&Path>,
    trees: &[Tree],
    deadline: &Deadline,
) -> HeldBack {
    if let Some(directory) = state {
        forget_gone(directory, deadline);
    }
    let folder: Option<PathBuf> = state.map(|directory| return directory.join(REMEMBERED_FOLDER));
    let mut held: HeldBack = Vec::new();
    // The folders whose entry this run wrote, held back if the write does not reach the disk.
    let mut written: Vec<PathBuf> = Vec::new();
    for tree in trees {
        if deadline.passed() {
            held.push((
                tree.path.clone(),
                String::from("the deadline passed before its workspace was written down"),
            ));
            continue;
        }
        // What: `match` takes the three answers of the ledger apart.
        // Why: no ledger names nothing to write, and an unread one may name a workspace nobody can write.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (answer === 'absent') continue; if (answer.unread) { held.push([tree, answer.why]); continue }
        // ```
        let workspace: PathBuf = match read_ledger_answer(&tree.path) {
            Ledger::Absent => continue,
            Ledger::Unread {
                why,
                ..
            } => {
                held.push((
                    tree.path.clone(),
                    format!("its ledger could not be read, so its workspace could not be written down: {why}"),
                ));
                continue;
            }
            Ledger::Named(named) => named,
        };
        if confirmed_gone(&workspace) {
            continue;
        }
        let answer: Result<bool, String> = match &folder {
            Some(found) => remember(found, &workspace),
            None => Err(String::from("there is no state directory")),
        };
        match answer {
            Ok(true) => written.push(tree.path.clone()),
            Ok(false) => {}
            Err(why) => held.push((
                tree.path.clone(),
                format!("its workspace could not be written down: {why}"),
            )),
        }
    }
    // What: `(state, &folder)` is a pair, and the pattern runs the body only when both are there; `and_then` runs the
    // second sync only when the first succeeded.
    // Why: the new names are in the folder, and on the first run the folder is a new name in the state directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (written.length) try { syncFolder(folder); syncFolder(state) } catch (e) { held.push(...written) }
    // ```
    if !written.is_empty()
        && let (Some(directory), Some(found)) = (state, &folder)
        && let Err(error) = sync_folder(found).and_then(|()| return sync_folder(directory))
    {
        for tree in written {
            held.push((
                tree,
                format!("its workspace could not be written down: {error}"),
            ));
        }
    }
    return held;
}
