//! Folder-open flow tying derivation,
//! records,
//! locks,
//! budget,
//! and segment store together (behind `service`).
//!
//! Improvements over the bundle's `reference/src/flow.rs`:
//! - `try_folder_locks` verifies recovered keys against `check` via `self.accepts(&key)`.
//! - `fall_back` reuses `self.lock_stores` instead of reopening stores inside the loop.
//! - `set_secret` keeps up to two identity directories (matching `cache.rs`'s downgrade safety).
//! - `preload` reduces `ids`'s cache budget so `ids` + `measure` + `locks` + `sort_floor` + `unsaved`
//!   stays strictly inside `cap`.
//! - `lookup` checks `mv < u16::MAX` before rewriting `Stat` records so versions never saturate.
//! - `relock` prunes orphaned `locks/<dir>/` folders not referenced by `self.units` after a full rebuild.
//! - Provides `seal_session_selected`,
//!   `open_session_selected`,
//!   and `opaque_ref` helpers for platform code.

/// Import budget splitting helpers.
use crate::cache_budget;
/// Import format classification for Opus locks.
use crate::cache_content::Format;
/// Import key derivation and hashing helpers.
use crate::cache_derive::{
    self,
    Key,
};
/// Import time and Opus lock helpers.
use crate::cache_locks;
/// Import record encoding/decoding and clustering helpers.
use crate::cache_record::{
    self,
    Kind,
    StoredDecision,
};
/// Import the encrypted segment store and directory fsync helper.
use crate::cache_store::{
    Config,
    Store,
    sync_dir,
};
/// Import canonical decision and identity types.
use crate::decision::Decision;
use crate::policy::CacheIdentity;

/// Import AES-256-GCM for sealing `units` and session selected-track blobs.
use aes_gcm::{
    Aes256Gcm,
    KeyInit,
    Nonce,
    aead::Aead,
};

