//! What:
//!  The digest a push's id carries for its branch,
//! and what may follow the kind in an id.
//! Why:
//!  A record's id is its file name and its idempotency key,
//! so it must hold every choice the id stands for:
//! the commit on `refs/heads/topic` and the same commit on `refs/heads/release` are two pushes to two remotes,
//! and the queue's key is the only thing that keeps their records apart.
//! The digest rules sit beside the record rather than in it,
//! because they are about a name and not about the work.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const branchDigest = (ref) => sha256(ref).slice(0, 8); const isIdSuffix = (kind, suffix) => …
//! ```

use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::WorkKind;
use crate::waits_logs_names_and_checksums_used_everywhere::sha_1_and_sha_256_of_bytes::sha_1_and_sha_256::sha256;

/// The reference distinguishes a whole worktree from an already renamed subvolume.
/// The queue and its callers must agree on the same wire value.
pub(crate) const WORKTREE_REMOVAL_REFERENCE: &str = "refs/worktree/cli-git-service/worktree-remove";

/// The reference of an upkeep record that asks the service to try one cut-off ZFS add.
pub(crate) const UNFINISHED_ADD_REFERENCE: &str = "refs/worktree/cli-git-service/unfinished-add";

/// The most characters an object name has:
/// 64 hexadecimal digits of a SHA-256 name.
/// With the longest kind,
/// a generation,
/// a reading that fills every field and the suffix of a recovery's temporary file,
/// such an id still makes a name of at most 223 bytes,
/// under the 255 a file name may have;
/// a longer id could make a claim's name fit and the name of its temporary file not.
pub(crate) const MAX_OBJECT_NAME_LENGTH: usize = 64;

/// Whether `object_name` is what follows the kind in an id:
/// 1 to `MAX_OBJECT_NAME_LENGTH` ASCII letters and digits,
/// so it holds no separator of a claim's name and no character a file name treats specially.
pub(crate) fn is_object_name(object_name: &str) -> bool {
    return !object_name.is_empty()
        && object_name.len() <= MAX_OBJECT_NAME_LENGTH
        && object_name.as_bytes().iter().all(u8::is_ascii_alphanumeric);
}

/// Whether `id` is a kind and an object name,
/// which makes every name built from it fit in a file name.
pub(crate) fn is_valid_id(id: &str) -> bool {
    for kind in [
        WorkKind::Review,
        WorkKind::Push,
        WorkKind::Maintenance,
        WorkKind::Trash,
        WorkKind::Prewarm,
        WorkKind::Relink,
        WorkKind::SubvolumeDelete,
        WorkKind::SnapshotAhead,
        WorkKind::LandedSweep,
    ] {
        if let Some(rest) = id.strip_prefix(format!("{}-", kind.name()).as_str())
            && crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_ids_and_names::is_id_suffix(&kind, rest)
        {
            return true;
        }
    }
    return false;
}

/// The most characters the part of an id after its kind may have:
/// an object name,
/// and for a push or a subvolume delete the digest a hyphen separates from it.
/// With the longest kind,
/// a generation,
/// a reading that fills every field and the suffix of a recovery's temporary file,
/// such an id still makes a name of at most 233 bytes,
/// under the 255 a file name may have;
/// a longer id could make a claim's name fit and the name of its temporary file not.
pub(crate) const MAX_ID_SUFFIX_LENGTH: usize = MAX_OBJECT_NAME_LENGTH + 1 + BRANCH_DIGEST_LENGTH;

/// The hexadecimal digits of the digest a push's id carries for its branch.
/// Eight bytes of SHA-256 name one branch as well as any longer digest does:
/// two ref names that a push's record confuses would have to be found,
/// and no one does that by accident.
const BRANCH_DIGEST_LENGTH: usize = 16;

/// What:
///  The digest of a branch reference that a push's id carries,
/// and of the directory that holds the subvolume a delete's id carries.
/// Why:
///   A record's id is its file name and its idempotency key,
/// so it must hold every choice it stands for:
/// the same commit on two branches is two pushes to two remotes,
/// and a subvolume id is unique on one filesystem only,
/// so two removals on two filesystems can carry one id.
/// Only ASCII letters and digits may join the id,
/// because the id is part of a claim's name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// createHash('sha256').update(text).digest('hex').slice(0, 16)
/// ```
pub(crate) fn digest_of(text: &str) -> String {
    let full: [u8; 32] = sha256(text.as_bytes());
    return crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::hexadecimal_of_bytes::hexadecimal_of_bytes(
        &full[..BRANCH_DIGEST_LENGTH / 2],
    );
}

/// What:
///  The digest of a branch reference that a push's id carries.
/// Why:
///   Two ref names that a push's record confuses would have to be found,
/// and no one does that by accident.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// branchDigest = (ref) => digestOf(ref)
/// ```
pub(crate) fn branch_digest(branch_ref: &str) -> String {
    return digest_of(branch_ref);
}

