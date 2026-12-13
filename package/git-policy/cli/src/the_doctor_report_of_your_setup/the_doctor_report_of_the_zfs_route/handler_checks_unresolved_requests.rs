//! What:
//!  Every clone whose request no receipt of this boot answers.
//! Why:
//!  A late receipt can be genuine and still describe a different request.
//!  Use the waiting command's test of dataset,
//!  nonce,
//!  operation and boot.
//!  A matching refusal is also an answer.
//!  The caller still has to check what happened.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const outcome = checkUnresolvedRequests(requests, liveBoot); // pass | finding('request')
//! ```

/// One check's answer,
/// and the two constructors this check builds it from.
use super::check_outcome::{
    CheckOutcome,
    finding,
    pass,
};
/// Types and comparison used by the waiting command.
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::{
    CloneMountReceipt,
    DatasetGuid,
    MountIntent,
    MountRequest,
    ReceiptStanding,
    standing_of,
};

//region The unresolved requests

/// What:
///  The work a clone's property asks for and its latest receipt.
/// Why:
///  The operation belongs to the request even when two requests share a nonce.
///  Keep the receipt intact so the report and the waiting caller use the same comparison.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RequestFacts = { clone: string; dataset: DatasetGuid; intent?: MountIntent; receipt?: CloneMountReceipt };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RequestFacts {
    /// The clone's dataset name.
    pub clone: String,
    /// The dataset identity read from the clone itself.
    pub(crate) dataset: DatasetGuid,
    /// The local intent when the clone asks for work.
    pub(crate) intent: Option<MountIntent>,
    /// The latest receipt read under that identity.
    pub(crate) receipt: Option<CloneMountReceipt>,
}

/// What:
///  Every clone whose request no receipt of this boot answers.
/// Why:
///  A clone that asked to be mounted or unmounted and got no answer is the one
///  state a person can act on,
///  while a request answered in another boot is not answered here,
///  and the report names each clone rather than a count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const outcome = check_unresolved_requests(requests, liveBoot); // pass | finding('request')
/// ```
pub fn check_unresolved_requests(
    requests: &[RequestFacts],
    live_boot: &str,
) -> CheckOutcome {
    let mut unresolved: Vec<String> = Vec::new();
    let mut asked: usize = 0;
    for request in requests {
        let Some(intent) = &request.intent else {
            continue;
        };
        asked += 1;
        let expected: MountRequest = MountRequest {
            dataset: request.dataset,
            operation: intent.operation,
            nonce: intent.nonce.clone(),
            boot: String::from(live_boot),
        };
        let why: String = match &request.receipt {
            Some(receipt) => match standing_of(&expected, receipt) {
                ReceiptStanding::Answer(_) => continue,
                ReceiptStanding::Stale(reason) => reason.word(),
            },
            None => String::from("no receipt was found"),
        };
        unresolved.push(format!(
            "`{}` asks for `{}` under nonce {} ({why})",
            request.clone,
            intent.operation.word(),
            intent.nonce.as_str()
        ));
    }
    if !unresolved.is_empty() {
        return finding(
            "request",
            format!(
                "{} clone request(s) lack a matching receipt from this boot: {}",
                unresolved.len(),
                unresolved.join(", ")
            ),
        );
    }
    return pass(format!(
        "{asked} clone request(s) are each answered by a receipt of this boot"
    ));
}

//endregion
