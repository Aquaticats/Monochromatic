//! What:
//! The private record that lets one folder do what another folder is allowed to do,
//! and the per-folder marker that forbids borrowing there.
//! Why:
//! A person grants the permission by naming the donor folder to `chromapm allow --same-allowance-as`,
//! or by an `install` the person started,
//! and the record stands in the person's private state folder,
//! so a downloaded folder cannot write it and no `.git` file decides who may borrow.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-borrowed-allowance-of-a-folder.ts
//! export function recordSameAllowanceAs(env: EnvMap, home: string, destination: string, donor: string): void
//! export function readBorrowedDonor(env: EnvMap, home: string, checkout: string): string | undefined
//! export function recordForbidden(env: EnvMap, home: string, checkout: string): void
//! ```

/// Imports the file-system module the record and marker are read and written through.
use std::fs;
/// Imports the borrowed and owned path types.
/// `Path` is the borrowed view and `PathBuf` the owned one.
/// Why:
/// Every function takes a folder to read or write without taking ownership of it.
use std::path::{
    Path,
    PathBuf,
};

/// Imports `ToolchainError` from `super::error`,
/// the one failure type every toolchain command answers with.
use super::error::ToolchainError;
/// Imports `EnvMap` from `super::scope`,
/// which names the person's state folder.
use super::scope::EnvMap;
/// Imports the list file's relative path,
/// so the record learns whether the donor's list is allowed by reading the same file the hooks read.
use super::the_folders_a_checkout_adds_to_path::CHECKOUT_LIST_RELATIVE_PATH;
/// Imports `write_atomically_with_mode` from `super::util`,
/// the temporary-beside-and-rename write that makes the record private and changes it in one step.
use super::util::write_atomically_with_mode;
/// Imports where the allowed copies stand and how their private folders are made.
use super::where_a_persons_allowances_stand::{
    PRIVATE_FILE_MODE,
    allowed_list_file,
    allowed_lists_root,
    make_private_folders,
};

/// Imports the rule a path inside a printed sentence obeys,
/// which shows every character of it nobody can see.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// What:
/// The name of the file inside a destination folder's private state folder that names the donor it borrows from.
/// Why:
/// The hooks,
/// `doctor` and the writer must spell the file name the same way,
/// and `rg` finds the record and the hooks by one name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SAME_ALLOWANCE_AS_FILE_NAME = 'same-allowance-as'
/// ```
pub const SAME_ALLOWANCE_AS_FILE_NAME: &str = "same-allowance-as";

/// What:
/// The name of the marker `chromapm forbid` writes in a folder's private state folder.
/// Why:
/// A forbidden folder must not borrow another folder's allowance,
/// and the hooks and `doctor` read the same marker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FORBIDDEN_FILE_NAME = 'forbidden'
/// ```
pub const FORBIDDEN_FILE_NAME: &str = "forbidden";

/// What:
/// Answers the private state folder that belongs to one checkout's physical path.
/// Why:
/// The allowed copy and both records stand together under that folder,
/// so their paths share one spelling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function allowanceFolder(env: EnvMap, home: string, checkout: string): string {
///   const list = allowedListFile(env, home, checkout)
///   return dirname(list)
/// }
/// ```
fn allowance_folder(
    env: &EnvMap,
    home: &Path,
    checkout: &Path,
) -> Result<PathBuf, ToolchainError> {
    // What: the allowed copy's path, which names the checkout's physical folder.
    // Why: every record of one checkout hangs off the same folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const list = allowedListFile(env, home, checkout)
    // ```
    let list: PathBuf = allowed_list_file(env, home, checkout)?;
    return match list.parent() {
        Some(folder) => Ok(folder.to_path_buf()),
        None => Err(ToolchainError::failure(format!(
            "the allowed list path {} has no folder for the folder's records",
            shown_in_a_sentence(&list)
        ))),
    };
}