/// What:
///  The digest of the directory that holds the subvolume a delete's record names.
/// Why:
///   A subvolume id is unique on one filesystem,
/// so the id alone cannot tell a removal on one filesystem from a removal on another;
///  the directory that held the subvolume can,
/// and it is the one field of the record that differs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// parentDigest = (parent) => digestOf(parent)
/// ```
pub(crate) fn parent_digest(parent: &str) -> String {
    return digest_of(parent);
}

/// Whether `digest` is a digest as `digest_of` writes one:
/// `BRANCH_DIGEST_LENGTH` lowercase hexadecimal digits.
fn is_join_digest(digest: &str) -> bool {
    return digest.len() == BRANCH_DIGEST_LENGTH
        && digest.as_bytes().iter().all(is_lowercase_hexadecimal_digit);
}

/// Whether a byte is a lowercase hexadecimal digit,
/// the only digits a branch digest holds.
fn is_lowercase_hexadecimal_digit(byte: &u8) -> bool {
    return byte.is_ascii_digit() || (b'a'..=b'f').contains(byte);
}

/// What:
///  Whether `kind`'s ids carry a digest after their object name.
/// Why:
///   A push's id carries the branch its record is for,
/// and a subvolume delete's carries the directory that held the subvolume,
/// each separated from the object by a hyphen;
/// every other kind's suffix is the object name alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const carriesDigest = (kind) => kind === 'push' || kind === 'subvolume-delete'
/// ```
fn carries_a_digest(kind: &WorkKind) -> bool {
    return *kind == WorkKind::Push || *kind == WorkKind::SubvolumeDelete;
}

/// What:
///  Whether `suffix` is what follows the kind in an id of `kind`,
/// which makes every name built from the id fit in a file name.
/// Why:
///   A push's suffix carries the branch its record is for and a delete's the directory that held the subvolume,
/// so the check must read the object name and the digest separately;
/// a record an earlier release named by the kind and the object alone keeps its name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// (kind) => (suffix) => carriesDigest(kind) ? /^[\w]{1,64}(-[0-9a-f]{16})?$/.test(suffix) : /^[\w]{1,64}$/.test(suffix)
/// ```
pub(crate) fn is_id_suffix(
    kind: &WorkKind,
    suffix: &str,
) -> bool {
    if carries_a_digest(kind)
        && let Some((object_name, digest)) = suffix.split_once('-')
    {
        return is_object_name(object_name) && is_join_digest(digest);
    }
    return is_object_name(suffix);
}

/// What:
///  The commit a push record's name is for:
/// the object after the kind,
/// without the digest this release carries for the branch.
/// Why:
///   A command that reads a held record says which commit is held,
/// and this release's name carries the branch digest after the object,
///  which is no part of a commit's name.
/// A record an earlier release named by the kind and the object alone answers the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const objectOfRecordName = (name) => name.startsWith('push-') ? name.slice(5).replace(/-[0-9a-f]{16}$/, '') : undefined
/// ```
pub(crate) fn object_of_a_record_name(name: &str) -> Option<&str> {
    let kind: String = format!("{}-", WorkKind::Push.name());
    let rest: &str = name.strip_prefix(kind.as_str())?;
    let object_name: &str = match rest.split_once('-') {
        Some((object_name, digest)) if is_join_digest(digest) => object_name,
        _ => rest,
    };
    return is_object_name(object_name).then_some(object_name);
}

/// What:
///  Whether a record's file name says the work it records is emptying a trash.
/// Why:
///  One listing of a state directory holds every kind of work,
///  and a reader that wants one kind must not open all of them:
///  the name carries the kind before the object
///  (`WorkItem::id`),
/// so the name answers before any bytes are read
///  (`doc/planning/cli-git-commit-latency-alpha-11-against-alpha-10.md`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const namesATrash = (name) => name.startsWith('trash-');
/// ```
pub(crate) fn names_a_trash_record(name: &str) -> bool {
    let kind: String = format!("{}-", WorkKind::Trash.name());
    let Some(rest) = name.strip_prefix(kind.as_str()) else {
        return false;
    };
    return !rest.is_empty();
}

/// What:
///  A candidate for a whole worktree removal or the deletion of a renamed subvolume.
/// Why:
///  Both use the same kind in the published id.
///  Only their contents tell them apart.
///  Check the kind before reading timestamps or bytes from other jobs in the same folder.
///  A name alone never authorizes removal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const namesASubvolumeDelete = (name) => name.startsWith(subvolumeDelete.name() + '-');
/// ```
pub(crate) fn names_a_subvolume_delete(name: &str) -> bool {
    let Some(tail) = name.strip_prefix(WorkKind::SubvolumeDelete.name()) else {
        return false;
    };
    return tail.starts_with('-');
}

/// The id-name rules are controlled in the test module.
#[cfg(test)]
#[path = "work_item_ids_and_names_tests.rs"]
mod tests;
