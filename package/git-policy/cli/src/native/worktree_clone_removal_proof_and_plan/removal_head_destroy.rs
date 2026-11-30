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
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const head = destroyTheHead({ plan, probe, device, ... });
//! ```

use crate::worktree_clone_mount_handler::sweep_dataset_reader::{
    DatasetReader,
    ListedChild,
};
use crate::worktree_clone_mount_protocol::dataset_guid::DatasetGuid;
use crate::worktree_clone_removal_proof_and_plan::plan_publication::PlanFolder;
use crate::worktree_clone_removal_proof_and_plan::plan_record::DestructionPlan;
use crate::worktree_clone_removal_proof_and_plan::plan_words::{
    HeadWord,
    SnapshotOutcome,
};
use crate::worktree_clone_removal_proof_and_plan::removal_snapshot_settlement::push_a_line;
use crate::worktree_clone_removal_proof_and_plan::removal_stop::RemovalStop;
use monochromatic_zfs_request_to_openzfs_kernel_device::{
    DatasetIdentity,
    DeviceError,
    NvList,
    ZfsDevice,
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

/// The parent dataset a clone hangs under:
/// its recorded name without the last `/`-separated component.
///
/// # Throws
/// A name with no parent,
/// which the add's layout never makes.
pub fn the_pinned_parent(clone_dataset: &str) -> Result<String, RemovalStop> {
    let Some((parent, _)) = clone_dataset.rsplit_once('/') else {
        return Err(RemovalStop::DoesNotAnswer {
            object: String::from(clone_dataset),
            reason: String::from("the clone's name has no parent dataset, so nothing pins it"),
        });
    };
    return Ok(String::from(parent));
}

/// What:
///  What the pool answers about one clone's own existence.
/// Why:
///  The four answers lead four ways:
///  the clone stands,
///  its name holds another object,
///  it is proved gone,
///  or the pool could not prove either.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CloneAbsence = { kind: 'there'; name; guid } | { kind: 'reused'; guid } | { kind: 'gone' } | { kind: 'unprovable'; said };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CloneAbsence {
    /// The clone answers under its recorded name with its recorded GUID.
    There {
        /// The name that answered.
        name: String,
        /// The GUID it answered.
        guid: DatasetGuid,
    },
    /// The recorded name holds another object.
    Reused {
        /// The GUID the name answered.
        guid: DatasetGuid,
    },
    /// The name is absent and no child of the pinned parent carries the GUID.
    Gone,
}

/// What:
///  Whether one clone is gone,
///  proved by its name and by no child of the pinned parent carrying its GUID.
/// Why:
///  The design's rule is both facts,
///  because a renamed clone is the same clone and a reused name is another object.
///
/// # Throws
/// A read the pool refused,
/// which proves nothing either way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const absence = theCloneAbsence(probe, clone, guid);
/// ```
pub fn the_clone_absence(
    probe: &dyn DatasetReader,
    clone_dataset: &str,
    clone_guid: DatasetGuid,
) -> Result<CloneAbsence, RemovalStop> {
    let mut reused: Option<DatasetGuid> = None;
    match probe.identity(clone_dataset) {
        Ok(identity) => {
            let live: DatasetGuid = guid_of_reply(&identity, clone_dataset)?;
            if live == clone_guid {
                return Ok(CloneAbsence::There {
                    name: String::from(clone_dataset),
                    guid: live,
                });
            }
            reused = Some(live);
        }
        Err(failure) if failure.errno == Some(libc::ENOENT) => {}
        Err(failure) => {
            return Err(RemovalStop::DoesNotAnswer {
                object: String::from(clone_dataset),
                reason: failure.message(),
            });
        }
    }
    let parent: String = the_pinned_parent(clone_dataset)?;
    let mut cursor: u64 = 0;
    loop {
        let next: Option<ListedChild> =
            probe.next_child(parent.as_str(), cursor).map_err(|said| {
                return RemovalStop::DoesNotAnswer {
                    object: parent.clone(),
                    reason: said,
                };
            })?;
        let Some(child) = next else {
            return match reused {
                Some(guid) => Ok(CloneAbsence::Reused {
                    guid,
                }),
                None => Ok(CloneAbsence::Gone),
            };
        };
        cursor = child.cursor;
        match probe.identity(child.name.as_str()) {
            Ok(identity) => {
                if guid_of_reply(&identity, child.name.as_str())? == clone_guid {
                    return Ok(CloneAbsence::There {
                        name: child.name,
                        guid: clone_guid,
                    });
                }
            }
            Err(failure) if failure.errno == Some(libc::ENOENT) => {}
            Err(failure) => {
                return Err(RemovalStop::DoesNotAnswer {
                    object: child.name,
                    reason: failure.message(),
                });
            }
        }
    }
}

/// The GUID one reply carries,
/// refused when the pool reports none.
fn guid_of_reply(
    identity: &DatasetIdentity,
    name: &str,
) -> Result<DatasetGuid, RemovalStop> {
    return DatasetGuid::parse(identity.stats.dds_guid.to_string().as_str()).map_err(|_| {
        return RemovalStop::DoesNotAnswer {
            object: String::from(name),
            reason: String::from("the reply carries no GUID"),
        };
    });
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
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HeadRequest = { plan; folder; probe; device; wait; pause; sleep };
/// ```
pub struct HeadDestroyRequest<'a> {
    /// The plan,
    /// which this step rewrites three times.
    pub plan: &'a mut DestructionPlan,
    /// The folder each write publishes into.
    pub folder: &'a PlanFolder,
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
/// type HeadDestroyed = { head; settled: string[]; errno?; asks; waited; said };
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
    publish(request)?;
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
        publish(request)?;
        return Err(RemovalStop::TheCloneNameWasReused {
            name: clone,
            recorded_guid: clone_guid.file_name(),
            live_guid: held.file_name(),
        });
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
            publish(request)?;
            Err(RemovalStop::TheCloneNameWasReused {
                name: clone,
                recorded_guid: clone_guid.file_name(),
                live_guid: guid.file_name(),
            })
        }
        Err(stop) => {
            request.plan.head = HeadWord::Unknown;
            publish(request)?;
            Err(stop)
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
            push_a_line(request.plan, &snapshot, SnapshotOutcome::Destroyed, None)?;
            settled.push(snapshot.name);
        }
    }
    publish(request)?;
    return Ok(HeadDestroyed {
        head,
        settled,
        errno,
        asks: asked.asks,
        waited: asked.waited,
        said: asked.said.clone(),
    });
}

/// One plan write through the folder that publishes it whole.
fn publish(request: &HeadDestroyRequest<'_>) -> Result<(), RemovalStop> {
    return match request.folder.publish(request.plan) {
        Ok(_path) => Ok(()),
        Err(refusal) => Err(RemovalStop::ThePlanCouldNotHoldTheAnswer {
            path: request
                .folder
                .path()
                .join(request.plan.facts.clone_guid.file_name()),
            said: refusal.message(request.folder.path()),
        }),
    };
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "removal_head_destroy_tests.rs"]
mod tests;
