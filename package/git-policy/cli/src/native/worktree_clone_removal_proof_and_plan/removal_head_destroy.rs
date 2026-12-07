//! What:
//!  The head destroy of one removal:
//!  its `requested` line,
//!  the one request the act asks again until the pool takes it,
//!  and the absence proof behind its word.
//! Why:
//!  The head is refused by the kernel while the clone holds snapshots of its own,
//!  so it is sent only once every name is settled,
//!  and a snapshot created after the final enumeration is never retried on an unexplained
//!  `EBUSY`
//!  (`doc/planning/cli-git-zfs-worktree-design-proposal.md`,
//!  "Removal and recovery",
//!  step 3).
//!  Once the head is gone no live inventory exists,
//!  so its absence is proved by its name and by no child of the pinned parent carrying its GUID,
//!  and that proof covers every snapshot it held
//!  (`doc/planning/cli-git-zfs-removal-destruction-plan-record-design.md`,
//!  "The absence rule,
//! object by object").
//!  The names the plan recorded are settled by their GUIDs in `removal_snapshot_settlement.rs`.
//!  The absence proof itself is in `the_clones_absence.rs`,
//!  and this file re-exports it where every caller already writes it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const head = destroyTheHead({ plan, probe, device, ... });
//! ```

use crate::worktree_clone_mount_handler::sweep_dataset_reader::DatasetReader;
use crate::worktree_clone_mount_protocol::dataset_guid::DatasetGuid;
use crate::worktree_clone_removal_proof_and_plan::plan_publication::PlanFolder;
use crate::worktree_clone_removal_proof_and_plan::plan_record::DestructionPlan;
use crate::worktree_clone_removal_proof_and_plan::plan_words::{
    HeadWord,
    SnapshotOutcome,
};
use crate::worktree_clone_removal_proof_and_plan::removal_snapshot_settlement::push_a_line;
use crate::worktree_clone_removal_proof_and_plan::removal_stop::{
    RemovalStop,
    WhatBecameOfTheClone,
};
use monochromatic_zfs_request_to_openzfs_kernel_device::{
    DeviceError,
    NvList,
    ZfsDevice,
};

/// What:
///  The absence proof a head destroy's word rests on,
///  re-exported where every caller already writes it.
/// Why:
///   The proof is one subject (`the_clones_absence.rs`),
///  and this file reached the repository's length limit with it in,
///  so the subject moved and the names did not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { CloneAbsence, theCloneAbsence, thePinnedParent } from './the_clones_absence';
/// ```
pub use super::the_clones_absence::{
    CloneAbsence,
    the_clone_absence,
    the_pinned_parent,
};

/// What:
///  The one request a head destroy sends.
/// Why:
///  The head is a dataset,
///  so its destroy is `ZFS_IOC_DESTROY` and not the snapshot set's request,
///  and a control answers it without opening this machine's device.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface DatasetDestroyDevice { destroyTheDataset(name): void }
/// ```
pub trait DatasetDestroyDevice {
    /// `ZFS_IOC_DESTROY` of one dataset,
    /// with no defer mark.
    ///
    /// # Throws
    ///
    /// What the binding's own `destroy` throws.
    fn destroy_the_dataset(
        &self,
        name: &str,
    ) -> Result<Option<NvList>, DeviceError>;
}

/// The open device is the production answer.
impl DatasetDestroyDevice for ZfsDevice {
    /// Sends the binding's own dataset destroy,
    /// which never carries a defer mark.
    fn destroy_the_dataset(
        &self,
        name: &str,
    ) -> Result<Option<NvList>, DeviceError> {
        return ZfsDevice::destroy(self, name, false);
    }
}