/// What:
/// Answers the record that names the donor a destination folder borrows from.
/// Why:
/// `chromapm allow`,
/// `install`,
/// `forbid`,
/// `doctor` and the tests name the same file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function sameAllowanceAsFile(env: EnvMap, home: string, destination: string): string {
///   return join(allowanceFolder(env, home, destination), SAME_ALLOWANCE_AS_FILE_NAME)
/// }
/// ```
pub fn same_allowance_as_file(
    env: &EnvMap,
    home: &Path,
    destination: &Path,
) -> Result<PathBuf, ToolchainError> {
    // What: the folder of the destination's own records.
    // Why: the borrowed-allowance record stands beside its allowed list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return join(allowanceFolder(env, home, destination), SAME_ALLOWANCE_AS_FILE_NAME)
    // ```
    let folder: PathBuf = allowance_folder(env, home, destination)?;
    return Ok(folder.join(SAME_ALLOWANCE_AS_FILE_NAME));
}

/// What:
/// Answers the marker file that forbids a folder from borrowing another folder's allowance.
/// Why:
/// The writer,
/// the hooks and `doctor` name the same marker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function forbiddenFile(env: EnvMap, home: string, checkout: string): string {
///   return join(allowanceFolder(env, home, checkout), FORBIDDEN_FILE_NAME)
/// }
/// ```
pub fn forbidden_file(
    env: &EnvMap,
    home: &Path,
    checkout: &Path,
) -> Result<PathBuf, ToolchainError> {
    // What: the folder of the checkout's own records.
    // Why: the marker stands beside the allowed list of the folder it forbids.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return join(allowanceFolder(env, home, checkout), FORBIDDEN_FILE_NAME)
    // ```
    let folder: PathBuf = allowance_folder(env, home, checkout)?;
    return Ok(folder.join(FORBIDDEN_FILE_NAME));
}

/// What:
/// Answers the checkout's list bytes when its allowed copy exists and holds the same bytes.
/// Why:
/// `doctor` and the writer both need the proof that a folder is allowed on its own path,
/// which the hooks make by comparing the two files byte for byte.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function allowedListBytes(env: EnvMap, home: string, checkout: string): Uint8Array | undefined {
///   let bytes; try { bytes = readFileSync(join(checkout, '.chromapm/environment.list')) } catch { return undefined }
///   try { const allowed = readFileSync(allowedListFile(env, home, checkout)); return equals(allowed, bytes) ? bytes : undefined } catch { return undefined }
/// }
/// ```
pub(crate) fn allowed_list_bytes(
    env: &EnvMap,
    home: &Path,
    checkout: &Path,
) -> Option<Vec<u8>> {
    // What: the checkout's own folders list.
    // Why: the allowed copy must equal those exact bytes to count.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes = readFileSync(join(checkout, '.chromapm/environment.list'))
    // ```
    let list_path: PathBuf = checkout.join(CHECKOUT_LIST_RELATIVE_PATH);
    // What: `.ok()?` turns the read into no bytes for a missing or unreadable list.
    // Why: a folder without a readable list is not allowed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { bytes = readFileSync(listPath) } catch { return undefined }
    // ```
    let bytes: Vec<u8> = fs::read(&list_path).ok()?;
    // What: `?` returns `None` when the allowed copy's path cannot be resolved.
    // Why: an unresolved folder has no allowed copy to compare with.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const allowedFile = allowedListFile(env, home, checkout)
    // ```
    let allowed_file: PathBuf = allowed_list_file(env, home, checkout).ok()?;
    // What: `?` returns `None` when the allowed copy is missing or unreadable.
    // Why: a list without a readable copy is not allowed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { allowed = readFileSync(allowedFile) } catch { return undefined }
    // ```
    let allowed: Vec<u8> = fs::read(&allowed_file).ok()?;
    if allowed == bytes {
        return Some(bytes);
    }
    return None;
}

