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
///     `Read` is the standard library's trait for reading bytes from a source;
///     it provides `read_to_string`,
///     which fills a `String` to the end of the file.
/// Why:
///     `read_trusted_file` opens the watch file or record and reads its whole text
///     with `read_to_string`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `fs.readFileSync(path, 'utf8')`.
/// import { readFileSync } from 'node:fs';
/// ```
use std::io::Read;
/// What:
///     `MetadataExt` is the Windows extension trait on `std::fs::Metadata`
///     that exposes the raw Windows attribute bits through `file_attributes`.
/// Why:
///     `is_reparse_point` reads the reparse-point attribute bit from each ancestor's metadata
///     to recognize a link or junction.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `fs.lstatSync(path).isSymbolicLink()`, though Windows junctions also count here.
/// ```
use std::os::windows::fs::MetadataExt;
/// What:
///     `Path` is the standard library's borrowed file-system path;
///     its sibling `PathBuf` is the owned form.
/// Why:
///     Every trust and read helper here takes the data folder,
///     watch file or record path
///     as a borrowed `&Path` to inspect or open it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a string path is enough in Node.
/// ```
use std::path::Path;

/// What:
///     `WatchFileTrust` is the collected trust facts of a data folder and watch file:
///     owner and rights of each,
///     foreign writers,
///     replacers and allowed accounts,
///     and whether either is a link.
/// Why:
///     `inspect_watches_trust` and `inspect_takeover_record_trust` fill it
///     so `check_watch_file_trust` and `check_takeover_record_trust` can list each trust problem.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WatchFileTrust } from './takeover_trust.ts';
/// ```
use crate::takeover_trust::WatchFileTrust;
/// What:
///     `is_reparse_point` says whether one Windows file-system entry is a reparse point,
///     which is how Windows marks links and junctions.
/// Why:
///     A link or junction at the watch file,
///     record or folder path is refused here,
///     never followed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isReparsePoint } from './acl_data_folder.ts';
/// ```
use crate::win::acl_data_folder::is_reparse_point;
/// What:
///     `DaclReport` is the inspected owner,
///     protection flag and foreign-account facts of one entry,
///     and `inspect_dacl` reads them from a path.
/// Why:
///     The trust inspections call `inspect_dacl` on the watch file or record and on the data folder
///     and copy those facts into `WatchFileTrust`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DaclReport, inspectDacl } from './acl_inspect.ts';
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