/// Import standard collections,
/// filesystem,
/// I/O,
/// and path types.
use std::collections::{
    BTreeMap,
    HashMap,
    HashSet,
};
use std::fs;
use std::io::{
    self,
    Write,
};
use std::path::{
    Path,
    PathBuf,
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

/// Maximum identity directories retained under `measure/` (current + 1 for downgrade safety).
const MAX_IDENTITY_DIRS: usize = 2;

/// Generate a random `u64` via OS randomness.
pub(crate) fn rand_u64() -> io::Result<u64> {
    let mut raw: [u8; 8] = [0_u8; 8];
    getrandom::fill(&mut raw).map_err(|error| {
        return io::Error::other(format!("getrandom failed: {error}"));
    })?;
    return Ok(u64::from_le_bytes(raw));
}

/// Atomically write bytes to `path` via a sibling `.tmp` file,
/// fsync,
/// rename,
/// and Unix directory sync.
pub(crate) fn atomic_write(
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
    root: PathBuf,
    /// Public random salt distinguishing lock member selection.
    pub salt: u64,
    lib: Option<Key>,
    ids: Option<Store>,
    measure: Option<Store>,
    identity: CacheIdentity,
    split: cache_budget::Split,
    transient: usize,
    units: HashMap<[u8; 16], (u64, u64)>,
    lock_stores: HashMap<u64, Store>,
    unsaved_stat: Vec<u8>,
    unsaved_name: Vec<u8>,
    unsaved_measure: Vec<u8>,
    read_size: usize,
}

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
                atomic_write(&salt_path, &fresh.to_le_bytes())?;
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
            units: HashMap::new(),
            lock_stores: HashMap::new(),
            unsaved_stat: Vec::new(),
            unsaved_name: Vec::new(),
            unsaved_measure: Vec::new(),
            read_size: DEFAULT_READ_SIZE,
        });
    }

    /// Open a unit's lock store directory.
    fn open_lock_store(
        &self,
        unit_dir: u64,
    ) -> io::Result<Store> {
        return Store::open(
            &self.root.join("locks").join(format!("{unit_dir:016x}")),
            Config {
                family: FAMILY_LOCKS,
                rec_lens: vec![cache_locks::REC_LEN],
                key: cache_derive::lock_file_key(self.salt),
                cache_bytes: self.split.locks_cache,
                transient_bytes: self.split.sort_floor,
                merge: false,
                fan_in: 8,
            },
        );
    }

    /// List numeric lock store directory IDs under `locks/`.
    fn lock_dirs(&self) -> Vec<u64> {
        let Ok(entries) = fs::read_dir(self.root.join("locks")) else {
            return Vec::new();
        };
        let mut out: Vec<u64> = Vec::new();
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if let Ok(id) = u64::from_str_radix(&name, 16) {
                out.push(id);
            }
        }
        return out;
    }

    /// Run unlock steps:
    /// time locks (root first,
    /// then subfolders),
    /// keystore,
    /// then Opus locks.
    pub fn unlock(
        &mut self,
        view: &[Listed],
        keystore: Option<Option<Key>>,
        opus_content: &mut dyn FnMut(usize) -> Option<u128>,
    ) -> io::Result<Opened> {
        for (folder, indices) in groups(view) {
            let files: Vec<Listed> = indices.iter().map(|idx| return view[*idx].clone()).collect();
            if self.try_folder_locks(&folder, &files)? {
                return Ok(Opened::TimeLock);
            }
        }
        return self.fall_back(view, keystore, opus_content);
    }

    /// Try opening the library secret from one completed folder subtree's time locks.
    pub fn try_folder_locks(
        &mut self,
        folder: &[String],
        files: &[Listed],
    ) -> io::Result<bool> {
        if self.lib.is_some() {
            return Ok(true);
        }
        let members: Vec<cache_locks::Member> = files
            .iter()
            .map(|file| {
                return cache_locks::Member {
                    size: file.size,
                    digest: cache_locks::member_digest(file.size, file.mtime_ns, file.btime_ns),
                };
            })
            .collect();
        let count = cache_locks::lock_count(members.len(), folder.is_empty());
        if count == 0 {
            return Ok(false);
        }
        let check_bytes = fs::read(self.root.join("check")).ok();
        let accept = |candidate: &Key| -> bool {
            match check_bytes.as_deref() {
                Some(expected) => return expected == cache_derive::secret_check(candidate),
                None => return true,
            }
        };
        for dir_id in self.lock_dirs() {
            if !self.lock_stores.contains_key(&dir_id) {
                let opened = self.open_lock_store(dir_id)?;
                self.lock_stores.insert(dir_id, opened);
            }
            let Some(store) = self.lock_stores.get_mut(&dir_id) else {
                continue;
            };
            let mut buf: Vec<Vec<u8>> = Vec::new();
            let recovered = cache_locks::open(
                &members,
                self.salt,
                count,
                &mut |locator| {
                    let id = u64::from_be_bytes([
                        locator[0], locator[1], locator[2], locator[3], locator[4], locator[5],
                        locator[6], locator[7],
                    ]);
                    let _ = store.get(0, id, &mut buf);
                    return buf.clone();
                },
                &accept,
            );
            if let Some(secret) = recovered {
                self.set_secret(secret)?;
                return Ok(true);
            }
        }
        return Ok(false);
    }

    /// Fallback unlock after time locks miss:
    /// keystore,
    /// then Opus locks,
    /// then Waiting/Closed/New.
    pub fn fall_back(
        &mut self,
        view: &[Listed],
        keystore: Option<Option<Key>>,
        opus_content: &mut dyn FnMut(usize) -> Option<u128>,
    ) -> io::Result<Opened> {
        let filtered_ks = match keystore {
            Some(Some(secret)) if !self.accepts(&secret) => None,
            other => other,
        };
        if let Some(Some(secret)) = filtered_ks {
            self.set_secret(secret)?;
            return Ok(Opened::Keystore);
        }
        let mut deep = groups(view);
        deep.sort_by_key(|group| return std::cmp::Reverse(group.0.len()));
        let mut contents: HashMap<usize, Option<u128>> = HashMap::new();
        let check_bytes = fs::read(self.root.join("check")).ok();
        let accept = |candidate: &Key| -> bool {
            match check_bytes.as_deref() {
                Some(expected) => return expected == cache_derive::secret_check(candidate),
                None => return true,
            }
        };
        for dir_id in self.lock_dirs() {
            if !self.lock_stores.contains_key(&dir_id) {
                let opened = self.open_lock_store(dir_id)?;
                self.lock_stores.insert(dir_id, opened);
            }
            let Some(store) = self.lock_stores.get_mut(&dir_id) else {
                continue;
            };
            for (folder, indices) in &deep {
                let opus_indices: Vec<usize> = indices
                    .iter()
                    .copied()
                    .filter(|idx| return Format::from_name(&view[*idx].name) == Format::Opus)
                    .collect();
                if opus_indices.len() < cache_locks::K {
                    continue;
                }
                let mut members: Vec<cache_locks::Member> = Vec::new();
                for idx in opus_indices {
                    let cid_opt = *contents.entry(idx).or_insert_with(|| return opus_content(idx));
                    if let Some(cid) = cid_opt {
                        members.push(cache_locks::Member {
                            size: view[idx].size,
                            digest: cache_locks::opus_digest(cid, view[idx].size),
                        });
                    }
                }
                let count = cache_locks::lock_count(members.len(), folder.is_empty());
                if count == 0 {
                    continue;
                }
                let mut buf: Vec<Vec<u8>> = Vec::new();
                let recovered = cache_locks::open(
                    &members,
                    self.salt ^ cache_locks::OPUS_SALT,
                    count,
                    &mut |locator| {
                        let id = u64::from_be_bytes([
                            locator[0], locator[1], locator[2], locator[3], locator[4],
                            locator[5], locator[6], locator[7],
                        ]);
                        let _ = store.get(0, id, &mut buf);
                        return buf.clone();
                    },
                    &accept,
                );
                if let Some(secret) = recovered {
                    self.set_secret(secret)?;
                    return Ok(Opened::OpusLock);
                }
            }
        }
        match filtered_ks {
            Some(None) => return Ok(Opened::Waiting),
            _ if self.has_store() => return Ok(Opened::Closed),
            _ => {
                let mut secret: Key = [0_u8; 32];
                getrandom::fill(&mut secret).map_err(|error| {
                    return io::Error::other(format!("getrandom failed: {error}"));
                })?;
                self.set_secret(secret)?;
                return Ok(Opened::New);
            }
        }
    }

    /// Whether a store has been initialized in this directory (`check` exists).
    pub fn has_store(&self) -> bool {
        return self.root.join("check").exists();
    }

    /// Whether `key` matches this store's `check` file (true when no store exists yet).
    pub fn accepts(
        &self,
        key: &Key,
    ) -> bool {
        match fs::read(self.root.join("check")) {
            Ok(bytes) => return bytes == cache_derive::secret_check(key),
            Err(_) => return true,
        }
    }

    /// Whether the library secret is currently unlocked.
    pub fn is_open(&self) -> bool {
        return self.lib.is_some();
    }

    /// Open this store with a secret recovered via another generation's `chain`.
    pub fn open_with(
        &mut self,
        key: Key,
    ) -> io::Result<bool> {
        if self.lib.is_some() {
            return Ok(true);
        }
        if !self.has_store() || !self.accepts(&key) {
            return Ok(false);
        }
        self.set_secret(key)?;
        return Ok(true);
    }

    /// Root path of this generation directory.
    pub fn root(&self) -> &Path {
        return &self.root;
    }

    /// Current unlocked library secret,
    /// if open.
    pub fn secret(&self) -> Option<Key> {
        return self.lib;
    }

    /// Active read-size cap for page prefetching.
    pub fn set_read_size(
        &mut self,
        bytes: usize,
    ) {
        self.read_size = bytes;
    }

    /// Install the unlocked secret and open `ids/` and `measure/<identity>/`.
    /// Retains up to `MAX_IDENTITY_DIRS` identity folders so a temporary downgrade preserves newer rows.
    fn set_secret(
        &mut self,
        key: Key,
    ) -> io::Result<()> {
        self.lib = Some(key);
        if !self.has_store() {
            atomic_write(&self.root.join("check"), &cache_derive::secret_check(&key))?;
        }
        let ids_store = Store::open(
            &self.root.join("ids"),
            Config {
                family: FAMILY_IDS,
                rec_lens: vec![Kind::Name.rec_len()],
                key: cache_derive::outer_key(&key, FAMILY_IDS),
                cache_bytes: self.split.ids_cache,
                transient_bytes: self.transient,
                merge: true,
                fan_in: 8,
            },
        )?;
        let measure_root = self.root.join("measure");
        let mine = cache_derive::identity_dir(&key, self.identity);
        if let Ok(entries) = fs::read_dir(&measure_root) {
            let mut others: Vec<(std::time::SystemTime, PathBuf)> = Vec::new();
            for entry in entries.flatten() {
                if entry.file_name().to_string_lossy() == mine {
                    continue;
                }
                let modified = entry
                    .metadata()
                    .and_then(|meta| return meta.modified())
                    .unwrap_or(std::time::UNIX_EPOCH);
                others.push((modified, entry.path()));
            }
            others.sort_by(|left, right| return right.0.cmp(&left.0));
            let keep_others = MAX_IDENTITY_DIRS.saturating_sub(1);
            for (_, path) in others.into_iter().skip(keep_others) {
                fs::remove_dir_all(path)?;
            }
        }
        let measure_store = Store::open(
            &measure_root.join(&mine),
            Config {
                family: FAMILY_MEASURE,
                rec_lens: vec![Kind::Measure.rec_len(), Kind::Stat.rec_len()],
                key: cache_derive::outer_key(&key, FAMILY_MEASURE),
                cache_bytes: self.split.measure_cache,
                transient_bytes: self.transient,
                merge: true,
                fan_in: 8,
            },
        )?;
        self.ids = Some(ids_store);
        self.measure = Some(measure_store);
        self.units = read_units(&self.root, &key)?;
        return Ok(());
    }

    /// Compute 40-bit cluster keys for one page's rows in walk order.
    pub fn clusters(
        &self,
        page: &[Listed],
    ) -> Vec<u64> {
        let lib = self.lib.expect("cache must be unlocked before clusters");
        let ids: Vec<u64> = page
            .iter()
            .map(|file| {
                let input = cache_derive::stat_input(file.size, file.mtime_ns, &file.name);
                return cache_record::derive(Kind::Stat, &lib, &input).id;
            })
            .collect();
        let folders: Vec<&Vec<String>> = page.iter().map(|file| return &file.folder).collect();
        return cache_record::cluster_keys(&lib, &ids, &folders);
    }

    /// Prefetch a page (or each folder when a page spans more than `read_size`).
    fn prefetch(
        &mut self,
        cluster: &[u64],
    ) -> io::Result<()> {
        if self.read_size == 0 || cluster.is_empty() {
            return Ok(());
        }
        let Some(measure) = self.measure.as_mut() else {
            return Ok(());
        };
        let cap = self.read_size.min(measure.cache_bytes() / 2);
        if cap == 0 {
            return Ok(());
        }
        let mut pages: Vec<u64> = cluster.iter().map(|c| return c >> 16).collect();
        pages.sort_unstable();
        pages.dedup();
        if pages.len() > 4 {
            return Ok(());
        }
        for page_key in pages {
            let too_wide = measure.prefetch_range(ARRAY_STAT, page_key << 40, (page_key + 1) << 40, cap)?;
            if !too_wide {
                continue;
            }
            let mut folders: Vec<u64> = cluster
                .iter()
                .copied()
                .filter(|c| return (c >> 16) == page_key)
                .collect();
            folders.sort_unstable();
            folders.dedup();
            for folder_cluster in folders {
                measure.prefetch_range(
                    ARRAY_STAT,
                    folder_cluster << 24,
                    (folder_cluster + 1) << 24,
                    cap,
                )?;
            }
        }
        return Ok(());
    }

    /// Look up all rows in `view`,
    /// using `cluster` from [`Cache::clusters`].
    pub fn lookup(
        &mut self,
        view: &[Listed],
        cluster: &[u64],
    ) -> io::Result<Vec<Option<Track>>> {
        let lib = self.lib.expect("cache must be unlocked before lookup");
        let count = view.len();
        self.prefetch(cluster)?;
        let mut content: Vec<Option<u128>> = vec![None; count];
        let mut carried: Vec<Option<(u16, Option<StoredDecision>)>> = vec![None; count];
        let stat_inputs: Vec<Vec<u8>> = view
            .iter()
            .map(|file| return cache_derive::stat_input(file.size, file.mtime_ns, &file.name))
            .collect();
        let stat_ids: Vec<u64> = (0..count)
            .map(|idx| {
                let derived = cache_record::derive(Kind::Stat, &lib, &stat_inputs[idx]);
                return cache_record::stat_id(cluster[idx], &derived);
            })
            .collect();
        if let Some(measure) = self.measure.as_mut() {
            let mut iter = (0..count).map(|idx| return (stat_ids[idx], idx as u64));
            measure.batch_until(
                ARRAY_STAT,
                &mut iter,
                &mut |tag, recs| {
                    let idx = tag as usize;
                    match cache_record::pick_at(Kind::Stat, &lib, &stat_inputs[idx], recs, stat_ids[idx]) {
                        Some((_, val)) => {
                            let (_, stored) = cache_record::read_stat(&val);
                            return stored.is_some_and(StoredDecision::is_final);
                        }
                        None => return false,
                    }
                },
                &mut |tag, recs| {
                    let idx = tag as usize;
                    if let Some((ver, val)) =
                        cache_record::pick_at(Kind::Stat, &lib, &stat_inputs[idx], recs, stat_ids[idx])
                    {
                        let (cid, stored) = cache_record::read_stat(&val);
                        content[idx] = Some(cid);
                        carried[idx] = Some((ver, stored));
                    }
                },
            )?;
        }
        let name_inputs: Vec<Vec<u8>> = view
            .iter()
            .map(|file| {
                let parent = file.folder.last().map_or("", String::as_str);
                return cache_derive::name_input(file.size, parent, &file.name);
            })
            .collect();
        let misses: Vec<usize> = (0..count).filter(|idx| return content[*idx].is_none()).collect();
        let mut hinted: HashSet<usize> = HashSet::new();
        if let Some(ids_store) = self.ids.as_mut()
            && !misses.is_empty()
        {
            let mut iter = misses.iter().map(|idx| {
                let id = cache_record::derive(Kind::Name, &lib, &name_inputs[*idx]).id;
                return (id, *idx as u64);
            });
            ids_store.batch_until(
                ARRAY_NAME,
                &mut iter,
                &mut |tag, recs| {
                    let idx = tag as usize;
                    return cache_record::pick(Kind::Name, &lib, &name_inputs[idx], recs).is_some();
                },
                &mut |tag, recs| {
                    let idx = tag as usize;
                    if let Some((_, val)) = cache_record::pick(Kind::Name, &lib, &name_inputs[idx], recs) {
                        content[idx] = Some(cache_record::read_content(&val));
                        hinted.insert(idx);
                    }
                },
            )?;
        }
        let ask_measure: Vec<Option<u128>> = (0..count)
            .map(|idx| {
                let is_settled = carried[idx].is_some_and(|(_, stored)| {
                    return stored.is_some_and(StoredDecision::is_final);
                });
                if is_settled {
                    return None;
                }
                return content[idx];
            })
            .collect();
        let found_measure = self.lookup_measurements(&ask_measure)?;
        let mut out: Vec<Option<Track>> = vec![None; count];
        for idx in 0..count {
            let Some(cid) = content[idx] else {
                continue;
            };
            let held = carried[idx].and_then(|(_, stored)| return stored);
            let best: Option<StoredDecision> = match (held, found_measure[idx]) {
                (Some(local), _) if local.is_final() => Some(local),
                (_, Some((_, remote))) => Some(remote),
                (local, None) => local,
            };
            out[idx] = Some(Track {
                content: cid,
                measured: best.and_then(StoredDecision::decision),
            });
            if hinted.contains(&idx) {
                self.put_stat(&view[idx], cluster[idx], cid, found_measure[idx]);
                continue;
            }
            if let (Some((stat_ver, _)), Some((meas_ver, _))) = (carried[idx], found_measure[idx])
                && meas_ver < u16::MAX
                && meas_ver + 1 > stat_ver
            {
                self.put_stat(&view[idx], cluster[idx], cid, found_measure[idx]);
            }
        }
        return Ok(out);
    }

    /// Preload all `Stat` chunks into memory when they fit within `cap` (shrinking `ids` cache to fit).
    pub fn preload(&mut self) -> io::Result<bool> {
        let total_budget = self.split.ids_cache + self.split.measure_cache + self.split.sort_floor;
        let min_ids_cache = self.split.ids_cache.min(64 << 10);
        let max_measure_budget = total_budget.saturating_sub(min_ids_cache);
        let Some(measure) = self.measure.as_mut() else {
            return Ok(false);
        };
        let need = measure.loaded_bytes(&[ARRAY_STAT]);
        if need > max_measure_budget {
            return Ok(false);
        }
        if let Some(ids_store) = self.ids.as_mut() {
            ids_store.set_cache_bytes(total_budget - need);
        }
        measure.set_cache_bytes(need.max(self.split.measure_cache));
        return measure.preload(&[ARRAY_STAT]);
    }

    /// Look up newest measurement records for a slice of optional content IDs.
    fn lookup_measurements(
        &mut self,
        contents: &[Option<u128>],
    ) -> io::Result<Vec<Option<(u16, StoredDecision)>>> {
        let lib = self.lib.expect("cache must be unlocked");
        let mut out: Vec<Option<(u16, StoredDecision)>> = vec![None; contents.len()];
        let Some(measure) = self.measure.as_mut() else {
            return Ok(out);
        };
        let inputs: Vec<Option<Vec<u8>>> = contents
            .iter()
            .map(|cid_opt| {
                return cid_opt.map(|cid| return cache_derive::measure_input(cid, self.identity));
            })
            .collect();
        let mut iter = (0..contents.len())
            .filter(|idx| return inputs[*idx].is_some())
            .map(|idx| {
                let input = inputs[idx].as_deref().unwrap_or(&[]);
                let id = cache_record::derive(Kind::Measure, &lib, input).id;
                return (id, idx as u64);
            });
        measure.batch_until(
            ARRAY_MEASURE,
            &mut iter,
            &mut |tag, recs| {
                let idx = tag as usize;
                let Some(input) = inputs[idx].as_deref() else {
                    return false;
                };
                match cache_record::pick(Kind::Measure, &lib, input, recs) {
                    Some((_, val)) => {
                        return StoredDecision::from_bytes(&val).is_some_and(StoredDecision::is_final);
                    }
                    None => return false,
                }
            },
            &mut |tag, recs| {
                let idx = tag as usize;
                let Some(input) = inputs[idx].as_deref() else {
                    return;
                };
                if let Some((ver, val)) = cache_record::pick(Kind::Measure, &lib, input, recs)
                    && let Some(stored) = StoredDecision::from_bytes(&val)
                {
                    out[idx] = Some((ver, stored));
                }
            },
        )?;
        return Ok(out);
    }

    /// Record a file's content ID after a copy check (`content_id`) and report any cached decision.
    pub fn resolve(
        &mut self,
        view: &[Listed],
        cluster: &[u64],
        index: usize,
        content: u128,
    ) -> io::Result<Track> {
        let lib = self.lib.expect("cache must be unlocked");
        let file = &view[index];
        let parent = file.folder.last().map_or("", String::as_str);
        let name_in = cache_derive::name_input(file.size, parent, &file.name);
        let name_val = cache_record::content_value(content);
        self.unsaved_name
            .extend(cache_record::encode(Kind::Name, &lib, &name_in, &name_val, 0));
        let found = self.lookup_measurements(&[Some(content)])?[0];
        if found.is_some() {
            self.put_stat(file, cluster[index], content, found);
        }
        let playable = found.and_then(|(_, stored)| return stored.decision());
        return Ok(Track {
            content,
            measured: playable,
        });
    }

    /// Queue a `Stat` record for `file`.
    fn put_stat(
        &mut self,
        file: &Listed,
        cluster: u64,
        content: u128,
        measured: Option<(u16, StoredDecision)>,
    ) {
        let lib = self.lib.expect("cache must be unlocked");
        let input = cache_derive::stat_input(file.size, file.mtime_ns, &file.name);
        let version = match measured {
            Some((ver, _)) => ver.saturating_add(1),
            None => 0,
        };
        let derived = cache_record::derive(Kind::Stat, &lib, &input);
        let id = cache_record::stat_id(cluster, &derived);
        let val = cache_record::stat_value(
            content,
            measured.map(|(_, stored)| return stored),
        );
        self.unsaved_stat
            .extend(cache_record::encode_at(Kind::Stat, &lib, &input, &val, version, id));
    }

    /// Queue a measurement record and its companion `Stat` record carrying the decision.
    pub fn put_measurement(
        &mut self,
        view: &[Listed],
        cluster: &[u64],
        index: usize,
        content: u128,
        decision: Decision,
        version: u16,
    ) {
        let lib = self.lib.expect("cache must be unlocked");
        let stored = StoredDecision::Present(decision);
        let input = cache_derive::measure_input(content, self.identity);
        let val = stored.to_bytes();
        self.unsaved_measure
            .extend(cache_record::encode(Kind::Measure, &lib, &input, &val, version));
        self.put_stat(&view[index], cluster[index], content, Some((version, stored)));
    }

    /// Queue a `Forgotten` tombstone so subsequent lookups treat the track as unmeasured.
    pub fn forget_measurement(
        &mut self,
        view: &[Listed],
        cluster: &[u64],
        index: usize,
        content: u128,
        next_version: u16,
    ) {
        let lib = self.lib.expect("cache must be unlocked");
        let stored = StoredDecision::Forgotten;
        let input = cache_derive::measure_input(content, self.identity);
        let val = stored.to_bytes();
        self.unsaved_measure
            .extend(cache_record::encode(Kind::Measure, &lib, &input, &val, next_version));
        self.put_stat(&view[index], cluster[index], content, Some((next_version, stored)));
    }

    /// Queue a `Name` record directly (used when copying across generations without duplicates).
    pub(crate) fn ensure_name(
        &mut self,
        file: &Listed,
        content: u128,
    ) {
        let lib = self.lib.expect("cache must be unlocked");
        let parent = file.folder.last().map_or("", String::as_str);
        let input = cache_derive::name_input(file.size, parent, &file.name);
        let val = cache_record::content_value(content);
        self.unsaved_name
            .extend(cache_record::encode(Kind::Name, &lib, &input, &val, 0));
    }

    /// Return the next version to use for writing a `Measure` record for `content`.
    pub fn next_measure_version(
        &mut self,
        content: u128,
    ) -> io::Result<Option<u16>> {
        let found = self.lookup_measurements(&[Some(content)])?[0];
        match found {
            None => return Ok(Some(0)),
            Some((ver, _)) if ver < u16::MAX => return Ok(Some(ver + 1)),
            Some((ver, _)) => {
                tracing::warn!(ver, "measurement version exhausted; refusing keystream reuse");
                return Ok(None);
            }
        }
    }

    /// Bytes currently queued in memory awaiting `save`.
    pub fn unsaved_bytes(&self) -> usize {
        return self.unsaved_stat.len() + self.unsaved_name.len() + self.unsaved_measure.len();
    }

    /// Configured unsaved-byte threshold that triggers an automatic save.
    pub fn unsaved_threshold(&self) -> usize {
        return self.split.unsaved;
    }

    /// Flush unsaved records as new immutable segments (merging full tiers in the same call).
    pub fn save(&mut self) -> io::Result<()> {
        let stat = std::mem::take(&mut self.unsaved_stat);
        let name = std::mem::take(&mut self.unsaved_name);
        let measure = std::mem::take(&mut self.unsaved_measure);
        if let Some(ids_store) = self.ids.as_mut() {
            ids_store.save(&[name])?;
        }
        if let Some(measure_store) = self.measure.as_mut() {
            measure_store.save(&[measure, stat])?;
        }
        return Ok(());
    }

    /// Update locks for an **entire unit** (never pass a single page,
    /// or `last` count flips).
    /// Rebuilds whole once stored locks would pass twice a fresh build and prunes unreferenced lock dirs.
    pub fn relock(
        &mut self,
        view: &[Listed],
        fresh: &[bool],
        contents: &[Option<u128>],
    ) -> io::Result<u64> {
        let lib = self.lib.expect("cache must be unlocked");
        if view.is_empty() {
            return Ok(0);
        }
        let uk = unit_key(&lib, view);
        let (dir_id, last_count) = match self.units.get(&uk).copied() {
            Some(pair) => pair,
            None => (rand_u64()?, u64::MAX),
        };
        let changed = fresh.iter().any(|is_fresh| return *is_fresh) || last_count != view.len() as u64;
        if !changed {
            return Ok(0);
        }
        let all_groups = groups(view);
        let skipped = pass_through(view, &all_groups);
        let mut fresh_total: u64 = 0;
        for (folder, indices) in &all_groups {
            if skipped.contains(folder) {
                continue;
            }
            let opus_count = indices
                .iter()
                .filter(|idx| {
                    return Format::from_name(&view[**idx].name) == Format::Opus
                        && contents[**idx].is_some();
                })
                .count();
            fresh_total += cache_locks::lock_count(indices.len(), folder.is_empty()) as u64;
            fresh_total += cache_locks::lock_count(opus_count, folder.is_empty()) as u64;
        }
        self.lock_stores.remove(&dir_id);
        let mut store = self.open_lock_store(dir_id)?;
        let build_records = |only_changed: bool| -> Vec<u8> {
            let mut out: Vec<u8> = Vec::new();
            for (folder, indices) in &all_groups {
                if only_changed
                    && !folder.is_empty()
                    && !indices.iter().any(|idx| return fresh[*idx])
                {
                    continue;
                }
                if skipped.contains(folder) {
                    continue;
                }
                let time_members: Vec<cache_locks::Member> = indices
                    .iter()
                    .map(|idx| {
                        let file = &view[*idx];
                        return cache_locks::Member {
                            size: file.size,
                            digest: cache_locks::member_digest(file.size, file.mtime_ns, file.btime_ns),
                        };
                    })
                    .collect();
                let time_count = cache_locks::lock_count(time_members.len(), folder.is_empty());
                for rec in cache_locks::build(&time_members, self.salt, &lib, time_count) {
                    out.extend_from_slice(&rec);
                }
                let mut opus_members: Vec<cache_locks::Member> = Vec::new();
                for idx in indices {
                    if Format::from_name(&view[*idx].name) == Format::Opus
                        && let Some(cid) = contents[*idx]
                    {
                        opus_members.push(cache_locks::Member {
                            size: view[*idx].size,
                            digest: cache_locks::opus_digest(cid, view[*idx].size),
                        });
                    }
                }
                let opus_count = cache_locks::lock_count(opus_members.len(), folder.is_empty());
                for rec in cache_locks::build(
                    &opus_members,
                    self.salt ^ cache_locks::OPUS_SALT,
                    &lib,
                    opus_count,
                ) {
                    out.extend_from_slice(&rec);
                }
            }
            return out;
        };
        let mut records_bytes = build_records(true);
        let existing_count = store.records(0);
        let full = existing_count == 0
            || existing_count + (records_bytes.len() / cache_locks::REC_LEN) as u64 > 2 * fresh_total;
        if full {
            records_bytes = build_records(false);
        }
        let written = (records_bytes.len() / cache_locks::REC_LEN) as u64;
        if full {
            store.replace_all(&[records_bytes])?;
        } else {
            store.save(&[records_bytes])?;
        }
        self.units.insert(uk, (dir_id, view.len() as u64));
        write_units(&self.root, &lib, &self.units)?;
        return Ok(written);
    }
}

