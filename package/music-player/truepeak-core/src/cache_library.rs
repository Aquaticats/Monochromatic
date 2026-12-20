//! Multi-generation wrapper handling broken or unavailable OS keystores (behind `service`).
//!
//! Improvements over the bundle's `reference/src/library.rs`:
//! - Strict cap splitting:
//!   generation 0 gets `7/8` of `cap` and generation 1 gets `1/8` when two
//!   generations exist (so combined caches never exceed `cap`).
//! - Exposes `try_folder_locks`,
//!   `clusters`,
//!   `preload`,
//!   `seal_session_selected`,
//!   `open_session_selected`,
//!   and `opaque_ref`.
//! - `lookup` accepts caller-provided `clusters` (and defaults to computing them via `lookup_page`).
//! - Fall-through copying upgrades `ProbeEstimate` rows when the other generation holds an exact decision,
//!   and avoids writing duplicate `Name` rows when `content` is already known.

/// Import the secret key type shared with the keystore answers.
use crate::cache_derive::Key;
/// Import single-generation cache types and constants.
use crate::cache_flow::{
    Cache,
    DEFAULT_READ_SIZE,
    Listed,
    Opened,
};
/// Import the canonical cache identity type.
use crate::policy::CacheIdentity;

/// Import filesystem and I/O types.
use std::fs;
/// Import the standard I/O result type.
use std::io;
/// Import path types.
use std::path::{
    Path,
    PathBuf,
};

/// Unlock across generations and the `chain` blob bridging them.
mod unlock;
/// Page operations delegated to the active generation.
mod lookup;

/// Normalized answer returned by each platform's OS keystore.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    /// Keystore returned a secret (checked against each generation's `check` file).
    Opened(
        /// Secret that must match the generation's `check` file.
        Key,
    ),
    /// Keystore holds an item but waits on user authentication/unlock.
    NeedsYou,
    /// Keystore daemon is absent,
    /// unreachable,
    /// or timed out.
    Unreachable,
    /// Keystore answered,
    /// but our item is missing or cannot decrypt.
    Lost,
}

/// Outcome of unlocking a `Library`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Unlocked {
    /// How the working generation opened (`Waiting` or `New` when applicable).
    pub opened: Opened,
    /// Whether the previous generation is also open for fall-through reads.
    pub previous_open: bool,
    /// Secret the platform code should try to seal in the keystore (best-effort on `Unreachable`).
    pub reseal: Option<Key>,
}

/// Generation directory path helper.
fn gen_dir(
    root: &Path,
    number: u64,
) -> PathBuf {
    return root.join(format!("gen-{number:016x}"));
}

/// Compute per-generation cache caps so the sum never exceeds `total_cap`.
fn generation_caps(
    total_cap: usize,
    has_previous: bool,
) -> (usize, usize) {
    if has_previous {
        let prev = total_cap / 8;
        return (total_cap - prev, prev);
    }
    return (total_cap, 0);
}

/// Multi-generation peak cache root managing at most two generations.
pub struct Library {
    /// Library root folder holding every `gen-<hex>` generation directory.
    root: PathBuf,
    /// Newest first:
    /// index 0 is current,
    /// optional index 1 is previous.
    gens: Vec<(u64, Cache)>,
    /// Cache identity tuple applied to every generation this library opens.
    identity: CacheIdentity,
    /// Total resident cap split across the retained generations.
    cap: usize,
    /// Transient sorting budget handed to each generation.
    transient: usize,
    /// Active read-size cap for page prefetching across generations.
    read_size: usize,
    /// Count of rows copied from the previous generation during this handle's lifetime.
    pub copied: u64,
}

