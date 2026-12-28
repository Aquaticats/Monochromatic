//! What:
//!  Keep the bytes of every file somebody changed,
//!  made or removed in
//!  the mounted clone after it was mounted,
//!  and before the restore overwrites
//!  or removes it.
//! Why:
//!  The clone is mounted at the add's destination before the restore runs,
//!  so a person's editor can already write there.
//!  The restore's `git clean --force -d` and `git read-tree --reset -u`
//!  overwrite and remove without asking,
//!  so the bytes are copied into the
//!  clone's trash before the restore and put back in place after the
//!  restore's writes and checks,
//!  where the file then differs from the commit
//!  as after any edit.
//!  The capture taken just before the snapshot records every tracked path's
//!  own facts,
//!  so a path whose facts moved since the capture is one written
//!  after the mount,
//!  and the add names each one and where its bytes are once
//!  at its end.

use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_fill_input_and_result::FillInput;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_capture::{
    CapturedEntry,
    CapturedKind,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_encoding::{
    bytes_as_hexadecimal,
    hexadecimal_as_bytes,
};
use crate::linux_file_and_disk_calls::the_names_a_trash_shares_and_the_manifest_it_records::the_names_and_the_manifest_of_the_trash::TRASH_PARENT;
use crate::linux_file_and_disk_calls::the_names_a_trash_shares_and_the_manifest_it_records::worktree_trash_manifest::{
    TrashManifest,
    is_trash_name,
};
use crate::linux_file_and_disk_calls::the_names_a_trash_shares_and_the_manifest_it_records::worktree_trash_own_manifest;
use std::ffi::OsStr;
use std::io::Write as _;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::MetadataExt;
use std::path::{
    Path,
    PathBuf,
};

/// One file somebody wrote into the worktree while the add ran.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct KeptFile {
    /// The path below the clone root.
    pub(crate) path: Vec<u8>,
    /// Whether the person changed,
    /// made or removed the path.
    pub(crate) what: KeptWhat,
    /// The trash entry that holds the bytes,
    /// when there are bytes.
    pub(crate) store: Option<String>,
}

/// What somebody did to one path.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum KeptWhat {
    /// Changed a file that was there.
    Changed,
    /// Made a file that was not there.
    Made,
    /// Removed a file that was there.
    Removed,
}

impl KeptWhat {
    fn word(self) -> &'static str {
        return match self {
            KeptWhat::Changed => "changed",
            KeptWhat::Made => "made",
            KeptWhat::Removed => "removed",
        };
    }

    fn parse(word: &str) -> Option<KeptWhat> {
        return match word {
            "changed" => Some(KeptWhat::Changed),
            "made" => Some(KeptWhat::Made),
            "removed" => Some(KeptWhat::Removed),
            _ => None,
        };
    }
}

/// The wrapper record that names the kept files of one add.
fn record_path(input: &FillInput<'_>) -> PathBuf {
    return input.home.join(format!("{}.kept-files", input.slot));
}

/// Whether a file's own facts match the capture entry it was taken from.
fn facts_match(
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
    if kind != entry.kind {
        return false;
    }
    if meta.len() != entry.size {
        return false;
    }
    if (meta.mtime(), meta.mtime_nsec() as u32) != entry.mtime {
        return false;
    }
    if (meta.ctime(), meta.ctime_nsec() as u32) != entry.ctime {
        return false;
    }
    if ((meta.mode() & 0o100) != 0) != entry.executable {
        return false;
    }
    if kind == CapturedKind::Link && link_target != entry.link_target.as_deref() {
        return false;
    }
    return true;
}

/// Open or make the clone's trash and answer its directory.
fn trash_directory(clone_root: &Path) -> Result<PathBuf, String> {
    let parent: PathBuf = clone_root.join(TRASH_PARENT);
    if let Ok(listing) = std::fs::read_dir(parent.as_path()) {
        for entry in listing.flatten() {
            if let Some(name) = entry.file_name().to_str()
                && is_trash_name(name)
                && entry.path().is_dir()
            {
                return Ok(entry.path());
            }
        }
    }
    let root: std::fs::File = crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_open::open_root(clone_root)
        .map_err(|error| { return format!("the clone root {} cannot be opened ({error})", clone_root.display()); })?;
    let made = crate::extra_working_folders_for_one_project::the_trash_a_worktree_removal_sets_aside::worktree_trash_set_aside::make_trash(&root)?;
    let name: String = made.name().to_string();
    let trash_dir: PathBuf = parent.join(name.as_str());
    // The manifest needs the trash directory's own identity; reopen it through the existing writer.
    let dir_identity = {
        let trash_root: std::fs::File =
            std::fs::File::open(trash_dir.as_path()).map_err(|error| {
                return format!(
                    "the trash {} cannot be opened ({error})",
                    trash_dir.display()
                );
            })?;
        crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::identity_of(&trash_root)
            .map_err(|error| { return format!("the trash cannot be examined ({error})"); })?
    };
    let manifest: TrashManifest = TrashManifest {
        name: name.clone(),
        trash: dir_identity,
        entries: Vec::new(),
        kept: true,
        copied_git: None,
        inherited: 0,
    };
    worktree_trash_own_manifest::write(clone_root, &manifest)?;
    return Ok(trash_dir);
}

