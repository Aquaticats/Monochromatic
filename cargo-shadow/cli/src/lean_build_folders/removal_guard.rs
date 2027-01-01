//! What:
//! The lock and process evidence that keeps a build folder,
//! and the atomic claim that moves a qualified folder into the trash.
//! Why:
//! Cargo's own profile lock is the evidence that a build is going on;
//! a readable process whose exe,
//! cwd,
//! open file,
//! mapping or command line names a path in the folder is the other.
//! A process that hides what it runs keeps nothing.
//! The lock is taken without waiting,
//! the folder is renamed into one trash directory on the same file system while the locks are held,
//! the locks are released,
//! and only then are the several workers told to delete what was claimed.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function lockFolder(profiles: string[], lockTable: string): HeldLocks[] | LockRefusal
//! export function claimIntoTrash(request: ClaimRequest): ClaimedFolder
//! ```

/// The reason this folder qualified.
use super::verdicts::RemovalReason;
/// The profile lock probe and the proof text of a held lock.
use crate::lean_lock_probe::{
    HeldLocks,
    LockOutcome,
    describe_held,
    lock_profile_directory,
};
/// The process scan evidence.
use crate::lean_proc_scan::ScanReport;
/// The atomic claim,
/// item identity and retained identity.
use crate::lean_removal::{
    ClaimIdentity,
    claim_into_trash,
    item_of,
};
/// Paths.
use std::path::{
    Path,
    PathBuf,
};

/// Why a folder's profile directories did not all yield their locks.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum LockRefusal {
    /// A build holds one of the lock files.
    Busy {
        /// The lock file.
        file: PathBuf,
    },
    /// A build is queued behind one of the lock files.
    Waiting {
        /// The lock file.
        file: PathBuf,
    },
    /// The file system refused a lock.
    Unlockable {
        /// The lock file.
        file: PathBuf,
        /// The system reason.
        reason: String,
    },
}

/// What:
/// `pub fn lock_folder_profiles(profiles: &[PathBuf], lock_table: &Path) -> Result<Vec<HeldLocks>, LockRefusal>`
/// takes every profile directory's Cargo locks without waiting.
/// Why:
/// A held lock means a build is running and a queued waiter means one is about to start;
/// both keep the folder.
/// A profile directory with no lock file has no build lock to take:
/// a build that is going on always holds one,
/// so that directory is left out of the locks this claim holds and the folder is judged by its age,
/// free room and readable process evidence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function lockFolderProfiles(profiles: string[], lockTable: string): HeldLocks[] | LockRefusal { const held = []; for (const profile of profiles) { const answer = lockProfileDirectory(profile, lockTable); if ('noLockFile' in answer) continue; if (!('held' in answer)) return answer; held.push(answer.held); } return held; }
/// ```
pub fn lock_folder_profiles(
    profiles: &[PathBuf],
    lock_table: &Path,
) -> Result<Vec<HeldLocks>, LockRefusal> {
    let mut held: Vec<HeldLocks> = Vec::with_capacity(profiles.len());
    for profile in profiles {
        match lock_profile_directory(profile, lock_table) {
            LockOutcome::Held(found) => held.push(found),
            LockOutcome::Busy(file) => {
                return Err(LockRefusal::Busy {
                    file,
                });
            }
            LockOutcome::Waiting(file) => {
                return Err(LockRefusal::Waiting {
                    file,
                });
            }
            LockOutcome::Unlockable {
                file,
                reason,
            } => {
                return Err(LockRefusal::Unlockable {
                    file,
                    reason,
                });
            }
            LockOutcome::NoLockFile => {}
        }
    }
    return Ok(held);
}

/// The proof text of a list of held locks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const locksProof = (held: HeldLocks[]): string => held.map(describeHeld).join(" | ")
/// ```
pub fn locks_proof(held: &[HeldLocks]) -> String {
    let mut parts: Vec<String> = Vec::with_capacity(held.len());
    for locks in held {
        parts.push(describe_held(locks));
    }
    return parts.join(" | ");
}

/// One folder claimed into the trash,
/// waiting for a deletion worker.
#[derive(Clone, Debug)]
pub struct ClaimedFolder {
    /// The original path the folder had.
    pub folder: PathBuf,
    /// Why it qualified.
    pub reason: RemovalReason,
    /// The path in the trash the rename gave it.
    pub claimed: PathBuf,
    /// The identity that travels with the claim.
    pub identity: ClaimIdentity,
    /// The original device,
    /// for the proof line.
    pub item_device: u64,
    /// The original inode,
    /// for the proof line.
    pub item_inode: u64,
    /// The lock and process proof text.
    pub proof: String,
}

/// What a claim request carries.
pub struct ClaimRequest<'a> {
    /// The folder to claim.
    pub folder: &'a Path,
    /// Why it qualified.
    pub reason: RemovalReason,
    /// The trash directory on the same file system.
    pub trash: &'a Path,
    /// The claim's serial number in this pass.
    pub serial: u64,
    /// The lock and process proof text.
    pub proof: String,
    /// The scan report,
    /// for its proof sentence.
    pub scan: &'a ScanReport,
}

/// What:
/// `pub fn claim_folder(request: ClaimRequest<'_>) -> Result<ClaimedFolder, String>` moves a locked folder into the trash.
/// Why:
/// The rename claims the folder atomically while the locks are still held;
/// the identity is read from the folder before the rename and travels in the claim's name,
/// so a later worker never deletes a folder that was swapped in its place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function claimFolder(req: ClaimRequest): ClaimedFolder { const item = itemOf(req.folder); const claimed = claimIntoTrash(item, req.trash, req.serial); return { folder: req.folder, reason: req.reason, claimed, identity: item.identity, itemDevice: item.identity.device, itemInode: item.identity.inode, proof: `${req.proof} | ${req.scan.describe()}` }; }
/// ```
pub fn claim_folder(request: ClaimRequest<'_>) -> Result<ClaimedFolder, String> {
    let item = match item_of(request.folder) {
        Ok(found) => found,
        Err(error) => return Err(error.to_string()),
    };
    let claimed: PathBuf = match claim_into_trash(&item, request.trash, request.serial) {
        Ok(target) => target,
        Err(refusal) => return Err(refusal.to_string()),
    };
    let proofs: String = format!(
        "{} | {}",
        locks_proof_text(&request.proof),
        request.scan.describe()
    );
    return Ok(ClaimedFolder {
        folder: request.folder.to_path_buf(),
        reason: request.reason,
        claimed,
        identity: item.identity,
        item_device: item.identity.device,
        item_inode: item.identity.inode,
        proof: proofs,
    });
}

/// What:
/// `fn locks_proof_text(existing: &str) -> &str` keeps the proof clause passed in,
/// or names no lock when a folder had no profile.
/// Why:
/// A folder with no profile directory has no lock to describe,
/// and the proof line still names the process scan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const locksProofText = (existing: string): string => existing.length === 0 ? "no profile lock file in this folder" : existing
/// ```
fn locks_proof_text(existing: &str) -> &str {
    if existing.is_empty() {
        return "no profile lock file in this folder";
    }
    return existing;
}
