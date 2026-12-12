//! What:
//! Compare the dataset,
//! nonce,
//! operation and boot of a receipt with the request a command is waiting for.
//! Why:
//! An older result can describe a real mount and still belong to another request.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const standing = standingOf(request, receipt);
//! ```

use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_intent::MountOperation;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipt::CloneMountReceipt;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;

/// What:
///  One request a caller is waiting for:
///  the dataset's GUID,
///  the operation,
///  the nonce and this boot.
/// Why:
///   A receipt answers only when all four agree,
///  so the request is one value the comparison and the timeout report share.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type MountRequest = { dataset; operation; nonce; boot };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MountRequest {
    /// The clone's dataset GUID.
    pub dataset: DatasetGuid,
    /// What the caller asked for.
    pub operation: MountOperation,
    /// The nonce the request was filed under.
    pub nonce: RequestNonce,
    /// This boot's kernel identifier.
    pub boot: String,
}

/// What:
///  Why a receipt on the file is not this request's answer.
/// Why:
///   A stale result is another request's answer,
///  and the caller must know which field differed rather than wait on a file
///  it believes is its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StaleReason = { kind: 'nonce' | 'operation' | 'boot'; found; expected };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum StaleReason {
    /// The receipt was filed for another dataset.
    Dataset {
        /// The GUID the receipt carries.
        found: String,
        /// The GUID the request names.
        expected: String,
    },
    /// The receipt carries another nonce.
    Nonce {
        /// The nonce the receipt carries.
        found: String,
        /// The request's nonce.
        expected: String,
    },
    /// The receipt names another operation.
    Operation {
        /// The operation the receipt names.
        found: String,
        /// What the request asked for.
        expected: String,
    },
    /// The receipt belongs to another boot.
    Boot {
        /// The boot the receipt names.
        found: String,
        /// This boot.
        expected: String,
    },
}

impl StaleReason {
    /// The reason in words.
    pub fn word(&self) -> String {
        return match self {
            StaleReason::Dataset {
                found,
                expected,
            } => {
                format!("the receipt names dataset GUID {found}, and the request names {expected}")
            }
            StaleReason::Nonce {
                found,
                expected,
            } => format!("the receipt's nonce is {found}, and the request's is {expected}"),
            StaleReason::Operation {
                found,
                expected,
            } => format!("the receipt names `{found}`, and the request asked for `{expected}`"),
            StaleReason::Boot {
                found,
                expected,
            } => format!("the receipt belongs to boot {found}, and this is boot {expected}"),
        };
    }
}

/// What:
///  What one receipt on the file is for this request.
/// Why:
///   The two answers this decides are separate:
///  an answer ends the wait,
///  and a stale receipt is recorded as the last observation.
///  A file that is not there at all is the read's own `None`,
///  which means the handler has not filed yet and is not a standing here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ReceiptStanding = { kind: 'answer' } | { kind: 'stale' };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ReceiptStanding {
    /// The receipt answers this request.
    Answer(CloneMountReceipt),
    /// The receipt is another request's answer.
    Stale(StaleReason),
}

/// What:
///  The standing of one receipt against one request.
/// Why:
///   The comparison is one place,
///  so the live wait and every control decide the same way,
///  and the dataset GUID is checked first because the file name already
///  names it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const standing = standingOf(request, receipt);
/// ```
pub fn standing_of(
    request: &MountRequest,
    receipt: &CloneMountReceipt,
) -> ReceiptStanding {
    if receipt.dataset != request.dataset {
        return ReceiptStanding::Stale(StaleReason::Dataset {
            found: receipt.dataset.file_name(),
            expected: request.dataset.file_name(),
        });
    }
    if receipt.nonce != request.nonce {
        return ReceiptStanding::Stale(StaleReason::Nonce {
            found: String::from(receipt.nonce.as_str()),
            expected: String::from(request.nonce.as_str()),
        });
    }
    if receipt.operation != request.operation {
        return ReceiptStanding::Stale(StaleReason::Operation {
            found: String::from(receipt.operation.word()),
            expected: String::from(request.operation.word()),
        });
    }
    if receipt.boot != request.boot {
        return ReceiptStanding::Stale(StaleReason::Boot {
            found: receipt.boot.clone(),
            expected: request.boot.clone(),
        });
    }
    return ReceiptStanding::Answer(receipt.clone());
}
