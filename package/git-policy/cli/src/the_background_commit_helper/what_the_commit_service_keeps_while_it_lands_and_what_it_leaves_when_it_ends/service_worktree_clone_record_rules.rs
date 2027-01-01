//! What:
//!  Which folder names are a worktree-clone slot's claim or retired receipt,
//!  and whether a receipt's boot and checkout mount can still be asked.
//! Why:
//!  The record sweep reads these two name and receipt rules before it takes a
//!  slot's claim;
//!  keeping them beside it leaves the sweep module under the
//!  package's file length limit.

use crate::making_and_mounting_a_worktree_clone::attaching_a_zfs_clone_folder::slot_name_refusal;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::{
    CLAIM_PREFIX_SEPARATOR,
    CLAIM_WORD,
    RETIRED_MOUNT_SUFFIX,
    claim_generation_of,
};
use crate::converting_the_main_checkout::single_owner_claim_purpose_note::PURPOSE_NOTE_SUFFIX;
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_file;
use std::path::{
    Path,
    PathBuf,
};

/// The hex digits of a receipt's SHA-256 digest,
/// two per byte of the 32-byte
/// digest.
const DIGEST_HEX_DIGITS: usize = 32 * 2;

/// The most bytes of a retired receipt read.
const RECEIPT_BYTE_LIMIT: u64 = 15_000;

/// The slot a claim or purpose-note name belongs to,
/// or nothing for another
/// name.
fn slot_of_claim_name(name: &str) -> Option<String> {
    let claim_name: &str = name.strip_suffix(PURPOSE_NOTE_SUFFIX).unwrap_or(name);
    let (slot_part, _generation_text) = claim_name.rsplit_once(CLAIM_PREFIX_SEPARATOR)?;
    let slot: &str = slot_part
        .strip_suffix(CLAIM_WORD)?
        .strip_suffix(CLAIM_PREFIX_SEPARATOR)?;
    claim_generation_of(claim_name, slot)?;
    if slot_name_refusal(slot).is_some() {
        return None;
    }
    return Some(String::from(slot));
}

/// The candidate one folder entry names,
/// or nothing for any other entry.
pub(crate) fn candidate_of_entry(name: &str) -> Option<(String, bool)> {
    if let Some(slot) = slot_of_claim_name(name) {
        return Some((slot, false));
    }
    let Some(slot) = name.strip_suffix(RETIRED_MOUNT_SUFFIX) else {
        return None;
    };
    if slot_name_refusal(slot).is_some() {
        return None;
    }
    return Some((String::from(slot), true));
}

/// Whether the receipt of `slot` can no longer be asked:
/// its boot or checkout
/// mount differs from this machine's,
/// or the receipt cannot be read as one.
pub(crate) fn receipt_question_ended(
    home: &Path,
    slot: &str,
    current_boot: Option<&str>,
    current_checkout: Option<u64>,
) -> bool {
    let path: PathBuf = home.join(format!("{slot}{RETIRED_MOUNT_SUFFIX}"));
    let bytes: Vec<u8> = match read_plain_file(path.as_path(), RECEIPT_BYTE_LIMIT) {
        Ok(found) => found,
        Err(_error) => return false,
    };
    let text: std::borrow::Cow<'_, str> = String::from_utf8_lossy(bytes.as_slice());
    let Some(line): Option<&str> = text.strip_suffix('\n') else {
        return false;
    };
    let mut fields = line.splitn(6, ' ');
    if fields.next() != Some("git-zfs-v1") {
        return false;
    }
    let Some(boot): Option<&str> = fields.next() else {
        return false;
    };
    let Some(checkout_mount): Option<u64> = fields.next().and_then(|word| return word.parse().ok())
    else {
        return false;
    };
    let Some(clone_mount): Option<u64> = fields.next().and_then(|word| return word.parse().ok())
    else {
        return false;
    };
    let Some(digest): Option<&str> = fields.next() else {
        return false;
    };
    let Some(slot_path): Option<&str> = fields.next() else {
        return false;
    };
    if clone_mount == 0
        || clone_mount == checkout_mount
        || slot_path.is_empty()
        || digest.len() != DIGEST_HEX_DIGITS
        || !digest
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
    {
        return false;
    }
    let Some(current_boot): Option<&str> = current_boot else {
        return false;
    };
    let Some(current_checkout): Option<u64> = current_checkout else {
        return false;
    };
    return boot != current_boot || checkout_mount != current_checkout;
}
