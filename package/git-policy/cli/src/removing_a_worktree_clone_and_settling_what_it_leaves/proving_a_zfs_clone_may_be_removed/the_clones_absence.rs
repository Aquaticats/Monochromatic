//! What:
//!  The absence proof behind one head destroy's word:
//!  the clone's recorded name read back as the GUID it holds,
//!  the parent dataset that pins it,
//!  and every child of that parent that could carry the clone's GUID.
//! Why:
//!  Once the head is gone no live inventory exists,
//!  so its absence is proved by its name and by no child of the pinned parent carrying its GUID,
//!  and a renamed clone is the same clone while a reused name is another object.
//!  The destroy that asks this proof is in `removal_head_destroy.rs`,
//!  which re-exports these names where every caller already writes them
//!  (`doc/planning/cli-git-zfs-removal-destruction-plan-record-design.md`,
//!  "The absence rule,
//!  object by object").
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const absence = theCloneAbsence(probe, clone, guid); // 'there' | 'reused' | 'gone'
//! ```

use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_dataset_reader::{
    DatasetReader,
    ListedChild,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_stop::RemovalStop;
use monochromatic_zfs_request_to_openzfs_kernel_device::DatasetIdentity;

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
        let next: Option<ListedChild> = match probe.next_child(parent.as_str(), cursor) {
            Ok(next) => next,
            Err(said) => {
                return Err(RemovalStop::DoesNotAnswer {
                    object: parent.clone(),
                    reason: said,
                });
            }
        };
        let Some(child) = next else {
            return match reused {
                Some(guid) => Ok(CloneAbsence::Reused {
                    guid,
                }),
                None => Ok(CloneAbsence::Gone),
            };
        };
        cursor = child.cursor;
        // What: the identity the listing step already carried for this child,
        // when it carried one.
        // Why: the kernel answered this child's statistics with its name,
        // so a second read of the same child can only add a refusal the
        // proof does not need, and one sibling that answers a fresh read
        // badly would leave every absence proof over this parent unproved.
        // A reader that supplies names alone still has its read taken below.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const carried = child.identity; // the listing's own stats, when present
        // ```
        let carried: Option<DatasetIdentity> = child.identity;
        match carried {
            Some(identity) => {
                // What: the GUID this child's carried identity holds, refused when the reply carries none.
                // Why: a child the pool cannot name a GUID for proves nothing either way.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const guid = guidOfReply(identity, child.name); // throws RemovedStop when absent
                // ```
                if guid_of_reply(&identity, child.name.as_str())? == clone_guid {
                    return Ok(CloneAbsence::There {
                        name: child.name,
                        guid: clone_guid,
                    });
                }
            }
            None => match probe.identity(child.name.as_str()) {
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
            },
        }
    }
}

/// The GUID one reply carries,
/// refused when the pool reports none.
fn guid_of_reply(
    identity: &DatasetIdentity,
    name: &str,
) -> Result<DatasetGuid, RemovalStop> {
    return match DatasetGuid::parse(identity.stats.dds_guid.to_string().as_str()) {
        Ok(guid) => Ok(guid),
        Err(_) => Err(RemovalStop::DoesNotAnswer {
            object: String::from(name),
            reason: String::from("the reply carries no GUID"),
        }),
    };
}
