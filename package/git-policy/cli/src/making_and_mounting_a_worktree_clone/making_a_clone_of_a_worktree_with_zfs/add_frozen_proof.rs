//! What:
//!  The frozen proof:
//!  the clone's copied index and every tracked path compared with the capture taken just before the snapshot,
//!  before any byte of the clone is written.
//! Why:
//!  The snapshot is one instant;
//!  a write between the capture and the snapshot moves a file after the capture and before the clone exists,
//!  so only the clone's own bytes can settle it
//!  (`doc/planning/cli-git-zfs-dirty-main-restore-on-rung-1-design.md`,
//!  "The frozen proof":
//!  D1 to D4).
//!  D3 and D4 are the digests step 11 adds:
//!  the bytes of every path the index's stat data cannot vouch for,
//!  and of every path in the racy set,
//!  which is the set a same-tick write can hide in.
//!  A path without a digest is one whose recorded fields are its own and whose tick had moved on,
//!  so D2 is what refuses a write there.
//!  No Git run reads the copied administration:
//!  a Git run there would treat the copied index as its own and could rewrite it and move the copied refs.
//!  A difference names the path and the field,
//!  so a person reads which write refused the add.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! proveTheClone(capture, cloneRoot); // throws with the path and the field
//! ```

use super::add_capture::{
    Capture,
    CapturedEntry,
    CapturedKind,
};
use super::add_capture_tree::{
    FoundFacts,
    PathWalk,
};
use super::add_capture_tree_parallel_walk::{
    walk_paths_through_visitor,
    walk_paths_through_visitor_with_workers,
};
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_read_with_the_reason_it_was_refused::open_regular_file;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_open::open_file_at;
use crate::waits_logs_names_and_checksums_used_everywhere::sha_1_and_sha_256_of_bytes::sha_1_and_sha_256::sha256;
use sha2::Digest as _;
use std::collections::HashMap;
use std::ffi::OsStr;
use std::io::Read as _;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  Prove one clone against one capture.
/// Why:
///  D1 compares the copied index's bytes first,
///  so a staged change or a commit in the window refuses before any file is read,
///  and D2 compares every tracked path's own facts.
///
/// # Errors
/// The clone's index differs,
/// a tracked path's kind,
/// size,
/// times or execute bit differs,
/// or a link's target differs.
pub fn prove_the_clone(
    capture: &Capture,
    clone_root: &Path,
) -> Result<(), String> {
    return prove_the_clone_with_worker_count(capture, clone_root, None);
}

/// What:
///  Prove one clone with the worker count a control names.
/// Why:
///  The controls prove the same clone on one worker and on several and compare the refusals and order.
#[cfg(test)]
pub(super) fn prove_the_clone_with_workers(
    capture: &Capture,
    clone_root: &Path,
    workers: usize,
) -> Result<(), String> {
    return prove_the_clone_with_worker_count(capture, clone_root, Some(workers));
}

