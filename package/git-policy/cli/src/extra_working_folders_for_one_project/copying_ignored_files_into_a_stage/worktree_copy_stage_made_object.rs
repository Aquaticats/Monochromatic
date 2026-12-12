//! What:
//!  The durable record of the object one stage's creation made:
//! the container's path,
//! its identity,
//! and the instant the wrapper last wrote into it.
//! Why:
//!  A claim names a stage container before the container exists,
//! so the claim alone proves nothing about what stands at that name when a
//!  later command finds it.
//! The wrapper reads the identity of the object it made as soon as it exists,
//! and keeps the instant
//!  after which nothing of its own is written into that object,
//! so a later command can tell the object this wrapper made from a directory another party put at the same name,
//!  and the entries the wrapper wrote from one a person added after the wrapper died.
//! Only a stage whose record proves both is removed by the reaping
//! (`worktree_copy_stage_claim_reaping.rs`);
//! a record that is there and damaged,
//! names another container,
//! or names no object and no source is
//!  left alone and reported,
//! which is the conservative answer for a folder that holds a copy of a checkout's ignored state.
//! An absent record decides nothing by itself:
//! it is also the state of a stage a plain copy fills,
//! and there the record of the process that made the stage decides it
//! (`worktree_copy_stage_maker_standing.rs`),
//! so only a maker proved gone lets that folder go and every other answer keeps it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await recordStageMadeObject({ commonDir, container, object }); // as soon as the container exists
//! const made = await readStageMadeObject(claim); // undefined for none, a damaged record included
//! await removeStageMadeObject(claim);
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::the_fields_of_a_record_with_a_path_as_hexadecimal_bytes::path_bytes_in_records::{
    bytes_of_hex,
    hex_of_bytes,
    hex_of_path,
    path_of_hex,
};
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::ObjectId;
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_atomic_write::write_atomic_unsynced;
use crate::waits_logs_names_and_checksums_used_everywhere::the_failure_and_the_item_names_of_ignored_file_copies::worktree_copy_error::WorktreeCopyError;
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_journal::{
    ensure_journal_root,
    journal_root,
};
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_journal_removal::remove_file_if_present;
use crate::waits_logs_names_and_checksums_used_everywhere::the_failure_and_the_item_names_of_ignored_file_copies::worktree_copy_stage_prefix::STAGE_PREFIX;
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_stage_snapshot_origin::SnapshotOrigin;
use std::path::{
    Path,
    PathBuf,
};
use std::time::{
    Duration,
    SystemTime,
    UNIX_EPOCH,
};

/// What:
///  The suffix of a stage's record of the object its creation made.
/// Why:
///   A claim ends in `.stage` and a destination record in `.add`;
/// a different suffix keeps this record from ever being read as either.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MADE_SUFFIX = '.made';
/// ```
pub(crate) const MADE_SUFFIX: &str = ".made";

/// The line that holds the container's bytes.
const STAGE_LINE_PREFIX: &str = "stage=";

/// The line that holds the object's identity.
const OBJECT_LINE_PREFIX: &str = "object=";

/// The line that holds the instant the wrapper last wrote into the container.
const WRITTEN_LINE_PREFIX: &str = "written=";

/// The Btrfs filesystem that gives the journal transaction and the snapshot creation their order.
const SNAPSHOT_FILESYSTEM_LINE_PREFIX: &str = "snapshotFilesystem=";

/// The line that holds the UUID of the source subvolume a snapshot was taken from.
const SNAPSHOT_PARENT_LINE_PREFIX: &str = "snapshotParent=";

/// A legacy `after=` line used the tree generation alone,
/// which could predate an existing
/// snapshot.
/// Both generations of reader refuse a field they cannot verify.
const AFTER_LINE_PREFIX: &str = "afterJournalChange=";

/// What:
///  The object one stage's creation made,
/// as the record holds it.
/// Why:
///   The reaping compares the object's identity with what stands at the container's name,
/// and asks the
///  accounting (`worktree_copy_stage_entries_the_record_accounts_for.rs`) what the folder holds,
/// counting every entry born after `written` as one the record cannot account for.
/// The identity is absent only for the record a command writes before it creates the container:
/// a kill in the
///  instant between that creation and the record of the object it made leaves a record that names the
///  container and the instant,
/// with the source the snapshot was taken from and the transaction it must follow,
/// and the folder is then judged by what the filesystem wrote into it and by what was born after the instant.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type MadeObject = { container: string; object?: ObjectId; snapshot?: SnapshotOrigin; written: number };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MadeObject {
    /// The stage container the wrapper made.
    pub container: PathBuf,
    /// The identity of that container at the moment it was recorded,
    /// or nothing while the record names only the creation the command is about to make.
    pub object: Option<ObjectId>,
    /// The source and the transaction a snapshot the command is about to take must follow,
    /// recorded before the snapshot exists.
    pub snapshot: Option<SnapshotOrigin>,
    /// The instant after which nothing of the wrapper's was written into the container.
    pub written: SystemTime,
}

