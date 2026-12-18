//! What:
//!  Reading one receipt file's text:
//!  the byte bound before any line,
//!  the exact key at each line,
//!  each value's own rule,
//!  and the mount fields that belong only to a done mount.
//! Why:
//!  The caller acts on this answer,
//!  so nothing is defaulted and no extra line is skipped:
//!  the keys are read in order,
//!  an absent mount field is `none` or a refusal,
//!  and a stale file is told apart from the answer by the nonce,
//!  the operation and the boot the caller compares afterwards
//!  (`doc/planning/cli-git-zfs-worktree-design-proposal.md`,
//!  "Requests,
//! results and ordering").
//!  The bound comes first so a huge file is refused without being split into lines.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const receipt = parseReceipt(text); // throws ReceiptRefusal
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::utc_time_stamps_like_javascript::instant_of_iso;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_intent::MountOperation;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipt::{
    ABSENT_WORD,
    CloneMountReceipt,
    MAXIMUM_PATH_BYTES,
    MAXIMUM_SAID_BYTES,
    MAXIMUM_WORD_BYTES,
    RECEIPT_KEYS,
    RECEIPT_KIND,
    RECEIPT_VERSION,
    ReceiptMountIdentity,
    ReceiptOutcome,
};
/// The field-value rules read out of this parser's own file.
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipt_parse_field_values::{
    check_outcome_words,
    dataset_name_of,
    decimal_of,
    text_of,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipt_refusals::ReceiptRefusal;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;

/// Read one receipt's text.
///
/// # Errors
/// The text is over the byte bound,
/// not text,
/// or any line's key or value does not fit the receipt.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const receipt = parseReceipt(text);
/// ```
pub fn parse_receipt(text: &str) -> Result<CloneMountReceipt, ReceiptRefusal> {
    let bound: usize =
        crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipt::MAXIMUM_RECEIPT_BYTES;
    if text.len() > bound {
        return Err(ReceiptRefusal::TooLarge {
            bytes: text.len(),
            bound,
        });
    }
    let lines: Vec<&str> = text.lines().collect();
    if lines.len() != RECEIPT_KEYS.len() {
        return Err(ReceiptRefusal::LineCount {
            found: lines.len(),
            expected: RECEIPT_KEYS.len(),
        });
    }
    if lines[0] != RECEIPT_VERSION {
        return Err(ReceiptRefusal::Key {
            number: 1,
            expected: RECEIPT_VERSION,
            found: String::from(lines[0]),
        });
    }
    let kind: &str = value_of(&lines, 1, RECEIPT_KEYS[1])?;
    if kind != RECEIPT_KIND {
        return Err(ReceiptRefusal::Value {
            key: RECEIPT_KEYS[1],
            shown: String::from(kind),
        });
    }
    let dataset: DatasetGuid = DatasetGuid::parse(value_of(&lines, 2, RECEIPT_KEYS[2])?)
        .map_err(ReceiptRefusal::Dataset)?;
    let nonce: RequestNonce = RequestNonce::parse(value_of(&lines, 3, RECEIPT_KEYS[3])?)
        .map_err(ReceiptRefusal::Nonce)?;
    let operation_word: &str = value_of(&lines, 4, RECEIPT_KEYS[4])?;
    let Some(operation) = MountOperation::from_word(operation_word) else {
        return Err(ReceiptRefusal::Value {
            key: RECEIPT_KEYS[4],
            shown: String::from(operation_word),
        });
    };
    let outcome_word: &str = value_of(&lines, 5, RECEIPT_KEYS[5])?;
    let Some(outcome) = ReceiptOutcome::from_word(outcome_word) else {
        return Err(ReceiptRefusal::Value {
            key: RECEIPT_KEYS[5],
            shown: String::from(outcome_word),
        });
    };
    let mount: Option<ReceiptMountIdentity> = read_mount(&lines, outcome, operation)?;
    let failed_step: Option<String> = read_word(&lines, 11, RECEIPT_KEYS[11])?;
    let errno: Option<String> = read_word(&lines, 12, RECEIPT_KEYS[12])?;
    let said: Option<String> = read_said(&lines, 13, RECEIPT_KEYS[13])?;
    check_outcome_words(outcome, &failed_step, &errno, &said)?;
    let boot: &str = value_of(&lines, 14, RECEIPT_KEYS[14])?;
    if !crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::random_names::is_canonical_uuid(boot) {
        return Err(ReceiptRefusal::Value {
            key: RECEIPT_KEYS[14],
            shown: String::from(boot),
        });
    }
    let time: &str = value_of(&lines, 15, RECEIPT_KEYS[15])?;
    if instant_of_iso(time).is_none() {
        return Err(ReceiptRefusal::Time {
            value: String::from(time),
        });
    }
    return Ok(CloneMountReceipt {
        dataset,
        operation,
        nonce,
        outcome,
        mount,
        failed_step,
        errno,
        said,
        boot: String::from(boot),
        time: String::from(time),
    });
}

/// What:
///  One optional handler sentence from its receipt line.
/// Why:
///  The sentence is free text on one line,
///  bounded by `MAXIMUM_SAID_BYTES`,
///  and `none` is the word an absent sentence carries;
///  a control character would break the file's one-line-per-field shape
///  and is refused rather than read as part of the sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const said = readSaid(lines, 13, 'said'); // string | null
/// ```
fn read_said(
    lines: &[&str],
    index: usize,
    key: &'static str,
) -> Result<Option<String>, ReceiptRefusal> {
    let value: &str = value_of(lines, index, key)?;
    if value == ABSENT_WORD {
        return Ok(None);
    }
    if value.len() > MAXIMUM_SAID_BYTES || value.chars().any(char::is_control) {
        return Err(ReceiptRefusal::Value {
            key,
            shown: String::from(value),
        });
    }
    return Ok(Some(String::from(value)));
}

/// What:
///  The value after the key at one place.
/// Why:
///   Every line is `<key> <value>`,
///  and a line whose key differs is refused rather than searched for,
///  so a reordered or foreign file cannot be read as a receipt.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const value = valueOf(lines, 2, 'dataset');
/// ```
fn value_of<'a>(
    lines: &[&'a str],
    index: usize,
    key: &'static str,
) -> Result<&'a str, ReceiptRefusal> {
    let line: &'a str = lines[index];
    let Some((found, value)) = line.split_once(' ') else {
        return Err(ReceiptRefusal::Key {
            number: index + 1,
            expected: key,
            found: String::from(line),
        });
    };
    if found != key {
        return Err(ReceiptRefusal::Key {
            number: index + 1,
            expected: key,
            found: String::from(found),
        });
    }
    if value.is_empty() {
        return Err(ReceiptRefusal::Value {
            key,
            shown: String::from("<empty>"),
        });
    }
    return Ok(value);
}

