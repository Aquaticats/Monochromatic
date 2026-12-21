//! What:
//!  What a rewrite of one index file is told beyond its paths,
//!  how the rewrite ended,
//!  the repository's hash length that goes into those options,
//!  and the bounded index read shared with the worktree fill.
//! Why:
//!  The lock decides how the index is protected from a Git command that writes it,
//!  the reference trees decide which entries Git recorded for the files the copy was made from,
//!  and the hash length decides how an index with an all-zero checksum is read.
//!  A caller that must not go on after a failed refresh reads the status rather than the sentence.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const options: RefreshOptions = { lock: 'acquire', references: [], hashLength: repositoryHashLength(gitDir) };
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::{
    SMALL_FILE_LIMIT,
    read_plain_file,
};
use std::path::{
    Path,
    PathBuf,
};

/// Keep the index reader's existing bound.
/// The largest index measured on 2026-11-09 held 3,097,973 bytes in a linked worktree.
/// This leaves room for repositories several hundred times larger.
/// The merge pass uses the same bound in `merge_second_pass_worktree_watch_index.rs`.
const INDEX_FILE_LIMIT: u64 = 1 << 30;

/// What:
///  Read a worktree index from a plain file within the refresh limit.
/// Why:
///  A replaced index must never redirect a fill or block it waiting for a pipe writer.
///  The reader checks the open handle and also bounds a file that grows during the read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const readWorktreeIndex = (path) => readPlainFile(path, INDEX_FILE_LIMIT);
/// ```
pub(crate) fn read_worktree_index(path: &Path) -> std::io::Result<Vec<u8>> {
    return read_plain_file(path, INDEX_FILE_LIMIT);
}

/// What:
///  How the rewrite of one index file is protected from a Git command that writes the same index.
///  `Arc<str>` shares the token of the migration whose lock is already held,
///  because a rewrite that runs as a job of the blocking pool must own what it reads.
/// Why:
///   Git replaces an index through `index.lock`.
/// A rewrite that runs by itself takes that lock,
/// as Git does,
/// before it reads the index and holds it until the new index is in place.
/// The migration already holds the lock of every index
///  while it completes the new checkout,
/// so its rewrite uses the held lock instead of creating one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type IndexLock = { kind: 'acquire' } | { kind: 'held'; token: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum IndexLock {
    /// Create `index.lock` for the duration of the rewrite and remove it after.
    Acquire,
    /// `index.lock` holds this token already;
    /// leave it in place for its owner to release.
    Held(std::sync::Arc<str>),
}

/// What:
///  What a rewrite of one index file is told beyond the paths.
///  `&'a [PathBuf]` borrows the list of trees.
/// Why:
///   The lock decides how the index is protected,
/// the references decide which entries Git recorded for the files the copy was made from,
/// and the hash length (read from the repository's configuration) decides how an index with an
///  all-zero checksum is read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RefreshOptions = { lock: IndexLock; references: string[]; hashLength?: number };
/// ```
#[derive(Clone, Debug)]
pub struct RefreshOptions<'a> {
    /// How the index is locked while it is rewritten.
    pub lock: IndexLock,
    /// Trees whose files the index may describe (the tree the copy was made from).
    /// An entry is refreshed only if the file in one of them still has the stat fields the entry records;
    /// empty means every entry may be refreshed.
    pub references: &'a [PathBuf],
    /// The repository's hash length in bytes,
    /// when known.
    pub hash_length: Option<usize>,
}

/// How a refresh ended,
/// apart from the words that describe it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RefreshStatus {
    /// The new index was installed.
    Refreshed,
    /// There is no index file,
    /// which is nothing to refresh and no failure.
    NoIndex,
    /// The index was left as it was,
    /// for the reason in the line.
    Skipped,
}

/// A refresh's line for the person and its status for the caller.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RefreshReport {
    /// The one-line report.
    pub line: String,
    /// How it ended.
    pub status: RefreshStatus,
}

