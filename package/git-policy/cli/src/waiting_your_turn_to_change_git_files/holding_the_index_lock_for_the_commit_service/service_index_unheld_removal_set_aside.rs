//! What:
//!  The identity recheck for a judged lock file and the places a dead lock and its stale PID file are set aside to.
//! Why:
//!  A removal acts only on the file it judged after the last fault point,
//!  and a set-aside lock is kept where the wrapper already keeps what a command took away
//!  and clears it after the configured age and size bounds.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! stillTheJudgedFile(path, opened); setAsideFolder(index, nowMs); setAsideName(file, inode)
//! ```

/// What:
///  The common Git directory a worktree's own Git directory belongs to.
/// Why:
///  The discarded folder lives in the common Git directory for every worktree.
use crate::waits_logs_names_and_checksums_used_everywhere::what_a_commondir_file_says_and_a_ref_name_as_git_printed_it::common_directory_of_a_git_directory::common_directory_of;
/// What:
///  A fresh timestamped directory under `monochromatic-git-policy-cli/discarded`.
/// Why:
///  The existing sweep removes those directories by age and size limits,
///  and a fresh directory never overwrites another set-aside file.
use crate::saving_copies_of_what_a_command_would_throw_away::keeping_the_copies_and_audit_of_discarded_work::conflict_sides::fresh_saved_directory;
/// What:
///  The Unix accessors of a file's device,
///  inode,
///  size and times.
/// Why:
///  The proof names one file by those fields,
///  and the check after the fault point compares them all again.
use std::os::unix::fs::MetadataExt;
/// What:
///  A borrowed filesystem path and its owned sibling.
/// Why:
///  The checked path is borrowed and the set-aside path is owned.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  Whether `path` still names the file whose metadata is `opened`.
/// Why:
///  A lock replaced between the judgement and the rename is another program's and is never moved.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// stillTheJudgedFile(path, opened) // same device, inode, size, ctime and mtime
/// ```
pub(crate) fn still_the_judged_file(
    path: &Path,
    opened: &std::fs::Metadata,
) -> bool {
    let Ok(now) = std::fs::symlink_metadata(path) else {
        return false;
    };
    return still_the_judged_file_on(&now, opened);
}

/// What:
/// What:
///  The birth time of a file in nanoseconds since the Unix epoch,
///  where the filesystem reports one.
/// Why:
///  A freed inode number can be handed to the next file created at that path at once;
///  the birth time is the file's own and tells the two apart even when size and times match.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const birthNs = (meta: Metadata) => { try { return BigInt(meta.createdMs) * 1000000n } catch { return undefined } };
/// ```
fn birth_ns_of(on_disk: &std::fs::Metadata) -> Option<u128> {
    let born: std::time::SystemTime = on_disk.created().ok()?;
    return match born.duration_since(std::time::UNIX_EPOCH) {
        Ok(elapsed) => Some(elapsed.as_nanos()),
        Err(_) => None,
    };
}

/// What:
///  Whether metadata `now` names the same file as metadata `opened`.
/// Why:
///  The removal reads the name's metadata once and compares it with the descriptor's own metadata,
///  so the name is not looked at twice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// sameFileMetadata(now, opened) // same device, inode, size, birth time, ctime and mtime
/// ```
pub(crate) fn still_the_judged_file_on(
    now: &std::fs::Metadata,
    opened: &std::fs::Metadata,
) -> bool {
    return now.dev() == opened.dev()
        && now.ino() == opened.ino()
        && now.len() == opened.len()
        && birth_ns_of(now) == birth_ns_of(opened)
        && now.ctime() == opened.ctime()
        && now.ctime_nsec() == opened.ctime_nsec()
        && now.mtime() == opened.mtime()
        && now.mtime_nsec() == opened.mtime_nsec();
}

/// What:
///  Whether the file moved aside under a new name is still the one that was judged.
/// Why:
///  A rename changes the moved file's change time,
///  so the comparison after the rename checks the fields a rename keeps:
///  device,
///  inode,
///  size,
///  birth time and modification time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// sameMovedFile(now, opened) // same device, inode, size, birth time and mtime
/// ```
pub(crate) fn still_the_judged_file_after_a_rename_on(
    now: &std::fs::Metadata,
    opened: &std::fs::Metadata,
) -> bool {
    return now.dev() == opened.dev()
        && now.ino() == opened.ino()
        && now.len() == opened.len()
        && birth_ns_of(now) == birth_ns_of(opened)
        && now.mtime() == opened.mtime()
        && now.mtime_nsec() == opened.mtime_nsec();
}

/// What:
///  A fresh folder under the discarded store for the files one removal sets aside.
/// Why:
///  The files must leave their old names without overwriting anything,
///  stay on the same file system for the rename,
///  and be cleared with the other discarded copies after the configured limits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// setAsideFolder(index, nowMs) // <common>/monochromatic-git-policy-cli/discarded/<stamp>
/// ```
pub(crate) fn set_aside_folder(
    index: &Path,
    now_ms: i64,
) -> std::io::Result<PathBuf> {
    let git_dir: &Path = index.parent().unwrap_or(Path::new("."));
    let common_dir: PathBuf = common_directory_of(git_dir);
    return fresh_saved_directory(common_dir.as_path(), now_ms);
}

/// What:
///  The name a set-aside file has in its folder,
///  with the inode it had when judged.
/// Why:
///  The name says which lock file this was and which inode was moved.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// setAsideName(file, inode) // `${basename(file)}-inode-${inode}`
/// ```
pub(crate) fn set_aside_name(
    file: &Path,
    inode: u64,
) -> String {
    return format!(
        "{}-inode-{inode}",
        file.file_name()
            .map(|part| return part.to_string_lossy().into_owned())
            .unwrap_or_else(|| return String::from("lock"))
    );
}