/// What:
///  The wait the destroy is re-asked under,
///  and how the pool answered the last ask.
/// Why:
///  A mount's last reference can be released after the task that held it has gone,
///  because the kernel may park the release on a delayed work item
///  (`mntput_no_expire`,
///  `fs/namespace.c`,
///  the branch that schedules `delayed_mntput_work`),
///  so a destroy asked at the instant the last holder's exit is reported can be
///  refused though nothing holds the clone.
///  The act therefore asks again until the pool answers,
///  and says `holder-still-holds` when the wait passes with the clone still there.
///  A refusal the pool does not answer with `EBUSY` is not a release still coming:
///  it ends the asking at once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheDestroyAwaited = { answer: Result; asks: number; waited: number };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TheDestroyAwaited {
    /// The kernel's error number of the last refusal,
    /// when it kept one.
    pub errno: Option<i32>,
    /// The pool's own words for the last refusal,
    /// empty when the pool took the destroy.
    pub said: String,
    /// How many times the destroy was asked.
    pub asks: u32,
    /// How long the asking took,
    /// measured from the first ask's start to the last ask's end.
    pub waited: std::time::Duration,
    /// What:
    ///  The GUID the clone's name held when the asking stopped,
    ///  where that is another object and no destroy was sent.
    /// Why:
    ///  A name cannot be reused while the dataset that held it stands,
    ///  so a name that answers another GUID is a dataset made again after a proof,
    ///  and a destroy sent to it would destroy an object this plan never named
    ///  (the alpha.58 read's finding 11).
    pub(crate) the_name_now_holds: Option<DatasetGuid>,
}

impl TheDestroyAwaited {
    /// Whether the pool took the destroy,
    /// which no refusal of its own was answered with.
    pub fn it_answered(&self) -> bool {
        return self.errno.is_none() && self.said.is_empty();
    }

    /// The kernel's error number,
    /// as a record or a sentence carries it.
    pub fn errno_word(&self) -> Option<u32> {
        return self.errno.and_then(|held| return u32::try_from(held).ok());
    }
}

/// What:
///  Ask the pool's destroy,
///  and ask it again after each answer that would still hold the clone,
///  until it answers or the wait passes.
/// Why:
///  This is the act's re-ask and nothing else:
///  the caller decides the bound and the pause,
///  and the answer says both how many asks the pool saw and how long they took,
///  so the receipt and the report can name what happened rather than guess.
///  The first ask is made before any pause,
///  because the exit that emptied the clone is usually the whole of the wait.
///
/// # Throws
///  Nothing:
///  a refusal is the answer this returns,
///  and only a request the pool could not receive at all would be a different shape of failure,
///  which this crate's `DeviceError` already carries as its `Open` variant.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const waited = await askTheDestroyAgain({ device, clone, wait, pause, sleep });
/// ```
pub fn ask_the_destroy_again(request: &TheDestroyReAsk<'_>) -> TheDestroyAwaited {
    let started: std::time::Instant = std::time::Instant::now();
    let mut asks: u32 = 0;
    loop {
        // What: the clone's name read back as the GUID it holds now, before the destroy is asked.
        // Why:  the destroy names the clone and not the GUID,
        //  and the act's own waits stand between the proof that made this plan and the ask,
        //  so a name that now holds another object must stop the asking rather than lose that object
        //  (the alpha.58 read's finding 11).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const holding = readTheNamesGuid(probe, clone);
        // if (holding.reused) return { theNameNowHolds: holding.reused, asks, waited };
        // ```
        match request.probe.identity(request.clone) {
            Ok(identity) => {
                let live: Option<DatasetGuid> =
                    DatasetGuid::parse(identity.stats.dds_guid.to_string().as_str()).ok();
                if live != Some(request.clone_guid) {
                    return TheDestroyAwaited {
                        errno: None,
                        said: String::new(),
                        asks,
                        waited: started.elapsed(),
                        the_name_now_holds: live,
                    };
                }
            }
            // The name answered nothing, so the property was destroyed by another command or by this
            // act's earlier ask: the absence proof that follows decides the head's word.
            Err(failure) if failure.errno == Some(libc::ENOENT) => {
                return TheDestroyAwaited {
                    errno: None,
                    said: String::new(),
                    asks,
                    waited: started.elapsed(),
                    the_name_now_holds: None,
                };
            }
            // A read the pool refused proves nothing about the name, so no destroy is sent and the
            // refusal travels as the answer.
            Err(failure) => {
                return TheDestroyAwaited {
                    errno: failure.errno,
                    said: failure.message(),
                    asks,
                    waited: started.elapsed(),
                    the_name_now_holds: None,
                };
            }
        }
        asks = asks.saturating_add(1);
        let answer: Result<Option<NvList>, DeviceError> =
            request.device.destroy_the_dataset(request.clone);
        let (errno, said): (Option<i32>, String) = match &answer {
            Ok(_nothing) => (None, String::new()),
            Err(error) => (error.errno(), error.to_string()),
        };
        let still_held: bool = errno == Some(libc::EBUSY);
        let spent: std::time::Duration = started.elapsed();
        let left: std::time::Duration = request.wait.saturating_sub(spent);
        if !still_held || left.is_zero() {
            return TheDestroyAwaited {
                errno,
                said,
                asks,
                waited: spent,
                the_name_now_holds: None,
            };
        }
        // What: the pause is never longer than what the wait has left, so the bound is the wait and not the pause.
        // Why:  a pause that outlasted the bound would make the act keep asking past the value the record names.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await sleep(Math.min(pause, wait - spent));
        // ```
        (request.sleep)(left.min(request.pause));
    }
}

