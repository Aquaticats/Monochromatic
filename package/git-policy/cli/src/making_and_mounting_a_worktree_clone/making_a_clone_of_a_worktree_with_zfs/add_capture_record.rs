//! What:
//!  The capture's own record grammar:
//!  its bytes in the grammar's order,
//!  a reader that refuses every shape it did not write,
//!  and the owner check that reader makes.
//! Why:
//!  A resume after a kill proves the clone against the capture only if the capture outlives the process,
//!  so it is a durable record of its own beside the binding
//!  (`doc/planning/cli-git-zfs-dirty-main-restore-on-rung-1-design.md`,
//!  "What 'the captured source' is").
//!  It is keyed by the add's nonce as well as its slot,
//!  so a capture another add left is never read as this one's.
//!  The widths its bound rests on are `add_capture_record_bound.rs`'s and the
//!  fields its reader refuses are `add_capture_record_fields.rs`'s,
//!  so this file is the order the writer puts its lines in and the reader's count and order,
//!  which are the writer's own.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const text = encodeCapture(capture); // the header and one line per entry
//! const capture = parseCapture(text); // throws with the line it refused
//! ```

use super::add_capture::{
    Capture,
    CapturedDigest,
    CapturedEntry,
    CapturedIndex,
    MAXIMUM_PATH_BYTES,
    digest_words,
    entry_words,
};
use super::add_capture_record_fields::{
    CaptureParseRefusal,
    commit_named,
    decimal_named,
    digest_named,
    hexadecimal_bytes_named,
    parse_digest,
    parse_entry,
    time_named,
};
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_capture_record_bound::CAPTURE_FIXED_KEYS;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_capture_record_bound::CAPTURE_HEADER;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_encoding::bytes_as_hexadecimal;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
use std::io::Read as _;
use std::os::unix::fs::MetadataExt as _;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  A capture's bytes,
///  in the grammar's order.
/// Why:
///  The writer puts every fixed key on its line and one line per entry,
///  so the reader's count and order are the writer's own.
pub fn encode_capture(capture: &Capture) -> Vec<u8> {
    let mut text: String = String::from(CAPTURE_HEADER);
    text.push('\n');
    text.push_str(format!("nonce={}\n", capture.nonce.as_str()).as_str());
    text.push_str(
        format!(
            "repository={}\n",
            bytes_as_hexadecimal(capture.repository.as_slice())
        )
        .as_str(),
    );
    text.push_str(
        format!(
            "source={}\n",
            bytes_as_hexadecimal(capture.source.as_slice())
        )
        .as_str(),
    );
    text.push_str(format!("checkoutGuid={}\n", capture.checkout_guid.file_name()).as_str());
    text.push_str(format!("indexSize={}\n", capture.index.size).as_str());
    text.push_str(
        format!(
            "indexMtime={}.{}\n",
            capture.index.mtime.0, capture.index.mtime.1
        )
        .as_str(),
    );
    text.push_str(
        format!(
            "indexDigest={}\n",
            bytes_as_hexadecimal(capture.index.digest.as_slice())
        )
        .as_str(),
    );
    text.push_str(format!("head={}\n", commit_word(capture.head.as_str())).as_str());
    text.push_str(format!("sourceHead={}\n", commit_word(capture.source_head.as_str())).as_str());
    text.push_str(format!("entries={}\n", capture.entries.len()).as_str());
    text.push_str(format!("digests={}\n", capture.digests.len()).as_str());
    for entry in &capture.entries {
        text.push_str(format!("entry={}\n", entry_words(entry)).as_str());
    }
    for digest in &capture.digests {
        text.push_str(format!("digest={}\n", digest_words(digest)).as_str());
    }
    return text.into_bytes();
}

/// One commit's word:
/// its hexadecimal name,
/// or `-` when the branch is unborn.
fn commit_word(commit: &str) -> &str {
    return if commit.is_empty() { "-" } else { commit };
}

