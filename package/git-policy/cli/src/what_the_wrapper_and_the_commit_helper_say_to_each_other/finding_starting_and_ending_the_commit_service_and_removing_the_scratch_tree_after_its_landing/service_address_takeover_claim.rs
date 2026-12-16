//! What:
//!  The right to replace the socket file at one worktree's address,
//!  held as a claim the kernel gives one process at a time for the few system calls a takeover makes.
//! Why:
//!   A service that was killed leaves its socket file,
//!  and the next server takes that file over:
//! it asks the kernel whether anything still holds the address,
//! a refusal of a connection is that proof,
//! and then it unlinks the file and binds its own.
//!  Two servers that meet one stale file both ask,
//!  both are refused,
//!  and both unlink and bind:
//! the second unlink removes the first's live socket file,
//! and one worktree is left with two live services,
//! the second of them listening on a name no path holds (the review of `76a08c9fac` reproduced it with the built binary).
//!  The three steps cannot be made one by position alone:
//! nothing in the file system says "unlink this file only while it is still the inode I asked about",
//! `unlink` removes whatever the path names by then,
//! and a rename of the path away is still a rename whatever the path names by then,
//! so a second taker can always arrive between another taker's question and its answer.
//!  So the claim is the kernel's own,
//!  on a file beside the address:
//! one process holds it at a time,
//! nothing is ever read from it,
//!  so it needs no owner text to be believed and has no window between being made and naming its owner,
//! and the kernel gives it up when the holder exits or is killed at any instruction,
//! so a claim never outlives its holder and never has to be taken over by a decision about its text.
//!  The claim is taken without waiting:
//! a process that finds it held is one that another server is taking the address over at this instant,
//! and it leaves the address alone rather than waiting for a turn.
//!
//! What the claim covers,
//!  and what it does not:
//!  It covers the three system calls of one takeover,
//!  a probe,
//!  an unlink and a bind,
//!  and nothing else.
//!  No command waits on it,
//!  and it is held for microseconds at the end of a service's start.
//!  A command killed inside a takeover leaves the claim file behind,
//!  and the next takeover opens it,
//!  takes the claim the kernel has already given up,
//!  and removes it at its own end.
//!  Nothing else in the tree reads it.
//!  The claim's own holder removes the file,
//!  by the inode it opened,
//!  so an ordinary service's life leaves no file at all.
//!  Removal is safe because it happens after the address is bound:
//!  a taker that arrives once the file is gone finds the address accepting and never claims anything.
//!  The file a claim is taken on is asked for again once the lock is held:
//!  a file that went between the open and the lock is a claim whose file no path names,
//!  and the command that opened it answers as it does for a claim another process holds.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const claim = tryClaim(`${address}.taking-over`); // { held } | { anotherProcessTakesOver } | throw
//! if (claim.held) { if (refuses(address)) { unlink(address); return listen(address) } }
//! ```

/// The descriptor the kernel's claim is taken on.
use std::os::fd::AsRawFd;
/// The device and inode of a file,
/// which say whether a path still names the file this process opened.
use std::os::unix::fs::MetadataExt;
/// The permission bits a claim file is made with.
use std::os::unix::fs::OpenOptionsExt;
/// The paths the claim and the address beside it are named by.
use std::path::{
    Path,
    PathBuf,
};

/// The ending of the file the claim on one address is held on.
pub(crate) const CLAIM_ENDING: &str = ".taking-over";

/// What:
///  The file one address's claim is held on,
///  beside the address's own file.
/// Why:
///   A claim is one file per address,
///  and its name says what it is to a person who lists the runtime directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// pathOf('/run/user/1000/x.sock') // '/run/user/1000/x.sock.taking-over'
/// ```
pub(crate) fn path(address: &Path) -> PathBuf {
    // What: The address's own file name as owned bytes, an `OsString` rather than a `String`, because a Unix name
    //       need not be UTF-8 and the sibling `String` would refuse a name the kernel accepts.
    // Why:  The claim's file must sit beside the address's file, so its name is built from that name and never from
    //       a name this program invents on its own.
    let mut name: std::ffi::OsString = address
        .file_name()
        .map(std::ffi::OsStr::to_os_string)
        .unwrap_or_default();
    // What: Append the claim's ending to the address's own name.
    // Why:  One ending for every address, so a person who lists the runtime directory knows which files are claims.
    name.push(CLAIM_ENDING);
    // What: The same folder as the address, under the new name. No trailing `;`, so this is the function's tail
    //       expression: Rust returns it to the caller.
    // Why:  The claim's file has to be beside the address's file, since both are made in the runtime directory the
    //       service's own address is given.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return pathWithFileName(address, name);
    // ```
    return address.with_file_name(name);
}

