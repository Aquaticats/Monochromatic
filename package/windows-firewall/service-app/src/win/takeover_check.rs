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
///     `read_trusted_watches` reads the older watch list without following a link.
/// Why:
///     Takeover reads the file only after the trust check and refuses a link on open.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readTrustedWatches(watchesPath: string): string
/// ```
pub(crate) fn read_trusted_watches(watches_path: &Path) -> Result<String, String> {
    if is_reparse_point(watches_path)? {
        return Err(format!(
            "the older watch list {} is a link or junction",
            watches_path.display()
        ));
    }
    let mut file = std::fs::File::open(watches_path)
        .map_err(|error| return format!("cannot open {}: {error}", watches_path.display()))?;
    let metadata = file
        .metadata()
        .map_err(|error| return format!("cannot inspect {}: {error}", watches_path.display()))?;
    if (metadata.file_attributes() & REPARSE_POINT_ATTRIBUTE) != 0 {
        return Err(format!(
            "the older watch list {} is a link or junction",
            watches_path.display()
        ));
    }
    let mut text: String = String::new();
    file.read_to_string(&mut text)
        .map_err(|error| return format!("cannot read {}: {error}", watches_path.display()))?;
    return Ok(text);
}
