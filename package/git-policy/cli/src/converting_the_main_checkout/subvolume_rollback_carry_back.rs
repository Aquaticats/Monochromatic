//! What:
//!  Carrying the person's work back out of the new subvolume:
//!  the entries the copy-back left out,
//!  the writes that landed after the copy-back was planned,
//!  the loose refs the checkout packed,
//!  and the words for the entries the restored tree keeps that the checkout no longer holds.
//! Why:
//!  A rollback deletes the directory that stood as the checkout,
//!  so a file written there after the carry-back would be lost;
//!  the late writes are carried once more before the exchange,
//!  and what could not be carried is reported with both ways forward rather than dropped.
//!  A ref the checkout packed has no loose file there,
//!  and the original tree's loose file would shadow the packed value,
//!  so a rollback would read an old commit for a branch that has moved (issue 6420).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! carryBackLeftOut(run); carryLateWrites(run); dropTheLooseRefsTheCheckoutPacked(root, oldTree);
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::{
    SMALL_FILE_LIMIT,
    read_plain_file,
};
use crate::converting_the_main_checkout::subvolume_error::MigrateError;
use crate::converting_the_main_checkout::subvolume_preflight_refusal::Refusal;
use crate::converting_the_main_checkout::subvolume_rollback_identity::shown_left_out;
use crate::converting_the_main_checkout::subvolume_run::Run;
use crate::converting_the_main_checkout::subvolume_sync_pass_state_and_checks::SyncStats;
use std::os::unix::ffi::OsStrExt;
use std::path::{
    Path,
    PathBuf,
};

/// The refusal of a rollback whose carry-back left entries of the new subvolume behind,
/// or nothing when it left none or the person accepted the loss.
/// Why:
///   The carry-back keeps the original tree's entry where the two trees hold different kinds of entry at one path,
/// so the new subvolume's directory and everything in it is the only copy of those files,
/// and this rollback deletes that subvolume:
/// the same rule the deletion of the old tree follows,
/// and the same flag accepts the loss.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const refusal = carryBackLeftOut(run, carried, discardLeftOut);
/// ```
pub(super) fn carry_back_left_out(
    run: &Run<'_>,
    carried: &SyncStats,
    discard_left_out: bool,
) -> Option<Refusal> {
    if discard_left_out || (carried.left_out.is_empty() && carried.conflicts.is_empty()) {
        return None;
    }
    let mut parts: Vec<String> = Vec::new();
    if !carried.left_out.is_empty() {
        parts.push(format!(
            "{} entr(ies) that {} lacks ({})",
            carried.left_out.len(),
            run.layout.old_path.display(),
            shown_left_out(carried.left_out.iter())
        ));
    }
    if !carried.conflicts.is_empty() {
        parts.push(format!(
            "{} entr(ies) whose path in {} holds another kind of entry, kept as the newer one ({})",
            carried.conflicts.len(),
            run.layout.old_path.display(),
            shown_left_out(carried.conflicts.iter())
        ));
    }
    return Some(Refusal {
        cause: format!(
            "{} did not reach {}: {} (this rollback deletes the new subvolume with them)",
            run.layout.root.display(),
            run.layout.old_path.display(),
            parts.join("; ")
        ),
        remedy: String::from(
            "Copy anything you want to keep out of the new subvolume first. If what the original tree keeps there is there on purpose, pass --discard-left-out together with --rollback to delete the new subvolume with it; you can also delete the new subvolume yourself.",
        ),
    });
}