/// What:
/// Writes the record that lets `destination` do what `donor` is allowed to do,
/// after proving that `donor`'s own folders list has a matching allowed copy.
/// Why:
/// The record is the security boundary:
/// only a command the person started can write it into the person's state folder,
/// and it never names a folder that is not itself allowed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function recordSameAllowanceAs(env: EnvMap, home: string, destination: string, donor: string): void {
///   const donorPhysical = realpathSync(donor)
///   if (allowedListBytes(env, home, donorPhysical) === undefined) throw new Error('donor list not allowed')
///   const file = sameAllowanceAsFile(env, home, destination)
///   makePrivateFolders(...)
///   writeAtomicallyWithMode(file, Buffer.from(donorPhysical), 0o600)
///   removeForbidden(env, home, destination)
/// }
/// ```
pub fn record_same_allowance_as(
    env: &EnvMap,
    home: &Path,
    destination: &Path,
    donor: &Path,
) -> Result<(), ToolchainError> {
    // What: the donor's physical path, which the record holds.
    // Why: a link name that later moves must not redirect the record to another folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const donorPhysical = realpathSync(donor)
    // ```
    let donor_physical: PathBuf = match fs::canonicalize(donor) {
        Ok(path) => path,
        Err(error) => {
            return Err(ToolchainError::failure(format!(
                "cannot resolve the donor folder {} for its borrowed allowance: {error}",
                shown_in_a_sentence(donor)
            )));
        }
    };
    // What: checks that the donor's own list has a matching allowed copy.
    // Why: a folder that is not itself allowed cannot lend a permission it does not have.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (allowedListBytes(env, home, donorPhysical) === undefined) throw new Error(...)
    // ```
    if allowed_list_bytes(env, home, &donor_physical).is_none() {
        return Err(ToolchainError::failure(format!(
            "the donor folder {} has no allowed folders list to lend; allow that folder first",
            shown_in_a_sentence(&donor_physical)
        )));
    }
    // What: the record path inside the destination's private state folder.
    // Why: the path fixes the destination folder this record grants.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const file = sameAllowanceAsFile(env, home, destination)
    // ```
    let file: PathBuf = same_allowance_as_file(env, home, destination)?;
    let Some(parent) = file.parent() else {
        return Err(ToolchainError::failure(format!(
            "the borrowed allowance path {} has no folder to write it in",
            shown_in_a_sentence(&file)
        )));
    };
    let root: PathBuf = allowed_lists_root(env, home);
    let Some(base) = root.parent() else {
        return Err(ToolchainError::failure(format!(
            "the allowed lists folder {} has no folder above it to make",
            shown_in_a_sentence(&root)
        )));
    };
    // What: makes every folder of the private path with the owner-only mode.
    // Why: the record is readable by the person alone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // makePrivateFolders(base, parent)
    // ```
    make_private_folders(base, parent)?;
    // What: the donor's physical path as the exact bytes the record holds.
    // Why: the hooks read the whole file as text, so a newline in a folder name stays part of the path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes = Buffer.from(donorPhysical)
    // ```
    let bytes: Vec<u8> = donor_physical.as_os_str().as_encoded_bytes().to_vec();
    // What: writes the record in one step with mode `0600`.
    // Why: a reader sees the old record or the new one, never a partial word.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeAtomicallyWithMode(file, bytes, 0o600)
    // ```
    write_atomically_with_mode(&file, &bytes, Some(PRIVATE_FILE_MODE))?;
    // What: removes the marker an earlier `chromapm forbid` left in this folder.
    // Why: allowing the borrowed folders again ends the earlier forbid.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // removeForbidden(env, home, destination)
    // ```
    remove_forbidden(env, home, destination)?;
    return Ok(());
}

