//! What:
//!  The renewal that keeps a commit's scratch tree from aging out while the command that owns it is alive.
//! Why:
//!  A sweep removes an entry of a scratch directory by its modification time,
//! which says nothing about whether the command that made it still runs,
//! and a commit can hold its tree for as long as a person leaves an editor open in it:
//! the step that runs real Git in the scratch repository is unwatched and unbounded
//! (`doc/handover/cli-git-rust-implementation.md`,
//! "Timing record names every step";
//! open for the owner).
//! Renewing the tree's time while the command lives ties its age to that command's liveness,
//! with no lock and no record of the process,
//! and the renewal stops the moment the value that started it goes,
//! however the command ends.
//! The first renewal is made at once and never after a whole span:
//! a tree is somebody's from the moment it is held,
//! and a tree that arrived already old
//! (a drawn tree carries the age of the pool member it was drawn from)
//! would otherwise sit at the sweep's own age for a whole span before its holder first renewed it.
//! `SCRATCH_REFRESH_EVERY` is a twenty-fourth of the stale age,
//! so a sweep that runs at any moment finds a live tree at most an hour old.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! using renewal = startScratchRenewal(tree, REFRESH_EVERY);
//! export const renew = (path: string) => { const s = statSync(path); utimesSync(path, s.atime, new Date()); };
//! ```

/// The span between two renewals.
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::scratch_location_renewal::SCRATCH_REFRESH_EVERY;
/// The call that sets an entry's modification time to now.
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::scratch_location_renewal::renew;
/// A path.
use std::path::{
    Path,
    PathBuf,
};
/// A span of time and the channel that stops the renewal.
use std::sync::mpsc::{
    Receiver,
    Sender,
    channel,
};
use std::time::Duration;

/// What:
///  The renewal of one scratch tree,
///  which stops when this value goes.
/// Why:
///   The value lives as long as the commit's scratch directory does,
///  so a command that ends,
///  by answer,
///  by a stop or by a panic,
///  stops renewing,
///  and one that is killed stops with the process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const renewal = startScratchRenewal(path); // stops on disposal
/// ```
#[derive(Debug)]
pub struct ScratchRenewal {
    /// The claim this command keeps on the tree while it lives,
    /// which is what a sweep reads before it takes the tree for abandoned.
    ///  Nothing reads it here: holding it is the whole of the claim,
    ///  and it ends with this value or with the process.
    _held: Option<
        crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::tree_held_by_a_live_process::HeldTree,
    >,
    /// The message that ends the waiting thread,
    /// which no one needs to receive:
    /// the thread ends when the sender goes,
    /// and the process ends with it.
    stop: Sender<()>,
}

impl ScratchRenewal {
    /// What:
    ///  Starts renewing `path` every `every`,
    ///  the first renewal made before this call returns.
    /// Why:
    ///   A caller that cannot start a thread keeps the tree without a renewal,
    ///  which is what the wrapper did for its whole life until now;
    ///  the tree then ages out as an unrenewed one does,
    ///  and the one renewal made here still says the tree is somebody's.
    ///  The first renewal is made here rather than inside the thread,
    ///  because a tree that arrived already old is a tree a sweep takes while its holder waits out the first span:
    ///  the mark is the whole of what says the tree is somebody's,
    ///  and a thread's first beat is a scheduling delay away.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// ScratchRenewal.start(path, REFRESH_EVERY);
    /// ```
    pub fn start(
        tree: PathBuf,
        every: Duration,
    ) -> (PathBuf, Self) {
        // What: The path stays this value's whether or not its claim can be taken.
        // Why:  The renewal's mark is what keeps a stocked tree fresh, and its claim is the second answer a sweep reads;
        //       a tree whose claim cannot be taken is still one to renew (`service_shadow_draw.rs`, the stock), and a
        //       commit handed such a tree asks for its own claim before it builds and gives it up when that is refused.
        //       A maker is the case that must not keep a refused tree, and a maker claims through `claim_a_made_tree`.
        let kept: PathBuf = tree.clone();
        let (path, held): (
            PathBuf,
            Option<crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::tree_held_by_a_live_process::HeldTree>,
        ) = match crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::tree_held_by_a_live_process::claim_a_made_tree(tree) {
            Err(crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::tree_held_by_a_live_process::TreeIsGoing) => (kept, None),
            // A volume that cannot answer leaves the mark alone, as every holder did before the claim existed.
            Ok(crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::tree_held_by_a_live_process::ClaimOnAMadeTree::TheVolumeCannotSay(unanswered)) => (unanswered, None),
            Ok(crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::tree_held_by_a_live_process::ClaimOnAMadeTree::Claimed(claimed)) => {
                let (made, claim) = claimed.into_parts();
                (made, Some(claim))
            }
        };
        let renewal: Self = Self::start_marking_and_holding(path.as_path(), every, renew, held);
        return (path, renewal);
    }

