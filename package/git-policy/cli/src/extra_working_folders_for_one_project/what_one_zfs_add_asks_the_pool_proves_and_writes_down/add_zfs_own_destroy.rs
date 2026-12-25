//! What:
//!  Destroying the clone and origin snapshot one add made,
//!  only after proving each is the object the record names.
//! Why:
//!  A proof refusal settles this attempt's clone and its origin snapshot
//!  (`doc/decision/cli-git-zfs-dirty-main-restore-fallback-proof-window-and-slot.md`),
//!  and a name alone never proves which object is destroyed:
//!  the record's GUID and `createtxg` must answer for the live object before any destroy is sent,
//!  and the absence of the name or GUID is done rather than a failure.
//!  The destroy requests carry no `defer` mark,
//!  so the pool never marks a snapshot this add did not leave for later reaping.
//!  The two `destroy` grants are the add's own because its failure path issues these requests.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await device.destroyTheAddedClone(clone, guid, txg, origin);
//! await device.destroyTheAddedSnapshot(snapshot, guid, txg, pool);
//! ```

use super::add_zfs::OpenedDevice;
/// What:
///  Bring in the removal's wait for a holder.
/// Why:
///  The add waits under the same limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TheWaitForAHolderToLeave } from './waitingForAHolderToLeave';
/// ```
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::waiting_for_a_holder_to_leave::TheWaitForAHolderToLeave;
use super::add_zfs_pool_answers::{
    ObjectIdentity,
    guid_of,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::DatasetGuid;

/// How often a destroy of the add's own clone is asked before its refusal is said:
/// once,
/// and once more for a snapshot a timer took in between.
const DESTROY_TRIES: u32 = 2;

/// What:
///  Why a clone was not destroyed:
///  whether the pool called it busy with every snapshot of it gone,
///  and the words saying so.
/// Why:
///  Only a busy clone is waited for,
///  and only a busy clone can still become the worktree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ACloneNotDestroyed = { busy: boolean; message: string };
/// ```
#[derive(Debug)]
pub(crate) struct ACloneNotDestroyed {
    /// Whether the pool answered `EBUSY` to the last destroy after every snapshot of the clone went.
    pub(crate) busy: bool,
    /// What the person reads.
    pub(crate) message: String,
}

impl From<String> for ACloneNotDestroyed {
    /// What:
    ///  Turn a refusal told in words into one that is not the pool's busy answer.
    ///  `From` is what lets `?` convert it on the way out.
    /// Why:
    ///  Every check before the destroy refuses in words.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const notBusy = (message: string) => ({ busy: false, message });
    /// ```
    fn from(message: String) -> ACloneNotDestroyed {
        return ACloneNotDestroyed {
            busy: false,
            message,
        };
    }
}

/// What:
///  The wait an add lends the unmount and the destroy of a copy it throws away,
///  and the slot it is for.
///  `'a` says both are borrowed.
/// Why:
///  An add waits for a holder that may be passing,
///  and the commit service,
///  whose queue holds other people's work,
///  does not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheWaitAnAddLends = { wait: TheWaitForAHolderToLeave; slot: string };
/// ```
#[derive(Clone, Copy)]
pub(crate) struct TheWaitAnAddLends<'a> {
    /// The add's one wait.
    pub(crate) wait: &'a TheWaitForAHolderToLeave,
    /// The slot the line names.
    pub(crate) slot: &'a str,
}

/// The GUID half of one recorded identity pair.
fn the_recorded_guid(recorded: (DatasetGuid, u64)) -> DatasetGuid {
    let (guid, _createtxg) = recorded;
    return guid;
}

/// What:
///  The live object at a name,
///  or nothing when the pool answers `ENOENT`.
/// Why:
///  Both destroy steps must tell a name that is already gone,
///  which is done,
///  from a pool that refused the read,
///  which proves nothing and stops the settle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const identity = liveIdentity(device, name); // null: ENOENT
/// ```
fn live_identity(
    device: &monochromatic_zfs_request_to_openzfs_kernel_device::ZfsDevice,
    name: &str,
) -> Result<Option<ObjectIdentity>, String> {
    return match device.objset_stats(name) {
        Ok(identity) => {
            let guid: DatasetGuid = guid_of(identity.stats.dds_guid, name)?;
            Ok(Some(ObjectIdentity {
                guid,
                createtxg: identity.stats.dds_creation_txg,
            }))
        }
        Err(error) if error.errno() == Some(libc::ENOENT) => Ok(None),
        Err(error) => Err(format!(
            "`{name}` cannot be read before its destroy ({error})"
        )),
    };
}

