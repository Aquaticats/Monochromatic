//! Store accessors and secret installation for one cache generation (behind `service`).

/// Import the cache type and shared constants this module extends.
use super::{
    Cache,
    FAMILY_IDS,
    FAMILY_MEASURE,
    MAX_IDENTITY_DIRS,
};
/// Import key derivation helpers.
use crate::cache_derive::{
    self,
    Key,
};
/// Import record kinds for store record widths.
use crate::cache_record::Kind;
/// Import the segment store and its configuration.
use crate::cache_store::{
    Config,
    Store,
};

/// Import filesystem helpers for the check and identity directories.
use std::fs;
/// Import the standard I/O result type.
use std::io;
/// Import the path type.
use std::path::{
    Path,
    PathBuf,
};

/// Import the atomic write helper.
use super::atomic_write;
/// Import the sealed units reader.
use super::units::read_units;

/// Store accessors and secret installation for the unlocked generation.
impl Cache {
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

    /// Reads done by the lock stores opened so far (for measuring).
    pub fn lock_reads(&self) -> (u64, u64, u64) {
        let mut calls: u64 = 0;
        let mut bytes: u64 = 0;
        let mut seeks: u64 = 0;
        for store in self.lock_stores.values() {
            calls += store.stats.read_calls;
            bytes += store.stats.read_bytes;
            seeks += store.stats.seeks;
        }
        return (calls, bytes, seeks);
    }

    /// Reads done by the size+name store alone (for measuring).
    pub fn ids_reads(&self) -> (u64, u64, u64) {
        return match self.ids.as_ref() {
            Some(store) => (store.stats.read_calls, store.stats.read_bytes, store.stats.seeks),
            None => (0, 0, 0),
        };
    }

    /// Reads done by the record stores (for measuring).
    pub fn store_reads(&self) -> (u64, u64, u64) {
        let (mut calls, mut bytes, mut seeks) = (0_u64, 0_u64, 0_u64);
        if let Some(store) = self.ids.as_ref() {
            calls += store.stats.read_calls;
            bytes += store.stats.read_bytes;
            seeks += store.stats.seeks;
        }
        if let Some(store) = self.measure.as_ref() {
            calls += store.stats.read_calls;
            bytes += store.stats.read_bytes;
            seeks += store.stats.seeks;
        }
        return (calls, bytes, seeks);
    }

    /// Install the unlocked secret and open `ids/` and `measure/<identity>/`.
    /// Retains up to `MAX_IDENTITY_DIRS` identity folders so a temporary downgrade preserves newer rows.
    pub(super) fn set_secret(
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

}
