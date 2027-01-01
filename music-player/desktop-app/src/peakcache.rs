//! Desktop peak-cache identity
//! and path metadata helpers.
//!
//! Replaces the plain SQLite `decisions.db` cache with `truepeak_core::PrivacyCacheLibrary`
//! stored under `config_dir/peak-cache/`.
//! `fingerprint(path)` stays as an in-memory file-version token for reload/sweep claims only;
//! it is no longer a persistent cache key.

/// Import the path types for cache directories and audio tracks.
use std::path::{
    Path,
    PathBuf,
};

/// Import `UNIX_EPOCH` for converting filesystem timestamps to nanoseconds.
use std::time::{
    SystemTime,
    UNIX_EPOCH,
};

/// Import the shared true-peak crate's policy,
/// identity,
/// and privacy cache listing types.
use truepeak_core::{
    CacheIdentity,
    PrivacyCacheListed,
    default_policy,
    track_fingerprint,
};

/// The peak-cache actor thread module.
#[path = "peakcache_service.rs"]
mod service;

/// The cloneable handle used by the controller,
/// `peak_swap`,
/// and `measure`.
#[path = "peakcache_handle.rs"]
mod handle;

/// Platform OS keystore adapter (Linux Secret Service,
/// macOS Keychain,
/// Windows DPAPI).
#[path = "peakcache_keystore.rs"]
pub mod keystore;

/// Page listing chunks and display-order page groups for the cache.
#[path = "peakcache_pages.rs"]
pub(crate) mod pages;

/// Re-export the handle type at `crate::peakcache::CacheHandle`.
pub(crate) use handle::CacheHandle;
/// Re-export the listing call record tests read.
#[cfg(test)]
pub(crate) use handle::ListingCall;
/// Re-export the page lookup answer the controller reads for visible rows.
pub(crate) use service::PageLookup;

/// Convert a `SystemTime` into signed nanoseconds relative to the Unix epoch.
pub(crate) fn system_time_ns(time: SystemTime) -> i128 {
    match time.duration_since(UNIX_EPOCH) {
        Ok(duration) => {
            return i128::from(duration.as_secs()) * 1_000_000_000
                + i128::from(duration.subsec_nanos());
        }
        Err(error) => {
            let before = error.duration();
            return -(i128::from(before.as_secs()) * 1_000_000_000
                + i128::from(before.subsec_nanos()));
        }
    }
}

/// Test counter of listing metadata reads,
/// so a rescan test can prove the actor statted no cached track.
#[cfg(test)]
// Only the Linux tests that watch opened files count these.
#[cfg(target_os = "linux")]
static LISTED_CALLS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// Reset the test listing-metadata counter before one measurement.
#[cfg(test)]
#[cfg(target_os = "linux")]
pub(crate) fn reset_listed_calls() {
    LISTED_CALLS.store(0, std::sync::atomic::Ordering::Relaxed);
}

/// Read how many listing metadata reads happened since the last reset.
#[cfg(test)]
#[cfg(target_os = "linux")]
pub(crate) fn listed_calls() -> usize {
    return LISTED_CALLS.load(std::sync::atomic::Ordering::Relaxed);
}

/// Read one path's metadata while the drive is counted open,
/// or nothing when the drive is leaving.
/// What:
/// every metadata look through this module holds a file handle briefly,
/// so an eject must wait for it and refuse it once the drive is leaving.
/// Why:
/// a metadata handle that outlives the player's answer is what made Windows cancel an eject.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function metadataWhileTheDriveStays(path: string): Metadata | undefined {
///   const openWhileLooking = OpenOnTheDrive.unlessTheDriveLeavesForAStamp();
///   return openWhileLooking ? statSync(path, { throwIfNoEntry: false }) : undefined;
/// }
/// ```
pub fn metadata_while_the_drive_stays(path: &Path) -> Option<std::fs::Metadata> {
    let metadata = {
        // What:     `match ... { Ok(guard) => guard, Err(_) => return None }` unwraps the guard from its `Result`.
        //           `Ok` holds the open-count guard; `Err` means the drive is leaving and there is no look.
        // Why:      the look must not start after the drive is asked to leave.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let openWhileLooking: OpenOnTheDrive;
        // try { openWhileLooking = OpenOnTheDrive.unlessTheDriveLeavesForAStamp(); }
        // catch { return undefined; }
        // ```
        let _open_while_looking =
            match crate::files_on_the_drive::OpenOnTheDrive::unless_the_drive_leaves_for_a_stamp() {
                Ok(guard) => guard,
                Err(_) => return None,
            };
        // What:     `std::fs::metadata(path).ok()` asks the system about the file and turns a failure into `None`.
        // Why:      the block ends right after the call, dropping the guard that keeps the drive counted open.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return statSync(path, { throwIfNoEntry: false });
        // ```
        std::fs::metadata(path).ok()
    };
    return metadata;
}

