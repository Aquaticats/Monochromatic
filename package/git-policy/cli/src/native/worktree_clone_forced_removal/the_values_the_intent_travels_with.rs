//! What:
//!  The two clone-local values one removal's `unmount` intent travels with,
//!  built from this process's own identity under the intent's nonce:
//!  the caller property,
//!  which says which process asked and what its recorded parent was,
//!  and the force property,
//!  which says the request was made with a force.
//! Why:
//!  The handler proves the named process is alive before every signal and every unmount,
//!  and it reads the force word off the clone,
//!  so both are written by the process that writes the intent,
//!  under the intent's own nonce,
//!  beside the intent itself
//!  (`doc/planning/cli-git-zfs-forced-removal-holders-ended-and-caller-spared-design.md`,
//!  A3, the design's own step list and V3).
//!  The process is this command,
//!  and not the child a two-force removal forks after its plan:
//!  the command writes the intent and waits for the receipt,
//!  so it is the one process that carries the request for the whole unmount turn,
//!  and a value naming a process that has gone is one the handler declines,
//!  filing `caller-gone`.
//!  Two answers rather than one,
//!  because the count a person spelled decides which of them a removal takes:
//!  a removal of one force writes the caller's value alone,
//!  since the force word starts the forced act and nothing else,
//!  and root's holder scan no longer depends on it
//!  (`doc/decision/cli-git-zfs-holder-scan-names-every-holder-it-can-read.md`,
//!  "The owner's answer of 2026-12-07: root scans at every removal").
//!  The removal composes the two into the one property list the single write carries,
//!  in the design's order,
//!  and each value is built by the function a reader parses it with,
//!  so a spelling written here twice cannot drift.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const properties = [...theCallersProperty(nonce), ...(twoForces ? theForceProperty(nonce) : [])];
//! ```

/// What:
///  The two builders of the values, and the read of this process's own identity.
/// Why:
///  A value a control reads back is built by the same function the release writes,
///  and the identity read is the one place a live process's number,
///  start time and recorded parent come from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CallerIdentity, caller_property_value, force_property_value, the_requester_of_this_process_reading } from './callerProperty.js';
/// ```
use crate::worktree_clone_forced_removal::caller_property::{
    CallerIdentity,
    caller_property_value,
    force_property_value,
    the_requester_of_this_process_reading,
};
/// What:
///  The two clone property names the values are written under.
/// Why:
///  A name is the whole of how a handler finds a value,
///  so it is spelled once, in the folder that writes every word of this arm.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CALLER_PROPERTY, FORCE_PROPERTY } from './forcedRemovalWords.js';
/// ```
use crate::worktree_clone_forced_removal::forced_removal_words::{
    CALLER_PROPERTY,
    FORCE_PROPERTY,
};
/// What:
///  The request nonce's own reading, which the values carry.
/// Why:
///  The nonce arrives as the digits the intent holds and is read back into the type the builders take,
///  so a text no intent could carry refuses here rather than becoming a value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RequestNonce } from '../worktreeCloneMountProtocol/requestNonce.js';
/// ```
use crate::worktree_clone_mount_protocol::request_nonce::RequestNonce;
/// What:
///  The borrowed paths the identity read is pointed at,
///  which are the kernel's own in a release and fixtures in a control.
/// Why:
///  A control never reads this machine's process table or its boot identifier,
///  so both places are named beside the release's own,
///  and the release's callers read the kernel's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { BOOT_ID_PATH } from '../worktreeCloneUnmount/stagingCalls.js';
/// import type { Path } from 'node:path';
/// ```
use crate::worktree_clone_unmount::staging_calls::BOOT_ID_PATH;
/// What:
///  The kernel's name-value list, which is the shape one request is written as.
/// Why:
///  A clone's local properties are set as one such list,
///  so each value answers the list the one write is made of,
///  and the removal joins them without ever naming a property.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { NvList } from 'monochromatic-zfs-request-to-openzfs-kernel-device';
/// ```
use monochromatic_zfs_request_to_openzfs_kernel_device::NvList;
use std::path::Path;

/// What:
///  The folder a release reads the kernel's process records under.
/// Why:
///  The identity read takes its root as a parameter so a control can state a fixture,
///  and a release names the kernel's own once, here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_RECORDS_ROOT = '/proc';
/// ```
pub(crate) const THE_RECORDS_ROOT: &str = "/proc";