    /// What:
    ///  `start` with a claim already taken and a mark the caller chose.
    /// Why:
    ///  `start_holding` is the commit's own scratch tree and `start_marking_and_holding` is the drawn tree,
    ///  whose renewal writes the clock reading the sweep judges it by.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// ScratchRenewal.startHolding(path, every, claim);
    /// ```
    pub fn start_holding(
        path: &Path,
        every: Duration,
        held: Option<
            crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::tree_held_by_a_live_process::HeldTree,
        >,
    ) -> Self {
        return Self::start_marking_and_holding(path, every, renew, held);
    }

    /// What:
    ///  `start_marking`, with the claim on the tree already taken,
    ///  so a holder that took the claim for another reason hands it to this value in one step.
    /// Why:
    ///  A drawn tree a commit takes is claimed before the commit asks anything of it,
    ///  and the claim must then travel with the renewal rather than be taken twice:
    ///  the second take would be refused by this process's own first claim.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// ScratchRenewal.startMarkingAndHolding(path, REFRESH_EVERY, markAHeldTree, claim);
    /// ```
    pub(crate) fn start_marking_and_holding(
        path: &Path,
        every: Duration,
        mark: fn(&Path),
        held: Option<
            crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::tree_held_by_a_live_process::HeldTree,
        >,
    ) -> Self {
        // The tree is somebody's from this moment, whatever age it arrived with.
        mark(path);
        let (stop, waited): (Sender<()>, Receiver<()>) = channel();
        let renewed: PathBuf = path.to_path_buf();
        let started = std::thread::Builder::new()
            .name(String::from("scratch-renewal"))
            .spawn(move || {
                while let Err(std::sync::mpsc::RecvTimeoutError::Timeout) =
                    waited.recv_timeout(every)
                {
                    mark(renewed.as_path());
                }
            });
        if let Err(error) = started {
            crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug(
                "monochromatic-git-policy-cli",
                format!(
                    "the scratch tree {} is not renewed while this command lives: {error}",
                    path.display()
                )
                .as_str(),
            );
        }
        return Self {
            _held: held,
            stop,
        };
    }

    /// What:
    ///  Stops renewing and gives the claim to the caller,
    ///  so a tree that changes hands is held by this holder until the next one has taken it.
    /// Why:
    ///  The stock hands a drawn tree to a commit the service does not control,
    ///  and the answer that names it travels over a socket:
    ///  the service's claim must not go while the commit is about to take its own,
    ///  so the value that stops renewing hands the claim on instead of dropping it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const claim = renewal.intoClaim(); // the renewal stops; the claim is the caller's
    /// ```
    pub(crate) fn into_claim(
        mut self
    ) -> Option<
        crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::tree_held_by_a_live_process::HeldTree,
    >{
        return self._held.take();
    }

    /// What:
    ///  The pace a commit's scratch tree is renewed at,
    ///  which is the one the sweep's rules are written against.
    /// Why:
    ///   One number for the command's whole life,
    ///  so a tree is never more than an hour old while a commit holds it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const every = SCRATCH_REFRESH_EVERY;
    /// ```
    pub fn of_a_commit(path: &Path) -> Self {
        let held: Option<
            crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::tree_held_by_a_live_process::HeldTree,
        > = match crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::tree_held_by_a_live_process::claim_a_made_tree(path.to_path_buf()) {
            // A tree a sweep is emptying cannot be kept alive, so this renewal carries no claim and the tree goes.
            Err(crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::tree_held_by_a_live_process::TreeIsGoing) => None,
            Ok(crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::tree_held_by_a_live_process::ClaimOnAMadeTree::TheVolumeCannotSay(_tree)) => None,
            Ok(crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::tree_held_by_a_live_process::ClaimOnAMadeTree::Claimed(claimed)) => {
                let (_tree, claim) = claimed.into_parts();
                Some(claim)
            }
        };
        return Self::start_marking_and_holding(path, SCRATCH_REFRESH_EVERY, renew, held);
    }
}

impl Drop for ScratchRenewal {
    /// Ends the waiting thread at its next beat,
    /// without waiting for it:
    /// a thread asleep for an hour must not hold a command that is ending.
    fn drop(&mut self) {
        // The sender is the signal; a send nobody waits for is not an error.
        let _sent: std::result::Result<(), std::sync::mpsc::SendError<()>> = self.stop.send(());
    }
}

/// The renewal and its pace are controlled in the test module.
#[cfg(test)]
#[path = "service_scratch_renewal_tests.rs"]
mod tests;
