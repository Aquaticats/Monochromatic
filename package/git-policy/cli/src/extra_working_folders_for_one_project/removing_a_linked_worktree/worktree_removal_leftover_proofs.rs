//! What:
//!  The small folder that proves a folder is a leftover of a landed worktree,
//!  and the record of what the last look compared it with.
//! Why:
//!  A command whose repository has no leftover folder must pay one failed open and never read a long queue.
//!  The proof therefore lives in a folder of its own,
//!  while the work queue holds only the request for the service.
//!  The record keeps the commit of `main` the last look compared with,
//!  the entry that kept the folder and that entry's stamp,
//!  so a later command queues another look only when `main` moved or that entry changed or went.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const proofs = readLeftoverProofs(commonDir);
//! writeLeftoverProof(commonDir, proof);
//! const changed = blockerChanged(proof);
//! ```

/// Import the directory maker for private state folders.
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_or_folder_the_account_alone_may_read_and_write::create_private_directory_all;
/// Import the writer that publishes a new record whole and the replacer that rewrites one.
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::saving_private_files::write_private_file_unsynced;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::private_storage_replacing_a_record::replace_private_file_unsynced;
/// Import the reader that accepts only a plain record file.
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text;
/// Import the reader of kept directory names.
use crate::names_kept_from_the_earlier_release::moving_kept_files_to_the_new_names::kept_names_in_the_git_directories::path_for_reading;
/// Import the hash that names one folder's proof.
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::file_name_of_one_branch::fnv_hex;
/// Import the hexadecimal bytes encoder and decoder for a blocker path.
use crate::waits_logs_names_and_checksums_used_everywhere::the_fields_of_a_record_with_a_path_as_hexadecimal_bytes::path_bytes_in_records::{
    bytes_of_hex,
    hex_of_bytes,
};
/// Import the hashes that name a folder and derive its identity.
use crate::waits_logs_names_and_checksums_used_everywhere::sha_1_and_sha_256_of_bytes::sha_1_and_sha_256::sha1;
use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::hexadecimal_of_bytes::hexadecimal_of_bytes;
/// Import device,
/// inode and timestamp access for stamps and identity.
use std::os::unix::fs::MetadataExt;
/// Import raw path bytes for the identity hash and blocker paths.
use std::os::unix::ffi::OsStrExt;
/// Import owned and borrowed paths.
use std::path::{
    Path,
    PathBuf,
};

/// Directory under the common Git directory that holds the proofs of leftover folders.
/// Why:
///  A command reads this one small folder and never walks the work queue for any state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PROOF_DIRECTORY = 'monochromatic-git-policy-cli/leftover-folders';
/// ```
const PROOF_DIRECTORY: &str = "monochromatic-git-policy-cli/leftover-folders";

/// First line of every proof record,
/// so a file another writer left there is never read as this program's proof.
const PROOF_MAGIC: &str = "monochromatic-git-policy-cli leftover folder 1";

/// The end of a proof record's own name.
const PROOF_SUFFIX: &str = ".txt";

/// The text that spells an absent value in a proof record.
const ABSENT: &str = "-";

/// What:
///  One entry that kept a leftover folder:
///  its repository-relative path bytes and the stamp of the entry.
/// Why:
///  A later command asks only this one entry whether it changed or went,
///  so a folder that stays because of one file is not walked again after every command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Blocker = { relative: Buffer; stamp: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct LeftoverBlocker {
    /// Repository-relative path bytes of the entry.
    pub(crate) relative: Vec<u8>,
    /// The stamp of that entry at the last look.
    pub(crate) stamp: String,
}

/// What:
///  One leftover folder's proof and the facts its last look recorded.
/// Why:
///  The record is both the provenance a person's folder never has and the answer to whether a command
///  must queue another look.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Proof = { target: string; identity: string; main: string | undefined; blocker: Blocker | undefined };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct LeftoverProof {
    /// The folder's absolute path text.
    pub(crate) target: String,
    /// The digest of the folder's path,
    /// device and inode.
    pub(crate) identity: String,
    /// The commit of `main` the last look compared with,
    /// or nothing when that look could not resolve `main`.
    pub(crate) main: Option<String>,
    /// The entry that kept the folder,
    /// or nothing when no single entry kept it.
    pub(crate) blocker: Option<LeftoverBlocker>,
}