/// What:
///  Read one capture's bytes.
/// Why:
///  A record whose count disagrees with its lines,
///  whose keys arrive out of order or twice,
///  or whose values do not fit their types is damage or a later grammar,
///  and neither is read under this one.
///
/// # Errors
/// The header,
/// a key,
/// a value or the count does not fit the grammar.
pub fn parse_capture(text: &str) -> Result<Capture, CaptureParseRefusal> {
    let mut lines = text.lines();
    match lines.next() {
        Some(first) if first == CAPTURE_HEADER => {}
        Some(first) => {
            return Err(format!(
                "the capture's first line is `{first}`, and this grammar's is `{CAPTURE_HEADER}`"
            ));
        }
        None => return Err(String::from("the capture is empty")),
    }
    let mut values: Vec<&str> = Vec::with_capacity(CAPTURE_FIXED_KEYS.len());
    for key in CAPTURE_FIXED_KEYS {
        let Some(line) = lines.next() else {
            return Err(format!("the capture ends before `{key}=`"));
        };
        let word: Option<&str> = if let Some(rest) = line.strip_prefix(key) {
            rest.strip_prefix('=')
        } else {
            None
        };
        match word {
            Some(found) => values.push(found),
            None => return Err(format!("the capture holds `{line}` where `{key}=` belongs")),
        }
    }
    let nonce: RequestNonce = match RequestNonce::parse(values[0]) {
        Ok(nonce) => nonce,
        Err(refusal) => {
            return Err(format!(
                "the capture's nonce is not 32 lowercase hexadecimal digits ({refusal:?})"
            ));
        }
    };
    let repository: Vec<u8> = hexadecimal_bytes_named(values[1], "repository", MAXIMUM_PATH_BYTES)?;
    let source: Vec<u8> = hexadecimal_bytes_named(values[2], "source", MAXIMUM_PATH_BYTES)?;
    let checkout_guid: DatasetGuid = match DatasetGuid::parse(values[3]) {
        Ok(guid) => guid,
        Err(refusal) => {
            return Err(format!(
                "the capture's checkout dataset GUID is not canonical decimal ({refusal:?})"
            ));
        }
    };
    let index_size: u64 = decimal_named(values[4], "indexSize")?;
    let index_mtime: (i64, u32) = time_named(values[5], "indexMtime")?;
    let digest: [u8; 32] = digest_named(values[6])?;
    let head: String = commit_named(values[7], "head")?;
    let source_head: String = commit_named(values[8], "sourceHead")?;
    let count: usize = match usize::try_from(decimal_named(values[9], "entries")?) {
        Ok(parsed) => parsed,
        Err(_overflow) => {
            return Err(String::from(
                "the capture's entry count does not fit this machine",
            ));
        }
    };
    let digest_count: usize = match usize::try_from(decimal_named(values[10], "digests")?) {
        Ok(parsed) => parsed,
        Err(_overflow) => {
            return Err(String::from(
                "the capture's digest count does not fit this machine",
            ));
        }
    };
    let mut entries: Vec<CapturedEntry> = Vec::with_capacity(count.min(1 << 16));
    for _ in 0..count {
        let Some(line) = lines.next() else {
            return Err(format!(
                "the capture says entries={count} and holds fewer entry lines"
            ));
        };
        let Some(words) = line.strip_prefix("entry=") else {
            return Err(format!("the capture holds `{line}` where `entry=` belongs"));
        };
        entries.push(parse_entry(words)?);
    }
    let mut digests: Vec<CapturedDigest> = Vec::with_capacity(digest_count.min(1 << 16));
    for _ in 0..digest_count {
        let Some(line) = lines.next() else {
            return Err(format!(
                "the capture says digests={digest_count} and holds fewer digest lines"
            ));
        };
        let Some(words) = line.strip_prefix("digest=") else {
            return Err(format!(
                "the capture holds `{line}` where `digest=` belongs"
            ));
        };
        digests.push(parse_digest(words)?);
    }
    if let Some(extra) = lines.next() {
        return Err(format!(
            "the capture holds a line after its `digests={digest_count}` lines: `{extra}`"
        ));
    }
    return Ok(Capture {
        nonce,
        repository,
        source,
        checkout_guid,
        index: CapturedIndex {
            size: index_size,
            mtime: index_mtime,
            digest,
        },
        head,
        source_head,
        entries,
        digests,
    });
}