/// Content-derived unit key (smallest `Stat` ID in `view[0].folder` plus depth),
/// never a path.
pub fn unit_key(
    lib: &Key,
    view: &[Listed],
) -> [u8; 16] {
    let first_folder = &view[0].folder;
    let mut min_id = u64::MAX;
    for file in view {
        if &file.folder != first_folder {
            continue;
        }
        let input = cache_derive::stat_input(file.size, file.mtime_ns, &file.name);
        let id = cache_record::derive(Kind::Stat, lib, &input).id;
        min_id = min_id.min(id);
    }
    let depth_bytes = (first_folder.len() as u32).to_le_bytes();
    let digest = cache_derive::h(&[cache_derive::DOMAIN_UNITS, lib, &min_id.to_le_bytes(), &depth_bytes]);
    let mut out: [u8; 16] = [0_u8; 16];
    out.copy_from_slice(&digest[..16]);
    return out;
}

/// Identify non-root folders that hold no files of their own and exactly one child subfolder.
pub fn pass_through(
    view: &[Listed],
    all_groups: &[(Vec<String>, Vec<usize>)],
) -> HashSet<Vec<String>> {
    let own: HashSet<&[String]> = view.iter().map(|file| return file.folder.as_slice()).collect();
    let mut children: HashMap<&[String], usize> = HashMap::new();
    for (folder, _) in all_groups {
        if !folder.is_empty() {
            *children.entry(&folder[..folder.len() - 1]).or_insert(0) += 1;
        }
    }
    let mut out: HashSet<Vec<String>> = HashSet::new();
    for (folder, _) in all_groups {
        if !folder.is_empty()
            && !own.contains(folder.as_slice())
            && children.get(folder.as_slice()) == Some(&1)
        {
            out.insert(folder.clone());
        }
    }
    return out;
}