/// What:
///  Why a live object is not the one the record names.
/// Why:
///  A name reused by another object must stop the destroy rather than destroy what this add did not make.
fn refuse_another_object(
    name: &str,
    live: ObjectIdentity,
    recorded_guid: DatasetGuid,
    recorded_createtxg: u64,
) -> Result<(), String> {
    if live.guid == recorded_guid && live.createtxg == recorded_createtxg {
        return Ok(());
    }
    return Err(format!(
        "`{name}` answers GUID {} at transaction group {}, and the record names GUID {} at {}, so nothing destroys it",
        live.guid.file_name(),
        live.createtxg,
        recorded_guid.file_name(),
        recorded_createtxg
    ));
}

/// What:
///  Why a clone whose origin is not the recorded snapshot is not the clone this add made.
/// Why:
///  A clone of another snapshot at the same name is another object,
///  and destroying it would destroy what this add did not make.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// refuseAnotherOrigin(name, origin, recorded); // throws naming both origins
/// ```
fn refuse_another_origin(
    name: &str,
    origin: Option<&str>,
    recorded: &str,
) -> Result<(), String> {
    if origin == Some(recorded) {
        return Ok(());
    }
    return Err(format!(
        "the clone `{name}` is made from `{}` and the record names `{recorded}`, so nothing destroys it",
        origin.unwrap_or("nothing")
    ));
}

impl OpenedDevice {
    /// What:
    ///  Destroy the clone an unfinished add made,
    ///  whether or not the record already carries its identity,
    ///  and answer the GUID the destroy proved gone.
    /// Why:
    ///  An add killed after the clone was made and before the record recorded its identity
    ///  leaves a clone proven only by its name and its origin snapshot;
    ///  a later command that rolls the add back must still destroy only the clone this add made.
    ///
    /// # Errors
    /// The pool refused a read or the destroy,
    /// a name answers another object,
    /// the clone is made from another snapshot,
    /// or the clone still answers after its destroy.
    pub(crate) fn destroy_the_clone_with_or_without_recorded_identity(
        &self,
        name: &str,
        recorded: Option<(DatasetGuid, u64)>,
        origin_snapshot: &str,
    ) -> Result<Option<DatasetGuid>, String> {
        return match self.destroy_the_clone_trying_again(
            name,
            recorded,
            origin_snapshot,
            None,
            None,
        ) {
            Ok(guid) => Ok(guid),
            Err(refusal) => Err(refusal.message),
        };
    }