/// What:
///  The claim on one address,
///  held for as long as this value lives,
///  and the file it is held on,
///  which this value removes as it ends.
/// Why:
///   The kernel holds it for this descriptor and no other,
///  so the claim ends where this value does,
///  and a process that is killed gives it up with everything else it had.
///  The file is unlinked by the inode this claim opened,
///  never by its path alone:
///  a command that ended and another that started could otherwise remove each other's claim file,
///  and two claims on one address are the defect the file exists for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AddressTakeoverClaim = { release(): void }; // flock(LOCK_EX) on the claim file, then unlink while it is still ours
/// ```
pub(crate) struct AddressTakeoverClaim {
    /// The file the kernel's claim is held on.
    file: std::fs::File,
    /// The path the claim file was opened at.
    path: PathBuf,
    /// The device and inode of the claim file this value opened,
    /// a `(device, inode)` pair rather than either number alone,
    /// because an inode number is reused and a device number says which file system to read it in.
    identity: (u64, u64),
}

impl AddressTakeoverClaim {
    /// What:
    ///  The claim on `file`,
    ///  which is the file at `claim_path`,
    ///  with the identity that says the path still names that file.
    /// Why:
    ///   The path is asked for again when the claim ends,
    ///  and a path that names another file is another claim's,
    ///  so this value must carry what it opened.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function of(file: File, claimPath: string): AddressTakeoverClaim {
    ///   const meta = statFile(file);
    ///   return { file, claimPath, identity: [meta.dev, meta.ino] };
    /// }
    /// ```
    fn of(
        file: std::fs::File,
        claim_path: PathBuf,
    ) -> std::io::Result<Self> {
        // What: Read the device and inode of the open file itself, never of the path.
        // Why:  The path can stop naming this file at any instant, and a claim that remembered the path's answer
        //       rather than its own would not know which file it holds.
        let metadata: std::fs::Metadata = file.metadata()?;
        // The device and inode of the file this call opened.
        let identity: (u64, u64) = (metadata.dev(), metadata.ino());
        // What: The claim value, owning the descriptor and the facts that end it.
        // Why:  The caller keeps the value alive for the takeover and lets it go at the end, which is what removes
        //       the file and gives the kernel's claim back.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { file, claimPath, identity };
        // ```
        return Ok(Self {
            file,
            path: claim_path,
            identity,
        });
    }
}

impl Drop for AddressTakeoverClaim {
    /// What:
    ///  Ends the claim:
    ///  removes the claim file while this value still holds it,
    ///  and gives the kernel's claim up.
    /// Why:
    ///   A file left behind is a file the wrapper leaves in a runtime directory it served for good (the review of `55f236a0a8`,
    ///  finding 3).
    ///  The inode comparison is what keeps two claims from being made on one address:
    ///  a path that names another file is another claim's,
    ///  and this one removes nothing.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// unlinkIfStillOurs(path, identity); unlock(file);
    /// ```
    fn drop(&mut self) {
        // What: This file's device and inode as the path names it now.
        // Why:  Only the claim's own file may go: the path may name another command's file by the time this claim
        //       ends, and removing that one would let a second claim be made on the same address.
        let now: Option<std::fs::Metadata> = std::fs::symlink_metadata(self.path.as_path()).ok();
        let still_ours: bool =
            matches!(now, Some(metadata) if (metadata.dev(), metadata.ino()) == self.identity);
        if still_ours {
            // What: Remove the claim's file. The result is dropped because a claim that is ending has nothing left
            //       to do about a removal that failed, and the address it protected is already bound.
            // Why:  An ordinary service's life leaves no file behind.
            let _removed: std::io::Result<()> = std::fs::remove_file(self.path.as_path());
        }
        // What: Give the kernel's claim back on the descriptor this value holds.
        // Why:  The claim is the kernel's own on one worktree's address, held for the three system calls of a
        //       takeover, and asking first is what says when it ended rather than leaving it to the close below.
        // Lock kept: the right to replace one worktree's address's socket file, held for the three system calls of a
        //            takeover and nothing else, taken without waiting, and given up by the kernel when its holder ends at
        //            any instruction (AGENTS.md's "one owner per item", and the record in
        //            `checking_the_source_tree_against_the_rules/service_lock_inventory_tests.rs`).
        // SAFETY: `flock` takes one descriptor of this claim's file and one number, and touches no memory.
        let _released: libc::c_int = unsafe { libc::flock(self.file.as_raw_fd(), libc::LOCK_UN) };
    }
}

