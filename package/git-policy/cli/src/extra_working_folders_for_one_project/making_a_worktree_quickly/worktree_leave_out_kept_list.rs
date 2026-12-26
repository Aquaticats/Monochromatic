//! What:
//!  The list of folders a full walk found to leave out of a new worktree,
//!  kept with the snapshot it was made from and a proof of each folder's identity.
//! Why:
//!  A later add reads the list and only walks what changed since that snapshot,
//!  so the list has to say exactly which snapshot and which rules it belongs to,
//!  and a read that does not fit must refuse the whole list rather than use part of it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const list = { snapshot, rulesVersion, foldersWalked, entries: [{ relative, checkout, identity }] };
//! writeAtomically(path, encode(list));
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_file;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::random_names::random_uuid;
use crate::waits_logs_names_and_checksums_used_everywhere::sha_1_and_sha_256_of_bytes::sha_1_and_sha_256::sha256;
use std::io::Write as _;
use std::path::{
    Path,
    PathBuf,
};

/// The version of the leave-out rules the list was made under.
/// Why:
///  Changing a name rule or the checkout rule without bumping this would let an add
///  reuse decisions another rule set made.
pub const LEAVE_OUT_RULES_VERSION: u32 = 1;

/// The bytes that begin a list file.
const MAGIC: &[u8; 8] = b"MGLVOUT1";

/// The suffix of a list file beside one slot's binding record,
/// followed by the snapshot's GUID and creation transaction group.
pub(crate) const LEAVE_OUT_LIST_SUFFIX: &str = ".leave-out-list";

/// The file name of one add's list beside its slot's binding record.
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

/// The largest list file read whole.
/// Why:
///  The design measured 5,253,551 bytes for 66,562 folder records;
///  a left-out list is smaller than that,
/// and 8 MiB leaves room for more folders.
const MAXIMUM_LIST_BYTES: usize = 8 * 1024 * 1024;

/// The largest path one record holds.
/// Why:
///  OpenZFS's `MAXPATHLEN` is 4096 bytes and a repository path is shorter than a ZFS path.
const MAXIMUM_PATH_BYTES: usize = 4096;

/// The checksum's byte count.
const CHECKSUM_BYTES: usize = 32;

/// The fixed fields before the records:
/// magic,
/// rules version,
/// GUID,
/// creation transaction,
/// folders walked,
/// the walk's milliseconds,
/// the second the walk finished,
/// the digest of the tracked directories,
/// and record count.
const HEADER_BYTES: usize = 8 + 4 + 8 + 8 + 8 + 8 + 8 + 8 + 4;

/// The identity of the snapshot a list was made from.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SnapshotIdentity {
    /// The dataset or snapshot's GUID.
    pub guid: u64,
    /// The transaction group that created the snapshot.
    pub creation_txg: u64,
}

/// What proves an object is the one a record names.
/// Why:
///  A ZFS object number alone can be handed out again after its object is freed;
///  the generation and mode tell a reused number from the same folder.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ObjectIdentity {
    /// The filesystem's object number,
    /// the inode number on a plain filesystem.
    pub object: u64,
    /// The generation the object was created or reused with.
    pub generation: u64,
    /// The mode bits whose file type tells a folder from a file or link.
    pub mode: u32,
}

/// A digest of the index-tracked directory set,
/// independent of how the set was iterated.
pub(crate) fn tracked_dirs_digest(tracked: &std::collections::HashSet<Vec<u8>>) -> u64 {
    let mut sorted: Vec<&Vec<u8>> = tracked.iter().collect();
    sorted.sort();
    let mut digest: u64 = 0xcbf2_9ce4_8422_2325;
    for path in sorted {
        digest ^= path.len() as u64;
        digest = digest.wrapping_mul(0x0000_0100_0000_01b3);
        for byte in path {
            digest ^= u64::from(*byte);
            digest = digest.wrapping_mul(0x0000_0100_0000_01b3);
        }
    }
    return digest;
}

/// The mode bits whose file type says whether an object is a folder.
/// Why:
///  A renamed or created object's identity carries its mode,
/// so the change set says whether it is a folder.
pub fn mode_is_folder(mode: u32) -> bool {
    return (mode & (libc::S_IFMT as u32)) == (libc::S_IFDIR as u32);
}

