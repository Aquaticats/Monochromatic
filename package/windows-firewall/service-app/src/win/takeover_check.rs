//! What:
//!     Inspecting the older watch file's links,
//!     owner and rights and reading its text only after that check.
//! Why:
//!     Takeover must not trust a watch file ordinary users can change or a path that follows a link.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function inspectWatchFileTrust(dataFolder: string, watchesPath: string): WatchFileTrust
//! export function readTrustedWatches(watchesPath: string): string
//! ```

/// What:
///     `Read` provide the read,
///     buffered-line and write methods this module calls.
/// Why:
///     Files and command input are read and written through standard IO traits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Read } from 'std::io';
/// ```
use std::io::Read;
/// What:
///     `MetadataExt` expose Windows file attribute bits on metadata.
/// Why:
///     A reparse point is recognized by its Windows attribute bit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MetadataExt } from 'std::os::windows::fs';
/// ```
use std::os::windows::fs::MetadataExt;
/// What:
///     `Path` name file and folder places as borrowed or owned paths.
/// Why:
///     The takeover steps pass every file and folder place as one standard path value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Path } from 'std::path';
/// ```
use std::path::Path;

/// What:
///     `WatchFileTrust` check the older watch file and data folder owner and rights.
/// Why:
///     An untrusted older file is refused before any takeover change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WatchFileTrust } from 'crate::takeover_trust';
/// ```
use crate::takeover_trust::WatchFileTrust;
/// What:
///     `is_reparse_point` detect reparse points on Windows entries.
/// Why:
///     A link or junction in the older watch path is refused,
///     never followed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { is_reparse_point } from 'crate::win::acl_data_folder';
/// ```
use crate::win::acl_data_folder::is_reparse_point;
/// What:
///     `DaclReport, inspect_dacl` read the watch file owner and DACL report.
/// Why:
///     Trust checks compare every allowed,
///     writer and replacer account.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DaclReport, inspect_dacl } from 'crate::win::acl_inspect';
/// ```
use crate::win::acl_inspect::{
    DaclReport,
    inspect_dacl,
};

/// What:
///     `REPARSE_POINT_ATTRIBUTE` is the Windows file attribute marking links and junctions.
/// Why:
///     A file opened with a link race must still be refused when its handle reports a reparse point.
const REPARSE_POINT_ATTRIBUTE: u32 = 0x400;

/// What:
///     `has_reparse_ancestor` says whether a path or any existing parent is a link or junction.
/// Why:
///     No link followed anywhere above the data folder may redirect the watch file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hasReparseAncestor(path: string): boolean
/// ```
fn has_reparse_ancestor(path: &Path) -> Result<bool, String> {
    for ancestor in path.ancestors() {
        if ancestor.as_os_str().is_empty() {
            continue;
        }
        if is_reparse_point(ancestor)? {
            return Ok(true);
        }
    }
    return Ok(false);
}

/// What:
///     `inspect_watches_trust` fills the pure trust record from the actual file and folder.
/// Why:
///     The person sees why an untrusted older watch list is refused before anything changes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function inspectWatchesTrust(dataFolder: string, watchesPath: string): WatchFileTrust
/// ```
pub(crate) fn inspect_watches_trust(
    data_folder: &Path,
    watches_path: &Path,
) -> Result<WatchFileTrust, String> {
    let file_metadata = std::fs::symlink_metadata(watches_path)
        .map_err(|error| return format!("cannot inspect {}: {error}", watches_path.display()))?;
    let folder_metadata = std::fs::symlink_metadata(data_folder)
        .map_err(|error| return format!("cannot inspect {}: {error}", data_folder.display()))?;
    let file_dacl: DaclReport = inspect_dacl(watches_path)?;
    let folder_dacl: DaclReport = inspect_dacl(data_folder)?;
    return Ok(WatchFileTrust {
        file_is_regular: file_metadata.file_type().is_file(),
        folder_is_directory: folder_metadata.file_type().is_dir(),
        file_is_link: is_reparse_point(watches_path)?,
        folder_is_link: has_reparse_ancestor(data_folder)?,
        folder_protected: folder_dacl.protected,
        file_owner_trusted: file_dacl.owner_trusted,
        folder_owner_trusted: folder_dacl.owner_trusted,
        file_foreign_writer: file_dacl.foreign_writer,
        file_foreign_replacer: file_dacl.foreign_replacer,
        file_foreign_allow: file_dacl.foreign_allow,
        folder_foreign_writer: folder_dacl.foreign_writer,
        folder_foreign_replacer: folder_dacl.foreign_replacer,
        folder_foreign_allow: folder_dacl.foreign_allow,
        file_allowed_count: file_dacl.allowed_count,
        folder_allowed_count: folder_dacl.allowed_count,
    });
}