/// Prove one clone with an explicit worker count when one is given.
fn prove_the_clone_with_worker_count(
    capture: &Capture,
    clone_root: &Path,
    workers: Option<usize>,
) -> Result<(), String> {
    let index: PathBuf = clone_root.join(".git").join("index");
    let file: std::fs::File = match open_regular_file(index.as_path()) {
        Ok(opened) => opened,
        Err(refusal) => {
            return Err(format!(
                "the clone's copied index cannot be read ({refusal:?}), and the capture recorded {} bytes with SHA-256 {}. Ways forward: this add settles the refused attempt and proves a new snapshot at this slot, or finishes the worktree with Git's own checkout",
                capture.index.size,
                hexadecimal(capture.index.digest.as_slice())
            ));
        }
    };
    let metadata: std::fs::Metadata = match file.metadata() {
        Ok(metadata) => metadata,
        Err(error) => {
            return Err(format!(
                "the clone's copied index cannot be read ({error}), and the capture recorded {} bytes with SHA-256 {}. Ways forward: this add settles the refused attempt and proves a new snapshot at this slot, or finishes the worktree with Git's own checkout",
                capture.index.size,
                hexadecimal(capture.index.digest.as_slice())
            ));
        }
    };
    if metadata.len() != capture.index.size {
        return Err(format!(
            "the clone's copied index differs in its length: the clone holds {} bytes, and the capture recorded {} bytes with SHA-256 {}. Ways forward: this add settles the refused attempt and proves a new snapshot at this slot, or finishes the worktree with Git's own checkout",
            metadata.len(),
            capture.index.size,
            hexadecimal(capture.index.digest.as_slice())
        ));
    }
    let mut bytes: Vec<u8> = Vec::new();
    if let Err(error) = file
        .take(capture.index.size.saturating_add(1))
        .read_to_end(&mut bytes)
    {
        return Err(format!(
            "the clone's copied index cannot be read ({error}), and the capture recorded {} bytes with SHA-256 {}. Ways forward: this add settles the refused attempt and proves a new snapshot at this slot, or finishes the worktree with Git's own checkout",
            capture.index.size,
            hexadecimal(capture.index.digest.as_slice())
        ));
    }
    if bytes.len() as u64 != capture.index.size || sha256(bytes.as_slice()) != capture.index.digest
    {
        return Err(format!(
            "the clone's copied index differs in its length and SHA-256: the clone holds {} bytes with SHA-256 {}, and the capture recorded {} bytes with SHA-256 {}. Ways forward: this add settles the refused attempt and proves a new snapshot at this slot, or finishes the worktree with Git's own checkout",
            bytes.len(),
            hexadecimal(sha256(bytes.as_slice()).as_slice()),
            capture.index.size,
            hexadecimal(capture.index.digest.as_slice())
        ));
    }
    let mut digests: HashMap<Vec<u8>, [u8; 32]> = HashMap::with_capacity(capture.digests.len());
    for digest in &capture.digests {
        if !digests.contains_key(digest.path.as_slice()) {
            digests.insert(digest.path.clone(), digest.digest);
        }
    }
    let walk = ProofWalk {
        digests,
    };
    let entries: Vec<CapturedEntry> = capture.entries.clone();
    let walked = match workers {
        Some(workers) => {
            walk_paths_through_visitor_with_workers(clone_root, entries, walk, workers)
        }
        None => walk_paths_through_visitor(clone_root, entries, walk),
    };
    let _slices: Vec<()> = walked?;
    return Ok(());
}

/// What:
///  The proof's walker:
///  each path's digest looked up by its own path.
/// Why:
///  A lookup by path compares each digested path with its own digest,
///  and does not read the list from its front for every tracked path.
struct ProofWalk {
    digests: HashMap<Vec<u8>, [u8; 32]>,
}

impl PathWalk for ProofWalk {
    type Item = CapturedEntry;
    type Slice = ();
    type Output = ();

    fn path_of<'a>(
        &self,
        entry: &'a Self::Item,
    ) -> &'a [u8] {
        return entry.path.as_slice();
    }

    fn new_slice(&self) -> () {
        return ();
    }

    fn visit(
        &self,
        _slice: &mut (),
        entry: &Self::Item,
        path: &Path,
        found: &FoundFacts,
        parent: Option<&std::fs::File>,
        name: &OsStr,
    ) -> Result<(), String> {
        compare_entry(entry, path, found)?;
        // A folder is missing only above an absent path, which the comparison above has just matched
        // with the capture, and an absent path has no bytes to compare.
        // `let ... else` takes the open folder out, and the `else` part runs when there is none.
        let Some(folder) = parent else {
            return Ok(());
        };
        return compare_digest(&self.digests, entry, found, folder, name, path);
    }

    fn finish(
        &self,
        _slice: (),
    ) -> () {
        return ();
    }
}

/// What:
///  D3 and D4:
///  the bytes of one digested path against the capture's digest.
/// Why:
///  A write in the file's own tick leaves every field of D2 equal,
///  so only the bytes can refuse it,
///  and the refusal names the path.
///  A regular file is read in one linear pass and a link's target bytes are the bytes the capture digested.
///
/// # Errors
/// The file cannot be read,
/// or its digest differs from the captured one.
fn compare_digest(
    digests: &HashMap<Vec<u8>, [u8; 32]>,
    entry: &CapturedEntry,
    found: &FoundFacts,
    parent: &std::fs::File,
    name: &OsStr,
    path: &Path,
) -> Result<(), String> {
    let Some(captured) = digests.get(entry.path.as_slice()) else {
        return Ok(());
    };
    let digest: [u8; 32] = match entry.kind {
        CapturedKind::Regular => digest_the_file(parent, name, path)?,
        CapturedKind::Link => sha256(found.link_target.as_deref().unwrap_or_default()),
        CapturedKind::Absent => return Ok(()),
    };
    if digest == *captured {
        return Ok(());
    }
    return Err(format!(
        "{} differs in its content: the clone holds bytes with SHA-256 {}, and the capture recorded SHA-256 {}. Ways forward: this add settles the refused attempt and proves a new snapshot at this slot, or finishes the worktree with Git's own checkout",
        String::from_utf8_lossy(entry.path.as_slice()),
        hexadecimal(digest.as_slice()),
        hexadecimal(captured.as_slice())
    ));
}