/// What:
///  The repository's hash length in bytes from its configuration file:
/// 32 when `extensions.objectformat` is `sha256`,
///  20 when the file has no such setting,
/// nothing when the file cannot be read.
/// Why:
///   An index does not say which hash it uses;
/// the configuration does.
/// The reading is the plain `[section]` and `key = value` grammar,
/// case-insensitive for section and key names,
/// without includes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function repositoryHashLength(gitDirectory: string): 20 | 32 | undefined;
/// ```
pub fn repository_hash_length(git_directory: &Path) -> Option<usize> {
    let text: String = String::from_utf8_lossy(
        read_plain_file(&git_directory.join("config"), SMALL_FILE_LIMIT)
            .ok()?
            .as_slice(),
    )
    .into_owned();
    let mut in_extensions: bool = false;
    for raw in text.lines() {
        let line: &str = raw.trim();
        if let Some(header) = line.strip_prefix('[') {
            in_extensions = match header.split(']').next() {
                Some(name) => name.trim().eq_ignore_ascii_case("extensions"),
                None => false,
            };
            continue;
        }
        if !in_extensions {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        if key.trim().eq_ignore_ascii_case("objectformat")
            && value.trim().eq_ignore_ascii_case("sha256")
        {
            return Some(32);
        }
    }
    return Some(20);
}

/// What:
///  Fingerprint a copied index by the staged data that must survive a rollback.
/// Why:
///  A status refresh rewrites cached stat fields even for an untouched tree.
///  The mode in the middle of those fields is staged data. Keep it, the object
///  ids, paths, merge stages, extended flags and every non-cache extension.
///  Unknown formats use their exact bytes, so a bad index cannot earn a match
///  by losing the parts we cannot interpret.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const bytes = readPlainAt(folder, name, indexLimit);
/// return digest(indexWithoutRebuildableFields(bytes) ?? bytes);
/// ```
pub(crate) fn copied_index_proof(
    folder: &std::fs::File,
    name: &Path,
) -> std::io::Result<(bool, [u8; 32])> {
    // Read a single component under the same open directory as the tree walk.
    let bytes = crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_file_at(
        folder,
        name,
        INDEX_FILE_LIMIT,
    )?;
    // The checksum kind and retained bytes distinguish the two object formats.
    let normalized = index_without_refresh_data(&bytes);
    let digest = crate::waits_logs_names_and_checksums_used_everywhere::sha_1_and_sha_256_of_bytes::sha_1_and_sha_256::sha256(
        normalized.as_deref().unwrap_or(&bytes),
    );
    return Ok((normalized.is_some(), digest));
}

/// What:
///  Keep Git's entry representation except the rebuildable stat and cache data.
/// Why:
///  Only normalize a known index layout with an unambiguous checksum length.
///  Split and sparse indexes can give entries a different meaning, so they
///  take the same exact-byte fallback as a malformed index.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (!understood(index)) return undefined;
/// return concat(header, ...stagedEntries, ...extensionsToKeep);
/// ```
fn index_without_refresh_data(bytes: &[u8]) -> Option<Vec<u8>> {
    // Use the same layout, checksum checks and extension policy as an index refresh.
    use super::subvolume_index_bytes as layout;
    if !bytes.starts_with(b"DIRC") || !(2..=4).contains(&layout::be32(bytes, 4)?) {
        return None;
    }
    let (hash_length, _) = layout::checksum_kind(bytes, None).ok()?;
    let (entries, end) = layout::walk_entries(bytes, hash_length)?;
    // Discriminate a normalized representation from any ordinary DIRC file.
    let mut kept = b"staged-index\0".to_vec();
    kept.extend_from_slice(&u64::try_from(hash_length).ok()?.to_le_bytes());
    let mut cursor = 0;
    for entry in entries {
        // Copy the header or the previous entry's remaining fields, then the
        // mode. Git's object id follows the fixed stat area.
        kept.extend_from_slice(bytes.get(cursor..entry.start)?);
        kept.extend_from_slice(&entry.mode.to_be_bytes());
        cursor = entry.start.checked_add(layout::STAT)?;
    }
    kept.extend_from_slice(bytes.get(cursor..end)?);
    let limit = bytes.len().checked_sub(hash_length)?;
    cursor = end;
    while cursor < limit {
        // An extension starts with a four-byte signature and a big-endian size.
        let signature_end = cursor.checked_add(4)?;
        let signature = bytes.get(cursor..signature_end)?;
        let size = usize::try_from(layout::be32(bytes, signature_end)?).ok()?;
        let next = signature_end.checked_add(4)?.checked_add(size)?;
        if next > limit || layout::is_listed(layout::DECLINED, signature) {
            return None;
        }
        if !layout::is_listed(layout::DROPPED, signature) {
            kept.extend_from_slice(bytes.get(cursor..next)?);
        }
        cursor = next;
    }
    return Some(kept);
}
