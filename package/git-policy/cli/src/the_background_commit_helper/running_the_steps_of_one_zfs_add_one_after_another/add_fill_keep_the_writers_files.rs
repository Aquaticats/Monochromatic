//! What:
//!  Moving into the clone's trash every path somebody wrote into the mounted
//!  clone after it was mounted,
//!  before the restore overwrites or removes it,
//!  and naming each one and where its bytes are once at the add's end.
//! Why:
//!  The clone stands at the destination before the restore runs,
//!  so an editor
//!  can write there.
//!  One rename into the trash keeps bytes,
//!  mode,
//!  times and a
//!  link as it is and costs nothing for a large file.
//!  The trash's own manifest
//!  carries the entries;
//!  a marker in each entry names the path it came from,
//!  so
//!  a killed and repeated add names what the first run set aside.

use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_fill_input_and_result::FillInput;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_directory_chain::DirectoryChain;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_entries::{
    entry_metadata_at,
    make_directory_at,
    rename_at,
};
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::{
    ObjectId,
    identity_at,
};
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_names::plain_components;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_open::{
    open_directory_at,
    open_file_at,
    open_root,
};
use crate::linux_file_and_disk_calls::the_names_a_trash_shares_and_the_manifest_it_records::the_names_and_the_manifest_of_the_trash::TRASH_PARENT;
use crate::linux_file_and_disk_calls::the_names_a_trash_shares_and_the_manifest_it_records::worktree_trash_manifest::{
    TrashManifest,
    entry_name,
};
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_exchange_trash::make_a_trash;
use crate::the_background_commit_helper::running_the_steps_of_one_zfs_add_one_after_another::add_fill_keep_the_writers_paths::{
    base_name,
    differing_paths,
    open_trash,
    read_marker,
    write_marker,
    write_manifest,
};
use std::ffi::{
    OsStr,
    OsString,
};
use std::io::Write as _;
use std::os::unix::ffi::OsStrExt;
use std::path::{
    Path,
    PathBuf,
};

fn set_aside(
    (trash, manifest): (&std::fs::File, &mut TrashManifest),
    chain: &mut DirectoryChain<'_>,
    path: &[u8],
    shown: &str,
    entry_index: usize,
) -> Result<(), String> {
    let Ok(names) = plain_components(Path::new(OsStr::from_bytes(path))) else {
        return Err(format!("{shown} is not a plain path"));
    };
    let Some((name, parents)) = names.split_last() else {
        return Err(format!("{shown} is not a plain path"));
    };
    let parent = match chain.directory(parents) {
        Ok(found) => found,
        Err(error) => {
            return Err(format!(
                "{shown} cannot be reached without following a link ({error})"
            ));
        }
    };
    let entry: String = entry_name(entry_index);
    let entry_dir: std::fs::File = match open_directory_at(trash, OsStr::new(entry.as_str())) {
        Ok(found) => found,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            match make_directory_at(trash, OsStr::new(entry.as_str()), 0o700) {
                Ok(made) if made => {}
                Ok(_already) => {}
                Err(refused) => {
                    return Err(format!(
                        "{shown} cannot be set aside: the trash entry {entry} cannot be made ({refused})"
                    ));
                }
            }
            match open_directory_at(trash, OsStr::new(entry.as_str())) {
                Ok(found) => found,
                Err(refused) => {
                    return Err(format!(
                        "{shown} cannot be set aside: the trash entry {entry} cannot be opened ({refused})"
                    ));
                }
            }
        }
        Err(error) => {
            return Err(format!(
                "{shown} cannot be set aside: the trash entry {entry} cannot be opened ({error})"
            ));
        }
    };
    write_marker(&entry_dir, path)
        .map_err(|reason| return format!("{shown} cannot be set aside: {reason}"))?;
    if manifest.entries.get(entry_index).is_none() {
        let identity: ObjectId =
            identity_at(trash, OsStr::new(entry.as_str())).map_err(|error| {
                return format!(
                    "{shown} cannot be set aside: the trash entry cannot be identified ({error})"
                );
            })?;
        manifest.entries.push(identity);
        write_manifest(trash, manifest)?;
    }
    rename_at(
        parent,
        name.as_os_str(),
        &entry_dir,
        name.as_os_str(),
        false,
    )
    .map_err(|error| return format!("{shown} cannot be set aside into the trash ({error})"))?;
    return Ok(());
}

/// Find an existing entry of this add that already names `path`,
/// so a resume
/// reuses it instead of making another.
fn entry_for(
    trash: &std::fs::File,
    manifest: &TrashManifest,
    path: &[u8],
) -> Option<usize> {
    for index in 0..manifest.entries.len() {
        let entry: String = entry_name(index);
        let Ok(dir) = open_directory_at(trash, OsStr::new(entry.as_str())) else {
            continue;
        };
        if read_marker(&dir).as_deref() == Some(path) {
            return Some(index);
        }
    }
    return None;
}