/// What:
///  The identity digest of a folder from its path,
///  device and inode.
///  `String` is forty lowercase hexadecimal digits.
/// Why:
///  The proof and the work item both name the folder by this digest,
///  and the service compares it with the folder's identity at removal time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function leftoverIdentityOf(target: string, device: bigint, inode: bigint): string
/// ```
pub(crate) fn leftover_identity_of(
    target: &Path,
    device: u64,
    inode: u64,
    birth: Option<(i64, u32)>,
) -> String {
    // What: bytes hashed for the identity, starting with a domain word and the path bytes.
    // Why: one folder on one device has one identity, and another path never shares it.
    // The birth time is hashed where the filesystem reports one and left out where it does not,
    // so a record an older wrapper wrote without one keeps its old meaning.
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes = Buffer.concat([Buffer.from('leftover\0'), Buffer.from(target), u64le(device), u64le(inode), ...(birth ? [i64le(birth.seconds), u32le(birth.nanos)] : [])]);
    // ```
    let mut bytes: Vec<u8> = Vec::new();
    bytes.extend_from_slice(b"leftover\0");
    bytes.extend_from_slice(target.as_os_str().as_bytes());
    bytes.extend_from_slice(device.to_le_bytes().as_slice());
    bytes.extend_from_slice(inode.to_le_bytes().as_slice());
    if let Some((seconds, nanos)) = birth {
        bytes.extend_from_slice(seconds.to_le_bytes().as_slice());
        bytes.extend_from_slice(nanos.to_le_bytes().as_slice());
    }
    // What: the digest as lowercase hexadecimal text.
    // Why: a work item's `oid` is written as text and checked for hexadecimal digits.
    // In TS you'd write (pseudocode):
    // ```ts
    // return Buffer.from(sha1(bytes)).toString('hex');
    // ```
    return hexadecimal_of_bytes(sha1(bytes.as_slice()).as_slice());
}

/// What:
///  Whether a recorded identity digest names the folder at `target`,
///  accepting a record an older wrapper wrote without a birth time.
/// Why:
///  A new folder at the same path can reuse the recorded inode number;
///  the birth time tells them apart where the filesystem reports one,
///  and an older digest still names its folder by device and inode alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function leftoverIdentityMatches(recorded: string, target: string): boolean
/// ```
pub(crate) fn leftover_identity_matches(
    recorded: &str,
    target: &Path,
) -> bool {
    let Ok(found) = std::fs::symlink_metadata(target) else {
        return false;
    };
    if !found.is_dir() {
        return false;
    }
    let Ok(identity) =
        crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::identity_of_path(target)
    else {
        return false;
    };
    if identity.device != found.dev() || identity.inode != found.ino() {
        return false;
    }
    return leftover_identity_matches_object(
        recorded,
        target,
        identity.device,
        identity.inode,
        identity.birth,
    );
}

/// What:
///  Whether a recorded identity digest names the object with this device,
///  inode and birth time,
///  accepting a record an older wrapper wrote without a birth time.
/// Why:
///  The service compares the folder the removal is about to open with the recorded one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function leftoverIdentityMatchesObject(recorded: string, target: string, device: bigint, inode: bigint, birth): boolean
/// ```
pub(crate) fn leftover_identity_matches_object(
    recorded: &str,
    target: &Path,
    device: u64,
    inode: u64,
    birth: Option<(i64, u32)>,
) -> bool {
    if recorded == leftover_identity_of(target, device, inode, birth) {
        return true;
    }
    return recorded == leftover_identity_of(target, device, inode, None);
}

