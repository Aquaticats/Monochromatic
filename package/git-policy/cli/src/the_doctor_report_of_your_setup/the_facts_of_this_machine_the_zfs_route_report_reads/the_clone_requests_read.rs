//! What:
//!  Every managed clone's durable mount request and the receipt that answers
//!  it.
//! Why:
//!  A clone asks the handler to mount or unmount it through one local property,
//!  and the handler answers in a receipt filed under the clone's own GUID,
//!  so a request with no matching receipt of this boot is the one work item a
//!  person can act on
//!  (`doc/planning/cli-git-zfs-worktree-design-proposal.md`,
//!  "Requests,
//!  results and ordering";
//!  plan step 18,
//!  "the latest readiness and unresolved requests").
//!  The request's own reading keeps three answers apart:
//!  a clone that asks for nothing,
//!  one whose property an ancestor set,
//!  and one whose property is words the grammar refuses.
//!  The last proves nothing about the clone's request,
//!  so it answers unknown rather than "no request",
//!  and the receipt's own refusal is the same.
//!  Nothing here writes a receipt or a property.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const requests = theRequestFacts({ datasets, receipts, unread }); // [{ clone, dataset, intent, receipt }]
//! ```

/// The unknown a read that failed answers.
use super::the_unknown_a_failed_read_answers::the_unknown_of;
/// One check's stable name,
/// and the report line a failed read answers.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::check_outcome::{
    Check,
    CheckReport,
};
/// One clone's request and the receipt that answers it.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::handler_checks_unresolved_requests::RequestFacts;
/// One dataset's role and what its read answered.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::zfs_checks_dataset_roles::{
    DatasetFacts,
    DatasetRole,
};
/// What a read of one dataset answered.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::zfs_checks_reading::Reading;
/// The folder the handler files its receipts in,
/// and the GUID a receipt is filed under.
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::{
    CloneMountReceipt,
    DatasetGuid,
    IntentReading,
    MountIntent,
    ReceiptsFolder,
    read_intent,
};

/// What:
///  The one check the requests feed.
/// Why:
///  A clone's request is judged only by the unresolved-requests check,
///  so a request that could not be read answers that check's unknown and no
///  other.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_CHECK_OF_THE_REQUESTS = 'unresolved-requests';
/// ```
const THE_CHECK_OF_THE_REQUESTS: Check = Check::UnresolvedRequests;

/// What:
///  Every clone's request and the receipt that answers it,
///  where either is there.
/// Why:
///  Keep the intent's operation with its nonce and the complete receipt.
///  A property or a receipt this run could not read leaves the check unable to
///  say whether the clone was answered,
///  so it answers unknown naming the clone rather than reporting the clone as
///  unresolved.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const requests = theRequestFacts({ datasets, receipts, unread });
/// ```
pub(crate) fn the_request_facts(
    datasets: &[DatasetFacts],
    receipts: &ReceiptsFolder,
    unread: &mut Vec<CheckReport>,
) -> Vec<RequestFacts> {
    let mut requests: Vec<RequestFacts> = Vec::new();
    for dataset in datasets {
        if !matches!(dataset.role, DatasetRole::Clone) {
            continue;
        }
        let Reading::Read(facts) = &dataset.reading else {
            continue;
        };
        let intent: Option<MountIntent> = match read_intent(
            Some(&facts.properties),
            facts.name.as_str(),
        ) {
            IntentReading::Request(intent) => Some(intent),
            IntentReading::Absent
            | IntentReading::Inherited {
                ..
            } => None,
            IntentReading::Refused(refusal) => {
                unread.push(the_unknown_of(
                        THE_CHECK_OF_THE_REQUESTS,
                        format!(
                            "`{}` asks for work through a property this route refuses ({}), so whether a receipt answers it is unproved",
                            facts.name,
                            refusal.message()
                        )
                        .as_str(),
                    ));
                None
            }
        };
        let Some(guid) = receipt_name(facts.guid, unread, facts.name.as_str()) else {
            continue;
        };
        requests.push(RequestFacts {
            clone: String::from(facts.name.as_str()),
            dataset: guid,
            intent,
            receipt: receipt_of(receipts, guid, unread, facts.name.as_str()),
        });
    }
    return requests;
}

/// What:
///  The receipt name for the GUID read from the kernel.
/// Why:
///  The reader and writer have to agree on one canonical file name for each clone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const guid = receiptName(numberFromKernel, unread, name);
/// ```
fn receipt_name(
    the_guid: u64,
    unread: &mut Vec<CheckReport>,
    clone: &str,
) -> Option<DatasetGuid> {
    return match DatasetGuid::parse(the_guid.to_string().as_str()) {
        Ok(named) => Some(named),
        Err(refusal) => {
            unread.push(the_unknown_of(
                THE_CHECK_OF_THE_REQUESTS,
                format!(
                    "`{clone}` reports a GUID this route cannot name ({refusal:?}), so its receipt cannot be found"
                )
                .as_str(),
            ));
            None
        }
    };
}

/// What:
///  The latest receipt in the handler's results folder for this clone.
/// Why:
///  A failed read leaves the request unproved,
///  so name the clone in the check's unknown result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const receipt = receiptOf(receipts, guid, unread, name);
/// ```
fn receipt_of(
    receipts: &ReceiptsFolder,
    held: DatasetGuid,
    unread: &mut Vec<CheckReport>,
    clone: &str,
) -> Option<CloneMountReceipt> {
    return match receipts.read(held) {
        Ok(answer) => answer,
        Err(refusal) => {
            unread.push(the_unknown_of(
                THE_CHECK_OF_THE_REQUESTS,
                format!(
                    "`{clone}`'s receipt could not be read ({}), so whether it was answered is unproved",
                    refusal.message()
                )
                .as_str(),
            ));
            None
        }
    };
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "the_clone_requests_read_tests.rs"]
mod tests;