/// What:
/// Reads the donor folder named in a destination folder's record,
/// or nothing when no record stands there.
/// Why:
/// `chromapm doctor` reports the borrowed folders from this record,
/// and removing one trailing line break lets a person-written record still name the path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function readBorrowedDonor(env: EnvMap, home: string, checkout: string): string | undefined {
///   let bytes; try { bytes = readFileSync(sameAllowanceAsFile(env, home, checkout)) } catch { return undefined }
///   const raw = bytes.toString('utf8')
///   if (existsSync(raw)) return raw
///   return raw.replace(/\r?\n$/, '')
/// }
/// ```
pub fn read_borrowed_donor(
    env: &EnvMap,
    home: &Path,
    checkout: &Path,
) -> Result<Option<PathBuf>, ToolchainError> {
    // What: the record's path.
    // Why: the read names one file under the checkout's state folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const file = sameAllowanceAsFile(env, home, checkout)
    // ```
    let file: PathBuf = same_allowance_as_file(env, home, checkout)?;
    // What: the record's exact bytes, or `None` when it is not there.
    // Why: a folder without a record borrows nothing and is no failure.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { bytes = readFileSync(file) } catch (error) { if (error.code === 'ENOENT') return undefined; throw error }
    // ```
    let bytes: Vec<u8> = match fs::read(&file) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => {
            return Err(ToolchainError::failure(format!(
                "cannot read the borrowed allowance {}: {error}",
                shown_in_a_sentence(&file)
            )));
        }
    };
    // What: the record's bytes read as text, with bytes that are no text replaced.
    // Why: the record holds a path's bytes and the caller compares paths.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = new TextDecoder().decode(bytes)
    // ```
    let text: String = String::from_utf8_lossy(&bytes).into_owned();
    // What: the path exactly as the record holds it, when a folder stands there.
    // Why: a folder name that ends with a line break is itself a valid path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const raw = PathBuf.from(text)
    // if (raw.exists()) return raw
    // ```
    let raw: PathBuf = PathBuf::from(&text);
    if raw.exists() {
        return Ok(Some(raw));
    }
    // What: the path with one trailing CRLF or line break removed.
    // Why: a person may write the donor path as one line, and the path itself then ends none with a break.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return raw.replace(/\r?\n$/, '')
    // ```
    let trimmed: &str = match text.strip_suffix("\r\n") {
        Some(cut) => cut,
        None => text.strip_suffix('\n').unwrap_or(&text),
    };
    let trimmed_path: &str = match trimmed.strip_suffix('\r') {
        Some(cut) => cut,
        None => trimmed,
    };
    return Ok(Some(PathBuf::from(trimmed_path)));
}

/// What:
/// Removes the borrowed-allowance record of a checkout when one is there.
/// Why:
/// `chromapm forbid` takes back the borrowed permission and leaves no record that could name a donor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function removeSameAllowanceAs(env: EnvMap, home: string, checkout: string): boolean {
///   try { unlinkSync(sameAllowanceAsFile(env, home, checkout)); return true }
///   catch (error) { if (error.code === 'ENOENT') return false; throw error }
/// }
/// ```
pub fn remove_same_allowance_as(
    env: &EnvMap,
    home: &Path,
    checkout: &Path,
) -> Result<bool, ToolchainError> {
    // What: the record's path.
    // Why: the removal names the exact file the writer made.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const file = sameAllowanceAsFile(env, home, checkout)
    // ```
    let file: PathBuf = same_allowance_as_file(env, home, checkout)?;
    // What: removes the record and answers whether there was one.
    // Why: `chromapm forbid` reports whether it took a borrowed permission back.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { unlinkSync(file); return true } catch (error) { if (error.code === 'ENOENT') return false; throw error }
    // ```
    return match fs::remove_file(&file) {
        Ok(()) => Ok(true),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(ToolchainError::failure(format!(
            "cannot remove the borrowed allowance {}: {error}",
            shown_in_a_sentence(&file)
        ))),
    };
}