/// What:
///  One caller property, built under the nonce the intent is written with.
/// Why:
///  The handler proves this process's number,
///  its start time and its recorded parent before it walks any chain,
///  so the value carries all three and the boot it was written in.
///
/// # Throws
/// This process's own record, its parent's, or the boot's own file could not be read,
/// in the sentence a person reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const properties: NvList = theCallersProperty(nonce);   // throws
/// ```
pub(crate) fn the_callers_property(nonce: &str) -> Result<NvList, String> {
    return the_callers_property_read_under(
        nonce,
        Path::new(THE_RECORDS_ROOT),
        Path::new(BOOT_ID_PATH),
    );
}

/// What:
///  The same caller property,
///  with the process table and the boot file a caller states.
/// Why:
///  A control points both at fixtures,
///  so no control reads this machine's own processes or its boot identifier,
///  and the release entry above names the kernel's own two places.
///
/// # Throws
/// The identity read's refusal,
/// in the removal's own sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const properties: NvList = theCallersPropertyReadUnder(nonce, table, bootFile);   // throws
/// ```
pub(crate) fn the_callers_property_read_under(
    nonce: &str,
    records_root: &Path,
    boot_path: &Path,
) -> Result<NvList, String> {
    // What: the intent's nonce read back into the type both builders take.
    // Why:  the value carries the nonce the intent is written under, and no fresh one, so a handler's comparison of the three holds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const requestNonce: RequestNonce = RequestNonce.parse(nonce);
    // ```
    let request_nonce: RequestNonce = a_nonce(nonce)?;
    // What: this process's own number, which is the process the handler proves is alive.
    // Why:  the command writes the intent and waits for its receipt, so its own number is the one a handler can check before every unmount.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const mine: number = process.pid;
    // ```
    //
    // SAFETY: `getpid` takes no argument, cannot fail, and reads one number.
    let mine: i32 = unsafe { libc::getpid() };
    // What: the identity the caller's value carries, read from the records under the places a caller states.
    // Why:  a value that names a process which has gone proves nothing, so a read that failed is taken as the refusal it is.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const requester: CallerIdentity = theRequesterOfThisProcessReading(requestNonce, recordsRoot, bootPath, mine);   // throws
    // ```
    let requester: CallerIdentity =
        the_requester_of_this_process_reading(request_nonce, records_root, boot_path, mine)
            .map_err(|refusal| {
                return format!(
                    "the caller property this removal's unmount intent travels with could not be written, because the identity of the process that asked could not be read: {refusal}"
                );
            })?;
    // What: the list holding the one value, under the name a handler reads it at.
    // Why:  a value under another name reaches no handler, and the name is written once in `forced_removal_words.rs`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [{ name: CALLER_PROPERTY, value: callerPropertyValue(requester) }];
    // ```
    let mut properties: NvList = NvList::new();
    properties.add_str(CALLER_PROPERTY, caller_property_value(&requester).as_str());
    return Ok(properties);
}

/// What:
///  The force property, built under the nonce the intent is written with.
/// Why:
///  The word says a force was given and carries the nonce and nothing else,
///  so a handler that finds the three values agreeing knows they are one request's.
///
/// # Throws
/// The nonce is not the grammar's,
/// in the sentence a person reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const properties: NvList = theForceProperty(nonce);   // throws
/// ```
pub(crate) fn the_force_property(nonce: &str) -> Result<NvList, String> {
    // What: the nonce read back into the type the force word's builder takes.
    // Why:  a text no intent could carry must refuse here rather than become a word no handler reads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const requestNonce: RequestNonce = RequestNonce.parse(nonce);
    // ```
    let request_nonce: RequestNonce = a_nonce(nonce)?;
    // What: the list holding the one word, under the name a handler reads it at.
    // Why:  the forced act finds the word by this name and nowhere else.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [{ name: FORCE_PROPERTY, value: forcePropertyValue(requestNonce) }];
    // ```
    let mut properties: NvList = NvList::new();
    properties.add_str(
        FORCE_PROPERTY,
        force_property_value(&request_nonce).as_str(),
    );
    return Ok(properties);
}

/// What:
///  The sentence one nonce a request must carry could not be read answers.
/// Why:
///  Both values carry the intent's nonce,
///  and the removal stops on this sentence rather than writing a value no handler would match.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const nonce: RequestNonce = aNonce(text);   // throws
/// ```
fn a_nonce(text: &str) -> Result<RequestNonce, String> {
    return RequestNonce::parse(text).map_err(|refusal| {
        return format!(
            "the request's own nonce could not be read back from the intent it belongs to, so no value was written: {}",
            refusal.message()
        );
    });
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "the_values_the_intent_travels_with_tests.rs"]
mod tests;
