//! What each workspace pinned when a pass last read it whole (issue 7268)
//!
//! One file for each workspace in the folder `lean-remembered-pins` of the state directory,
//! named by the SHA-256 of the workspace's path.
//! Its first line is the SHA-256 of everything after it,
//! its second the workspace,
//! and each further line a dated nightly the workspace pinned.
//! No further line says the workspace pinned none.
//! A file whose first line does not fit the rest is damaged,
//! and is never read as "no pin".
//! The folder is beside the list of remembered workspaces and not inside it,
//! because an older release reads every file of that list as a workspace's path.

/// What:
///     `Deadline` is the moment the pass stops at.
/// Why:
///     The walk over the records stops there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Deadline } from './lean-identity.ts'
/// ```
use crate::lean_identity::Deadline;
/// What:
///     `confirmed_gone` says that a path is not there and that no file system that is not mounted could explain it.
/// Why:
///     Only the record of such a workspace is dropped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { confirmedGone } from './lean-mounts.ts'
/// ```
use crate::lean_mounts::confirmed_gone;
/// What:
///     `save_staged` writes a file under another name and renames it over the old one.
/// Why:
///     A reader sees the old record or the new one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { saveStaged } from './lean-progress.ts'
/// ```
use crate::lean_progress::save_staged;
/// What:
///     `read_small_text` reads a file as text,
///     up to a bound.
/// Why:
///     A record is read by it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readSmallText } from './lean-text.ts'
/// ```
use crate::lean_text::read_small_text;
/// What:
///     `sha2` is the RustCrypto library of the SHA-2 hashes,
///     `Sha256` one of them,
///     and `Digest` the trait that gives it its `digest` function.
/// Why:
///     The hash names a record's file and tells a damaged record from a whole one.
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
///     `fs` is the file system module,
///     `Path` a borrowed path and `PathBuf` an owned one.
/// Why:
///     Records are files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as fs from 'node:fs'
/// type Path = string
/// ```
use std::{
    fs,
    path::{
        Path,
        PathBuf,
    },
};

/// What:
///     The name of the folder of records in the state directory.
/// Why:
///     Tests and the writer name the same folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const PINS_FOLDER = 'lean-remembered-pins'
/// ```
pub(crate) const PINS_FOLDER: &str = "lean-remembered-pins";

/// What:
///     The most a record may be,
///     which is the bound of a ledger.
///     `usize` is the unsigned integer of lengths,
///     the type the reader takes.
/// Why:
///     A record holds one path and a few nightly names,
///     and a ledger holds one path too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RECORD_BYTES = LEDGER_BYTES
/// ```
const RECORD_BYTES: usize = crate::lean_keyed_folder::LEDGER_BYTES;

/// What:
///     `enum PinRecord` is the three answers a look for a record has.
/// Why:
///     A damaged record must not look like a workspace that was never read,
///     and neither may look like one that pins nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PinRecord = { kind: 'absent' } | { kind: 'read', names: string[] } | { kind: 'damaged', why: string }
/// ```
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum PinRecord {
    /// No pass has written one.
    Absent,
    /// The nightlies the workspace pinned,
    /// which may be none.
    /// `Vec<String>` is a growable list of owned strings,
    /// as the record's text is dropped after the look.
    Read(
        /// The dated nightlies.
        Vec<String>,
    ),
    /// A file is there and is not a whole record of this workspace.
    Damaged(
        /// Why the file is no whole record of this workspace.
        String,
    ),
}

/// What:
///     `record_name` is the name of the record of one workspace.
///     `as_os_str().as_encoded_bytes()` lends the bytes of the path,
///     and `hex` writes their hash as text.
///     `String` is a new text the caller owns.
/// Why:
///     A path holds characters a file name cannot,
///     and the writer and the reader name one file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const recordName = (workspace: string): string => sha256(workspace)
/// ```
fn record_name(workspace: &Path) -> String {
    return crate::verify::hex(&Sha256::digest(workspace.as_os_str().as_encoded_bytes()));
}

/// What:
///     `is_one_line` says whether a text holds no line break.
///     `&&str` is a borrow of a borrowed text,
///     which is what `filter` hands its function.
/// Why:
///     A record holds the workspace on one line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isOneLine = (text: string): boolean => !text.includes('\\n')
/// ```
fn is_one_line(text: &&str) -> bool {
    return !text.contains('\n');
}

/// What:
///     The path of the record of one workspace.
///     `&Path` arguments are lent,
///     and `PathBuf` is a new path the caller owns.
/// Why:
///     Reader,
///     writer and the line that names a damaged record agree on it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const recordFile = (state: string, workspace: string): string
/// ```
pub(crate) fn record_file(
    state: &Path,
    workspace: &Path,
) -> PathBuf {
    return state.join(PINS_FOLDER).join(record_name(workspace));
}