/// What:
///  The destroy the re-ask asks,
///  the clone's name and the two bounds it keeps.
/// Why:
///  One value carries the seam the ask goes through,
///  so a control answers it with a device of its own and a pause of its own and no
///  second parameter list exists to disagree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheDestroyReAsk = { device; clone; wait; pause; sleep };
/// ```
pub struct TheDestroyReAsk<'a> {
    /// The device the destroy is sent to.
    pub device: &'a dyn DatasetDestroyDevice,
    /// The pool reads that prove the name still holds this clone.
    pub(crate) probe: &'a dyn DatasetReader,
    /// The clone the destroy names.
    pub clone: &'a str,
    /// The GUID this plan proved the clone by,
    /// which every ask reads the name back against.
    pub(crate) clone_guid: DatasetGuid,
    /// How long the asking may take.
    pub wait: std::time::Duration,
    /// How long one pause between two asks is.
    pub pause: std::time::Duration,
    /// The pause itself,
    /// which a control answers without waiting.
    pub sleep: &'a dyn Fn(std::time::Duration),
}

/// The pause the release makes between two asks:
/// the thread the removal runs on waits,
/// which is not the async runtime's
/// (`source_guard`'s runtime guard).
pub fn wait_out_the_pause(pause: std::time::Duration) {
    std::thread::sleep(pause);
}

/// What:
///  The head destroy's inputs,
///  which are the plan it writes,
///  the pool it proves through and the one device it sends to.
/// Why:
///  The head's word travels in the plan's header and nowhere else,
///  so the plan and its file are the step's own inputs.
///  The slot travels with them because a plan write that refuses here stands after the clone left that slot,
///  and the sentence a person reads names it with the way back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HeadRequest = { plan; folder; slot; probe; device; wait; pause; sleep };
/// ```
pub struct HeadDestroyRequest<'a> {
    /// The plan,
    /// which this step rewrites three times.
    pub plan: &'a mut DestructionPlan,
    /// The folder each write publishes into.
    pub folder: &'a PlanFolder,
    /// The slot this removal is removing,
    /// which a refused write's sentence quotes.
    pub slot: &'a str,
    /// The pool reads the absence proof makes.
    pub probe: &'a dyn DatasetReader,
    /// The device the one destroy goes to.
    pub device: &'a dyn DatasetDestroyDevice,
    /// How long the destroy is asked again,
    /// which the removal's order takes from the forced act's own constants.
    pub wait: std::time::Duration,
    /// How long one pause between two asks is.
    pub pause: std::time::Duration,
    /// The pause itself,
    /// which a control answers without waiting.
    pub sleep: &'a dyn Fn(std::time::Duration),
}