/// What:
///  What a claim attempt came to.
/// Why:
///   A claim another process holds is a normal answer,
///  that process is taking the address over in three system calls,
///  and not a failure,
///  and it is never a reason to wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ClaimOutcome = { kind: 'held'; claim } | { kind: 'anotherProcessTakesOver' };
/// ```
pub(crate) enum Claim {
    /// This process may take the address over.
    Held(AddressTakeoverClaim),
    /// Another process either holds the claim now,
    /// or took the address over and gave the claim back between this process's look and its own;
    /// either way this process must not unlink what is there.
    AnotherProcessTakesOver,
}

/// What:
///  Claims the takeover of one address,
///  or says that another process has it.
/// Why:
///   See the module description.
/// A file that cannot be opened or claimed is an error rather than a claim:
/// the caller leaves the address as it is,
///  which is the state a takeover that could not be proven leaves it in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// claim(address) // flock(claimFile(address), LOCK_EX | LOCK_NB)
/// ```
pub(crate) fn claim(address: &Path) -> std::io::Result<Claim> {
    // What: The claim with no call between the open and the lock, which is the ordinary takeover.
    // Why:  A control needs a seam there and no caller does, so the seam is named in one place and every release
    //       call comes through this one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return claimSeamed(address, () => {});
    // ```
    return claim_seamed(address, &mut do_nothing);
}

/// The call a claim makes between opening the claim file and taking the kernel's lock on it:
/// none.
fn do_nothing() {}

/// What:
///  `claim` with a call between the open and the lock,
///  where a control may let another command open the same file,
///  let its holder unlink it,
///  and put another file at the path.
/// Why:
///   A reviewer needs that stretch held open to show what this process answers when the file it opened is no longer the address's claim,
///  and a seam is cheaper to read than a trace.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// claimSeamed(address, afterTheOpen) // the same answer as claim, with afterTheOpen() before the lock
/// ```
pub(crate) fn claim_seamed(
    address: &Path,
    after_the_open: &mut dyn FnMut(),
) -> std::io::Result<Claim> {
    // The file this address's claim is held on.
    let claim_path: PathBuf = path(address);
    // What: Two rounds, and each one ends in a claim or in another process's claim.
    // Why:  This command creates the file when no takeover is in flight, and the round after a file that went
    //       between the two steps is the file another command created and removed in the meantime.
    for _round in 0..2 {
        // What: Make the claim file, and only if no file of that name is there.
        // Why:  A file that exists is not a claim: the claim is the kernel's lock on it, and a file created without
        //       one is a file another process may take.
        let made: std::io::Result<std::fs::File> = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(claim_path.as_path());
        match made {
            // What: A file this command made is claimed in the same step, so no second process can slip in between
            //       the create and the lock.
            // Why:  The claim is the lock, so the file this call created must be locked before anything else looks
            //       at it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return claimThe(file, claimPath, afterTheOpen);
            // ```
            Ok(file) => return claim_the(file, claim_path, after_the_open),
            // What: A file that is there is opened and claimed, or it is another process's claim.
            // Why:  A file a killed taker left holds no claim, because the kernel gave that up when the process
            //       ended, so this command takes it and removes it at the end of its own takeover.
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
                // What: Open the file another command left. The result is a `Result`, and the `?`-less `let ... else`
                //       below discards it by going on to the next round instead of returning.
                // Why:  A file that went between the create and this open is nothing this command can claim, and
                //       the next round makes a file of its own.
                let opened: std::io::Result<std::fs::File> = std::fs::OpenOptions::new()
                    .read(true)
                    .write(true)
                    .open(claim_path.as_path());
                let Ok(file) = opened else { continue };
                // What: Claim the file this call opened.
                // Why:  A file that exists is claimed by its lock and by nothing else.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return claimThe(file, claimPath, afterTheOpen);
                // ```
                return claim_the(file, claim_path, after_the_open);
            }
            // What: Any other refusal is the caller's to read: a folder that is not there, a descriptor this process
            //       may not open, or a name that is not the claim's to make.
            // Why:  A takeover that could not be claimed is no takeover, and the caller then leaves the address as
            //       it is.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw refused;
            // ```
            Err(refused) => return Err(refused),
        }
    }
    // What: Both rounds found a file that went, which is another command claiming this address right now.
    // Why:  This process must not unlink what is there, so it answers as it does for a claim it cannot have.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { kind: 'anotherProcessTakesOver' };
    // ```
    return Ok(Claim::AnotherProcessTakesOver);
}

