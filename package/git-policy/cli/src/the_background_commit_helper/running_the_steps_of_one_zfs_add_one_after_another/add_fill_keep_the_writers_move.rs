//! Move one path into a new trash entry and say where it went;
//! a path that is gone is passed over.

use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_directory_chain::DirectoryChain;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_entries::rename_at;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::identity_at;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_names::plain_components;
use crate::linux_file_and_disk_calls::the_names_a_trash_shares_and_the_manifest_it_records::the_names_and_the_manifest_of_the_trash::TRASH_PARENT;
use crate::linux_file_and_disk_calls::the_names_a_trash_shares_and_the_manifest_it_records::worktree_trash_manifest::{
    TrashManifest,
    entry_name,
};
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_exchange_trash::write_the_manifest_atomically;
use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::path::{
    Path,
    PathBuf,
};

/// Move one path into a new trash entry and say where it went.
///
/// # Errors
/// The path cannot be reached,
/// identified,
/// recorded,
/// or renamed.
pub(crate) fn set_aside_one(
    (trash, manifest): (&std::fs::File, &mut TrashManifest),
    chain: &mut DirectoryChain<'_>,
    clone_root: &Path,
    path: &[u8],
) -> Result<bool, String> {
    let shown: String = String::from_utf8_lossy(path).into_owned();
    let Ok(names) = plain_components(Path::new(OsStr::from_bytes(path))) else {
        return Err(format!("{shown} is not a plain path"));
    };
    let Some((name, parents)) = names.split_last() else {
        return Err(format!("{shown} is not a plain path"));
    };
    let holder = match chain.directory(parents) {
        Ok(found) => found,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(false),
        Err(error) => {
            return Err(format!(
                "{shown} cannot be reached without following a link ({error})"
            ));
        }
    };
    let entry: String = entry_name(manifest.entries.len());
    let identity = match identity_at(holder, name.as_os_str()) {
        Ok(found) => found,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(false),
        Err(error) => {
            return Err(format!(
                "{shown} cannot be set aside: it cannot be identified ({error})"
            ));
        }
    };
    manifest.entries.push(identity);
    // What: the writer count now names every trailing entry, or every non-inherited entry when an old manifest had no count.
    // Why:  a rewrite of an old manifest cannot tell its leave-outs from writers, so it keeps the whole non-inherited range as written.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // manifest.written = manifest.written === undefined ? manifest.entries.length - manifest.inherited : manifest.written + 1;
    // ```
    manifest.written = Some(match manifest.written {
        Some(count) => count + 1,
        None => manifest.entries.len().saturating_sub(manifest.inherited),
    });
    write_the_manifest_atomically(trash, manifest)?;
    if let Err(error) = rename_at(
        holder,
        name.as_os_str(),
        trash,
        OsStr::new(entry.as_str()),
        false,
    ) {
        if error.kind() == std::io::ErrorKind::NotFound {
            // The entry stays in the manifest; the emptying accepts an absent entry as `Removal::Absent`.
            return Ok(false);
        }
        return Err(format!(
            "{shown} cannot be set aside into the trash ({error})"
        ));
    }
    let kept: PathBuf = clone_root
        .join(TRASH_PARENT)
        .join(manifest.name.as_str())
        .join(entry.as_str());
    let line: String = format!(
        "{shown} was written while the worktree was still being made. The commit's version stands there now; yours is at {}.\n",
        kept.display()
    );
    let _written: std::io::Result<()> =
        std::io::Write::write_all(&mut std::io::stderr(), line.as_bytes());
    return Ok(true);
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "add_fill_keep_the_writers_move_tests.rs"]
mod tests;