/// What:
///     `inspect_takeover_record_trust` reads the data folder and optional record owner,
///     rights and links before any record is read.
/// Why:
///     An ordinary user may create `%ProgramData%\wfwc` and a made-up record first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function inspectTakeoverRecordTrust(dataFolder: string, recordPath: string): WatchFileTrust | null
/// ```
pub(crate) fn inspect_takeover_record_trust(
    data_folder: &Path,
    record_path: &Path,
) -> Result<Option<WatchFileTrust>, String> {
    let folder_metadata = match std::fs::symlink_metadata(data_folder) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => {
            return Err(format!(
                "cannot inspect the data folder {}: {error}",
                data_folder.display()
            ));
        }
    };
    let folder_is_link: bool = has_reparse_ancestor(data_folder)?;
    let folder_is_directory: bool = folder_metadata.file_type().is_dir() && !folder_is_link;
    let mut trust: WatchFileTrust = WatchFileTrust {
        file_is_regular: true,
        file_owner_trusted: true,
        file_allowed_count: 1,
        folder_is_directory,
        folder_is_link,
        ..WatchFileTrust::default()
    };
    if folder_is_directory {
        let folder_dacl: DaclReport = inspect_dacl(data_folder)?;
        trust.folder_protected = folder_dacl.protected;
        trust.folder_owner_trusted = folder_dacl.owner_trusted;
        trust.folder_foreign_writer = folder_dacl.foreign_writer;
        trust.folder_foreign_replacer = folder_dacl.foreign_replacer;
        trust.folder_foreign_allow = folder_dacl.foreign_allow;
        trust.folder_allowed_count = folder_dacl.allowed_count;
    }
    let file_metadata = match std::fs::symlink_metadata(record_path) {
        Ok(metadata) => Some(metadata),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
        Err(error) => {
            return Err(format!(
                "cannot inspect the takeover record {}: {error}",
                record_path.display()
            ));
        }
    };
    if let Some(metadata) = file_metadata {
        let file_is_link: bool = is_reparse_point(record_path)?;
        let file_is_regular: bool = metadata.file_type().is_file() && !file_is_link;
        trust.file_is_regular = file_is_regular;
        trust.file_is_link = file_is_link;
        if file_is_regular {
            let file_dacl: DaclReport = inspect_dacl(record_path)?;
            trust.file_owner_trusted = file_dacl.owner_trusted;
            trust.file_foreign_writer = file_dacl.foreign_writer;
            trust.file_foreign_replacer = file_dacl.foreign_replacer;
            trust.file_foreign_allow = file_dacl.foreign_allow;
            trust.file_allowed_count = file_dacl.allowed_count;
        } else {
            trust.file_owner_trusted = false;
            trust.file_allowed_count = 0;
        }
    }
    return Ok(Some(trust));
}

/// What:
///     `read_trusted_watches` reads the older watch list without following a link.
/// Why:
///     Takeover reads the file only after the trust check and refuses a link on open.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readTrustedWatches(watchesPath: string): string
/// ```
pub(crate) fn read_trusted_watches(watches_path: &Path) -> Result<String, String> {
    return read_trusted_file(watches_path, "the older watch list");
}

/// What:
///     `read_trusted_record` reads the takeover journal without following a link.
/// Why:
///     The record is read only after the owner,
///     rights and link check passes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readTrustedRecord(recordPath: string): string
/// ```
pub(crate) fn read_trusted_record(record_path: &Path) -> Result<String, String> {
    return read_trusted_file(record_path, "the takeover record");
}

/// What:
///     `read_trusted_file` reads one trusted file without following a link on open.
/// Why:
///     Watches and the takeover record share the link-safe open and read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readTrustedFile(path: string, subject: string): string
/// ```
fn read_trusted_file(
    path: &Path,
    subject: &str,
) -> Result<String, String> {
    if is_reparse_point(path)? {
        return Err(format!(
            "{subject} {} is a link or junction",
            path.display()
        ));
    }
    let mut file = std::fs::File::open(path)
        .map_err(|error| return format!("cannot open {}: {error}", path.display()))?;
    let metadata = file
        .metadata()
        .map_err(|error| return format!("cannot inspect {}: {error}", path.display()))?;
    if (metadata.file_attributes() & REPARSE_POINT_ATTRIBUTE) != 0 {
        return Err(format!(
            "{subject} {} is a link or junction",
            path.display()
        ));
    }
    let mut text: String = String::new();
    file.read_to_string(&mut text)
        .map_err(|error| return format!("cannot read {}: {error}", path.display()))?;
    return Ok(text);
}