/// What:
///  One plan write the head destroy could not make stand,
///  and the file it refused.
/// Why:
///  A head the pool left standing is a stop the removal's own caller takes,
///  and the failed write has to travel to that caller beside the word,
///  or the only trace of it would be a plan file that says less than the pool does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ThePlanWriteThatFailed = { path; said };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ThePlanWriteThatFailed {
    /// The plan's file the write refused.
    pub path: std::path::PathBuf,
    /// Why the plan could not take the line,
    /// in the record's own words.
    pub said: String,
}

/// What:
///  What the head destroy did,
///  with the snapshots its proof covered.
/// Why:
///  The outcome names whether the clone is gone,
///  refused or unknown,
///  and the names the head's proof settles,
///  so the report can print both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HeadDestroyed = { head; settled: string[]; errno?; asks; waited; said; theWriteThatFailed? };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HeadDestroyed {
    /// The word the plan's header ends on.
    pub head: HeadWord,
    /// The snapshots the absence proof settled.
    pub settled: Vec<String>,
    /// The errno of a refused request,
    /// when the kernel kept one.
    pub errno: Option<u32>,
    /// How many times the destroy was asked,
    /// which is one unless the pool answered a holder first.
    pub asks: u32,
    /// How long the asking took.
    pub waited: std::time::Duration,
    /// The pool's own words for its last refusal,
    /// empty when it took the destroy.
    pub said: String,
    /// What:
    ///  The plan write that refused after the proof,
    ///  when one did.
    /// Why:
    ///  A head the pool refused is the caller's stop,
    ///  so the failure of the line that records the word travels to that stop instead of replacing it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// theWriteThatFailed?: ThePlanWriteThatFailed;
    /// ```
    pub the_write_that_failed: Option<ThePlanWriteThatFailed>,
}

/// What:
///  One head destroy:
///  the `requested` write,
///  the one request,
///  and the proof that decides its word.
/// Why:
///  The head is the one request whose in-flight state is stored,
///  and it is stored before the request because a kill inside it leaves a clone that may be gone,
///  which the next run proves rather than guesses.
///  A refusal does not end the run's authority to read the pool:
///  an error may still have taken effect,
///  so the absence proof decides between `gone` and `refused`.
///
/// # Throws
/// A plan write that refused,
/// or a pool that cannot prove the absence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const head = destroyTheHead({ plan, folder, probe, device });
/// ```
pub fn destroy_the_head(
    request: &mut HeadDestroyRequest<'_>
) -> Result<HeadDestroyed, RemovalStop> {
    let clone: String = request.plan.facts.clone_dataset.clone();
    let clone_guid: DatasetGuid = request.plan.facts.clone_guid;
    request.plan.head = HeadWord::Requested;
    publish(request, WhatBecameOfTheClone::Standing)?;
    // What: the destroy is asked at the instant this step reaches it, and again after every refusal that still
    //  answers a holder, until the pool takes it or the act's own bound passes.
    // Why:  a mount's last reference can be released after the task that held it has gone, so one ask can be refused
    //  with nothing holding the clone any more.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const asked = askTheDestroyAgain({ device: request.device, clone, wait: request.wait, pause: request.pause, sleep: request.sleep });
    // ```
    let asked: TheDestroyAwaited = ask_the_destroy_again(&TheDestroyReAsk {
        device: request.device,
        probe: request.probe,
        clone: clone.as_str(),
        clone_guid,
        wait: request.wait,
        pause: request.pause,
        sleep: request.sleep,
    });
    // What: a name that answered another GUID stops the removal before its absence is proved.
    // Why:  nothing was destroyed by this act,
    //  and the sentence that names the reused name is the one a person acts on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (asked.theNameNowHolds !== undefined) return refuseTheReusedName(clone, cloneGuid, asked.theNameNowHolds);
    // ```
    if let Some(held) = asked.the_name_now_holds {
        request.plan.head = HeadWord::Unknown;
        return Err(the_stop_and_the_write(
            request,
            RemovalStop::TheCloneNameWasReused {
                name: clone,
                recorded_guid: clone_guid.file_name(),
                live_guid: held.file_name(),
            },
            WhatBecameOfTheClone::Unproved,
        ));
    }
    let errno: Option<u32> = asked.errno_word();
    return match the_clone_absence(request.probe, clone.as_str(), clone_guid) {
        // What: a clone the pool still answers is the word `refused`, and how many asks it took travels with it.
        // Why:  the caller decides whether a refusal is a holder outlasting the act's own bound, because the stop it
        //  then takes is the removal's own and one of them asks the answer that puts the clone back.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return settleTheHead(request, 'refused', errno, asked);
        // ```
        Ok(CloneAbsence::Gone) => settle_the_head(request, HeadWord::Gone, None, &asked),
        Ok(CloneAbsence::There {
            ..
        }) => settle_the_head(request, HeadWord::Refused, errno, &asked),
        Ok(CloneAbsence::Reused {
            guid,
        }) => {
            request.plan.head = HeadWord::Unknown;
            Err(the_stop_and_the_write(
                request,
                RemovalStop::TheCloneNameWasReused {
                    name: clone,
                    recorded_guid: clone_guid.file_name(),
                    live_guid: guid.file_name(),
                },
                WhatBecameOfTheClone::Unproved,
            ))
        }
        Err(stop) => {
            request.plan.head = HeadWord::Unknown;
            Err(the_stop_and_the_write(
                request,
                stop,
                WhatBecameOfTheClone::Unproved,
            ))
        }
    };
}