/// One folder a full walk leaves out,
/// with its identity in the list's snapshot.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct KeptLeftOut {
    /// Its path below the checkout root,
    /// as exact bytes.
    pub relative: Vec<u8>,
    /// Whether it is another checkout.
    pub checkout: bool,
    /// What proves it is the same folder in the list's snapshot.
    pub identity: ObjectIdentity,
}

/// The kept list of one snapshot.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct KeptList {
    /// The snapshot the walk read.
    pub snapshot: SnapshotIdentity,
    /// The leave-out rules the walk applied.
    pub rules_version: u32,
    /// How many folders that walk listed,
    /// the count the change path is weighed against.
    pub folders_walked: u64,
    /// How long the full walk that made this list took,
    /// in milliseconds.
    /// The next add gives up asking the pool when asking has passed a share of it.
    pub walk_ms: u64,
    /// The Unix second when the walk finished,
    /// so a later add can record how old the list it followed was.
    pub walked_at_seconds: u64,
    /// A digest of the index-tracked directories the walk read,
    /// so a later add can tell that the tracked paths changed.
    pub tracked_dirs_digest: u64,
    /// The folders it found to leave out,
    /// sorted by path.
    pub entries: Vec<KeptLeftOut>,
}

/// Which bytes a serialized field occupies.
struct Reader<'a> {
    /// The bytes left to read.
    bytes: &'a [u8],
}

impl<'a> Reader<'a> {
    /// Take `count` bytes from the front,
    /// or say the file is too short.
    fn take(
        &mut self,
        count: usize,
    ) -> Result<&'a [u8], String> {
        if self.bytes.len() < count {
            return Err(String::from(
                "the kept list ends before its declared fields do",
            ));
        }
        let (front, rest) = self.bytes.split_at(count);
        self.bytes = rest;
        return Ok(front);
    }

    /// Read a big-endian `u32`.
    fn u32(&mut self) -> Result<u32, String> {
        let field: &[u8] = self.take(4)?;
        return Ok(u32::from_be_bytes([field[0], field[1], field[2], field[3]]));
    }

    /// Read a big-endian `u64`.
    fn u64(&mut self) -> Result<u64, String> {
        let field: &[u8] = self.take(8)?;
        return Ok(u64::from_be_bytes([
            field[0], field[1], field[2], field[3], field[4], field[5], field[6], field[7],
        ]));
    }
}

/// Append a big-endian `u32`.
fn put_u32(
    bytes: &mut Vec<u8>,
    value: u32,
) {
    bytes.extend_from_slice(value.to_be_bytes().as_slice());
}

/// Append a big-endian `u64`.
fn put_u64(
    bytes: &mut Vec<u8>,
    value: u64,
) {
    bytes.extend_from_slice(value.to_be_bytes().as_slice());
}

/// Encode a list into its file bytes,
/// or refuse it when a field does not fit.
///
/// # Errors
/// A path is empty,
/// too long,
/// absolute or holds a parent or empty component;
/// entries are not strictly sorted by path;
/// one entry lies below another;
/// or the whole file would pass the size bound.
pub fn encode_kept_list(list: &KeptList) -> Result<Vec<u8>, String> {
    let count: u32 = match u32::try_from(list.entries.len()) {
        Ok(fits) => fits,
        Err(_too_many) => {
            return Err(String::from(
                "the kept list has more folders than its count field holds",
            ));
        }
    };
    let mut bytes: Vec<u8> = Vec::new();
    bytes.extend_from_slice(MAGIC.as_slice());
    put_u32(&mut bytes, list.rules_version);
    put_u64(&mut bytes, list.snapshot.guid);
    put_u64(&mut bytes, list.snapshot.creation_txg);
    put_u64(&mut bytes, list.folders_walked);
    put_u64(&mut bytes, list.walk_ms);
    put_u64(&mut bytes, list.walked_at_seconds);
    put_u64(&mut bytes, list.tracked_dirs_digest);
    put_u32(&mut bytes, count);
    let mut previous: Option<&[u8]> = None;
    for entry in &list.entries {
        check_relative_path(entry.relative.as_slice())?;
        if let Some(before) = previous {
            if before >= entry.relative.as_slice() {
                return Err(String::from(
                    "the kept list's folders are not strictly sorted by path",
                ));
            }
            if entry.relative.starts_with(before) && entry.relative.get(before.len()) == Some(&b'/')
            {
                return Err(String::from(
                    "the kept list holds a folder below another folder it leaves out",
                ));
            }
        }
        previous = Some(entry.relative.as_slice());
        let length: u16 = match u16::try_from(entry.relative.len()) {
            Ok(fits) => fits,
            Err(_too_long) => return Err(String::from("a kept path is too long for its record")),
        };
        put_u32(&mut bytes, u32::from(length));
        bytes.push(u8::from(entry.checkout));
        put_u64(&mut bytes, entry.identity.object);
        put_u64(&mut bytes, entry.identity.generation);
        put_u32(&mut bytes, entry.identity.mode);
        bytes.extend_from_slice(entry.relative.as_slice());
        if bytes.len() + CHECKSUM_BYTES > MAXIMUM_LIST_BYTES {
            return Err(String::from(
                "the kept list is larger than the size it may take",
            ));
        }
    }
    let checksum: [u8; 32] = sha256(bytes.as_slice());
    bytes.extend_from_slice(checksum.as_slice());
    if bytes.len() > MAXIMUM_LIST_BYTES {
        return Err(String::from(
            "the kept list is larger than the size it may take",
        ));
    }
    return Ok(bytes);
}