/// What:
///  The identity digest of the directory standing at `target`,
///  or nothing when the path is missing,
///  a link or not a directory.
/// Why:
///  A proof names one folder and never another object that took its path later.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function leftoverIdentity(target: string): string | undefined
/// ```
pub(crate) fn leftover_identity(target: &Path) -> Option<String> {
    let found = std::fs::symlink_metadata(target).ok()?;
    if !found.is_dir() {
        return None;
    }
    let identity =
        crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::identity_of_path(target)
            .ok()?;
    if identity.device != found.dev() || identity.inode != found.ino() {
        return None;
    }
    return Some(leftover_identity_of(
        target,
        identity.device,
        identity.inode,
        identity.birth,
    ));
}

/// What:
///  The stamp of one metadata reading:
///  its mode,
///  device,
///  inode,
///  byte size and the modification and change times.
/// Why:
///  A later command compares this one string with the entry's reading then and knows whether it changed or went.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stampOf(meta: Stats): string
/// ```
pub(crate) fn stamp_of(metadata: &std::fs::Metadata) -> String {
    return format!(
        "{:o}:{}:{}:{}:{}.{}:{}.{}",
        metadata.mode(),
        metadata.dev(),
        metadata.ino(),
        metadata.size(),
        metadata.mtime(),
        metadata.mtime_nsec(),
        metadata.ctime(),
        metadata.ctime_nsec()
    );
}

/// What:
///  The stamp of the entry `relative` below `target`,
///  or nothing when that path cannot be read without following a link.
/// Why:
///  The blocker's stamp is one `lstat` of one entry,
///  so a command never walks the folder to decide whether a look is owed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stampOfRelative(target: string, relative: Buffer): string | undefined
/// ```
pub(crate) fn stamp_of_relative(
    target: &Path,
    relative: &[u8],
) -> Option<String> {
    // What: the full path of the entry below the folder.
    // Why: the stamp reads the entry's own metadata without following a link.
    // In TS you'd write (pseudocode):
    // ```ts
    // const path = joinPathBytes(target, relative);
    // ```
    let mut path: PathBuf = target.to_path_buf();
    path.push(std::ffi::OsStr::from_bytes(relative));
    return match std::fs::symlink_metadata(path.as_path()) {
        Ok(found) => Some(stamp_of(&found)),
        Err(_unreadable) => None,
    };
}

/// What:
///  Whether the blocker of `proof` still stands unchanged below `proof.target`.
///  `false` when the proof has no blocker.
/// Why:
///  A blocker that changed or went allows another look;
///  one unchanged means the folder is not walked again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function blockerChanged(proof: Proof): boolean
/// ```
pub(crate) fn blocker_changed(proof: &LeftoverProof) -> bool {
    let Some(blocker) = proof.blocker.as_ref() else {
        return false;
    };
    let target: PathBuf = PathBuf::from(proof.target.as_str());
    // What:     `.starts_with(..)` asks which of the two spellings the stamp has.
    // Why:      A blocker of a failed deletion is compared with its entry and the folder that holds it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const now = stamp.startsWith(HOLDER_MARK) ? stampWithHolder(target, relative) : stampOfRelative(target, relative);
    // ```
    let now: Option<String> = if blocker.stamp.starts_with(WITH_HOLDER_MARK) {
        Some(stamp_with_holder(
            target.as_path(),
            blocker.relative.as_slice(),
        ))
    } else {
        stamp_of_relative(target.as_path(), blocker.relative.as_slice())
    };
    return now.as_deref() != Some(blocker.stamp.as_str());
}

/// What:
///     the stamp of an entry that could not be deleted together with that of the folder holding it.
///     `&[u8]` is the entry's path below `target` as bytes,
///     empty for `target` itself.
/// Why:
///     What keeps an entry from being deleted is its own state or its folder's:
///     a folder without the write bit keeps a file that never changes.
///     A later look waits for either to change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stampWithHolder(target: string, relative: Buffer): string
/// ```
pub(crate) fn stamp_with_holder(
    target: &Path,
    relative: &[u8],
) -> String {
    let mut path: PathBuf = target.to_path_buf();
    if !relative.is_empty() {
        path.push(std::ffi::OsStr::from_bytes(relative));
    }
    // What:     `match` turns facts that could be read into their stamp, and the rest into an empty text.
    // Why:      An entry that went has a different stamp from one that stands.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const entry = lstatOrUndefined(path); const holder = lstatOrUndefined(dirname(path));
    // ```
    let entry: String = match std::fs::symlink_metadata(path.as_path()) {
        Ok(found) => stamp_of(&found),
        Err(_unreadable) => String::new(),
    };
    let holder: String = match path.parent().map(std::fs::symlink_metadata) {
        Some(Ok(found)) => stamp_of(&found),
        _ => String::new(),
    };
    return format!("{WITH_HOLDER_MARK}{entry} {holder}");
}