/// Open and unlock the retained cache generations.
impl Library {
    /// Open (or initialize) the cache library root at `root`.
    pub fn open(
        root: &Path,
        identity: CacheIdentity,
        cap: usize,
        transient: usize,
    ) -> io::Result<Library> {
        fs::create_dir_all(root)?;
        let mut numbers: Vec<u64> = Vec::new();
        for entry in fs::read_dir(root)?.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if let Some(hex_part) = name.strip_prefix("gen-")
                && let Ok(parsed) = u64::from_str_radix(hex_part, 16)
            {
                numbers.push(parsed);
            }
        }
        numbers.sort_unstable_by(|left, right| return right.cmp(left));
        for old_num in numbers.iter().skip(2) {
            fs::remove_dir_all(gen_dir(root, *old_num))?;
        }
        numbers.truncate(2);
        if numbers.is_empty() {
            numbers.push(1);
        }
        let (cur_cap, prev_cap) = generation_caps(cap, numbers.len() > 1);
        let mut gens: Vec<(u64, Cache)> = Vec::with_capacity(numbers.len());
        for (idx, num) in numbers.iter().enumerate() {
            let gen_cap = if idx == 0 {
                cur_cap
            } else {
                prev_cap
            };
            let mut cache = Cache::open(&gen_dir(root, *num), identity, gen_cap, transient)?;
            cache.set_read_size(DEFAULT_READ_SIZE);
            gens.push((*num, cache));
        }
        return Ok(Library {
            root: root.to_path_buf(),
            gens,
            identity,
            cap,
            transient,
            read_size: DEFAULT_READ_SIZE,
            copied: 0,
        });
    }

    /// Number of generations currently retained (always 1 or 2).
    pub fn generations(&self) -> usize {
        return self.gens.len();
    }

    /// Whether any retained generation accepts `key` as its library secret.
    ///
    /// An uninitialized generation accepts any secret.
    /// This matches `Cache::accepts`.
    pub fn accepts_secret(
        &self,
        key: &Key,
    ) -> bool {
        for (_number, cache) in &self.gens {
            if cache.accepts(key) {
                return true;
            }
        }
        return false;
    }

    /// Progressively try time locks for one completed folder subtree across retained generations.
    /// What:
    ///     `try_folder_locks` tries `folder`'s time locks in every generation that is still closed
    ///     and reports whether a lock newly opened any of them.
    /// Why:
    ///     A listing reports each finished folder once,
    ///     and a generation already open from the keystore or an earlier lock needs no lock attempt.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// tryFolderLocks(folder: string[], files: Listed[]): boolean {
    ///   let opened = false;
    ///   for (const cache of this.gens) if (!cache.isOpen() && cache.tryFolderLocks(folder, files)) opened = true;
    ///   if (opened) { this.followChain(); this.writeChain(); }
    ///   return opened;
    /// }
    /// ```
    pub fn try_folder_locks(
        &mut self,
        folder: &[String],
        files: &[Listed],
    ) -> io::Result<bool> {
        // What:     Remember whether any closed generation opened from this folder's lock.
        // Why:      The actor reports a notice only when a lock actually opened the store.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let openedAny = false;
        // ```
        let mut opened_any: bool = false;
        // What:     Walk the retained generations and try the lock only on a closed one.
        // Why:      `Cache::try_folder_locks` returns true for an already-open generation,
        //           which would otherwise look like a fresh lock opening.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const [, cache] of this.gens) if (!cache.isOpen() && cache.tryFolderLocks(folder, files)) openedAny = true;
        // ```
        for (_number, cache) in &mut self.gens {
            if cache.is_open() {
                continue;
            }
            if cache.try_folder_locks(folder, files)? {
                opened_any = true;
            }
        }
        // What:     Link both generations once a lock opened one of them.
        // Why:      The chain blob lets the working generation read the other one later.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (openedAny) { this.followChain(); this.writeChain(); }
        // ```
        if opened_any {
            self.follow_chain()?;
            self.write_chain()?;
        }
        // What:     Report whether a lock newly opened a generation. Tail expression.
        // Why:      The caller decides whether to wake resume waiters and report the lock event.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return openedAny;
        // ```
        return Ok(opened_any);
    }

    /// Return the index of the generation accepting writes (0 when open,
    /// else 1).
    fn working_index(&self) -> usize {
        if self.gens[0].1.is_open() || self.gens.len() < 2 {
            return 0;
        }
        return 1;
    }

    /// Borrow the active working generation mutably.
    pub fn cache_mut(&mut self) -> &mut Cache {
        let idx = self.working_index();
        return &mut self.gens[idx].1;
    }

    /// Borrow the active working generation immutably.
    pub fn cache(&self) -> &Cache {
        let idx = self.working_index();
        return &self.gens[idx].1;
    }
}