/// Whether a relative path is one a kept list may hold.
fn check_relative_path(path: &[u8]) -> Result<(), String> {
    if path.is_empty() {
        return Err(String::from("a kept path is empty"));
    }
    if path.len() > MAXIMUM_PATH_BYTES {
        return Err(String::from("a kept path is longer than a path may be"));
    }
    if path[0] == b'/' || path.contains(&0) {
        return Err(String::from("a kept path is absolute or holds a zero byte"));
    }
    for component in path.split(|byte| return *byte == b'/') {
        if component.is_empty() || component == b"." || component == b".." {
            return Err(String::from(
                "a kept path holds an empty or parent component",
            ));
        }
    }
    return Ok(());
}

/// Decode a whole file,
/// or refuse it whole.
/// Why:
///  Any bad field,
/// checksum,
/// bound or ordering refuses the list,
/// so no caller sees part of one.
///
/// # Errors
/// The bytes exceed the size bound,
/// are too short,
/// fail the checksum,
/// have another magic or version,
/// or hold an invalid record.
pub fn decode_kept_list(bytes: &[u8]) -> Result<KeptList, String> {
    if bytes.len() > MAXIMUM_LIST_BYTES {
        return Err(String::from(
            "the kept list is larger than the size it may take",
        ));
    }
    if bytes.len() < HEADER_BYTES + CHECKSUM_BYTES {
        return Err(String::from("the kept list is too short to hold a header"));
    }
    let body_length: usize = bytes.len() - CHECKSUM_BYTES;
    let (body, recorded_checksum) = bytes.split_at(body_length);
    let computed: [u8; 32] = sha256(body);
    if computed.as_slice() != recorded_checksum {
        return Err(String::from(
            "the kept list's checksum does not match its bytes",
        ));
    }
    let mut reader: Reader<'_> = Reader {
        bytes: body,
    };
    let _magic: &[u8] = reader.take(8)?;
    if _magic != MAGIC.as_slice() {
        return Err(String::from("the file is not a kept leave-out list"));
    }
    let rules_version: u32 = reader.u32()?;
    let guid: u64 = reader.u64()?;
    let creation_txg: u64 = reader.u64()?;
    let folders_walked: u64 = reader.u64()?;
    let walk_ms: u64 = reader.u64()?;
    let walked_at_seconds: u64 = reader.u64()?;
    let tracked_dirs_digest: u64 = reader.u64()?;
    let count: usize = reader.u32()? as usize;
    let mut entries: Vec<KeptLeftOut> = Vec::new();
    let mut previous: Option<Vec<u8>> = None;
    for _index in 0..count {
        let length: usize = reader.u32()? as usize;
        if length == 0 || length > MAXIMUM_PATH_BYTES {
            return Err(String::from("a kept path record has an invalid length"));
        }
        let checkout_byte: &[u8] = reader.take(1)?;
        let checkout: bool = match checkout_byte[0] {
            0 => false,
            1 => true,
            _other => {
                return Err(String::from(
                    "a kept record's checkout flag is neither zero nor one",
                ));
            }
        };
        let object: u64 = reader.u64()?;
        let generation: u64 = reader.u64()?;
        let mode: u32 = reader.u32()?;
        let relative: Vec<u8> = reader.take(length)?.to_vec();
        check_relative_path(relative.as_slice())?;
        if let Some(before) = previous.as_deref() {
            if before >= relative.as_slice() {
                return Err(String::from(
                    "the kept list's folders are not strictly sorted by path",
                ));
            }
            if relative.starts_with(before) && relative.get(before.len()) == Some(&b'/') {
                return Err(String::from(
                    "the kept list holds a folder below another folder it leaves out",
                ));
            }
        }
        previous = Some(relative.clone());
        entries.push(KeptLeftOut {
            relative,
            checkout,
            identity: ObjectIdentity {
                object,
                generation,
                mode,
            },
        });
    }
    if !reader.bytes.is_empty() {
        return Err(String::from("the kept list has bytes past its last record"));
    }
    let _rules: u32 = rules_version;
    return Ok(KeptList {
        snapshot: SnapshotIdentity {
            guid,
            creation_txg,
        },
        rules_version,
        folders_walked,
        walk_ms,
        walked_at_seconds,
        tracked_dirs_digest,
        entries,
    });
}