/// What starts the stamp of a blocker that is compared together with its folder.
const WITH_HOLDER_MARK: &str = "with-holder ";

/// What:
///  The directory that holds one repository's leftover proofs.
/// Why:
///  A reader visits a Git directory this process may not have settled,
///  so the path is spelled through the reader of kept names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const directory = pathForReading(commonDir, PROOF_DIRECTORY);
/// ```
pub(crate) fn proof_directory(common_dir: &Path) -> PathBuf {
    return path_for_reading(common_dir, PROOF_DIRECTORY);
}

/// What:
///  The file one leftover folder's proof is written under.
/// Why:
///  A path is what the proof is about,
///  so its digest is a name two folders never share.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const name = `leftover-${fnvHex(target)}.txt`;
/// ```
fn proof_record_name(target: &str) -> String {
    return format!("leftover-{}{PROOF_SUFFIX}", fnv_hex(target));
}

/// What:
///  The file path of one leftover folder's proof.
/// Why:
///  Both the creator and the service updater name the same file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const path = join(proofDirectory(commonDir), proofRecordName(target));
/// ```
pub(crate) fn proof_path(
    common_dir: &Path,
    target: &str,
) -> PathBuf {
    return proof_directory(common_dir).join(proof_record_name(target));
}

/// What:
///  The proof record's text.
/// Why:
///  Every field is one line,
///  the blocker path is hexadecimal bytes and an absent value is `-`,
///  so the reader never guesses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function encodeProof(proof: Proof): string
/// ```
fn encode_proof(proof: &LeftoverProof) -> String {
    let main: String = match proof.main.clone() {
        Some(main) => main,
        None => String::from(ABSENT),
    };
    let (blocker, stamp): (String, String) = match proof.blocker.as_ref() {
        Some(found) => (hex_of_bytes(found.relative.as_slice()), found.stamp.clone()),
        None => (String::from(ABSENT), String::from(ABSENT)),
    };
    return format!(
        "{PROOF_MAGIC}\nworktree: {}\nidentity: {}\nmain: {main}\nblocker: {blocker}\nstamp: {stamp}\n",
        proof.target, proof.identity
    );
}

/// What:
///  The proof a text holds,
///  or nothing when the text is not one of this program's proof records.
/// Why:
///  A file another writer left in the folder is skipped rather than treated as a folder's proof.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function decodeProof(text: string): Proof | undefined
/// ```
fn decode_proof(text: &str) -> Option<LeftoverProof> {
    let mut lines = text.splitn(7, '\n');
    if lines.next()? != PROOF_MAGIC {
        return None;
    }
    let target: String = lines.next()?.strip_prefix("worktree: ")?.to_owned();
    let identity: String = lines.next()?.strip_prefix("identity: ")?.to_owned();
    let main_line: &str = lines.next()?.strip_prefix("main: ")?;
    let blocker_line: &str = lines.next()?.strip_prefix("blocker: ")?;
    let stamp_line: &str = lines.next()?.strip_prefix("stamp: ")?;
    if identity.is_empty() || target.is_empty() {
        return None;
    }
    let main: Option<String> = match main_line {
        ABSENT => None,
        _ => Some(main_line.to_owned()),
    };
    let blocker: Option<LeftoverBlocker> = if blocker_line == ABSENT {
        None
    } else {
        Some(LeftoverBlocker {
            relative: bytes_of_hex(blocker_line)?,
            stamp: String::from(stamp_line),
        })
    };
    return Some(LeftoverProof {
        target,
        identity,
        main,
        blocker,
    });
}