/// The head's word written after its proof,
/// with every remaining name settled by that proof when the head is gone.
fn settle_the_head(
    request: &mut HeadDestroyRequest<'_>,
    head: HeadWord,
    errno: Option<u32>,
    asked: &TheDestroyAwaited,
) -> Result<HeadDestroyed, RemovalStop> {
    request.plan.head = head;
    let mut settled: Vec<String> = Vec::new();
    if head == HeadWord::Gone {
        for snapshot in request.plan.named_snapshots() {
            if request
                .plan
                .current_state(snapshot.name.as_str())
                .map(|held| return held.outcome == SnapshotOutcome::Destroyed)
                .unwrap_or(false)
            {
                continue;
            }
            push_a_line(
                request.plan,
                &snapshot,
                SnapshotOutcome::Destroyed,
                None,
                WhatBecameOfTheClone::Destroyed,
            )?;
            settled.push(snapshot.name);
        }
    }
    // What: the one write that ends the head's step, whose refusal means a different thing for each word.
    // Why:  a head the pool took leaves a destroy this run made and no other stop to return, so a plan that could
    //  not record it is the removal's own stop; a head the pool refused leaves the caller a stop of its own, and
    //  the failed write travels to that stop rather than taking its place
    //  (finding L1 of the second-pass read of 0.6.1-alpha.67, of 2026-12-07).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const failed = thePlanWrite(request);
    // if (head === 'gone' && failed.error) return thePlanWriteStop(request.slot, failed.error, 'destroyed');
    // return { head, settled, errno, asks, waited, said, theWriteThatFailed: failed.error };
    // ```
    let the_write: Option<ThePlanWriteThatFailed> = the_plan_write(request).err();
    if head == HeadWord::Gone {
        let Some(refused) = the_write.as_ref() else {
            return Ok(HeadDestroyed {
                head,
                settled,
                errno,
                asks: asked.asks,
                waited: asked.waited,
                said: asked.said.clone(),
                the_write_that_failed: None,
            });
        };
        return Err(the_plan_write_stop(
            request.slot,
            refused,
            WhatBecameOfTheClone::Destroyed,
        ));
    }
    return Ok(HeadDestroyed {
        head,
        settled,
        errno,
        asks: asked.asks,
        waited: asked.waited,
        said: asked.said.clone(),
        the_write_that_failed: the_write,
    });
}