/// Find what somebody changed,
/// made or removed in the clone since the capture,
/// copy the bytes into the trash,
/// and write down where each one's bytes are.
pub(crate) fn keep_who_wrote(input: &FillInput<'_>) -> Result<Vec<KeptFile>, String> {
    let record: PathBuf = record_path(input);
    if let Ok(text) = std::fs::read_to_string(record.as_path())
        && let Some(kept) = parse_record(input, text.as_str())
    {
        return Ok(kept);
    }
    let mut kept: Vec<KeptFile> = Vec::new();
    for entry in &input.capture.entries {
        let relative: &Path = Path::new(OsStr::from_bytes(entry.path.as_slice()));
        let full: PathBuf = input.clone_root.join(relative);
        let looked = std::fs::symlink_metadata(full.as_path());
        match entry.kind {
            CapturedKind::Absent => {
                if looked.is_ok() {
                    kept.push(KeptFile {
                        path: entry.path.clone(),
                        what: KeptWhat::Made,
                        store: None,
                    });
                }
            }
            CapturedKind::Regular | CapturedKind::Link => match looked {
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                    kept.push(KeptFile {
                        path: entry.path.clone(),
                        what: KeptWhat::Removed,
                        store: None,
                    });
                }
                Err(_error) => {}
                Ok(meta) => {
                    let link_target: Option<Vec<u8>> = if meta.file_type().is_symlink() {
                        std::fs::read_link(full.as_path())
                            .ok()
                            .map(|target| return target.as_os_str().as_bytes().to_vec())
                    } else {
                        None
                    };
                    if !facts_match(entry, &meta, link_target.as_deref()) {
                        kept.push(KeptFile {
                            path: entry.path.clone(),
                            what: KeptWhat::Changed,
                            store: None,
                        });
                    }
                }
            },
        }
    }
    let baseline: Vec<Vec<u8>> = input
        .source
        .dirty
        .as_ref()
        .map(|dirty| return dirty.untracked.clone())
        .unwrap_or_default();
    if input.capture.head != input.capture.source_head {
        let target: crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_ladder_target::Target =
            crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_ladder_target::Target {
                admin: input.admin_path.to_path_buf(),
                index: Some(input.admin_path.join(
                    crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_index::PENDING_INDEX_NAME,
                )),
                pointer: input.pointer.to_vec(),
                commit: input.capture.head.clone(),
                differs: false,
                line: String::new(),
            };
        let listed: Vec<Vec<u8>> = crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_dirty_restore_stage_git_questions::listed_untracked(
            input.context,
            &target,
            input.clone_root,
        )?;
        let captured: std::collections::BTreeSet<Vec<u8>> = input
            .capture
            .entries
            .iter()
            .map(|entry| return entry.path.clone())
            .collect();
        for listed_path in listed {
            if captured.contains(&listed_path)
                || kept.iter().any(|one| return one.path == listed_path)
            {
                continue;
            }
            let under_baseline: bool = baseline.iter().any(|base| {
                let trimmed: &[u8] = base.strip_suffix(b"/").unwrap_or(base.as_slice());
                return listed_path == trimmed
                    || (listed_path.starts_with(trimmed)
                        && listed_path.get(trimmed.len()) == Some(&b'/'));
            });
            if under_baseline {
                continue;
            }
            kept.push(KeptFile {
                path: listed_path,
                what: KeptWhat::Made,
                store: None,
            });
        }
    }
    if kept.is_empty() {
        return Ok(kept);
    }
    let trash: PathBuf = trash_directory(input.clone_root)?;
    for (index, file) in kept.iter_mut().enumerate() {
        if file.what == KeptWhat::Removed {
            continue;
        }
        let full: PathBuf = input
            .clone_root
            .join(Path::new(OsStr::from_bytes(file.path.as_slice())));
        let bytes: Vec<u8> = std::fs::read(full.as_path()).map_err(|error| {
            return format!(
                "{} cannot be read before the restore ({error})",
                full.display()
            );
        })?;
        let name: String = format!("kept-{index}");
        std::fs::write(trash.join(name.as_str()).as_path(), bytes.as_slice()).map_err(|error| {
            return format!(
                "the kept copy of {} cannot be written ({error})",
                full.display()
            );
        })?;
        file.store = Some(name);
    }
    let mut text: String = format!("nonce={}\n", input.nonce.as_str());
    for file in &kept {
        text.push_str(format!("{}=", file.what.word()).as_str());
        text.push_str(bytes_as_hexadecimal(file.path.as_slice()).as_str());
        if let Some(store) = file.store.as_ref() {
            text.push_str(format!(" {store}").as_str());
        }
        text.push('\n');
    }
    std::fs::write(record.as_path(), text.as_bytes()).map_err(|error| {
        return format!("the kept-files record cannot be written ({error})");
    })?;
    return Ok(kept);
}