/// What:
/// Writes the marker that forbids a checkout from borrowing another folder's allowance.
/// Why:
/// `chromapm forbid` must stop both the folder's own allowance and any borrowed one,
/// even when the folder has no allowed copy and no borrowed record yet.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function recordForbidden(env: EnvMap, home: string, checkout: string): void {
///   const marker = forbiddenFile(env, home, checkout)
///   makePrivateFolders(...)
///   writeAtomicallyWithMode(marker, Buffer.from('forbidden\n'), 0o600)
/// }
/// ```
pub fn record_forbidden(
    env: &EnvMap,
    home: &Path,
    checkout: &Path,
) -> Result<(), ToolchainError> {
    // What: the marker's path.
    // Why: the marker stands in the checkout's private state folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const marker = forbiddenFile(env, home, checkout)
    // ```
    let marker: PathBuf = forbidden_file(env, home, checkout)?;
    let Some(parent) = marker.parent() else {
        return Err(ToolchainError::failure(format!(
            "the forbidden marker {} has no folder to write it in",
            shown_in_a_sentence(&marker)
        )));
    };
    let root: PathBuf = allowed_lists_root(env, home);
    let Some(base) = root.parent() else {
        return Err(ToolchainError::failure(format!(
            "the allowed lists folder {} has no folder above it to make",
            shown_in_a_sentence(&root)
        )));
    };
    // What: makes every folder of the private path with the owner-only mode.
    // Why: the marker is readable by the person alone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // makePrivateFolders(base, parent)
    // ```
    make_private_folders(base, parent)?;
    // What: writes the marker in one step with mode `0600`.
    // Why: a reader sees the marker whole or not at all.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeAtomicallyWithMode(marker, Buffer.from('forbidden\n'), 0o600)
    // ```
    write_atomically_with_mode(&marker, b"forbidden\n", Some(PRIVATE_FILE_MODE))?;
    return Ok(());
}

/// What:
/// Removes the marker that forbids a checkout from borrowing,
/// when one is there.
/// Why:
/// `chromapm allow` and `chromapm install` restore the folder's permission,
/// so the marker must not keep the borrowed folders away.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function removeForbidden(env: EnvMap, home: string, checkout: string): void {
///   try { unlinkSync(forbiddenFile(env, home, checkout)) } catch (error) { if (error.code !== 'ENOENT') throw error }
/// }
/// ```
pub fn remove_forbidden(
    env: &EnvMap,
    home: &Path,
    checkout: &Path,
) -> Result<(), ToolchainError> {
    // What: the marker's path.
    // Why: the removal names the exact marker the writer made.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const marker = forbiddenFile(env, home, checkout)
    // ```
    let marker: PathBuf = forbidden_file(env, home, checkout)?;
    // What: ignores the marker already being absent.
    // Why: allowing a folder that was never forbidden changes nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { unlinkSync(marker) } catch (error) { if (error.code !== 'ENOENT') throw error }
    // ```
    match fs::remove_file(&marker) {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => {
            return Err(ToolchainError::failure(format!(
                "cannot remove the forbidden marker {}: {error}",
                shown_in_a_sentence(&marker)
            )));
        }
    }
    return Ok(());
}

/// What:
/// Answers whether a checkout has the marker that forbids borrowing.
/// Why:
/// The hooks and `doctor` ask this before reading a borrowed record,
/// so a forbidden folder borrows nothing even when a record still names a donor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function isForbidden(env: EnvMap, home: string, checkout: string): boolean {
///   return existsSync(forbiddenFile(env, home, checkout))
/// }
/// ```
pub fn is_forbidden(
    env: &EnvMap,
    home: &Path,
    checkout: &Path,
) -> Result<bool, ToolchainError> {
    // What: the marker's path.
    // Why: the caller needs a yes or no about that exact file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return existsSync(forbiddenFile(env, home, checkout))
    // ```
    let marker: PathBuf = forbidden_file(env, home, checkout)?;
    return Ok(marker.is_file());
}