/// Build one listing from metadata already read.
fn listed_from_metadata(
    path: &Path,
    meta: &std::fs::Metadata,
) -> Option<PrivacyCacheListed> {
    let modified = meta.modified().ok()?;
    let mtime_ns = system_time_ns(modified);
    let btime_ns = meta.created().ok().map(system_time_ns);
    let name = path.file_name()?.to_string_lossy().into_owned();
    let folder: Vec<String> = match path.parent() {
        Some(parent) => match parent.file_name() {
            Some(segment) => vec![segment.to_string_lossy().into_owned()],
            None => Vec::new(),
        },
        None => Vec::new(),
    };
    return Some(PrivacyCacheListed {
        folder,
        name,
        size: meta.len(),
        mtime_ns,
        btime_ns,
    });
}

/// Read size,
/// mtime,
/// and optional btime (`created()`) for one file in a single metadata call.
pub(crate) fn listed_from_path(path: &Path) -> Option<PrivacyCacheListed> {
    #[cfg(all(test, target_os = "linux"))]
    LISTED_CALLS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let meta = metadata_while_the_drive_stays(path)?;
    return listed_from_metadata(path, &meta);
}

/// Read one listing while the caller already holds an open count for the whole operation.
/// Why:
/// a called-off eject must not turn a refused look into a vanished file.
pub(crate) fn listed_from_path_while_the_drive_is_counted(
    path: &Path
) -> Option<PrivacyCacheListed> {
    #[cfg(all(test, target_os = "linux"))]
    LISTED_CALLS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let meta = std::fs::metadata(path).ok()?;
    return listed_from_metadata(path, &meta);
}

/// Convert a duration into nanoseconds.
fn duration_nanos(duration: std::time::Duration) -> u128 {
    return duration.as_nanos();
}

/// Test counter of fingerprint calls,
/// so a sweep test can prove cached rows are not statted.
#[cfg(test)]
static FINGERPRINT_CALLS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// Reset the test fingerprint counter before one measurement.
#[cfg(test)]
pub(crate) fn reset_fingerprint_calls() {
    FINGERPRINT_CALLS.store(0, std::sync::atomic::Ordering::Relaxed);
}

/// Read how many fingerprint calls happened since the last reset.
#[cfg(test)]
pub(crate) fn fingerprint_calls() -> usize {
    return FINGERPRINT_CALLS.load(std::sync::atomic::Ordering::Relaxed);
}

/// Compute an in-memory version token `(path, size, mtime)` for reload checks and sweep claims.
/// Not used as a persistent cache key.
pub(crate) fn fingerprint(path: &Path) -> Option<u64> {
    return match fingerprint_with_stamp(path) {
        Some(pair) => Some(pair.0),
        None => None,
    };
}

/// Compute one in-memory version token while the caller already holds an open count for the whole operation.
/// Why:
/// a called-off eject must not turn a refused look into a vanished file.
pub(crate) fn fingerprint_while_the_drive_is_counted(path: &Path) -> Option<u64> {
    let meta = std::fs::metadata(path).ok()?;
    let modified = meta.modified().ok()?;
    let mtime_nanos: u128 = modified
        .duration_since(UNIX_EPOCH)
        .ok()
        .map_or(0, duration_nanos);
    let path_text = path.to_string_lossy();
    return Some(track_fingerprint(&path_text, meta.len(), mtime_nanos));
}