/// What:
///  One optional step or errno word.
/// Why:
///   The two fields name a failure and nothing else,
///  so `none` is the only word without content and any other is checked to a bounded set of printable characters.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const word = readWord(lines, 11, 'failed-step'); // string | null
/// ```
fn read_word(
    lines: &[&str],
    index: usize,
    key: &'static str,
) -> Result<Option<String>, ReceiptRefusal> {
    let value: &str = value_of(lines, index, key)?;
    if value == ABSENT_WORD {
        return Ok(None);
    }
    if value.len() > MAXIMUM_WORD_BYTES || !value.bytes().all(is_word_byte) {
        return Err(ReceiptRefusal::Value {
            key,
            shown: String::from(value),
        });
    }
    return Ok(Some(String::from(value)));
}

/// Whether a byte is alphanumeric or one of the word's two separators.
fn is_word_byte(byte: u8) -> bool {
    return byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_';
}

/// What:
///  The mount identity a done mount carries and the absence every other result carries.
/// Why:
///   A mount identity on a refused or failed result would invite a caller to
///  confirm a mount the handler never reported,
///  and a done mount without one cannot be confirmed.
///  An unmount that verified absence has no mount to identify,
///  so a done unmount carries `none` there,
///  and its receipt names the clone's GUID alone:
///  the design asks for the identity "where applicable" (`doc/planning/cli-git-zfs-worktree-design-proposal.md`,
///  "Requests,
/// results and ordering").
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const mount = readMount(lines, outcome, operation); // identity | null
/// ```
fn read_mount(
    lines: &[&str],
    outcome: ReceiptOutcome,
    operation: MountOperation,
) -> Result<Option<ReceiptMountIdentity>, ReceiptRefusal> {
    let may_carry: bool = (outcome == ReceiptOutcome::Done && operation == MountOperation::Mount)
        || (outcome == ReceiptOutcome::Cancelled && operation == MountOperation::Unmount);
    let present_keys: [&'static str; 5] = [
        RECEIPT_KEYS[6],
        RECEIPT_KEYS[7],
        RECEIPT_KEYS[8],
        RECEIPT_KEYS[9],
        RECEIPT_KEYS[10],
    ];
    let words: [&str; 5] = [
        value_of(lines, 6, present_keys[0])?,
        value_of(lines, 7, present_keys[1])?,
        value_of(lines, 8, present_keys[2])?,
        value_of(lines, 9, present_keys[3])?,
        value_of(lines, 10, present_keys[4])?,
    ];
    let mut all_absent: bool = true;
    let mut all_present: bool = true;
    for word in &words {
        if *word == ABSENT_WORD {
            all_present = false;
        } else {
            all_absent = false;
        }
    }
    if !may_carry {
        for (key, word) in present_keys.iter().zip(words.iter()) {
            if *word != ABSENT_WORD {
                return Err(ReceiptRefusal::MountField {
                    key,
                    wanted: false,
                });
            }
        }
        return Ok(None);
    }
    if !all_absent && !all_present {
        return Err(ReceiptRefusal::MountField {
            key: present_keys[0],
            wanted: true,
        });
    }
    if all_absent {
        return Ok(None);
    }
    let mount_id: u64 = decimal_of(present_keys[0], words[0])?;
    let device: u64 = decimal_of(present_keys[1], words[1])?;
    let inode: u64 = decimal_of(present_keys[2], words[2])?;
    let source: String = dataset_name_of(present_keys[3], words[3])?;
    let canonical_path: String = text_of(present_keys[4], words[4], MAXIMUM_PATH_BYTES)?;
    if !canonical_path.starts_with('/') {
        return Err(ReceiptRefusal::Value {
            key: RECEIPT_KEYS[10],
            shown: canonical_path,
        });
    }
    return Ok(Some(ReceiptMountIdentity {
        mount_id,
        device,
        inode,
        source,
        canonical_path,
    }));
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "clone_mount_receipt_parse_tests.rs"]
mod tests;