/// What:
///  Carry into the checkout what was written to the old tree after the catch-up finished.
/// Why:
///   A process that kept a descriptor in the old tree can write there until it is stopped,
/// and the catch-up that was recorded as done cannot see those writes.
/// The pass is update-only:
/// it copies a file that is newer than the checkout's,
/// and a file the checkout lacks only when it is no older than the catch-up (older ones were deleted from
///  the checkout on purpose).
/// A journal without the catch-up's time carries only the newer files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await carryLateWrites(run, pinned, shown);
/// ```
pub(super) fn carry_late_writes(
    run: &mut Run<'_>,
    destination: &Path,
    shown: &Path,
) -> Result<(), MigrateError> {
    let old_path: PathBuf = run.layout.old_path.clone();
    let since: i64 = run.journal.seconds_of("catchup").unwrap_or(i64::MAX);
    let stats: SyncStats = run.pass_late(
        "late writes (files written to the old tree after the catch-up)",
        old_path.as_path(),
        destination,
        since,
    )?;
    if stats.files_copied > 0 || !stats.conflicts.is_empty() {
        run.line(
            format!(
                "{} file(s) written to the old tree after the catch-up were carried into {}",
                stats.files_copied,
                shown.display()
            )
            .as_str(),
        );
    }
    return Ok(());
}

/// What:
///  Remove the loose ref files of the original tree whose name the checkout's `packed-refs` holds,
///  and say each value that went.
/// Why:
///  `git pack-refs` writes a ref's value into `.git/packed-refs` and removes its loose file,
///  and Git reads a loose file before the packed value.
///  The carry-back copies the checkout's `packed-refs` into the original tree and never deletes there,
///  so the original tree's loose file would keep the value the branch had at the migration,
///  and a branch that moved since would read its old commit after the rollback (issue 6420).
///  Only a ref the checkout's own `packed-refs` names is removed,
///  so no ref the checkout does not hold is touched,
///  and both values are said in case a person set one of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const [name, value] of packedRefs(root + '/.git/packed-refs')) {
///   const loose = oldTree + '/' + name;
///   if (!isFile(loose)) continue;
///   const said = readFile(loose).trim(); unlink(loose);
///   say(`the checkout packed ${name} at ${value}, and the loose ${name} it shadowed said ${said}`);
/// }
/// ```
pub(super) fn drop_the_loose_refs_the_checkout_packed(
    root: &Path,
    old_tree: &Path,
) -> Result<Vec<String>, MigrateError> {
    let packed_path: PathBuf = root.join(".git/packed-refs");
    let packed: Vec<u8> = match read_plain_file(packed_path.as_path(), SMALL_FILE_LIMIT) {
        Ok(bytes) => bytes,
        // A repository that never packed a ref holds no such file, and then every loose file is the checkout's own.
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => {
            return Err(MigrateError::io("read", packed_path.as_path(), &error));
        }
    };
    let mut lines: Vec<String> = Vec::new();
    for (name, value) in packed_refs_entries(packed.as_slice()) {
        // A name in `packed-refs` is relative to the Git directory, so the loose file of that name is there.
        let loose: PathBuf = old_tree.join(".git").join(&name);
        let Ok(found) = std::fs::symlink_metadata(&loose) else {
            continue;
        };
        if found.is_dir() {
            continue;
        }
        let said: String = match read_plain_file(loose.as_path(), SMALL_FILE_LIMIT) {
            Ok(bytes) => String::from_utf8_lossy(bytes.as_slice()).trim().to_string(),
            Err(_unreadable) => String::from("text this run could not read"),
        };
        MigrateError::from_io_result(
            std::fs::remove_file(&loose),
            "remove the loose ref the checkout packed",
            loose.as_path(),
        )?;
        lines.push(format!(
            "the checkout packed {} at {}, and the loose file of that name in the original tree said {said}; it is removed, because Git reads a loose ref before a packed one",
            name.display(),
            value
        ));
    }
    return Ok(lines);
}

/// What:
///  Whether one byte is the line end a packed-refs file writes.
/// Why:
///  `slice::split` asks a named function rather than a closure this crate cannot keep.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function byteIsNewline(byte: Uint8Array): boolean {
///   return byte === 0x0a;
/// }
/// ```
fn byte_is_newline(byte: &u8) -> bool {
    return *byte == b'\n';
}