/// What:
///  The record's path for a claim file,
/// which keeps the claim's own name and changes only its suffix.
/// Why:
///   The claim file and this record are one stage's two names,
/// so a reader that starts from either finds the other without a
///  second rule about which stage container names are reserved.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const madeOfAClaim = (claim: string) => claim.replace(/\.stage$/, MADE_SUFFIX);
/// ```
pub fn made_record_beside_claim(claim: &Path) -> PathBuf {
    return claim.with_extension(&MADE_SUFFIX[1..]);
}

/// What:
///  The text of a record:
/// the container's bytes,
/// the object's identity when there is one,
/// and the instant,
/// one field per line.
/// Why:
///   A path is written as its bytes,
/// so a container whose name is not text is recorded whole,
/// and each line is
///  read by its own key rather than by its position.
/// The identity line is left out only where the command records the creation before the container exists,
/// and that record then names the source and the transaction instead.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `${STAGE_LINE}${hex(container)}\n${object === undefined ? '' : `${OBJECT_LINE}${object}\n`}${snapshot === undefined ? '' : `${SNAPSHOT_PARENT_LINE}${hex(snapshot.parent)}\n${AFTER_LINE}${snapshot.after}\n`}${WRITTEN_LINE}${seconds}.${nanos}\n`
/// ```
fn made_text(
    container: &Path,
    object: Option<ObjectId>,
    snapshot: Option<&SnapshotOrigin>,
    written: SystemTime,
) -> String {
    let since: Duration = written.duration_since(UNIX_EPOCH).unwrap_or(Duration::ZERO);
    let identity: String = match object {
        Some(named) => format!("{OBJECT_LINE_PREFIX}{}\n", named.encode()),
        None => String::new(),
    };
    let origin: String = match snapshot {
        Some(known) => format!(
            "{SNAPSHOT_FILESYSTEM_LINE_PREFIX}{}\n{SNAPSHOT_PARENT_LINE_PREFIX}{}\n{AFTER_LINE_PREFIX}{}\n",
            hex_of_bytes(known.filesystem.as_slice()),
            hex_of_bytes(known.parent.as_slice()),
            known.after
        ),
        None => String::new(),
    };
    return format!(
        "{STAGE_LINE_PREFIX}{}\n{identity}{origin}{WRITTEN_LINE_PREFIX}{}.{}\n",
        hex_of_path(container),
        since.as_secs(),
        since.subsec_nanos()
    );
}

