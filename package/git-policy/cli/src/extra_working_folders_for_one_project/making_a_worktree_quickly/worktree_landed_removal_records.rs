//! What:
//!  The records one landed sweep is asked with and answers with:
//!  where it looks and which worktree it must never remove,
//!  a worktree it removed,
//!  one it removed and left something in,
//!  one it left with the reason,
//!  one whose files went and whose registration stayed,
//!  one it handed to the commit service,
//!  one nothing proves the wrapper made,
//!  and everything one sweep did.
//! Why:
//!   The notice a person reads is written from these records,
//!  and every one of them names a fact a removal told apart:
//!  a worktree that is gone is not one that stayed,
//!  and a registration that stayed with its files gone is neither.
//!  They are a file of their own because the sweep that fills them is over the line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type LandedSweep = { landedBranch: string; removed: RemovedWorktree[]; kept: KeptWorktree[] };
//! ```

use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::WorkItem;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::subvolume_remove_walk_boundary_and_refusal::Boundary;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_landed_registrations::{
    RegisteredBefore,
    RegisteredWorktree,
};
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_queue_and_wake_hand_over::TheServiceTold;
use std::path::{
    Path,
    PathBuf,
};
use std::sync::Arc;
use std::sync::atomic::{
    AtomicBool,
    Ordering,
};

/// What:
///  Where one sweep looks,
/// and which worktree it must never remove.
/// Why:
///   The repository decides which registrations count,
///  the worktree the command runs in is the person's own,
///  and the process table answers whether anything is working in a candidate.
pub struct LandedPlace<'a> {
    /// How to start real Git.
    pub context: &'a GitContext,
    /// The directory every Git start of the sweep runs in.
    pub cwd: &'a Path,
    /// The canonical common Git directory of the repository the merge ran in.
    pub common_dir: &'a Path,
    /// The root of the worktree the merge ran in,
    /// which is never removed.
    pub current_root: Option<&'a Path>,
    /// The process table to read:
    /// a control asks it of a fixture listing.
    pub(crate) proc_root: &'a Path,
    /// The registrations the repository had before the merge ran.
    ///
    /// A worktree a command added while the merge ran,
    /// or after it landed,
    /// is not in it,
    /// and it did not exist when the merge did.
    pub(crate) registered_before: &'a RegisteredBefore,
    /// The Git directory whose commit service performs every removal this sweep hands over,
    /// and whose work queue the record is read from.
    ///
    /// It is the repository's common Git directory,
    /// which is where a person's own `git worktree remove` records its subvolume delete:
    /// the merge's own instance then stays free for the push that follows the merge,
    /// and a removal that takes minutes never queues a merge's work behind it.
    pub git_dir: &'a Path,
    /// How a handed-over removal tells that service a record waits,
    /// which a control replaces with its own answer so no test reaches a service.
    pub(crate) told: &'a dyn TheServiceTold,
}

/// What:
///  Tell the service once,
///  keeping the first refusal for every later candidate.
/// Why:
///  `examine_and_remove` asks a named type rather than a capturing closure this crate cannot keep.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class TellTheServiceOnce { tell(context, gitDir) { if (this.wakeFailed) return this.wakeFailed; return this.place.told(context, gitDir); } }
/// ```
pub(super) struct TellTheServiceOnce<'place, 'inner> {
    /// The first refusal,
    /// shared by every later candidate of this sweep.
    pub(super) wake_failed: &'place std::cell::RefCell<Option<String>>,
    /// Where the sweep looks and how it tells its service.
    pub(super) place: &'place LandedPlace<'inner>,
}

impl crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_queue_and_wake_hand_over::TheServiceTold for TellTheServiceOnce<'_, '_> {
    fn tell(&self, context: &GitContext, git_dir: &Path) -> Result<(), String> {
        if let Some(already) = self.wake_failed.borrow().as_ref() {
            return Err(already.clone());
        }
        let answer: Result<(), String> = self.place.told.tell(context, git_dir);
        if let Err(reason) = &answer {
            *self.wake_failed.borrow_mut() = Some(reason.clone());
        }
        return answer;
    }
}

/// What:
///  How one landed sweep is paced and observed:
///  the flag that stops it at its next worktree after its wait ended,
///  and a stand-in a control may run before each look at a worktree.
/// Why:
///  The service stops waiting at its ceiling,
///  and the thread it started must stop by itself at its next worktree;
///  a control makes one look slow without changing the removal rule.
///
pub(crate) struct LandedSweepControl {
    /// Set when the caller stopped waiting for the sweep.
    stop: Option<Arc<AtomicBool>>,
    /// Run before each look at a worktree,
    /// for a control's slow stand-in.
    before_worktree: Option<Arc<dyn Fn(&Path) + Send + Sync>>,
}