/// Read one trash's manifest inside a directory of another trash,
/// for an
/// inherited trash a previous attempt of this add left.
fn nested_manifest(dir: &std::fs::File) -> Option<TrashManifest> {
    let file: std::fs::File = open_file_at(dir, OsStr::new(".manifest")).ok()?;
    let mut bytes: Vec<u8> = Vec::new();
    std::io::Read::read_to_end(&mut std::io::Read::take(&file, 1_048_577), &mut bytes).ok()?;
    if bytes.len() > 1_048_576 {
        return None;
    }
    let text: String = String::from_utf8(bytes).ok()?;
    let name: String = String::from_utf8(vec![b'0'; 40]).ok()?;
    return TrashManifest::decode(name.as_str(), text.as_str()).ok();
}

/// Move kept entries out of inherited trashes into this trash's own entries,
/// so the service never deletes them,
/// and answer the manifest that names them.
fn adopt_inherited(
    trash: &std::fs::File,
    manifest: &TrashManifest,
) -> Result<TrashManifest, String> {
    let mut updated: TrashManifest = manifest.clone();
    if manifest.inherited == 0 {
        return Ok(updated);
    }
    for index in 0..manifest.inherited {
        let entry: String = entry_name(index);
        let Ok(dir) = open_directory_at(trash, OsStr::new(entry.as_str())) else {
            continue;
        };
        let Some(old) = nested_manifest(&dir) else {
            continue;
        };
        for old_index in 0..old.entries.len() {
            let old_name: String = entry_name(old_index);
            let Ok(old_dir) = open_directory_at(&dir, OsStr::new(old_name.as_str())) else {
                continue;
            };
            let Some(path) = read_marker(&old_dir) else {
                continue;
            };
            let Ok(base) = base_name(path.as_slice()) else {
                continue;
            };
            if entry_metadata_at(&old_dir, base.as_os_str()).is_err() {
                continue;
            }
            let new_name: String = entry_name(updated.entries.len());
            let identity: ObjectId =
                identity_at(&dir, OsStr::new(old_name.as_str())).map_err(|error| {
                    return format!("an inherited kept entry cannot be identified ({error})");
                })?;
            rename_at(
                &dir,
                OsStr::new(old_name.as_str()),
                trash,
                OsStr::new(new_name.as_str()),
                false,
            )
            .map_err(|error| {
                return format!("an inherited kept entry cannot be adopted ({error})");
            })?;
            updated.entries.push(identity);
            write_manifest(trash, &updated)?;
        }
    }
    return Ok(updated);
}

/// Set aside every path somebody wrote into the mounted clone,
/// in the clone's
/// trash,
/// before the restore writes over it.
///
/// # Errors
/// A path cannot be examined or renamed into the trash,
/// or its manifest cannot
/// be written;
/// the refusal names the path and the add ends before the restore.
pub(crate) fn set_aside_who_wrote(
    input: &FillInput<'_>,
    manifest: Option<TrashManifest>,
) -> Result<Option<TrashManifest>, String> {
    let root: std::fs::File = open_root(input.clone_root)
        .map_err(|error| return format!("the clone root cannot be opened ({error})"))?;
    let mut current: Option<TrashManifest> = manifest;
    if let Some(existing) = current.as_ref() {
        let trash: std::fs::File = open_trash(&root, existing, input.clone_root)?;
        let adopted: TrashManifest = adopt_inherited(&trash, existing)?;
        if adopted != *existing {
            write_manifest(&trash, &adopted)?;
        }
        current = Some(adopted);
    }
    let paths: Vec<Vec<u8>> = differing_paths(input)?;
    if paths.is_empty() {
        return Ok(current);
    }
    let mut manifest: TrashManifest = match current {
        Some(found) => found,
        None => {
            let made: TrashManifest = make_a_trash(&root, input.clone_root)?;
            let trash: std::fs::File = open_trash(&root, &made, input.clone_root)?;
            write_manifest(&trash, &made)?;
            made
        }
    };
    let trash: std::fs::File = open_trash(&root, &manifest, input.clone_root)?;
    let Ok(chain_root) = root.try_clone() else {
        return Err(String::from("the clone root cannot be held"));
    };
    let Ok(mut chain) = DirectoryChain::new(&chain_root) else {
        return Err(String::from("the clone root cannot be walked"));
    };
    for path in &paths {
        let shown: String = String::from_utf8_lossy(path.as_slice()).into_owned();
        let index: usize = match entry_for(&trash, &manifest, path.as_slice()) {
            Some(found) => found,
            None => manifest.entries.len(),
        };
        set_aside(
            (&trash, &mut manifest),
            &mut chain,
            path.as_slice(),
            shown.as_str(),
            index,
        )?;
    }
    write_manifest(&trash, &manifest)?;
    return Ok(Some(manifest));
}