/// Read the kept files when this add's own record stands.
fn parse_record(
    input: &FillInput<'_>,
    text: &str,
) -> Option<Vec<KeptFile>> {
    let mut lines = text.lines();
    if lines.next() != Some(format!("nonce={}", input.nonce.as_str()).as_str()) {
        return None;
    }
    let mut kept: Vec<KeptFile> = Vec::new();
    for line in lines {
        let (what_word, rest) = line.split_once('=')?;
        let what: KeptWhat = KeptWhat::parse(what_word)?;
        let (hex_path, store) = match rest.split_once(' ') {
            Some((hex_path, store)) => (hex_path, Some(store.to_string())),
            None => (rest, None),
        };
        let path: Vec<u8> = hexadecimal_as_bytes(hex_path)?;
        kept.push(KeptFile {
            path,
            what,
            store,
        });
    }
    return Some(kept);
}

/// Put every kept file back in place after the restore wrote and checked,
/// and name each one and where its bytes are once.
pub(crate) fn put_back_and_name(
    input: &FillInput<'_>,
    kept: &[KeptFile],
) -> Result<(), String> {
    if kept.is_empty() {
        return Ok(());
    }
    let trash: PathBuf = trash_directory(input.clone_root)?;
    let mut lines: Vec<String> = Vec::new();
    for file in kept {
        let full: PathBuf = input
            .clone_root
            .join(Path::new(OsStr::from_bytes(file.path.as_slice())));
        let shown: String = String::from_utf8_lossy(file.path.as_slice()).into_owned();
        match file.what {
            KeptWhat::Removed => {
                match std::fs::remove_file(full.as_path()) {
                    Ok(()) => {}
                    Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                    Err(error) => {
                        return Err(format!("{shown} could not be left removed ({error})"));
                    }
                }
                lines.push(format!("{shown} (removed, and left removed)"));
            }
            KeptWhat::Changed | KeptWhat::Made => {
                let store: &String = file.store.as_ref().ok_or_else(|| {
                    return format!("the kept record of {shown} names no copy of its bytes");
                })?;
                let bytes: Vec<u8> =
                    std::fs::read(trash.join(store.as_str()).as_path()).map_err(|error| {
                        return format!("the kept copy of {shown} cannot be read ({error})");
                    })?;
                if let Some(parent) = full.parent() {
                    std::fs::create_dir_all(parent).map_err(|error| {
                        return format!("the folder of {shown} cannot be made ({error})");
                    })?;
                }
                std::fs::write(full.as_path(), bytes.as_slice()).map_err(|error| {
                    return format!("{shown} cannot be put back in place ({error})");
                })?;
                lines.push(format!(
                    "{shown} (kept in place; its bytes are also at {})",
                    trash.join(store.as_str()).display()
                ));
            }
        }
    }
    let said: String = format!(
        "monochromatic-git-policy-cli: kept what was written in the new worktree while the add ran: {}.\n",
        lines.join("; ")
    );
    let _written: std::io::Result<()> = std::io::stderr().write_all(said.as_bytes());
    return Ok(());
}

/// Forget the kept-files record once the fill finished.
pub(crate) fn forget(input: &FillInput<'_>) {
    let _removed: std::io::Result<()> = std::fs::remove_file(record_path(input).as_path());
}