    /// What:
    ///  [`destroy_the_clone_with_or_without_recorded_identity`],
    ///  asking again while the pool calls the clone busy and the lent wait lasts.
    ///  Before each later ask the written space of the clone must still be `written_before_the_last_proof`,
    ///  the value the caller read before the last proof that let the clone go.
    ///  Without that value the clone is asked for no longer.
    /// Why:
    ///  A holder that leaves must cost the add its time and nothing else.
    ///  A holder may write between that proof and a later ask,
    ///  and a clone that then counts another value is not destroyed.
    ///  The value is read before the proof and not after it,
    ///  because the read begins with a sync that can take seconds,
    ///  and a write made in them would otherwise count as proven.
    ///
    /// # Errors
    /// The same refusals,
    /// with `busy` set where the pool's last answer was `EBUSY` and no snapshot of the clone stayed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function destroyTheCloneTryingAgain(name, recorded, origin, waiting?, writtenBefore?): DatasetGuid | null
    /// ```
    pub(crate) fn destroy_the_clone_trying_again(
        &self,
        name: &str,
        recorded: Option<(DatasetGuid, u64)>,
        origin_snapshot: &str,
        waiting: Option<TheWaitAnAddLends<'_>>,
        written_before_the_last_proof: Option<u64>,
    ) -> Result<Option<DatasetGuid>, ACloneNotDestroyed> {
        let Some(live): Option<ObjectIdentity> = live_identity(&self.device, name)? else {
            return Ok(recorded.map(the_recorded_guid));
        };
        let guid: DatasetGuid = match recorded {
            Some((recorded_guid, recorded_createtxg)) => {
                refuse_another_object(name, live, recorded_guid, recorded_createtxg)?;
                recorded_guid
            }
            None => live.guid,
        };
        let live_origin = match self.device.objset_stats(name) {
            Ok(live_origin) => live_origin,
            Err(error) => {
                return Err(ACloneNotDestroyed::from(format!(
                    "`{name}` cannot be read for its origin ({error})"
                )));
            }
        };
        let origin_text: String = live_origin.stats.origin().to_string();
        let origin: Option<&str> = match origin_text.is_empty() {
            true => None,
            false => Some(origin_text.as_str()),
        };
        refuse_another_origin(name, origin, origin_snapshot)?;
        // The dataset is now proven the add's own: it answers the recorded identity, where one is recorded, and it
        // is a clone of the snapshot only this add made. A timer snapshots every dataset, this one included, so
        // the clone's own snapshots go with it: the pool answers busy to the destroy of a clone that has one.
        // A timer may take the next one between the two requests, so a refused destroy is tried once more.
        let mut tries: u32 = 0;
        loop {
            tries += 1;
            // A snapshot that will not go is named beside the clone's own refusal.
            let snapshots: Result<(), String> =
                self.destroy_the_clones_own_snapshots(name, live.createtxg);
            match self.device.destroy(name, false) {
                Ok(_destroyed) => break,
                Err(error) if tries >= DESTROY_TRIES => {
                    // A snapshot that would not go keeps the clone, and no program's leaving ends that, as for a
                    // removal: only a destroy the pool calls busy with every snapshot gone is waited for.
                    let every_snapshot_went: bool = snapshots.is_ok();
                    let why: String = match snapshots {
                        Ok(()) => String::new(),
                        Err(reason) => format!("; {reason}"),
                    };
                    let refusal = ACloneNotDestroyed {
                        busy: every_snapshot_went && error.errno() == Some(libc::EBUSY),
                        message: format!("the clone `{name}` was not destroyed ({error}){why}"),
                    };
                    // What: `let ... && ...` runs the block only when every part holds, left to right.
                    // Why:  the pause comes first and the read of the written space after it, just before the next ask.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // if (refusal.busy && waiting && before !== undefined && wait.anotherTry() && written() === before) continue;
                    // ```
                    if refusal.busy
                        && let Some(lent) = waiting
                        && let Some(before) = written_before_the_last_proof
                        && lent.wait.another_try(lent.slot, refusal.message.as_str())
                        && self.written_of_the_clone(name, origin_snapshot) == Some(before)
                    {
                        continue;
                    }
                    return Err(refusal);
                }
                Err(_busy) => {}
            }
        }
        return match live_identity(&self.device, name)? {
            None => Ok(Some(guid)),
            Some(_still) => Err(ACloneNotDestroyed::from(format!(
                "the clone `{name}` still answers after its destroy; the settle stops with it standing"
            ))),
        };
    }

    /// The written space the clone counts since its origin snapshot,
    /// or nothing where the pool cannot say.
    pub(crate) fn written_of_the_clone(
        &self,
        name: &str,
        origin_snapshot: &str,
    ) -> Option<u64> {
        let (pool, _datasets) = name.split_once('/')?;
        // What: `ok()?` leaves with nothing when the pool's sync fails.
        // Why:  bytes still in memory are counted only after the sync.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await syncPool(pool); return writtenSince(name, origin);
        // ```
        self.sync_pool(pool).ok()?;
        return self.written_since(name, origin_snapshot).ok();
    }