/// Version token from the stamp the held file already took,
/// without asking the drive.
pub(crate) fn fingerprint_from_stamp(
    path: &Path,
    stamp: monochromatic_file_read_ahead::Stamp,
) -> u64 {
    let mtime_nanos: u128 = u128::try_from(stamp.modified_nanos).unwrap_or(0);
    let path_text = path.to_string_lossy();
    return track_fingerprint(&path_text, stamp.size, mtime_nanos);
}

/// Read size and time once for both the fingerprint and the facts stamp.
/// Why:
/// the measuring thread hands over the very metadata its fingerprint used.
pub(crate) fn fingerprint_with_stamp(path: &Path) -> Option<(u64, crate::sweep_report::FileStamp)> {
    #[cfg(test)]
    FINGERPRINT_CALLS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let meta = metadata_while_the_drive_stays(path)?;
    let modified = meta.modified().ok()?;
    let time_nanos: i128 = system_time_ns(modified);
    let mtime_nanos: u128 = modified
        .duration_since(UNIX_EPOCH)
        .ok()
        .map_or(0, duration_nanos);
    let path_text = path.to_string_lossy();
    return Some((
        track_fingerprint(&path_text, meta.len(), mtime_nanos),
        crate::sweep_report::FileStamp {
            size: meta.len(),
            time_nanos,
        },
    ));
}

/// Read one file's size and modification time.
/// Why:
/// the current-track measurement thread hands them over from its own read.
pub(crate) fn file_stamp(path: &Path) -> Option<crate::sweep_report::FileStamp> {
    let meta = metadata_while_the_drive_stays(path)?;
    let modified = meta.modified().ok()?;
    return Some(crate::sweep_report::FileStamp {
        size: meta.len(),
        time_nanos: system_time_ns(modified),
    });
}

/// Build-time decoder stack identity generated by this app's build script from Cargo.lock.
/// What:
///     Includes `OUT_DIR/decoder_stack_id.rs`,
/// holding the hash of the decoder packages in Cargo.lock.
/// Why:
///     The identity tracks resolved decoder versions and revisions without a hand-written sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DECODER_STACK_ID = 123n;
/// ```
mod built_identity {
    include!(concat!(env!("OUT_DIR"), "/decoder_stack_id.rs"));
}

/// Encode raw bytes as lowercase hexadecimal text.
pub(crate) fn encode_hex(bytes: &[u8]) -> String {
    /// Lowercase hexadecimal digits indexed by nibble value.
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        out.push(DIGITS[usize::from(byte >> 4)] as char);
        out.push(DIGITS[usize::from(byte & 0x0f)] as char);
    }
    return out;
}

/// Decode lowercase or uppercase hexadecimal text into raw bytes.
pub(crate) fn decode_hex(text: &str) -> Option<Vec<u8>> {
    let raw = text.as_bytes();
    if !raw.len().is_multiple_of(2) {
        return None;
    }
    let mut out: Vec<u8> = Vec::with_capacity(raw.len() / 2);
    let mut idx: usize = 0;
    while idx < raw.len() {
        let hi = hex_nibble(raw[idx])?;
        let lo = hex_nibble(raw[idx + 1])?;
        out.push((hi << 4) | lo);
        idx += 2;
    }
    return Some(out);
}

/// Convert one ASCII hex character to its 4-bit value.
fn hex_nibble(byte: u8) -> Option<u8> {
    return match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    };
}

/// Build the desktop's four-part `CacheIdentity`.
pub(crate) fn cache_identity() -> CacheIdentity {
    return default_policy().cache_identity(built_identity::DECODER_STACK_ID);
}

/// Directory holding the encrypted peak cache (`config_dir/peak-cache`).
fn cache_root() -> Option<PathBuf> {
    let dir = crate::identity::config_dir()?;
    return Some(dir.join("peak-cache"));
}

/// Unit tests for `peakcache`.
#[cfg(test)]
#[path = "peakcache_tests.rs"]
mod tests;

/// Page-at-a-time read-path tests for the desktop cache path.
#[cfg(test)]
#[path = "peakcache_page_tests.rs"]
mod page_tests;

/// Quiet keystore retry tests for the desktop cache actor.
#[cfg(test)]
#[path = "peakcache_keystore_retry_tests.rs"]
mod keystore_retry_tests;

/// Actor-level tests for the in-memory gain table.
#[cfg(test)]
#[path = "gain_table_tests.rs"]
mod gain_table_tests;