/// Group all file indices by every ancestor folder in the unit,
/// sorted shallowest first.
pub fn groups(view: &[Listed]) -> Vec<(Vec<String>, Vec<usize>)> {
    let mut map: BTreeMap<Vec<String>, Vec<usize>> = BTreeMap::new();
    for (idx, file) in view.iter().enumerate() {
        for depth in 0..=file.folder.len() {
            map.entry(file.folder[..depth].to_vec()).or_default().push(idx);
        }
    }
    let mut out: Vec<(Vec<String>, Vec<usize>)> = map.into_iter().collect();
    out.sort_by_key(|group| return group.0.len());
    return out;
}

/// Read and decrypt the sealed `units` table.
fn read_units(
    root: &Path,
    lib: &Key,
) -> io::Result<HashMap<[u8; 16], (u64, u64)>> {
    let mut out: HashMap<[u8; 16], (u64, u64)> = HashMap::new();
    let Ok(bytes) = fs::read(root.join("units")) else {
        return Ok(out);
    };
    if bytes.len() < 12 {
        return Ok(out);
    }
    let key = cache_derive::outer_key(lib, FAMILY_UNITS);
    let cipher = Aes256Gcm::new(&key.into());
    let mut nonce_bytes: [u8; 12] = [0_u8; 12];
    nonce_bytes.copy_from_slice(&bytes[..12]);
    let nonce = Nonce::from(nonce_bytes);
    let Ok(plain) = cipher.decrypt(&nonce, &bytes[12..]) else {
        return Ok(out);
    };
    let (entries, _) = plain.as_chunks::<32>();
    for entry in entries {
        let mut uk: [u8; 16] = [0_u8; 16];
        uk.copy_from_slice(&entry[..16]);
        let dir_id = u64::from_le_bytes([
            entry[16], entry[17], entry[18], entry[19], entry[20], entry[21], entry[22], entry[23],
        ]);
        let count = u64::from_le_bytes([
            entry[24], entry[25], entry[26], entry[27], entry[28], entry[29], entry[30], entry[31],
        ]);
        out.insert(uk, (dir_id, count));
    }
    return Ok(out);
}

