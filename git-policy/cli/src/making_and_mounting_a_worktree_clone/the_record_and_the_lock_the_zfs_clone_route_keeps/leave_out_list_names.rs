//! What:
//!  The name scheme and removal of the leave-out lists kept beside a slot's binding record,
//!  and the snapshot identity those names carry.
//! Why:
//!  The add,
//!  the list route and the removal all name the same per-slot files,
//!  and the record folder's own names belong in the folder the records live in,
//!  so a removal removes them without reading the add's leave-out code.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const name = leaveOutListFileName(slot, snapshot); // `${slot}.leave-out-list.${guid}.${txg}`
//! removeListsForSlot(home, slot);
//! ```

use std::path::Path;

/// The suffix of a list file beside one slot's binding record,
/// followed by the snapshot's GUID and creation transaction group.
pub(crate) const LEAVE_OUT_LIST_SUFFIX: &str = ".leave-out-list";

/// The prefix of the temporary file a kept-list write fills before its rename,
/// followed by 32 lowercase hexadecimal characters.
pub(crate) const LEAVE_OUT_LIST_TEMP_PREFIX: &str = ".cli-git-leave-out-list-";

/// The number of lowercase hexadecimal characters in a temporary list's name.
const LEAVE_OUT_LIST_TEMP_HEX_DIGITS: usize = 32;

/// The identity of the snapshot a list was made from.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SnapshotIdentity {
    /// The dataset or snapshot's GUID.
    pub guid: u64,
    /// The transaction group that created the snapshot.
    pub creation_txg: u64,
}

/// The file name an add of an earlier release gave its list beside its slot's binding record,
/// which the controls plant to see such a list go.
#[cfg(test)]
pub(crate) fn leave_out_list_file_name(
    slot: &str,
    snapshot: SnapshotIdentity,
) -> String {
    return format!(
        "{slot}{LEAVE_OUT_LIST_SUFFIX}.{}.{}",
        snapshot.guid, snapshot.creation_txg
    );
}

/// The slot and snapshot identity a list file name carries,
/// or nothing when the name is not one this wrapper writes.
pub(crate) fn list_file_owner(name: &str) -> Option<(String, SnapshotIdentity)> {
    let (slot, rest) = name.split_once(LEAVE_OUT_LIST_SUFFIX)?;
    let after_suffix: &str = rest.strip_prefix('.')?;
    let (guid_text, txg_text) = after_suffix.split_once('.')?;
    if slot.is_empty() || txg_text.contains('.') {
        return None;
    }
    let guid: u64 = guid_text.parse().ok()?;
    let creation_txg: u64 = txg_text.parse().ok()?;
    return Some((
        String::from(slot),
        SnapshotIdentity {
            guid,
            creation_txg,
        },
    ));
}

/// What:
///  Whether one byte is an ASCII decimal digit or a lowercase hexadecimal letter.
/// Why:
///  A temporary list's name ends in 32 lowercase hexadecimal characters.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isLowercaseHexDigit = (byte: number) => (byte >= 0x30 && byte <= 0x39) || (byte >= 0x61 && byte <= 0x66);
/// ```
fn is_lowercase_hex_digit(byte: u8) -> bool {
    return byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte);
}

/// Whether one name is the temporary file a kept-list write fills before its rename.
pub(crate) fn is_leave_out_list_temp_name(name: &str) -> bool {
    let Some(hex) = name.strip_prefix(LEAVE_OUT_LIST_TEMP_PREFIX) else {
        return false;
    };
    if hex.len() != LEAVE_OUT_LIST_TEMP_HEX_DIGITS {
        return false;
    }
    return hex.bytes().all(is_lowercase_hex_digit);
}

/// Remove every kept leave-out list in `home` that belongs to one slot,
/// so a list goes with its slot's record.
pub(crate) fn remove_lists_for_slot(
    home: &Path,
    slot: &str,
) {
    let Ok(listing) = std::fs::read_dir(home) else {
        return;
    };
    for item in listing.flatten() {
        let Some(name) = item.file_name().to_str().map(String::from) else {
            continue;
        };
        let Some((owner, _snapshot)) = list_file_owner(name.as_str()) else {
            continue;
        };
        if owner == slot {
            let _removed: std::io::Result<()> = std::fs::remove_file(item.path());
        }
    }
}
