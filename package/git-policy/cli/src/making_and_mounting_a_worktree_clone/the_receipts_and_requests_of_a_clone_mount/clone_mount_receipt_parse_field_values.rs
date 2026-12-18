//! What:
//!  The field-value rules of one receipt file:
//!  a decimal count,
//!  a bounded dataset name,
//!  bounded text with no control character,
//!  and the agreement between an outcome and its failure words.
//! Why:
//!  The receipt parser reads these values and names each refusal by its field,
//!  and they stand in their own file so the parser stays within the code-line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const mountId = decimalOf('mount-id', word); checkOutcomeWords(outcome, failedStep, errno, said);
//! ```

/// The receipt's own field names and outcome words.
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipt::{
    MAXIMUM_DATASET_NAME_BYTES,
    RECEIPT_KEYS,
    ReceiptOutcome,
};
/// The refusal a field's own value gives.
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipt_refusals::ReceiptRefusal;

/// Whether a byte is an ASCII decimal digit.
fn is_decimal_byte(byte: u8) -> bool {
    return byte.is_ascii_digit();
}

/// Whether a byte is in a ZFS dataset name's alphabet.
fn is_dataset_name_byte(byte: u8) -> bool {
    return byte.is_ascii_alphanumeric()
        || matches!(byte, b'_' | b'-' | b'.' | b':' | b'/' | b'@' | b'$' | b'%');
}

/// What:
///  A decimal count or the refusal naming its field.
/// Why:
///   The mount identity's three numbers are the kernel's own,
///  and a sign or a prefix would name another number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const count = decimalOf('mount-id', '41');
/// ```
pub(super) fn decimal_of(
    key: &'static str,
    word: &str,
) -> Result<u64, ReceiptRefusal> {
    if word.is_empty() || !word.bytes().all(is_decimal_byte) {
        return Err(ReceiptRefusal::Value {
            key,
            shown: String::from(word),
        });
    }
    return match word.parse::<u64>() {
        Ok(number) => Ok(number),
        Err(_error) => Err(ReceiptRefusal::Value {
            key,
            shown: String::from(word),
        }),
    };
}

/// What:
///  A bounded dataset name.
/// Why:
///   The source is a ZFS dataset's own name,
///  whose letters,
///  digits and `_-.:/@` are the kernel's alphabet,
///  so a space or a control character is another value and no name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const name = datasetNameOf('source', word);
/// ```
pub(super) fn dataset_name_of(
    key: &'static str,
    word: &str,
) -> Result<String, ReceiptRefusal> {
    if word.is_empty()
        || word.len() > MAXIMUM_DATASET_NAME_BYTES
        || !word.bytes().all(is_dataset_name_byte)
        || word.starts_with('/')
    {
        return Err(ReceiptRefusal::Value {
            key,
            shown: String::from(word),
        });
    }
    return Ok(String::from(word));
}

/// What:
///  A bounded text value with no control character.
/// Why:
///   The source and the canonical path are written one per line,
///  and a control character or a newline would break the file's own shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const text = textOf('source', word, 255);
/// ```
pub(super) fn text_of(
    key: &'static str,
    word: &str,
    bound: usize,
) -> Result<String, ReceiptRefusal> {
    if word.is_empty() || word.len() > bound || word.chars().any(char::is_control) {
        return Err(ReceiptRefusal::Value {
            key,
            shown: String::from(word),
        });
    }
    return Ok(String::from(word));
}

/// What:
///  Whether a result's outcome agrees with its failure words.
/// Why:
///   A done result names no failing step,
///  and a refused or failed one names the step,
///  so the two fields cannot quietly disagree with the outcome.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// checkOutcomeWords(outcome, failedStep, errno); // throws
/// ```
pub(super) fn check_outcome_words(
    outcome: ReceiptOutcome,
    failed_step: &Option<String>,
    errno: &Option<String>,
    said: &Option<String>,
) -> Result<(), ReceiptRefusal> {
    return match outcome {
        ReceiptOutcome::Done => {
            if failed_step.is_some() {
                return Err(ReceiptRefusal::Value {
                    key: RECEIPT_KEYS[11],
                    shown: String::from("a step on a done result"),
                });
            }
            if errno.is_some() {
                return Err(ReceiptRefusal::Value {
                    key: RECEIPT_KEYS[12],
                    shown: String::from("an errno on a done result"),
                });
            }
            if said.is_some() {
                return Err(ReceiptRefusal::Value {
                    key: RECEIPT_KEYS[13],
                    shown: String::from("a sentence on a done result"),
                });
            }
            Ok(())
        }
        ReceiptOutcome::Refused | ReceiptOutcome::Failed | ReceiptOutcome::Cancelled => {
            if failed_step.is_none() {
                return Err(ReceiptRefusal::MountField {
                    key: RECEIPT_KEYS[11],
                    wanted: true,
                });
            }
            Ok(())
        }
    };
}