/// Encrypt and atomically write the sealed `units` table.
fn write_units(
    root: &Path,
    lib: &Key,
    units: &HashMap<[u8; 16], (u64, u64)>,
) -> io::Result<()> {
    let mut plain: Vec<u8> = Vec::with_capacity(units.len() * 32);
    for (uk, (dir_id, count)) in units {
        plain.extend_from_slice(uk);
        plain.extend_from_slice(&dir_id.to_le_bytes());
        plain.extend_from_slice(&count.to_le_bytes());
    }
    let key = cache_derive::outer_key(lib, FAMILY_UNITS);
    let cipher = Aes256Gcm::new(&key.into());
    let mut nonce_bytes: [u8; 12] = [0_u8; 12];
    getrandom::fill(&mut nonce_bytes).map_err(|error| {
        return io::Error::other(format!("getrandom failed: {error}"));
    })?;
    let nonce = Nonce::from(nonce_bytes);
    let ciphertext = cipher.encrypt(&nonce, plain.as_slice()).map_err(|_| {
        return io::Error::other("AES-256-GCM units encryption failed");
    })?;
    let mut out: Vec<u8> = Vec::with_capacity(12 + ciphertext.len());
    out.extend_from_slice(&nonce_bytes);
    out.extend_from_slice(&ciphertext);
    return atomic_write(&root.join("units"), &out);
}