/// What:
///  The record read as text,
/// or nothing when it is not a record this release writes.
/// Why:
///   A record that does not read proves nothing,
/// so anything unexpected is answered as "nothing proved"
/// instead of
///  failing a command that was only looking.
/// The identity line may be absent,
/// and so may the source and the transaction a record written before the container exists names,
/// but the source,
/// filesystem and transaction stand or fall together,
/// and no line may repeat.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const made = readMadeText(text); // undefined unless every line is a known key and the required ones are there
/// ```
fn read_made_text(text: &str) -> Option<MadeObject> {
    let mut container: Option<PathBuf> = None;
    let mut object: Option<ObjectId> = None;
    let mut filesystem: Option<[u8; 16]> = None;
    let mut parent: Option<[u8; 16]> = None;
    let mut after: Option<u64> = None;
    let mut written: Option<SystemTime> = None;
    for line in text.lines() {
        // A key this release writes twice is a record two writers disagreed about, so it proves nothing.
        if let Some(value) = line.strip_prefix(STAGE_LINE_PREFIX) {
            if container.is_some() {
                return None;
            }
            container = Some(path_of_hex(value)?);
            continue;
        }
        if let Some(value) = line.strip_prefix(OBJECT_LINE_PREFIX) {
            if object.is_some() {
                return None;
            }
            object = Some(ObjectId::decode(value)?);
            continue;
        }
        if let Some(value) = line.strip_prefix(SNAPSHOT_FILESYSTEM_LINE_PREFIX) {
            if filesystem.is_some() {
                return None;
            }
            let id = <[u8; 16]>::try_from(bytes_of_hex(value)?.as_slice()).ok()?;
            if id == [0; 16] {
                return None;
            }
            filesystem = Some(id);
            continue;
        }
        if let Some(value) = line.strip_prefix(SNAPSHOT_PARENT_LINE_PREFIX) {
            if parent.is_some() {
                return None;
            }
            let bytes: Vec<u8> = bytes_of_hex(value)?;
            parent = Some(<[u8; 16]>::try_from(bytes.as_slice()).ok()?);
            continue;
        }
        if let Some(value) = line.strip_prefix(AFTER_LINE_PREFIX) {
            if after.is_some() {
                return None;
            }
            after = Some(value.parse().ok()?);
            continue;
        }
        if let Some(value) = line.strip_prefix(WRITTEN_LINE_PREFIX) {
            if written.is_some() {
                return None;
            }
            let (seconds, nanos) = value.split_once('.')?;
            written = Some(UNIX_EPOCH + Duration::new(seconds.parse().ok()?, nanos.parse().ok()?));
            continue;
        }
        // A line a reader does not know could be another field, and this record has none.
        return None;
    }
    let snapshot: Option<SnapshotOrigin> = match (filesystem, parent, after) {
        (Some(known_filesystem), Some(known_parent), Some(known_after)) => Some(SnapshotOrigin {
            filesystem: known_filesystem,
            parent: known_parent,
            after: known_after,
        }),
        (None, None, None) => None,
        // Older records have no evidence that the two transactions use the same counter.
        _incomplete_origin => return None,
    };
    return Some(MadeObject {
        container: container?,
        object,
        snapshot,
        written: written?,
    });
}

/// What:
///  Reads the record of the object a claim's stage creation made,
/// or nothing when there is none to read.
/// Why:
///   The reaping asks one question of it:
/// does this record prove the object at the container's name is the one the wrapper made?
/// A record that cannot be read proves nothing and is never acted on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const made = await readStageMadeObject(claim); // undefined: absent, unreadable, or not a record of this shape
/// ```
pub fn read_made(claim: &Path) -> Option<MadeObject> {
    let text: String = std::fs::read_to_string(made_record_beside_claim(claim)).ok()?;
    return read_made_text(text.as_str());
}

/// What:
///  Records the object a stage's creation made,
/// at the instant it is called.
/// Why:
///   Called as soon as the object exists,
/// and called again after the wrapper's last write into it,
/// so the record's
///  instant is the cut-off the accounting compares against.
/// Neither call flushes anything:
/// the record is published whole by one rename,
/// a kill leaves the page cache
///  intact,
/// and a machine crash that loses it leaves the record of the process that made the stage to decide the folder,
/// which keeps it unless that process is proved gone;
/// a flush on the ladder's path is what the swap of a subvolume makes a
///  commit of the whole filesystem,
/// which waits behind every other writer's data.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await recordStageMadeObject({ commonDir, container, object }); // rename only, no flush
/// ```
pub fn record_made(
    common_dir: &Path,
    container: &Path,
    object: ObjectId,
) -> Result<(), WorktreeCopyError> {
    return record_made_at(common_dir, container, object, SystemTime::now());
}

/// What:
///  `record_made` with the instant given,
/// for a caller that measures its own cut-off.
/// Why:
///   The ladder records the object as soon as the snapshot exists and raises the cut-off once its last write is done;
/// a
///  control writes a record whose cut-off it chooses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await recordStageMadeObjectAt({ commonDir, container, object, written });
/// ```
pub fn record_made_at(
    common_dir: &Path,
    container: &Path,
    object: ObjectId,
    written: SystemTime,
) -> Result<(), WorktreeCopyError> {
    return record_at(common_dir, container, Some(object), None, written);
}

