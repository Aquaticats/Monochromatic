//! What:
//!  The one clone whose unanswered request can override the idle sweep budget.
//! Why:
//!  A snapshot history name can name that clone,
//!  a parent event cannot,
//!  and a child of a clone is outside the sweep.
//!  Use the dataset's own local intent and the same receipt comparison as the wait.
//!  This read can only admit a full pass.
//!  The pass still proves each clone before acting on it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const pending = eventNamesUnansweredRequest(event, parent, reader, receipts, boot);
//! ```

use super::event_filter_scope::before_its_snapshot;
use super::event_identity::EventIdentity;
use super::origin_snapshot_mount_request::{
    RequestReading,
    read_request,
};
use super::sweep_dataset_reader::DatasetReader;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::{
    DatasetGuid,
    IntentReading,
    MountRequest,
    ReceiptStanding,
    ReceiptsFolder,
    read_intent,
    standing_of,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipts_folder_refusals::ReceiptsRefusal;

/// Look up a single immediate child of the configured dataset.
/// Only a GUID returned by OpenZFS is ever used as a file name.
fn named_clone<'a>(
    event: &'a EventIdentity,
    parent: &str,
) -> Option<&'a str> {
    let dataset: &str = before_its_snapshot(event.dataset()?);
    let (ancestor, child) = dataset.rsplit_once('/')?;
    if ancestor != parent || child.is_empty() {
        return None;
    }
    return Some(dataset);
}

/// What:
///  Decide whether the named clone has work without a current answer.
/// Why:
///  A refusal answers its request.
///  A missing receipt,
///  a stale one or an unreadable answer must never strand a waiting command.
///  A clone destroyed before its event arrived has no request left.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return request !== undefined && !receiptAnswers(request, receipt, boot);
/// ```
pub(crate) fn event_names_unanswered_request(
    event: &EventIdentity,
    parent: &str,
    reader: &dyn DatasetReader,
    receipts: &ReceiptsFolder,
    origin_snapshot_receipts: &ReceiptsFolder,
    boot: &str,
) -> Result<bool, String> {
    let Some(name) = named_clone(event, parent) else {
        return Ok(false);
    };
    let identity = match reader.identity(name) {
        Ok(found) => found,
        Err(error) if error.errno == Some(libc::ENOENT) => return Ok(false),
        Err(error) => {
            return Err(format!(
                "the request on `{name}` could not be checked ({})",
                error.message()
            ));
        }
    };
    let guid = identity.stats.dds_guid;
    let dataset: DatasetGuid = match DatasetGuid::parse(&guid.to_string()) {
        Ok(dataset) => dataset,
        Err(_reason) => {
            return Err(format!(
                "the dataset identifier {guid} of `{name}` cannot name its receipt"
            ));
        }
    };
    // What: the origin snapshot request property is an unanswered request too, against the origin snapshot receipts folder.
    // Why:  an add writes that request before its clone mount intent, so without this read a clock window spent before the
    //  request holds the sweep for thirty seconds and sends the add to today's order.
    match read_request(Some(&identity.properties), name) {
        RequestReading::Absent
        | RequestReading::Inherited {
            ..
        } => {}
        RequestReading::Refused(refusal) => {
            return Err(format!(
                "the origin snapshot request on `{name}` could not be read ({})",
                refusal.message()
            ));
        }
        RequestReading::Request(snapshot) => {
            let snapshot_request = MountRequest {
                dataset,
                nonce: snapshot.nonce,
                operation: snapshot.operation,
                boot: String::from(boot),
            };
            let mut receipt = match origin_snapshot_receipts.read(dataset) {
                Ok(receipt) => receipt,
                Err(ReceiptsRefusal::DirectoryAbsent {
                    path,
                }) => {
                    return Err(format!(
                        "the origin snapshot receipt for `{name}` could not be read (the results directory {} does not exist yet)",
                        path.display()
                    ));
                }
                Err(reason) => {
                    return Err(format!(
                        "the origin snapshot receipt for `{name}` could not be read ({})",
                        reason.message()
                    ));
                }
            };
            if receipt.is_none() {
                receipt = match receipts.read_origin_snapshot_answer(dataset) {
                    Ok(found) => found,
                    Err(ReceiptsRefusal::DirectoryAbsent {
                        ..
                    }) => None,
                    Err(reason) => {
                        return Err(format!(
                            "the origin snapshot receipt for `{name}` could not be read ({})",
                            reason.message()
                        ));
                    }
                };
            }
            let mut standing: Option<ReceiptStanding> = None;
            if let Some(answer) = receipt.as_ref() {
                standing = Some(standing_of(&snapshot_request, answer));
            }
            if !matches!(standing, Some(ReceiptStanding::Answer(_))) {
                return Ok(true);
            }
        }
    }
    let intent = match read_intent(Some(&identity.properties), name) {
        IntentReading::Request(local) => local,
        IntentReading::Absent
        | IntentReading::Inherited {
            ..
        } => return Ok(false),
        IntentReading::Refused(refusal) => {
            return Err(format!(
                "the request on `{name}` could not be read ({})",
                refusal.message()
            ));
        }
    };
    let request = MountRequest {
        dataset,
        nonce: intent.nonce,
        operation: intent.operation,
        boot: String::from(boot),
    };
    let receipt = match receipts.read(dataset) {
        Ok(receipt) => receipt,
        // What: an absent results folder is no answer yet, not a reading error.
        // Why:  it is the ordinary state before the first answer and changes no pass.
        Err(ReceiptsRefusal::DirectoryAbsent {
            ..
        }) => None,
        Err(reason) => {
            return Err(format!(
                "the receipt for `{name}` could not be read ({})",
                reason.message()
            ));
        }
    };
    return Ok(match receipt.as_ref() {
        None => true,
        Some(answer) => !matches!(standing_of(&request, answer), ReceiptStanding::Answer(_)),
    });
}

#[cfg(test)]
#[path = "the_request_named_by_an_event_tests.rs"]
mod tests;
