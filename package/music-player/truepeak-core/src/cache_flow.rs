//! Folder-open flow tying derivation,
//! records,
//! locks,
//! budget,
//! and segment store together (behind `service`).
//!
//! Improvements over the bundle's `reference/src/flow.rs`:
//! - `try_folder_locks` verifies recovered keys against `check` via `self.accepts(&key)`.
//! - `fall_back` reuses `self.lock_stores` instead of reopening stores inside the loop.
//! - `set_secret` removes every identity directory except the current one (no downgrade cache).
//! - `preload` reduces `ids`'s cache budget so `ids` + `measure` + `locks` + `sort_floor` + `unsaved`
//!   stays strictly inside `cap`.
//! - `lookup` checks `mv < u16::MAX` before rewriting `Stat` records so versions never saturate.
//! - `relock` keeps one `locks/<dir>/` folder for each unit,
//!   also when the unit's name changes.
//! - Provides `seal_session_selected`,
//!   `open_session_selected`,
//!   and `opaque_ref` helpers for platform code.
//!
//! Sibling files:
//! - `units.rs`:
//!   unit keys and folder grouping.
//! - `unit_folders.rs`:
//!   what is kept for each unit,
//!   how it is recognized,
//!   and the removal of old lock folders.
//! - `unlock_steps.rs`:
//!   time locks and the keystore and Opus fallback.
//! - `secret_and_stores.rs`:
//!   store accessors and secret installation.
//! - `stats.rs`:
//!   measurement lookup and `Stat` queueing.
//! - `lookup.rs`:
//!   page clustering and the page lookup.
//! - `records.rs`:
//!   record queueing.
//! - `rebuilding_locks.rs`:
//!   rebuilding the lock stores of one unit.

/// Import budget splitting helpers.
use crate::cache_budget;
/// Import key derivation helpers.
use crate::cache_derive::{
    self,
    Key,
};
/// Import the segment store and directory fsync helper.
use crate::cache_store::{
    Store,
    sync_dir,
};
/// Import the canonical decision type.
use crate::decision::Decision;
/// Import the canonical cache identity type.
use crate::policy::CacheIdentity;

/// Import AES-256-GCM for sealing session selected-track blobs.
use aes_gcm::{
    Aes256Gcm,
    KeyInit,
    Nonce,
    aead::Aead,
};

/// Import the map type holding units and lock stores.
use std::collections::HashMap;
/// Import filesystem helpers for opening a generation directory.
use std::fs;
/// Import standard I/O types and the write trait.
use std::io::{
    self,
    Write,
};
/// Import path types.
use std::path::{
    Path,
    PathBuf,
};

/// One lock folder for each unit.
mod unit_folders;
/// Unit keys and folder grouping.
mod units;
/// The places a test stops a renewal at.
#[cfg(test)]
pub(crate) use self::unit_folders::StopAfter;
/// Memory cap changes for an open generation.
mod cap;
/// Page clustering and the page lookup.
mod lookup;
/// Rebuilding the lock stores of one unit.
mod rebuilding_locks;
/// Record queueing.
mod records;
/// Store accessors and secret installation.
mod secret_and_stores;
/// Measurement lookup and `Stat` queueing.
mod stats;
/// Time-lock and fallback unlock steps.
mod unlock_steps;

/// Re-export the unit key and grouping helpers.
pub use self::units::{
    groups,
    pass_through,
    pass_through_folder,
    unit_key,
};

/// Family byte for the `ids/` (size+name) store.
const FAMILY_IDS: u8 = 1;
/// Family byte for the `measure/<identity>/` store.
const FAMILY_MEASURE: u8 = 2;
/// Family byte for the `locks/<unit>/` stores.
const FAMILY_LOCKS: u8 = 3;
/// Family byte for the sealed `units` file.
const FAMILY_UNITS: u8 = 4;

/// Array index of `Name` records inside `ids/`.
const ARRAY_NAME: usize = 0;
/// Array index of `Measure` records inside `measure/<identity>/`.
const ARRAY_MEASURE: usize = 0;
/// Array index of `Stat` records inside `measure/<identity>/`.
const ARRAY_STAT: usize = 1;