/// What:
///  Records the creation a command is about to make,
/// before the container exists,
/// with the instant after which nothing of the wrapper's is written into it,
/// and the source and transaction the snapshot it is about to take must follow.
/// Why:
///   The identity of an object cannot be read before it exists,
/// and a kill in the instant between creating it and
///  recording its identity left a whole snapshot of the checkout that nothing could prove the wrapper
///  made (`worktree_copy_stage_reaping_proof_and_words.rs`).
/// This record names the container,
/// the instant,
/// the source the snapshot is taken from and the transaction it must follow,
/// so the next
///  command judges such a folder by what the filesystem wrote into it and by what was born after that instant,
///  and settles it instead of keeping it for ever;
/// a snapshot another party took before that transaction is kept,
/// because
///  the filesystem says it was made then.
/// It flushes nothing,
/// for the reason [`record_made`] gives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await recordCreatingAt({ commonDir, container, written }); // no identity: the container does not exist yet
/// ```
pub fn record_creating_at(
    common_dir: &Path,
    container: &Path,
    written: SystemTime,
    snapshot: Option<&SnapshotOrigin>,
) -> Result<(), WorktreeCopyError> {
    return record_at(common_dir, container, None, snapshot, written);
}

/// What:
///  `record_made_at` and `record_creating_at`:
/// the one write of a stage's record,
/// with the identity when the caller has one.
/// Why:
///   One writer keeps the record's shape in one place,
/// so a reader never meets a record the writer does not make.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await recordAt({ commonDir, container, object, written });
/// ```
fn record_at(
    common_dir: &Path,
    container: &Path,
    object: Option<ObjectId>,
    snapshot: Option<&SnapshotOrigin>,
    written: SystemTime,
) -> Result<(), WorktreeCopyError> {
    let Some(path) = made_record_path(common_dir, container) else {
        // A stage name is reserved by the claim naming rule; a name outside it has no claim to record for.
        return Ok(());
    };
    ensure_journal_root(common_dir)?;
    return write_atomic_unsynced(
        path.as_path(),
        made_text(container, object, snapshot, written).as_bytes(),
        "stage object record",
    );
}

/// What:
///  The record's path for a container,
/// or nothing when the container's name is not one a claim reserves.
/// Why:
///   A record written beside a claim this wrapper never made would be a file the reaping never reads and nothing
///  removes;
/// the reserved prefix keeps every other stage name out of the journal root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const path = madeRecordPath(commonDir, container); // join(root, `${stem}${MADE_SUFFIX}`)
/// ```
fn made_record_path(
    common_dir: &Path,
    container: &Path,
) -> Option<PathBuf> {
    let name: &str = container.file_name()?.to_str()?;
    let identifier: &str = name.strip_prefix(STAGE_PREFIX)?;
    if identifier.is_empty() {
        return None;
    }
    return Some(journal_root(common_dir).join(format!("{identifier}{MADE_SUFFIX}")));
}

/// What:
///  Removes the record of the object a claim's stage creation made,
/// accepting a record that is already gone.
/// Why:
///   A record is only worth keeping while the claim beside it stands,
/// so a release removes it first:
/// a command killed after that leaves a claim whose stage the next pass decides by the record of its maker,
/// never a record nothing names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await removeStageMadeObject(claim);
/// ```
pub fn remove_made(claim: &Path) -> Result<(), WorktreeCopyError> {
    return remove_file_if_present(made_record_beside_claim(claim).as_path());
}

/// What:
///  Whether the object the record beside `claim` names as the one the stage's creation made stands at `path`.
/// Why:
///   A snapshot rung swaps its finished stage with the destination,
/// so the object the record of the stage's creation made is the worktree
///  afterwards,
/// and that object is the proof that the new worktree received the source's ignored state with the snapshot:
/// nothing is
///  missing there and no copy is owed.
/// The stage name itself is never an answer,
/// because a name and its object are one question here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const placed = readMade(claim)?.object === identityOf(path) && made.container !== path;
/// ```
pub fn the_made_object_stands_at(
    claim: &Path,
    path: &Path,
) -> bool {
    let Some(made) = read_made(claim) else {
        return false;
    };
    if made.container.as_path() == path {
        return false;
    }
    return is_the_recorded_object(path, &made);
}

/// What:
///  Whether the object at the container's name is the one the record names,
/// a link at either name not followed.
/// Why:
///   The record proves what the wrapper made only while that object is still at the name;
/// another object there,
/// a
///  directory a person made,
/// or one moved in from elsewhere,
/// has another identity and is never removed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// identityOfName(container) === made.object
/// ```
pub fn is_the_recorded_object(
    container: &Path,
    made: &MadeObject,
) -> bool {
    let Some(recorded) = made.object else {
        return false;
    };
    return crate::linux_file_and_disk_calls::reading_where_a_worktree_and_its_registration_point::worktree_add_binding_registration_path::path_identity(container)
        == Some(recorded);
}
