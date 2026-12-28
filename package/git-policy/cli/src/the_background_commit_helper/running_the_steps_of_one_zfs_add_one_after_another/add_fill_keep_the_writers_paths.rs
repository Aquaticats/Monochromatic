//! What:
//!  Reading the clone and its trash for the files written while an add runs:
//!  the paths whose facts differ from the capture,
//!  the marker in a trash entry,
//!  and the opening of the trash.

use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_fill_input_and_result::FillInput;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_directory_chain::DirectoryChain;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_entries::{
    create_file_at,
    entry_metadata_at,
    read_link_at,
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
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_capture::{
    CapturedEntry,
    CapturedKind,
};
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_exchange_trash::write_the_manifest_atomically;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_encoding::{
    bytes_as_hexadecimal,
    hexadecimal_as_bytes,
};
use std::ffi::{
    OsStr,
    OsString,
};
use std::io::Write as _;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::MetadataExt;
use std::path::{
    Path,
    PathBuf,
};

const MARKER_NAME: &str = ".kept-path";

/// The most bytes of one marker.
const MARKER_LIMIT: usize = 8192;

/// The name written into the trash manifest for the package,
/// kept here so a
/// reader knows which entry is a kept file.
pub(crate) fn marker_of(path: &[u8]) -> String {
    return bytes_as_hexadecimal(path);
}

/// Make or open the trash directory `name` below the clone's trash parent.
pub(crate) fn open_trash(
    root: &std::fs::File,
    manifest: &TrashManifest,
    clone_root: &Path,
) -> Result<std::fs::File, String> {
    let claude: std::fs::File = open_directory_at(root, OsStr::new(".claude"))
        .map_err(|error| return format!("the clone's .claude cannot be opened ({error})"))?;
    let parent: std::fs::File = open_directory_at(&claude, OsStr::new("cli-git-trash"))
        .map_err(|error| return format!("the trash parent cannot be opened ({error})"))?;
    return open_directory_at(&parent, OsStr::new(manifest.name.as_str())).map_err(|error| {
        return format!(
            "the trash {} cannot be opened ({error})",
            clone_root.join(TRASH_PARENT).join(&manifest.name).display()
        );
    });
}

/// Whether the entries of `manifest` carry the same bytes as the trash on disk.
pub(crate) fn write_manifest(
    trash: &std::fs::File,
    manifest: &TrashManifest,
) -> Result<(), String> {
    return write_the_manifest_atomically(trash, manifest);
}

/// Whether one captured entry still has its captured facts,
/// read without
/// following a link.
pub(crate) fn facts_match(
    entry: &CapturedEntry,
    meta: &std::fs::Metadata,
    link_target: Option<&[u8]>,
) -> bool {
    let kind: CapturedKind = if meta.file_type().is_symlink() {
        CapturedKind::Link
    } else if meta.file_type().is_file() {
        CapturedKind::Regular
    } else {
        return false;
    };
    if kind != entry.kind
        || meta.len() != entry.size
        || (meta.mtime(), meta.mtime_nsec() as u32) != entry.mtime
        || (meta.ctime(), meta.ctime_nsec() as u32) != entry.ctime
        || ((meta.mode() & 0o100) != 0) != entry.executable
    {
        return false;
    }
    if kind == CapturedKind::Link && link_target != entry.link_target.as_deref() {
        return false;
    }
    return true;
}

/// One path below the clone root whose facts differ from the capture,
/// or an
/// untracked path the clean removes.
pub(crate) fn differing_paths(input: &FillInput<'_>) -> Result<Vec<Vec<u8>>, String> {
    let root: std::fs::File = open_root(input.clone_root)
        .map_err(|error| return format!("the clone root cannot be opened ({error})"))?;
    let Ok(mut chain) = DirectoryChain::new(&root) else {
        return Err(String::from("the clone root cannot be walked"));
    };
    let mut paths: Vec<Vec<u8>> = Vec::new();
    for entry in &input.capture.entries {
        let shown: String = String::from_utf8_lossy(entry.path.as_slice()).into_owned();
        let Ok(names) = plain_components(Path::new(OsStr::from_bytes(entry.path.as_slice())))
        else {
            return Err(format!("{shown} is not a plain path"));
        };
        let Some((name, parents)) = names.split_last() else {
            return Err(format!("{shown} is not a plain path"));
        };
        let parent = match chain.directory(parents) {
            Ok(found) => found,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(error) => {
                return Err(format!(
                    "{shown} cannot be reached without following a link ({error})"
                ));
            }
        };
        let looked = entry_metadata_at(parent, name.as_os_str());
        match entry.kind {
            CapturedKind::Absent => {
                if looked.is_ok() {
                    paths.push(entry.path.clone());
                }
            }
            CapturedKind::Regular | CapturedKind::Link => {
                let Ok(meta) = looked else {
                    continue;
                };
                let target: Option<Vec<u8>> = if meta.file_type().is_symlink() {
                    read_link_at(parent, name.as_os_str())
                        .ok()
                        .map(|found| return found.as_os_str().as_bytes().to_vec())
                } else {
                    None
                };
                if !facts_match(entry, &meta, target.as_deref()) {
                    paths.push(entry.path.clone());
                }
            }
        }
    }
    let dirty_untracked: Vec<Vec<u8>> = input
        .source
        .dirty
        .as_ref()
        .map(|dirty| return dirty.untracked.clone())
        .unwrap_or_default();
    let listed: Vec<Vec<u8>> = super::add_proof_clean_removes_record::read_clean_removes(
        input.home,
        input.slot,
        input.nonce,
    )?;
    for path in listed {
        let under_baseline: bool = dirty_untracked.iter().any(|base| {
            let trimmed: &[u8] = base.strip_suffix(b"/").unwrap_or(base.as_slice());
            return path == trimmed
                || (path.starts_with(trimmed) && path.get(trimmed.len()) == Some(&b'/'));
        });
        if under_baseline || paths.contains(&path) {
            continue;
        }
        paths.push(path);
    }
    return Ok(paths);
}

/// Read the marker naming the original path of one entry,
/// when it is ours.
pub(crate) fn read_marker(entry_dir: &std::fs::File) -> Option<Vec<u8>> {
    let file: std::fs::File = open_file_at(entry_dir, OsStr::new(MARKER_NAME)).ok()?;
    let mut bytes: Vec<u8> = Vec::new();
    std::io::Read::read_to_end(
        &mut std::io::Read::take(&file, (MARKER_LIMIT + 1) as u64),
        &mut bytes,
    )
    .ok()?;
    if bytes.len() > MARKER_LIMIT {
        return None;
    }
    let text: String = String::from_utf8(bytes).ok()?;
    return hexadecimal_as_bytes(text.trim());
}

/// Write the marker naming the original path of one entry.
pub(crate) fn write_marker(
    entry_dir: &std::fs::File,
    path: &[u8],
) -> Result<(), String> {
    if open_file_at(entry_dir, OsStr::new(MARKER_NAME)).is_ok() {
        return Ok(());
    }
    let mut file: std::fs::File = match create_file_at(entry_dir, OsStr::new(MARKER_NAME), 0o600) {
        Ok(file) => file,
        Err(error) => {
            return Err(format!("the kept-path marker cannot be made ({error})"));
        }
    };
    if let Err(error) = file.write_all(marker_of(path).as_bytes()) {
        return Err(format!("the kept-path marker cannot be written ({error})"));
    }
    return Ok(());
}

/// The last component of a path,
/// as the name it keeps inside its trash entry.
pub(crate) fn base_name(path: &[u8]) -> Result<OsString, String> {
    let names = plain_components(Path::new(OsStr::from_bytes(path))).map_err(|error| {
        return format!(
            "{} is not a plain path ({error})",
            String::from_utf8_lossy(path)
        );
    })?;
    let Some((name, _parents)) = names.split_last() else {
        return Err(String::from("a path names the clone itself"));
    };
    return Ok(name.clone());
}

/// Name each path the add set aside,
/// once,
/// at the add's end.
///
/// # Errors
/// The trash cannot be opened or an entry's marker cannot be read.
pub(crate) fn name_kept_files(
    input: &FillInput<'_>,
    manifest: Option<&TrashManifest>,
) -> Result<(), String> {
    let Some(manifest) = manifest else {
        return Ok(());
    };
    let root: std::fs::File = open_root(input.clone_root)
        .map_err(|error| return format!("the clone root cannot be opened ({error})"))?;
    let trash: std::fs::File = open_trash(&root, manifest, input.clone_root)?;
    let mut lines: Vec<String> = Vec::new();
    for index in 0..manifest.entries.len() {
        let entry: String = entry_name(index);
        let Ok(dir) = open_directory_at(&trash, OsStr::new(entry.as_str())) else {
            continue;
        };
        let Some(path) = read_marker(&dir) else {
            continue;
        };
        let Ok(base) = base_name(path.as_slice()) else {
            continue;
        };
        if entry_metadata_at(&dir, base.as_os_str()).is_err() {
            continue;
        }
        let shown: String = String::from_utf8_lossy(path.as_slice()).into_owned();
        let kept_at: PathBuf = input
            .clone_root
            .join(TRASH_PARENT)
            .join(manifest.name.as_str())
            .join(entry.as_str())
            .join(base.as_os_str());
        lines.push(format!(
            "monochromatic-git-policy-cli: {shown} was written while the worktree was still being made; the commit's version stands there now; yours is at {}.\n",
            kept_at.display()
        ));
    }
    for line in lines {
        let _written: std::io::Result<()> = std::io::stderr().write_all(line.as_bytes());
    }
    return Ok(());
}