impl LandedSweepControl {
    /// A sweep with no stop request and no stand-in.
    pub(crate) fn none() -> LandedSweepControl {
        return LandedSweepControl {
            stop: None,
            before_worktree: None,
        };
    }

    /// A sweep that stops when `stop` is set and runs `before_worktree` before each look.
    pub(crate) fn with(
        stop: Arc<AtomicBool>,
        before_worktree: Option<Arc<dyn Fn(&Path) + Send + Sync>>,
    ) -> LandedSweepControl {
        return LandedSweepControl {
            stop: Some(stop),
            before_worktree,
        };
    }

    /// Whether the caller stopped waiting for this sweep.
    pub(crate) fn stop_requested(&self) -> bool {
        return match self.stop.as_ref() {
            Some(flag) => flag.load(Ordering::SeqCst),
            None => false,
        };
    }

    /// Record the stop on `sweep` and answer whether it stopped.
    pub(crate) fn stop_if_requested(
        &self,
        sweep: &mut LandedSweep,
    ) -> bool {
        if !self.stop_requested() {
            return false;
        }
        sweep.stopped_before_its_next_worktree();
        return true;
    }

    /// Run the control's stand-in before a look at `worktree`.
    pub(crate) fn before_worktree(
        &self,
        worktree: &Path,
    ) {
        if let Some(stand_in) = self.before_worktree.as_ref() {
            stand_in(worktree);
        }
    }
}

/// What:
///  The stop request and the progress one try of a landed sweep carries.
/// Why:
///  The sweep stops at its next worktree when its wait ends,
///  and skips the worktrees earlier tries already looked at.
///
pub(crate) struct LandedSweepProgress<'a> {
    /// The stop request and stand-in of this try.
    pub(crate) control: &'a LandedSweepControl,
    /// The administrative directories earlier tries already looked at.
    pub(crate) already_looked: &'a std::collections::HashSet<PathBuf>,
    /// The id of the queued sweep item,
    /// when a try records progress.
    pub(crate) sweep_id: Option<&'a str>,
}

/// What:
///  Build the stop request and progress one retry pass carries.
/// Why:
///  The fields stay together in one value while the sweep's caller does not list them one by one.
///
pub(crate) fn retry_progress<'a>(
    control: &'a LandedSweepControl,
    already_looked: &'a std::collections::HashSet<PathBuf>,
    sweep_id: Option<&'a str>,
) -> LandedSweepProgress<'a> {
    return LandedSweepProgress {
        control,
        already_looked,
        sweep_id,
    };
}

/// A worktree this sweep removed.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RemovedWorktree {
    /// The worktree directory.
    pub worktree: PathBuf,
    /// The branch it had checked out,
    /// which is kept.
    pub branch: String,
}

/// A worktree this sweep removed and left something in:
/// what someone else put inside it stands where it was,
/// with the directories that lead to it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RemovedAroundWorktree {
    /// The worktree directory,
    /// which is gone from Git's records and holds nothing but what was left.
    pub worktree: PathBuf,
    /// The branch it had checked out,
    /// which is kept.
    pub branch: String,
    /// What stands where it was,
    /// each with what it is.
    pub left: Vec<Boundary>,
}

/// A worktree this sweep left,
/// and why.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct KeptWorktree {
    /// The worktree directory.
    pub worktree: PathBuf,
    /// The branch it has checked out.
    pub branch: String,
    /// What kept it,
    /// in words a person reads without knowing this program.
    pub why: String,
}

/// What:
///  A worktree this sweep removed the files of and could not unregister.
/// Why:
///   The files are gone and the registration is not,
/// which is neither a removed worktree nor one left in place,
/// and a person who read either of those would look for a worktree that is not there or skip a registration that still
///  is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type UnfinishedWorktree = { worktree: string; branch: string; report: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UnfinishedWorktree {
    /// The worktree directory,
    /// which is gone.
    pub worktree: PathBuf,
    /// The branch it had checked out,
    /// which is kept.
    pub branch: String,
    /// What the removal said,
    /// which names the registration that stayed and every command that finishes it.
    pub report: String,
}

/// A worktree whose branch landed and whose removal the commit service performs,
/// with the record that names it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HandedOverWorktree {
    /// The worktree directory,
    /// which is still there when the merge ends.
    pub worktree: PathBuf,
    /// The branch it has checked out,
    /// which is kept.
    pub branch: String,
    /// The record the service reads,
    /// whose id is the name this wrapper keeps what became of the removal under.
    pub record: WorkItem,
}