/// What:
///  Takes the kernel's exclusive claim on an open claim file,
///  without waiting,
///  and only while the path still names the file this call opened.
/// Why:
///   A claim another process holds is a normal answer,
///  not a failure:
///  it is taking this address over at this instant.
///  The file this call opened can stop being the claim's file between the open and the lock:
///  a holder that is ending unlinks the file by its inode,
///  a command between the two steps creates another at the path,
///  and this call's lock lands on a file no path names any more.
///  Two takers would then hold a claim each,
///  one of them on a dead file,
///  and the claim would no longer be one process's for one address (the review of `77f5d525e3`,
///  finding 2).
///  So the lock is taken and then the path is asked again:
///  a path that names another file is another command's claim,
///  and this call releases its lock and answers as it does for a claim it cannot have.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// flock(file, LOCK_EX | LOCK_NB) && sameFile(path, file) ? held : anotherProcessTakesOver
/// ```
fn claim_the(
    file: std::fs::File,
    claim_path: PathBuf,
    after_the_open: &mut dyn FnMut(),
) -> std::io::Result<Claim> {
    // The seam a control holds the file open at, before the lock is taken.
    after_the_open();
    // What: Take the kernel's exclusive claim without waiting, and read the call's own status.
    // Why:  An exclusive lock is what lets exactly one process take the address over, and the non-blocking flag is
    //       what makes a claim another process holds an answer rather than a wait.
    // SAFETY: `flock` takes a descriptor this process owns and one number, and touches no memory.
    let taken: libc::c_int =
        unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) };
    if taken != 0 {
        // What: The kernel's own answer to a lock it did not grant.
        // Why:  A claim another process holds, and a file system that answers something else, are two different
        //       things to the caller.
        let refused: std::io::Error = std::io::Error::last_os_error();
        return match refused.raw_os_error() {
            // What: A claim another process holds is this process's answer, never a wait and never a failure.
            // Why:  That process is in the middle of a takeover, and this one must leave the address alone.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return { kind: 'anotherProcessTakesOver' };
            // ```
            Some(code) if code == libc::EWOULDBLOCK => Ok(Claim::AnotherProcessTakesOver),
            // What: Any other refusal is the caller's to read, since no takeover was proven.
            // Why:  A claim that could not be taken is no takeover.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw refused;
            // ```
            _ => Err(refused),
        };
    }
    // What: The device and inode of the file this call locked.
    // Why:  The lock alone says which file this process holds, never that the file is the address's claim: the
    //       file is unlinked by inode when the holder it was opened beside ends, and the next command creates a
    //       new one.
    let locked_metadata: std::fs::Metadata = file.metadata()?;
    let opened: (u64, u64) = (locked_metadata.dev(), locked_metadata.ino());
    // What: The device and inode the path names now, or nothing when no file is there.
    // Why:  A path that names another file, or no file at all, is another claim's or nothing, and this call holds
    //       no claim on the address.
    let named_now: Option<(u64, u64)> =
        std::fs::symlink_metadata(claim_path.as_path())
            .ok()
            .map(|metadata| {
                return (metadata.dev(), metadata.ino());
            });
    if named_now != Some(opened) {
        // What: Give the lock back and answer that another process has the claim.
        // Why:  Two claims on one address, one of them on a dead file, is the defect the file exists for.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { kind: 'anotherProcessTakesOver' }; // the lock goes with the file this call does not keep
        // ```
        return Ok(Claim::AnotherProcessTakesOver);
    }
    // What: The claim value that holds the lock and removes the file as the takeover ends.
    // Why:  The caller keeps it for the probe, the unlink and the bind, and no longer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { kind: 'held', claim: of(file, claimPath) };
    // ```
    return Ok(Claim::Held(AddressTakeoverClaim::of(file, claim_path)?));
}

/// Controls of the claim stay out of the release executable.
#[cfg(test)]
#[path = "service_address_takeover_claim_tests.rs"]
mod tests;