/// Default single-read page prefetch size (512 KiB).
pub const DEFAULT_READ_SIZE: usize = 512 << 10;

/// Generate a random `u64` via OS randomness.
pub(crate) fn rand_u64() -> io::Result<u64> {
    let mut raw: [u8; 8] = [0_u8; 8];
    getrandom::fill(&mut raw).map_err(|error| {
        return io::Error::other(format!("getrandom failed: {error}"));
    })?;
    return Ok(u64::from_le_bytes(raw));
}

/// Replace `path` through a sibling `.tmp` file and a rename,
/// without forcing anything to the disk.
///
/// For files that are made again when a power loss empties them:
/// the salt (locks are rebuilt under a new one),
/// the check (an absent or torn one is written again),
/// and the sealed unit table (read as empty,
/// and locks are rebuilt).
pub(crate) fn replace_through_rename(
    path: &Path,
    bytes: &[u8],
) -> io::Result<()> {
    let tmp_path = path.with_extension("tmp");
    let mut file = fs::File::create(&tmp_path)?;
    file.write_all(bytes)?;
    fs::rename(&tmp_path, path)?;
    return Ok(());
}

/// Replace `path` as `replace_through_rename` does,
/// and force the file and its folder to the disk.
///
/// For `chain` alone:
/// it can be the only way left to the previous generation's levels,
/// hours of measuring,
/// because the keystore is handed the current secret right after it is written
/// and held the previous one until then.
pub(crate) fn replace_through_rename_forced_to_disk(
    path: &Path,
    bytes: &[u8],
) -> io::Result<()> {
    let tmp_path = path.with_extension("tmp");
    let mut file = fs::File::create(&tmp_path)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    fs::rename(&tmp_path, path)?;
    if let Some(parent) = path.parent() {
        sync_dir(parent)?;
    }
    return Ok(());
}

/// Seal a small blob (such as the session's selected track path) with AES-256-GCM and a random 12-byte nonce.
pub fn seal_session_selected(
    lib: &Key,
    plaintext: &[u8],
) -> io::Result<Vec<u8>> {
    let key = cache_derive::session_key(lib);
    let cipher = Aes256Gcm::new(&key.into());
    let mut nonce_bytes: [u8; 12] = [0_u8; 12];
    getrandom::fill(&mut nonce_bytes).map_err(|error| {
        return io::Error::other(format!("getrandom failed: {error}"));
    })?;
    let nonce = Nonce::from(nonce_bytes);
    let ciphertext = cipher.encrypt(&nonce, plaintext).map_err(|_| {
        return io::Error::other("AES-256-GCM session encryption failed");
    })?;
    let mut out: Vec<u8> = Vec::with_capacity(12 + ciphertext.len());
    out.extend_from_slice(&nonce_bytes);
    out.extend_from_slice(&ciphertext);
    return Ok(out);
}

/// Open a sealed session blob produced by [`seal_session_selected`].
pub fn open_session_selected(
    lib: &Key,
    sealed: &[u8],
) -> Option<Vec<u8>> {
    if sealed.len() < 12 {
        return None;
    }
    let key = cache_derive::session_key(lib);
    let cipher = Aes256Gcm::new(&key.into());
    let mut nonce_bytes: [u8; 12] = [0_u8; 12];
    nonce_bytes.copy_from_slice(&sealed[..12]);
    let nonce = Nonce::from(nonce_bytes);
    return cipher.decrypt(&nonce, &sealed[12..]).ok();
}

/// Derive a 16-byte opaque track reference for plain state files (such as unplayable notices).
pub fn opaque_ref(
    lib: &Key,
    content: u128,
) -> [u8; 16] {
    return cache_derive::playback_ref(lib, content);
}

