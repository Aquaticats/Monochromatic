//! Store accessors and secret installation for one cache generation (behind `service`).

/// Import the cache type and shared constants this module extends.
use super::{
    Cache,
    FAMILY_IDS,
    FAMILY_MEASURE,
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
use std::path::Path;

/// Import the unforced replacing write.
use super::replace_through_rename;

/// What:
///     `fn whole_check(bytes: &[u8]) -> Option<[u8; 8]>` answers the stored check,
///     or `None` for one a power loss left empty,
///     cut short or zeroed.
///     `&[u8]` is a borrowed byte slice (not an owned `Vec<u8>`) and `[u8; 8]` exactly eight bytes.
/// Why:
///     A torn check must not refuse the store's own secret.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const wholeCheck = (bytes) => bytes.length === 8 && bytes.some((b) => b !== 0) ? bytes : undefined;
/// ```
pub(super) fn whole_check(bytes: &[u8]) -> Option<[u8; 8]> {
    let check: [u8; 8] = bytes.try_into().ok()?;
    return (check != [0_u8; 8]).then_some(check);
}

/// Store accessors and secret installation for the unlocked generation.
impl Cache {
    /// Whether a store has been initialized in this directory (`check` exists).
    pub fn has_store(&self) -> bool {
        // What:     A check that reads but is torn counts as absent; one that cannot be read at all does not.
        //           `is_none_or` is true when there is no error kind to object to.
        // Why:      The check is not forced to the disk, so a power loss can leave it empty.
        //           A permission or input/output error must not look like a new store.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { return whole(readFileSync(check)); } catch (error) { return error.code !== "ENOENT"; }
        // ```
        return match fs::read(self.root.join("check")) {
            Ok(bytes) => whole_check(&bytes).is_some(),
            Err(error) => error.kind() != io::ErrorKind::NotFound,
        };
    }

    /// Whether `key` matches this store's `check` file (true when no store exists yet).
    pub fn accepts(
        &self,
        key: &Key,
    ) -> bool {
        match fs::read(self.root.join("check")) {
            Ok(bytes) => {
                return whole_check(&bytes)
                    .is_none_or(|expected| return expected == cache_derive::secret_check(key));
            }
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
            Some(store) => (
                store.stats.read_calls,
                store.stats.read_bytes,
                store.stats.seeks,
            ),
            None => (0, 0, 0),
        };
    }

    /// What:
    ///     `pub fn store_reads(&self) -> (u64, u64, u64)` reports the cumulative physical reads of the `ids/`
    ///     and `measure/<identity>/` stores as `(read calls, bytes read, seeks)`.
    /// Why:
    ///     Tests and diagnostics count store reads to prove a page lookup costs one read instead of one per row;
    ///     lock-store reads stay out so a time-lock open does not blur the page cost.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const storeReads = (cache: Cache): [number, number, number] => {
    ///   let calls = 0, bytes = 0, seeks = 0;
    ///   for (const store of [cache.ids, cache.measure]) {
    ///     if (!store) continue;
    ///     calls += store.stats.readCalls;
    ///     bytes += store.stats.readBytes;
    ///     seeks += store.stats.seeks;
    ///   }
    ///   return [calls, bytes, seeks];
    /// };
    /// ```
    pub fn store_reads(&self) -> (u64, u64, u64) {
        // What:     Start every counter at zero before the two stores are folded in.
        // Why:      A cache opened before its secret is set has neither store, so its counters are zero.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let calls = 0, bytes = 0, seeks = 0;
        // ```
        let mut calls: u64 = 0;
        let mut bytes: u64 = 0;
        let mut seeks: u64 = 0;
        // What:     `for store in [self.ids.as_ref(), self.measure.as_ref()].into_iter().flatten()` visits each
        //           opened store once. `as_ref` borrows the `Option<Store>` as `Option<&Store>`; `flatten` skips the
        //           `None` slots, and `into_iter` turns the array into a walkable sequence.
        // Why:      Both record stores count toward the page read cost, and unopened stores have nothing to add.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const store of [ids, measure]) if (store) { calls += store.stats.readCalls; bytes += store.stats.readBytes; seeks += store.stats.seeks; }
        // ```
        for store in [self.ids.as_ref(), self.measure.as_ref()]
            .into_iter()
            .flatten()
        {
            calls += store.stats.read_calls;
            bytes += store.stats.read_bytes;
            seeks += store.stats.seeks;
        }
        // What:     Return the three sums as a tuple.
        // Why:      Callers subtract two readings to price one lookup.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return [calls, bytes, seeks];
        // ```
        return (calls, bytes, seeks);
    }

    /// Install the unlocked secret and open `ids/` and `measure/<identity>/`.
    /// Deletes every other identity folder:
    /// a changed identity measures again,
    /// with no downgrade cache.
    pub(super) fn set_secret(
        &mut self,
        key: Key,
    ) -> io::Result<()> {
        self.lib = Some(key);
        if !self.has_store() {
            replace_through_rename(&self.root.join("check"), &cache_derive::secret_check(&key))?;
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
            for entry in entries.flatten() {
                if entry.file_name().to_string_lossy() == mine {
                    continue;
                }
                let path = entry.path();
                if path.is_dir() {
                    fs::remove_dir_all(path)?;
                } else {
                    fs::remove_file(path)?;
                }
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
        // The next renewal reads the unit table under this secret.
        self.units = None;
        return Ok(());
    }
}