/// A worktree whose branch landed and which nothing proves the wrapper made.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UnprovenWorktree {
    /// The worktree directory.
    pub worktree: PathBuf,
    /// The branch it has checked out.
    pub branch: String,
}

/// What one sweep did,
/// and the landed branch it did it for.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct LandedSweep {
    /// The branch the merge ran in,
    /// which received the landed commits.
    pub landed_branch: String,
    /// What it removed.
    pub removed: Vec<RemovedWorktree>,
    /// What it removed and left something in,
    /// which the notice says in its own words.
    pub removed_around: Vec<RemovedAroundWorktree>,
    /// What it removed while the volume it went around had gone,
    /// so the emptied root went with one `rmdir`,
    /// which the notice says in its own words.
    pub removed_emptied: Vec<RemovedWorktree>,
    /// What it handed to the commit service to remove,
    /// because that removal is Git's own read of every tracked file and may not be run twice.
    pub handed_over: Vec<HandedOverWorktree>,
    /// What it left,
    /// with the reason.
    pub kept: Vec<KeptWorktree>,
    /// What landed and the wrapper cannot prove it made.
    pub unproven: Vec<UnprovenWorktree>,
    /// How many worktrees whose branch landed have a recorded holder that still runs.
    pub held: usize,
    /// The worktrees whose files went and whose registration stayed,
    /// with what finishes each.
    pub unfinished: Vec<UnfinishedWorktree>,
    /// The worktrees whose removal refused,
    /// with the report that says what stands in the way and what clears it.
    pub refused: Vec<KeptWorktree>,
    /// The lines that say which commit a removal would have deleted,
    /// and the reference of this repository that now names it.
    pub kept_commits: Vec<String>,
    /// What could not be saved before a removal the sweep was about to make,
    /// which the person reads as it stands.
    /// A removal deletes the worktree's own Git directory,
    /// and with it the push failures nobody saw and the pushes the service had not run yet,
    /// so they are copied into the removal snapshot first and shown by the next command
    /// (`worktree_removal_rescue.rs`).
    pub rescue_problems: Vec<String>,
    /// Whether a held commit no reference of this repository could hold stopped this sweep,
    /// which no later merge finishes.
    pub refused_commits: bool,
    /// Why no candidate was examined,
    /// when the repository could not be read.
    pub failed: Option<String>,
    /// The branch a remembered worktree's work landed on,
    /// by worktree,
    /// where that is not `landed_branch`:
    /// an earlier merge landed it,
    /// and this later sweep only tries its removal again.
    pub landed_earlier_on: std::collections::HashMap<PathBuf, String>,
    /// The kept worktrees an earlier sweep left and this one only tried again,
    /// whose lines say what changed since their work landed.
    /// A `HashSet` is a `Set`.
    pub tried_again: std::collections::HashSet<PathBuf>,
}

impl LandedSweep {
    /// What:
    ///  The branch the work of `worktree`'s branch landed on.
    ///  `&str` borrows from this record or from the other map entry.
    /// Why:
    ///  Every line and notice names that branch and no other (issue 7271).
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// landedOn(worktree) { return this.landedEarlierOn.get(worktree) ?? this.landedBranch; }
    /// ```
    pub(crate) fn landed_on(
        &self,
        worktree: &Path,
    ) -> &str {
        // What: `match` on the lookup: the stored name viewed as text, or this sweep's own.
        // Why:  only a remembered worktree has an entry.
        return match self.landed_earlier_on.get(worktree) {
            Some(earlier) => earlier.as_str(),
            None => self.landed_branch.as_str(),
        };
    }

    /// Record that the sweep stopped before its next worktree because its wait ended.
    pub(crate) fn stopped_before_its_next_worktree(&mut self) {
        if self.failed.is_none() {
            self.failed = Some(String::from(
                "the sweep stopped at its next worktree because its wait ended",
            ));
        }
    }
}

/// What:
///  The registration whose worktree is the path a kept record remembers,
///  or `None` when no registration names that path.
/// Why:
///   A kept worktree is remembered by its path,
///  so a worktree the person removed takes its retry record with it,
///  and a named function takes the place of a closure that captured the record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// registered.find((one) => one.worktree === worktree)
/// ```
pub(super) fn registration_of_worktree<'a>(
    registered: &'a [RegisteredWorktree],
    worktree: &Path,
) -> Option<&'a RegisteredWorktree> {
    for one in registered {
        if one.worktree == worktree {
            return Some(one);
        }
    }
    return None;
}