/// One listed audio file passed to the cache (folder path stays in memory only,
/// never stored).
#[derive(Clone, Debug)]
pub struct Listed {
    /// Folder path components relative to the unit root.
    pub folder: Vec<String>,
    /// File name without directory components.
    pub name: String,
    /// File length in bytes.
    pub size: u64,
    /// Modified timestamp in nanoseconds since the Unix epoch.
    pub mtime_ns: i128,
    /// Creation (birth) timestamp in nanoseconds since the Unix epoch,
    /// if the OS reports it.
    pub btime_ns: Option<i128>,
}

/// How the library secret was obtained on this open.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Opened {
    /// Opened by a folder's size+time lock with no audio reads.
    TimeLock,
    /// Opened by the OS keystore.
    Keystore,
    /// Opened by an Opus content lock.
    OpusLock,
    /// Brand-new store initialized with a fresh random secret.
    New,
    /// Existing store could not open because the keystore waits on user unlock.
    Waiting,
    /// Existing store could not open and the keystore is not waiting;
    /// `Library` starts a new generation.
    Closed,
}

/// Lookup result for one file whose content ID is known.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Track {
    /// 128-bit content ID.
    pub content: u128,
    /// Cached playable decision,
    /// or `None` if unmeasured or explicitly forgotten.
    pub measured: Option<Decision>,
}

/// Single-generation encrypted peak cache store.
pub struct Cache {
    /// Generation directory holding this store's files.
    root: PathBuf,
    /// Public random salt distinguishing lock member selection.
    pub salt: u64,
    /// Unlocked library secret once the keystore or a lock opened the store.
    lib: Option<Key>,
    /// Store of size-plus-name records for copy and rename matches.
    ids: Option<Store>,
    /// Store of measurement and `Stat` records for the current identity.
    measure: Option<Store>,
    /// Cache identity tuple selecting the `measure/` subdirectory.
    identity: CacheIdentity,
    /// Budget split across the id store and the measurement store.
    split: cache_budget::Split,
    /// Transient sorting budget handed to the measurement store.
    transient: usize,
    /// Sealed unit table mapping a unit key to its lock directory and what recognizes the unit.
    /// `None` until a renewal reads it,
    /// and again after one that did not write it.
    units: Option<HashMap<[u8; 16], unit_folders::UnitEntry>>,
    /// Where the next renewal stops,
    /// as a killed process would.
    #[cfg(test)]
    pub(crate) stop_after: Option<StopAfter>,
    /// Open lock stores keyed by their numeric directory id.
    lock_stores: HashMap<u64, Store>,
    /// Queued `Stat` records awaiting `save`.
    unsaved_stat: Vec<u8>,
    /// Queued `Name` records awaiting `save`.
    unsaved_name: Vec<u8>,
    /// Queued `Measure` records awaiting `save`.
    unsaved_measure: Vec<u8>,
    /// Active read-size cap for page prefetching.
    read_size: usize,
}

/// Open and initialize a single-generation cache directory.
impl Cache {
    /// Open or initialize one generation directory at `root`.
    pub fn open(
        root: &Path,
        identity: CacheIdentity,
        cap: usize,
        transient: usize,
    ) -> io::Result<Cache> {
        fs::create_dir_all(root)?;
        let salt_path = root.join("salt");
        let salt = match fs::read(&salt_path) {
            Ok(bytes) if bytes.len() == 8 => u64::from_le_bytes([
                bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5], bytes[6], bytes[7],
            ]),
            _ => {
                let fresh = rand_u64()?;
                replace_through_rename(&salt_path, &fresh.to_le_bytes())?;
                fresh
            }
        };
        return Ok(Cache {
            root: root.to_path_buf(),
            salt,
            lib: None,
            ids: None,
            measure: None,
            identity,
            split: cache_budget::split(cap),
            transient,
            units: None,
            #[cfg(test)]
            stop_after: None,
            lock_stores: HashMap::new(),
            unsaved_stat: Vec::new(),
            unsaved_name: Vec::new(),
            unsaved_measure: Vec::new(),
            read_size: DEFAULT_READ_SIZE,
        });
    }
}
