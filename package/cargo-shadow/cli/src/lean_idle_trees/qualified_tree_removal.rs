//! What:
//! The removal of one qualified tree under the protocol every lean-folder tool uses:
//! take the profile directories' locks,
//! read the activity again,
//! scan every process,
//! claim the tree into the trash,
//! and delete the claim.
//! Why:
//! A tree that could not be emptied whole is reported as partly removed,
//! never as skipped,
//! because part of it is gone.
//! The claim asks the kernel about the mount points the reason for this removal rests on,
//! as the last act before its rename:
//! the rule asked when it decided the workspace was gone,
//! and everything above stands between that question and this rename,
//! so a file system that left in the meantime keeps the tree (issue 6856).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function collectOne(tree: Tree, reason: string, mountPoints: string[], trash: string, env: GuardEnvironment, now: number, needed: number, deadline: Deadline, log: string[]): TreeVerdict
//! ```
/// Imports the verdict this removal answers with.
use super::idle_policy_and_verdicts::TreeVerdict;
/// Imports the tree being removed,
/// the profile directories to lock and the activity read again under the locks.
use crate::lean_build_trees::{
    ActivityUnknown,
    Tree,
    WalkUnknown,
    last_activity,
    profile_dirs_of,
};
/// Imports the locks a profile directory yields,
/// the environment the guard reads and the guarded handle the tree is held under.
use crate::lean_guard::{
    Guard,
    GuardEnvironment,
    Guarded,
    guard_profile,
};
/// Imports the run's deadline.
use crate::lean_identity::Deadline;
/// Imports the record of the process scan and the scan itself.
use crate::lean_proc_scan::{
    ScanReport,
    scan_processes,
};
/// Imports the claim and the deletion that finish a removal,
/// the words the proof line is made of,
/// and the rule the tool counts bytes by.
use crate::lean_removal::{
    Refusal,
    allocated_bytes_of,
    claim_into_trash_unless_a_file_system_left,
    delete_claimed,
    item_of,
    modes_named,
};
/// Imports the streaming log line.
use crate::lean_run_report::emit;
/// Imports the borrowed and owned path types the item's name is built from.
use std::path::{
    Path,
    PathBuf,
};
/// What:
/// `pub(super) fn collect_one(tree, reason, mount_points, trash, environment, now, needed, deadline, log) -> TreeVerdict`
/// removes one qualified tree under the protocol.
/// Why:
/// Unlinking what a directory holds needs write and search on it,
/// so a directory this user owns and may not write is made writable first and the removal's proof line says so;
/// a directory of another user stays as it is and is named.
/// A tree that could not be emptied whole is reported as partly removed,
/// never as skipped,
/// because part of it is gone.
/// The mount points the tree's reason rests on are handed to the claim,
/// which asks the kernel about them as the last act before the rename:
/// the rule asked at the moment it decided the workspace was gone,
/// and this whole protocol stands after that question (issue 6856).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function collectOne(tree: Tree, reason: string, mountPoints: string[], trash: string, env: GuardEnvironment, now: number, needed: number, deadline: Deadline, log: string[]): TreeVerdict
/// ```
pub(super) fn collect_one(
    tree: &Tree,
    reason: &str,
    mount_points: &[PathBuf],
    trash: &Path,
    environment: &GuardEnvironment,
    now: i64,
    needed: i64,
    deadline: &Deadline,
    log: &mut Vec<String>,
) -> TreeVerdict {
    // What: `held_mounts` is one descriptor on each mount point this tree's reason rests on, held from here to the claim's rename.
    // Why: an ordinary unmount of such a file system is refused with `EBUSY` while a descriptor on it is open, which was measured on a
    // rented machine, so the lock-taking, the second activity read, the process scan and the identity read cannot lose the file
    // system between them (issue 6856).
    // The hold starts before the locks and ends after the rename, and the claim asks the kernel once more in between,
    // so a lazy unmount is the only way past both.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const heldMounts = holdTheMountsAt(mountPoints)
    // ```
    let held_mounts: Vec<std::os::fd::OwnedFd> =
        crate::lean_mounts::hold_the_mounts_at(mount_points);
    let mut held: Vec<Guarded> = Vec::new();
    // What: `profile_dirs_of(&tree.path, deadline)` answers a walk the deadline stopped as a skip, and removes nothing.
    // Why: the locks of a profile directory the walk never found are locks nothing took, so the proof this removal rests on is
    // unfinished (Low 4 of the alpha.21 read).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const profiles = profileDirsOf(tree.path, deadline); if (profiles.kind === 'deadline-passed') return { skip: 'the deadline passed while looking for its profile directories' }; if (profiles.kind === 'folder-not-read') return { skip: `${profiles.notRead.folder}: ${profiles.notRead.why}` };
    // ```
    let profiles: Vec<PathBuf> = match profile_dirs_of(&tree.path, deadline) {
        Ok(found) => found,
        Err(WalkUnknown::DeadlinePassed) => {
            return TreeVerdict::Skip(String::from(
                "the deadline passed while looking for its profile directories, so nothing was removed",
            ));
        }
        Err(WalkUnknown::FolderNotRead(not_read)) => {
            return TreeVerdict::Skip(format!(
                "the folder {:?} could not be listed, so its profile directories were not all found: {}",
                not_read.folder, not_read.why
            ));
        }
    };
    for profile in profiles {
        match guard_profile(&profile, environment, deadline) {
            Guard::Ready(ready) => held.push(ready),
            Guard::Skip(why) => return TreeVerdict::Skip(format!("{}: {why}", profile.display())),
        }
    }
    match last_activity(&tree.path, deadline) {
        Ok(activity) if now - activity > needed => {}
        Ok(_) => {
            return TreeVerdict::Skip(String::from(
                "a write happened while the locks were being taken",
            ));
        }
        Err(ActivityUnknown::DeadlinePassed) => {
            return TreeVerdict::Skip(String::from("the deadline passed while reading the tree"));
        }
        // What: a folder the activity read could not list skips the tree, and the line names the folder and why.
        // Why: a write in it could not be seen, so nothing shows the tree quiescent (Medium 1 of the alpha.22 read).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'folder-not-read': return { skip: `the folder ${folder} could not be listed, so its writes were not read: ${why}` };
        // ```
        Err(ActivityUnknown::FolderNotRead(not_read)) => {
            return TreeVerdict::Skip(format!(
                "the folder {:?} could not be listed, so its writes were not read: {}",
                not_read.folder, not_read.why
            ));
        }
    }
    // What: `scan_processes` answers nothing when the deadline stopped it, and a cut scan is no proof of anything.
    // Why: the processes it never reached are the uncertain part of the proof, and a removal that read the part it saw as "no
    // process uses this" would remove what a process is using.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const scan = scanProcesses(env.procRoot, [tree.path], [], env.ownPid, deadline); if (scan === undefined) return { skip: 'the deadline passed while scanning the processes, so nothing was removed' };
    // ```
    let Some(scan): Option<ScanReport> = scan_processes(
        &environment.proc_root,
        &[tree.path.as_path()],
        &[],
        environment.own_pid,
        deadline,
    ) else {
        return TreeVerdict::Skip(String::from(
            "the deadline passed while scanning the processes, so nothing was removed",
        ));
    };
    if let Some(used) = scan.blocks(&tree.path) {
        return TreeVerdict::Skip(format!(
            "pid {} uses {} as {}",
            used.pid,
            used.path.display(),
            used.how
        ));
    }
    let mut proofs: Vec<String> = Vec::new();
    for guarded in &held {
        proofs.push(guarded.proof.clone());
    }
    proofs.push(scan.describe());
    let item = match item_of(&tree.path) {
        Ok(found) => found,
        Err(error) => return TreeVerdict::Skip(error.to_string()),
    };
    // What: `claimed` is the item moved into the trash, or the refusal that kept it, and the claim asks the kernel about
    // `mount_points` as the last act before its rename.
    // Why: a file system that left since the rule's question keeps the tree here, which is the window this removal could not see
    // before issue 6856.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const claimed = claimIntoTrashUnlessAFileSystemLeft(item, trash, 0, mountPoints)
    // ```
    let claimed: PathBuf =
        match claim_into_trash_unless_a_file_system_left(&item, trash, 0, mount_points) {
            Ok(target) => target,
            Err(refusal) => return TreeVerdict::Skip(refusal.to_string()),
        };
    // What: the hold on the mount points ends here, at the rename that the claim made.
    // Why: a file system is kept from being detached the ordinary way only for as long as this removal needs it,
    // and holding it longer would refuse a person's own unmount for nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // heldMounts.forEach((fd) => close(fd))
    // ```
    drop(held_mounts);
    drop(held);
    return match delete_claimed(&claimed, item.identity, allocated_bytes_of) {
        Ok(deleted) => {
            emit(
                log,
                format!(
                    "removed tree {} (device {} inode {}): {reason}; proof: {}{}",
                    tree.path.display(),
                    item.identity.device,
                    item.identity.inode,
                    proofs.join(" | "),
                    modes_named(&deleted.modes_added)
                ),
            );
            TreeVerdict::Removed {
                reason: reason.to_string(),
                bytes: deleted.bytes,
            }
        }
        Err(Refusal::Gone(_)) => {
            TreeVerdict::Skip(String::from("another owner removed the claimed entry"))
        }
        Err(Refusal::PartlyRemoved {
            deleted,
            ..
        }) => {
            emit(
                log,
                format!(
                    "partly removed tree {} (device {} inode {}): {reason}; {} disk bytes are gone and {} part(s) stay{}; each stayed because: {}; proof: {}",
                    tree.path.display(),
                    item.identity.device,
                    item.identity.inode,
                    deleted.bytes,
                    deleted.remaining.len(),
                    modes_named(&deleted.modes_added),
                    deleted.remaining.join("; "),
                    proofs.join(" | ")
                ),
            );
            TreeVerdict::PartlyRemoved {
                reason: reason.to_string(),
                bytes: deleted.bytes,
                remaining: deleted.remaining.join("; "),
            }
        }
        Err(refusal) => TreeVerdict::Skip(refusal.to_string()),
    };
}