/// The SHA-256 of one regular file's bytes,
/// read in one linear pass with a fixed buffer.
fn digest_the_file(
    parent: &std::fs::File,
    name: &OsStr,
    path: &Path,
) -> Result<[u8; 32], String> {
    let file: std::fs::File = match open_file_at(parent, name) {
        Ok(file) => file,
        Err(error) => {
            return Err(format!(
                "{} cannot be read for its digest ({error})",
                path.display()
            ));
        }
    };
    let mut hasher: sha2::Sha256 = sha2::Sha256::new();
    let mut buffer: [u8; 64 * 1024] = [0; 64 * 1024];
    let mut reader: std::io::BufReader<std::fs::File> = std::io::BufReader::new(file);
    loop {
        let read: usize = match reader.read(&mut buffer) {
            Ok(read) => read,
            Err(error) => {
                return Err(format!(
                    "{} cannot be read for its digest ({error})",
                    path.display()
                ));
            }
        };
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    return Ok(hasher.finalize().into());
}

/// The refusal naming one differing field and both values.
fn difference_refusal(
    shown: &str,
    field: &str,
    got: String,
    wanted: String,
) -> String {
    return format!(
        "{shown} differs in its {field}: the clone holds {got}, and the capture recorded {wanted}. Ways forward: this add settles the refused attempt and proves a new snapshot at this slot, or finishes the worktree with Git's own checkout"
    );
}

/// A person's view of bytes that spells absence as `none`.
fn target_word(bytes: Option<&[u8]>) -> String {
    return match bytes {
        Some(target) => String::from_utf8_lossy(target).into_owned(),
        None => String::from("none"),
    };
}

/// Compare one captured entry with the clone's own facts.
fn compare_entry(
    entry: &CapturedEntry,
    _path: &Path,
    found: &FoundFacts,
) -> Result<(), String> {
    let shown: String = String::from_utf8_lossy(entry.path.as_slice()).into_owned();
    if found.kind.word() != entry.kind.word() {
        return Err(difference_refusal(
            shown.as_str(),
            "kind",
            String::from(found.kind.word()),
            String::from(entry.kind.word()),
        ));
    }
    if entry.kind == CapturedKind::Absent {
        return Ok(());
    }
    let pairs: [(&str, String, String); 4] = [
        ("size", found.size.to_string(), entry.size.to_string()),
        (
            "modification time",
            format!("{}.{}", found.mtime.0, found.mtime.1),
            format!("{}.{}", entry.mtime.0, entry.mtime.1),
        ),
        (
            "change time",
            format!("{}.{}", found.ctime.0, found.ctime.1),
            format!("{}.{}", entry.ctime.0, entry.ctime.1),
        ),
        (
            "execute bit",
            u8::from(found.executable).to_string(),
            u8::from(entry.executable).to_string(),
        ),
    ];
    for (field, got, wanted) in pairs {
        if got != wanted {
            return Err(difference_refusal(shown.as_str(), field, got, wanted));
        }
    }
    if entry.kind == CapturedKind::Link
        && found.link_target.as_deref() != entry.link_target.as_deref()
    {
        return Err(difference_refusal(
            shown.as_str(),
            "link target",
            target_word(found.link_target.as_deref()),
            target_word(entry.link_target.as_deref()),
        ));
    }
    return Ok(());
}

/// Bytes as the person reads them in a proof's refusal.
fn hexadecimal(bytes: &[u8]) -> String {
    return crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_encoding::bytes_as_hexadecimal(bytes);
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "add_frozen_proof_tests.rs"]
mod tests;