/// What:
///  Write the proof of one folder into the small proof folder.
///  It is created whole when absent and replaced whole when the service records another look.
/// Why:
///  A kill leaves either no proof or a complete one,
///  and a later command never reads a half-written record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeProof(commonDir: string, proof: Proof): void // throws
/// ```
///
/// # Errors
///
/// The words for a directory or record that could not be written.
pub(crate) fn write_proof(
    common_dir: &Path,
    proof: &LeftoverProof,
) -> Result<(), String> {
    let directory: PathBuf = proof_directory(common_dir);
    if let Err(error) = create_private_directory_all(directory.as_path()) {
        return Err(format!(
            "the folder of leftover proofs cannot be made ({error})"
        ));
    }
    let path: PathBuf = directory.join(proof_record_name(proof.target.as_str()));
    let text: String = encode_proof(proof);
    return match replace_private_file_unsynced(path.as_path(), text.as_bytes()) {
        Ok(()) => Ok(()),
        Err(error) => Err(format!(
            "the proof {} of a leftover folder cannot be written ({error})",
            path.display()
        )),
    };
}

/// What:
///  Create the proof of a folder when no proof for it stands yet,
///  and leave an existing proof as it is.
/// Why:
///  The command that reads a failed removal record writes the proof before taking that record,
///  while a proof a service already updated holds the last look's answer and must not be set back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function createProofIfAbsent(commonDir: string, proof: Proof): void // throws
/// ```
///
/// # Errors
///
/// The words for a directory or record that could not be written.
pub(crate) fn create_proof_if_absent(
    common_dir: &Path,
    proof: &LeftoverProof,
) -> Result<(), String> {
    let directory: PathBuf = proof_directory(common_dir);
    if let Err(error) = create_private_directory_all(directory.as_path()) {
        return Err(format!(
            "the folder of leftover proofs cannot be made ({error})"
        ));
    }
    let path: PathBuf = directory.join(proof_record_name(proof.target.as_str()));
    let text: String = encode_proof(proof);
    return match write_private_file_unsynced(path.as_path(), text.as_bytes()) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => Ok(()),
        Err(error) => Err(format!(
            "the proof {} of a leftover folder cannot be written ({error})",
            path.display()
        )),
    };
}

/// What:
///  Every proof record this repository holds,
///  in name order.
///  `Vec<LeftoverProof>` is the growable list of decoded records.
/// Why:
///  A command reads this one small folder,
///  and an absent folder is one failed open and no work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readProofs(commonDir: string): Proof[]
/// ```
pub(crate) fn read_proofs(common_dir: &Path) -> Vec<LeftoverProof> {
    let Ok(listing) = std::fs::read_dir(proof_directory(common_dir)) else {
        return Vec::new();
    };
    let mut paths: Vec<PathBuf> = Vec::new();
    for entry in listing.flatten() {
        let path: PathBuf = entry.path();
        let is_proof_name: bool = match path.file_name() {
            Some(name) => name.to_string_lossy().ends_with(PROOF_SUFFIX),
            None => false,
        };
        if is_proof_name {
            paths.push(path);
        }
    }
    paths.sort();
    let mut proofs: Vec<LeftoverProof> = Vec::new();
    for path in paths {
        let Ok(text) = read_plain_text(path.as_path()) else {
            continue;
        };
        if let Some(proof) = decode_proof(text.as_str()) {
            proofs.push(proof);
        }
    }
    return proofs;
}

/// What:
///  Remove the proof of one folder,
///  because the folder was removed or is no longer the recorded leftover.
/// Why:
///  A proof that no longer names a leftover must not queue another look.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function removeProof(commonDir: string, target: string): void
/// ```
pub(crate) fn remove_proof(
    common_dir: &Path,
    target: &str,
) {
    let path: PathBuf = proof_path(common_dir, target);
    let _removed: Result<(), std::io::Error> = std::fs::remove_file(path.as_path());
}