    /// What:
    ///  Destroy every snapshot taken of the clone since it was made.
    /// Why:
    ///  A tool that takes snapshots on a timer reaches a clone that lives across one of its turns,
    ///  and the pool answers busy to the destroy of a clone with a snapshot,
    ///  which ended an add on 2026-12-23.
    ///  Only a caller that proved nobody ever wrote into the clone asks this:
    ///  such a snapshot holds what the origin snapshot holds.
    ///  A snapshot of any other clone may hold somebody's bytes and stops the destroy.
    ///  A snapshot at or before the clone's own transaction group is not one of those and stops the destroy,
    ///  as the settle of a clone whose worktree is gone does.
    ///
    /// # Errors
    /// The pool refused the listing or the destroy,
    /// or a snapshot is not newer than the clone.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function destroyTheClonesOwnSnapshots(clone, createtxg): void
    /// ```
    pub(crate) fn destroy_the_clones_own_snapshots(
        &self,
        clone: &str,
        clone_createtxg: u64,
    ) -> Result<(), String> {
        let mut names: Vec<String> = Vec::new();
        let mut cursor: u64 = 0;
        loop {
            let step = match self.device.snapshot_list_next(clone, cursor) {
                Ok(Some(step)) => step,
                Ok(None) => break,
                Err(error) => {
                    return Err(format!(
                        "the snapshots of `{clone}` cannot be listed ({error})"
                    ));
                }
            };
            cursor = step.cursor;
            if step.stats.dds_creation_txg <= clone_createtxg {
                return Err(format!(
                    "the clone `{clone}` holds the snapshot `{}`, which is not newer than the clone, so nothing destroys either",
                    step.name
                ));
            }
            names.push(step.name);
        }
        if names.is_empty() {
            return Ok(());
        }
        let Some((pool, _datasets)) = clone.split_once('/') else {
            return Err(format!("the clone `{clone}` names no pool"));
        };
        let listed: Vec<&str> = names.iter().map(String::as_str).collect();
        if let Err(error) = self.device.destroy_snaps(pool, listed.as_slice()) {
            return Err(format!(
                "the snapshots of `{clone}` were not destroyed ({error})"
            ));
        }
        return Ok(());
    }

    /// What:
    ///  Destroy the clone this add recorded,
    ///  after proving it is that clone and that it is made from the recorded snapshot,
    ///  and prove the clone is gone.
    /// Why:
    ///  Only the clone this add made may be destroyed,
    ///  so the identity and origin are read first;
    ///  a name already absent is done,
    ///  and a clone that still answers after the request is a failed settle.
    ///
    /// # Errors
    /// The pool refused a read,
    /// the name answers another object,
    /// the clone answers another origin,
    /// the destroy was refused,
    /// or the clone still answers after it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// if (live && !matches) throw ...; await device.destroy(name, false); if (stillLive) throw ...;
    /// ```
    pub(crate) fn destroy_the_added_clone(
        &self,
        name: &str,
        recorded_guid: DatasetGuid,
        recorded_createtxg: u64,
        origin_snapshot: &str,
    ) -> Result<(), String> {
        let _guid: Option<DatasetGuid> = self.destroy_the_clone_with_or_without_recorded_identity(
            name,
            Some((recorded_guid, recorded_createtxg)),
            origin_snapshot,
        )?;
        return Ok(());
    }

    /// What:
    ///  Destroy the origin snapshot this add recorded,
    ///  after proving it is that snapshot,
    ///  and prove the snapshot is gone.
    /// Why:
    ///  A snapshot destroy names the pool and one snapshot and never carries a defer mark;
    ///  the identity read refuses a name another snapshot took,
    ///  and an absent snapshot is done.
    ///
    /// # Errors
    /// The pool refused a read,
    /// the name answers another object,
    /// the destroy was refused,
    /// or the snapshot still answers after it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// if (live && !matches) throw ...; await device.destroySnaps(pool, [name]); if (stillLive) throw ...;
    /// ```
    pub(crate) fn destroy_the_added_snapshot(
        &self,
        pool: &str,
        snapshot: &str,
        recorded_guid: DatasetGuid,
        recorded_createtxg: u64,
    ) -> Result<(), String> {
        let Some(live): Option<ObjectIdentity> = live_identity(&self.device, snapshot)? else {
            return Ok(());
        };
        refuse_another_object(snapshot, live, recorded_guid, recorded_createtxg)?;
        if let Err(error) = self.device.destroy_snaps(pool, &[snapshot]) {
            return Err(format!(
                "the origin snapshot `{snapshot}` was not destroyed ({error})"
            ));
        }
        return match live_identity(&self.device, snapshot)? {
            None => Ok(()),
            Some(_still) => Err(format!(
                "the origin snapshot `{snapshot}` still answers after its destroy; the settle stops with it standing"
            )),
        };
    }
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "add_zfs_own_destroy_tests.rs"]
mod tests;