/// Write a list to `path` through a temporary file and one rename,
/// or write nothing.
/// Why:
///  A kill or a failed write leaves the previous list in place,
/// never half of this one.
///
/// # Errors
/// The list does not fit,
/// the temporary file cannot be written,
/// or the rename fails.
pub fn write_kept_list_atomically(
    path: &Path,
    list: &KeptList,
) -> Result<(), String> {
    return write_kept_list_atomically_with(path, list, &mut || {});
}

/// Write a list to `path` through a temporary file and one rename,
/// calling `after_write` after the temporary file is written and before the rename,
/// or write nothing.
///
/// # Errors
/// The list does not fit,
/// the temporary file cannot be written,
/// or the rename fails.
pub(crate) fn write_kept_list_atomically_with(
    path: &Path,
    list: &KeptList,
    after_write: &mut dyn FnMut(),
) -> Result<(), String> {
    let bytes: Vec<u8> = encode_kept_list(list)?;
    let parent: &Path = match path.parent() {
        Some(folder) => folder,
        None => return Err(String::from("the kept list path has no parent folder")),
    };
    let unique: String = match random_uuid() {
        Ok(name) => name.replace('-', ""),
        Err(error) => {
            return Err(format!(
                "no temporary name for the kept list could be made ({})",
                error.0
            ));
        }
    };
    let temporary: PathBuf = parent.join(format!(".cli-git-leave-out-list-{unique}"));
    let written: std::io::Result<()> = (|| {
        let mut file: std::fs::File = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(temporary.as_path())?;
        file.write_all(bytes.as_slice())?;
        return Ok(());
    })();
    if let Err(error) = written {
        let _ignored: std::io::Result<()> = std::fs::remove_file(temporary.as_path());
        return Err(format!("the kept list cannot be written ({error})"));
    }
    after_write();
    if let Err(error) = std::fs::rename(temporary.as_path(), path) {
        let _ignored: std::io::Result<()> = std::fs::remove_file(temporary.as_path());
        return Err(format!(
            "the kept list cannot be renamed into place ({error})"
        ));
    }
    return Ok(());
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

/// Read a list from `path`,
/// refusing it whole when it does not fit.
///
/// # Errors
/// The file cannot be read or does not hold a valid kept list.
pub fn read_kept_list(path: &Path) -> Result<KeptList, String> {
    let metadata: std::fs::Metadata = match std::fs::metadata(path) {
        Ok(found) => found,
        Err(error) => return Err(format!("the kept list cannot be read ({error})")),
    };
    if metadata.len() > MAXIMUM_LIST_BYTES as u64 {
        return Err(String::from(
            "the kept list is larger than the size it may take",
        ));
    }
    let bytes: Vec<u8> = match read_plain_file(path, MAXIMUM_LIST_BYTES as u64) {
        Ok(found) => found,
        Err(error) => return Err(format!("the kept list cannot be read ({error})")),
    };
    return decode_kept_list(bytes.as_slice());
}