/// The first bytes of a capture file,
/// enough for the header and the count.
pub(super) fn read_prefix(
    home: &Path,
    name: &str,
) -> Result<Option<Vec<u8>>, String> {
    let path: PathBuf = home.join(name);
    let file: std::fs::File =
        match crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_read_with_the_reason_it_was_refused::open_regular_file(path.as_path()) {
            Ok(opened) => opened,
            Err(crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_read_with_the_reason_it_was_refused::ReadRefusal::Missing) => return Ok(None),
            Err(refusal) => {
                return Err(format!(
                    "the capture {} cannot be read ({refusal:?})",
                    path.display()
                ));
            }
        };
    // The prefix is the first bytes of a record whose whole length is not yet known.
    // It is taken from the open file rather than read as a whole.
    // `read_regular_file` refuses anything longer than its limit.
    // A capture of a few hundred tracked paths is longer than the prefix.
    let mut bytes: Vec<u8> = Vec::new();
    if let Err(error) = file.take(CAPTURE_PREFIX_BYTES).read_to_end(&mut bytes) {
        return Err(format!(
            "the capture {} cannot be read ({error})",
            path.display()
        ));
    }
    return Ok(Some(bytes));
}

/// The prefix bytes the reader takes before it knows the entry count.
/// Why:
///  The count sets the whole record's bound,
///  so it is read from a bounded prefix of a record whose length is unbounded
///  until that count is known.
pub(super) const CAPTURE_PREFIX_BYTES: u64 = 8 * 1024;

/// The `entries=` count of a capture's prefix.
pub(super) fn count_from_prefix(prefix: &[u8]) -> Result<usize, String> {
    let text: &str = match std::str::from_utf8(prefix) {
        Ok(text) => text,
        Err(_not_text) => return Err(String::from("the capture is not text")),
    };
    for line in text.lines() {
        if let Some(value) = line.strip_prefix("entries=")
            && let Ok(count) = value.parse::<usize>()
        {
            return Ok(count);
        }
    }
    return Err(String::from(
        "the capture's prefix holds no `entries=` line, so its bound cannot be computed",
    ));
}

/// What:
///  Refuse a capture record another account owns,
///  or one this account's group or others may write.
/// Why:
///  The record names what a clone must match,
///  so only its owner may write it.
///
/// # Errors
/// The record cannot be examined,
/// belongs to another account,
/// or may be written by this account's group or others.
pub(super) fn check_the_records_owner(path: &Path) -> Result<(), String> {
    let found: std::fs::Metadata = match std::fs::symlink_metadata(path) {
        Ok(found) => found,
        Err(error) => {
            return Err(format!(
                "the capture {} cannot be examined ({error})",
                path.display()
            ));
        }
    };
    // SAFETY: `geteuid` has no preconditions and reads this process's own identity.
    let ours: u32 = unsafe { libc::geteuid() };
    if found.uid() != ours {
        return Err(format!(
            "the capture {} belongs to account {}, and this is account {ours}; Ways forward: read it and delete it as its owner, then run the add again",
            path.display(),
            found.uid()
        ));
    }
    if found.mode() & 0o077 != 0 {
        return Err(format!(
            "the capture {} may be written by this account's group or others (mode {:o}); Ways forward: stop the account that could write it and delete the record, then run the add again",
            path.display(),
            found.mode() & 0o777
        ));
    }
    return Ok(());
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "add_capture_record_tests.rs"]
mod tests;