/// What:
///  Whether one byte is the space between a packed ref's hash and its name.
/// Why:
///  `slice::iter` asks a named function rather than a closure this crate cannot keep.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function byteIsSpace(byte: Uint8Array): boolean {
///   return byte === 0x20;
/// }
/// ```
fn byte_is_space(byte: &u8) -> bool {
    return *byte == b' ';
}

/// What:
///  The ref names a `packed-refs` file holds,
///  each with the value written beside it,
///  by the path a checkout names that ref under.
/// Why:
///  Git's format is one line per ref:
/// the value,
/// one space,
/// the name;
/// a line that begins `#` is a header and a line that begins `^` is the commit an annotated tag peels to,
/// and neither names a ref.
///  The name is bytes,
///  so a ref whose name is not text is still the path Git reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const entries = [];
/// for (const line of text.split('\\n')) {
///   if (line.startsWith('#') || line.startsWith('^')) continue;
///   const space = line.indexOf(' '); if (space < 0) continue;
///   entries.push([line.slice(space + 1), line.slice(0, space)]);
/// }
/// ```
fn packed_refs_entries(packed: &[u8]) -> Vec<(PathBuf, String)> {
    let mut entries: Vec<(PathBuf, String)> = Vec::new();
    for line in packed.split(byte_is_newline) {
        if line.is_empty() || line.first() == Some(&b'#') || line.first() == Some(&b'^') {
            continue;
        }
        let Some(space) = line.iter().position(byte_is_space) else {
            continue;
        };
        let value: String = String::from_utf8_lossy(line.get(..space).unwrap_or_default())
            .trim()
            .to_string();
        let named: &[u8] = line.get(space + 1..).unwrap_or_default();
        let without_the_line_end: &[u8] = match named.last() {
            Some(b'\r') => named
                .get(..named.len().saturating_sub(1))
                .unwrap_or_default(),
            _ => named,
        };
        if without_the_line_end.is_empty() {
            continue;
        }
        entries.push((
            PathBuf::from(std::ffi::OsStr::from_bytes(without_the_line_end)),
            value,
        ));
    }
    return entries;
}

/// What:
///  The lines a rollback says about the entries the restored tree holds that the checkout no longer does.
/// Why:
///  A rollback puts the original tree back with the checkout's newer work carried into it and nothing deleted,
///  so every file a person deleted from the checkout since the migration is there again.
///  Saying so is the difference between restoring a directory and putting files back without a word (issue 6420).
///  The paths are relative to the tree the rollback keeps,
///  this program's own records are nobody's work and are left out,
///  and the list is capped the way the refusals cap theirs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const kept = carried.destinationOnly.filter((path) => !isBookkeeping(path));
/// if (kept.length === 0) return [];
/// return [`${kept.length} entries ... : ${kept.slice(0, 10)}`];
/// ```
pub(super) fn what_the_rollback_puts_back(
    carried: &SyncStats,
    root: &Path,
    old_tree: &Path,
) -> Vec<String> {
    let mut kept: Vec<&PathBuf> = Vec::new();
    for path in &carried.destination_only {
        if !crate::converting_the_main_checkout::subvolume_tree_proof::is_bookkeeping_of_this_program(path.as_path()) {
            kept.push(path);
        }
    }
    if kept.is_empty() {
        return Vec::new();
    }
    let mut shown: Vec<String> = Vec::new();
    for path in kept.iter().take(10) {
        shown.push(path.display().to_string());
    }
    let more: usize = kept.len().saturating_sub(shown.len());
    let tail: String = if more > 0 {
        format!(", and {more} more")
    } else {
        String::new()
    };
    return vec![format!(
        "{} entr(ies) that {} no longer holds stay in the restored tree {}: a rollback restores the directory as it was and deletes nothing from it, so what was deleted from the checkout since the migration is here again ({}); Git's own bookkeeping under `.git` is among them when the checkout packed or pruned it{tail}",
        kept.len(),
        root.display(),
        old_tree.display(),
        shown.join(", ")
    )];
}