/// What:
///     Looks for the record of one workspace and judges it whole or damaged.
/// Why:
///     A workspace that cannot be read is judged by what this answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readPinRecord(state: string, workspace: string): PinRecord
/// ```
pub(crate) fn read_pin_record(
    state: &Path,
    workspace: &Path,
) -> PinRecord {
    // What:
    //     `match` picks a branch by the shape of the `Result`: `Ok(found)` holds the text, `Err(error)` the failure.
    //     `PinRecord::Absent` and `PinRecord::Damaged(...)` are answers of the enum.
    // Why:
    //     A file that is not there is a workspace never read, and any other failure is damage.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { text = readSmallText(file) } catch (error) { return error.code === 'ENOENT' ? absent : damaged(error) }
    // ```
    let text: String = match read_small_text(&record_file(state, workspace), RECORD_BYTES) {
        Ok(found) => found,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return PinRecord::Absent,
        Err(error) => return PinRecord::Damaged(error.to_string()),
    };
    // What:
    //     `let ... else` takes the two parts out of `Some((digest, body))` and runs the block when there is no line break.
    //     `split_once` answers borrowed views of the text on each side of the first line break.
    // Why:
    //     A file without a first line is not a record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const at = text.indexOf('\\n'); if (at < 0) return damaged
    // ```
    let Some((digest, body)) = text.split_once('\n') else {
        return PinRecord::Damaged(String::from("it is not a whole record"));
    };
    // A half written or altered record has another hash than the one it starts with.
    if digest != crate::verify::hex(&Sha256::digest(body.as_bytes())) {
        return PinRecord::Damaged(String::from("it is not a whole record"));
    }
    // What:
    //     `lines()` hands out the lines one at a time, and `next()` takes the first of them as `Some(line)` or `None`.
    // Why:
    //     The first line of the body is the workspace the record belongs to.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [first, ...names] = body.split('\\n')
    // ```
    let mut lines = body.lines();
    if lines.next().map(Path::new) != Some(workspace) {
        return PinRecord::Damaged(String::from("it names another workspace"));
    }
    // What:
    //     `map(String::from)` makes an owned string of each borrowed line, and `collect()` gathers them into the list.
    // Why:
    //     The answer outlives the text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { kind: read, names: [...names] }
    // ```
    return PinRecord::Read(lines.map(String::from).collect());
}

/// What:
///     Writes the record of one workspace,
///     unless the one on the disk already says the same.
///     `&[String]` is a borrowed view of the names.
///     `Result<(), String>` is success with nothing to hand back,
///     or the reason it failed.
/// Why:
///     A pass that finds nothing changed writes nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writePinRecord(state: string, workspace: string, names: string[]): void
/// ```
pub(crate) fn write_pin_record(
    state: &Path,
    workspace: &Path,
    names: &[String],
) -> Result<(), String> {
    // What:
    //     `to_vec()` copies the borrowed names into a list this function may change, and `sort` orders it.
    //     `mut` allows that change.
    // Why:
    //     The same pins give the same record, in whatever order the files were read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const sorted = [...names].sort()
    // ```
    let mut sorted: Vec<String> = names.to_vec();
    sorted.sort();
    if read_pin_record(state, workspace) == PinRecord::Read(sorted.clone()) {
        return Ok(());
    }
    // What:
    //     `let ... else` takes the text out of `Some(text)` when the path is UTF-8.
    // Why:
    //     A path with a line break, or one that is not text, cannot be a line of the record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (workspace.includes('\\n')) throw new Error(...)
    // ```
    let Some(path) = workspace.to_str().filter(is_one_line) else {
        return Err(format!(
            "{} cannot be written as one line",
            workspace.display()
        ));
    };
    // What:
    //     `format!` builds a `String` from a template, and `push_str` appends to it.
    // Why:
    //     The body is what the first line is the hash of.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const body = [path, ...sorted].map(line => line + '\\n').join('')
    // ```
    let mut body: String = format!("{path}\n");
    for name in &sorted {
        body.push_str(name);
        body.push('\n');
    }
    let text: String = format!(
        "{}\n{body}",
        crate::verify::hex(&Sha256::digest(body.as_bytes()))
    );
    if text.len() > RECORD_BYTES {
        return Err(format!(
            "the record of {path} would be over {RECORD_BYTES} bytes"
        ));
    }
    // What:
    //     `record_file(...)` is asked for its last part, the name `save_staged` writes in the folder.
    //     `unwrap_or_default` answers empty text if there were none, which a hash name never is.
    // Why:
    //     The write and the read name one file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // saveStaged(folder, basename(recordFile(state, workspace)), text)
    // ```
    return save_staged(&state.join(PINS_FOLDER), &record_name(workspace), &text);
}

/// What:
///     Removes the record of one workspace.
/// Why:
///     A workspace confirmed gone pins nothing any more.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function dropPinRecord(state: string, workspace: string): void
/// ```
pub(crate) fn drop_pin_record(
    state: &Path,
    workspace: &Path,
) {
    // `let _ =` drops the answer on purpose: a record that could not be removed is judged again by the next pass.
    let _ = fs::remove_file(record_file(state, workspace));
}

/// What:
///     Removes every record whose workspace is confirmed gone.
/// Why:
///     A workspace whose build folder and list entry are both gone is read by no pass,
///     so only this walk ends its record.
///     A damaged record names no workspace for certain and is left.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function forgetPinsOfGoneWorkspaces(state: string, deadline: Deadline): void
/// ```
pub(crate) fn forget_pins_of_gone_workspaces(
    state: &Path,
    deadline: &Deadline,
) {
    // What:
    //     `let ... else` leaves the function when the folder cannot be listed.
    //     `flatten()` passes over entries that could not be read.
    // Why:
    //     There may be no record yet.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const entry of readdirSync(folder)) { ... }
    // ```
    let Ok(listing) = fs::read_dir(state.join(PINS_FOLDER)) else {
        return;
    };
    for entry in listing.flatten() {
        if deadline.passed() {
            return;
        }
        let Ok(text) = read_small_text(&entry.path(), RECORD_BYTES) else {
            continue;
        };
        // `lines().nth(1)` is the second line, the workspace.
        let Some(workspace) = text.lines().nth(1).map(Path::new) else {
            continue;
        };
        if workspace.is_absolute() && confirmed_gone(workspace) {
            let _ = fs::remove_file(entry.path());
        }
    }
}