/// What:
///  One plan write into the folder that publishes it whole,
///  and the file and reason when it refused.
/// Why:
///  Three arms of this step publish a line and then take a stop of their own,
///  and each needs the refused write as a value rather than as a stop,
///  so the file's name and the refusal's words travel together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const failed: { path; said } | undefined = request.folder.publish(request.plan) && refusalOf();
/// ```
fn the_plan_write(request: &HeadDestroyRequest<'_>) -> Result<(), ThePlanWriteThatFailed> {
    return match request.folder.publish(request.plan) {
        Ok(_written) => Ok(()),
        Err(refusal) => Err(ThePlanWriteThatFailed {
            path: request
                .folder
                .path()
                .join(request.plan.facts.clone_guid.file_name()),
            said: refusal.message(request.folder.path()),
        }),
    };
}

/// What:
///  The stop a refused plan write makes,
///  in the state this step has reached.
/// Why:
///  Every producer of the stop names the same file and the same words,
///  and only the state of the clone differs,
///  so one constructor keeps the states from drifting apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stop = { kind: 'the-plan-could-not-hold-the-answer', slot, path: failed.path, said: failed.said, whatBecameOfTheClone };
/// ```
fn the_plan_write_stop(
    slot: &str,
    failed: &ThePlanWriteThatFailed,
    what_became_of_the_clone: WhatBecameOfTheClone,
) -> RemovalStop {
    return RemovalStop::ThePlanCouldNotHoldTheAnswer {
        slot: Some(String::from(slot)),
        path: failed.path.clone(),
        said: failed.said.clone(),
        what_became_of_the_clone,
    };
}

/// What:
///  The plan write the head could not record,
///  as the stop the caller adds to the one its own word took.
/// Why:
///  A word the pool refused means the destroy was asked and the pool proved neither answer,
///  and the caller's sentence is the fault a person acts on first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stop = thePlanWriteStop(slot, failed, 'unproved');
/// ```
pub(super) fn the_plan_write_the_head_could_not_record(
    slot: &str,
    failed: &ThePlanWriteThatFailed,
) -> RemovalStop {
    return the_plan_write_stop(slot, failed, WhatBecameOfTheClone::Unproved);
}

/// What:
///  The stop one arm of this step takes,
///  with the plan write that failed beside it.
/// Why:
///  A write that refuses at the `unknown` word stands after a destroy the pool may have taken,
///  so losing the arm's own stop would hide the reused name or the unproved absence,
///  and dropping the refused write would leave a plan that says less than the pool does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stop = failed ? { kind: 'the-stop-and-the-plan-write-that-failed', stop, planWrite } : stop;
/// ```
fn the_stop_and_the_write(
    request: &HeadDestroyRequest<'_>,
    stop: RemovalStop,
    what_became_of_the_clone: WhatBecameOfTheClone,
) -> RemovalStop {
    return match the_plan_write(request).err() {
        Some(failed) => RemovalStop::TheStopAndThePlanWriteThatFailed {
            stop: Box::new(stop),
            plan_write: Box::new(the_plan_write_stop(
                request.slot,
                &failed,
                what_became_of_the_clone,
            )),
        },
        None => stop,
    };
}

/// One plan write whose refusal is the removal's stop,
///  in the state this step has reached.
fn publish(
    request: &HeadDestroyRequest<'_>,
    what_became_of_the_clone: WhatBecameOfTheClone,
) -> Result<(), RemovalStop> {
    return the_plan_write(request).map_err(|failed| {
        return the_plan_write_stop(request.slot, &failed, what_became_of_the_clone);
    });
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "removal_head_destroy_tests.rs"]
mod tests;
