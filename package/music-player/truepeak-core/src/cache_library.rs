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

/// Import derivation helpers.
use crate::cache_derive::{
    self,
    Key,
};
/// Import single-generation cache types and helpers.
use crate::cache_flow::{
    self,
    Cache,
    DEFAULT_READ_SIZE,
    Listed,
    Opened,
    Track,
    atomic_write,
};
/// Import canonical decision and identity types.
use crate::decision::{
    Decision,
    DecisionKind,
};
use crate::policy::CacheIdentity;

/// Import AES-256-GCM for sealing `chain`.
use aes_gcm::{
    Aes256Gcm,
    KeyInit,
    Nonce,
    aead::Aead,
};

/// Import filesystem and I/O types.
use std::fs;
use std::io;
use std::path::{
    Path,
    PathBuf,
};

/// Normalized answer returned by each platform's OS keystore.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    /// Keystore returned a secret (checked against each generation's `check` file).
    Opened(Key),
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
    root: PathBuf,
    /// Newest first:
    /// index 0 is current,
    /// optional index 1 is previous.
    gens: Vec<(u64, Cache)>,
    identity: CacheIdentity,
    cap: usize,
    transient: usize,
    /// Count of rows copied from the previous generation during this handle's lifetime.
    pub copied: u64,
}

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
            copied: 0,
        });
    }

    /// Number of generations currently retained (always 1 or 2).
    pub fn generations(&self) -> usize {
        return self.gens.len();
    }

    /// Progressively try time locks for one completed folder subtree across retained generations.
    pub fn try_folder_locks(
        &mut self,
        folder: &[String],
        files: &[Listed],
    ) -> io::Result<bool> {
        let mut opened_any = false;
        for (_, cache) in &mut self.gens {
            if cache.try_folder_locks(folder, files)? {
                opened_any = true;
            }
        }
        if opened_any {
            self.follow_chain()?;
            self.write_chain()?;
        }
        return Ok(opened_any);
    }

    /// Complete unlock across generations using time locks,
    /// the keystore answer,
    /// Opus locks,
    /// and `chain`.
    pub fn unlock(
        &mut self,
        view: &[Listed],
        answer: Answer,
        opus_content: &mut dyn FnMut(usize) -> Option<u128>,
    ) -> io::Result<Unlocked> {
        let cur_ks = match answer {
            Answer::Opened(key) if self.gens[0].1.accepts(&key) => Some(Some(key)),
            Answer::NeedsYou => Some(None),
            _ => None,
        };
        let mut opened = self.gens[0].1.unlock(view, cur_ks, opus_content)?;
        self.follow_chain()?;
        if self.gens.len() > 1 && !self.gens[1].1.is_open() {
            let prev_ks = match answer {
                Answer::Opened(key) if self.gens[1].1.accepts(&key) => Some(Some(key)),
                _ => None,
            };
            let prev_opened = self.gens[1].1.unlock(view, prev_ks, opus_content)?;
            if !self.gens[0].1.is_open() && self.gens[1].1.is_open() {
                opened = prev_opened;
            }
        }
        self.write_chain()?;
        let prev_open_before_roll = self.gens.get(1).is_some_and(|slot| return slot.1.is_open());
        if !self.gens[0].1.is_open() && !prev_open_before_roll {
            if answer == Answer::NeedsYou {
                return Ok(Unlocked {
                    opened: Opened::Waiting,
                    previous_open: false,
                    reseal: None,
                });
            }
            let next_num = self.gens[0].0 + 1;
            if self.gens.len() > 1 {
                let (oldest_num, _) = self.gens.pop().expect("len checked > 1");
                fs::remove_dir_all(gen_dir(&self.root, oldest_num))?;
            }
            let (new_cap, old_cap) = generation_caps(self.cap, true);
            let mut fresh = Cache::open(&gen_dir(&self.root, next_num), self.identity, new_cap, self.transient)?;
            fresh.set_read_size(DEFAULT_READ_SIZE);
            opened = fresh.unlock(view, None, &mut |_| return None)?;
            let (prev_num, prev_cache) = self.gens.pop().expect("len >= 1");
            drop(prev_cache);
            let mut reopened_prev = Cache::open(&gen_dir(&self.root, prev_num), self.identity, old_cap, self.transient)?;
            reopened_prev.set_read_size(DEFAULT_READ_SIZE);
            self.gens = vec![(next_num, fresh), (prev_num, reopened_prev)];
        }
        let working_idx = self.working_index();
        let reseal = match (working_idx, answer) {
            (0, Answer::Opened(key)) if self.gens[0].1.secret() == Some(key) => None,
            (0, Answer::NeedsYou) => None,
            (0, _) => self.gens[0].1.secret(),
            _ => None,
        };
        let previous_open = self.gens.get(1).is_some_and(|slot| return slot.1.is_open());
        return Ok(Unlocked {
            opened,
            previous_open,
            reseal,
        });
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

    /// Attempt to open the previous generation using the current generation's `chain` blob.
    fn follow_chain(&mut self) -> io::Result<()> {
        if self.gens.len() < 2 || self.gens[1].1.is_open() {
            return Ok(());
        }
        let Some(cur_secret) = self.gens[0].1.secret() else {
            return Ok(());
        };
        let Ok(bytes) = fs::read(self.gens[0].1.root().join("chain")) else {
            return Ok(());
        };
        if bytes.len() < 12 {
            return Ok(());
        }
        let key = cache_derive::chain_key(&cur_secret);
        let cipher = Aes256Gcm::new(&key.into());
        let mut nonce_bytes: [u8; 12] = [0_u8; 12];
        nonce_bytes.copy_from_slice(&bytes[..12]);
        let nonce = Nonce::from(nonce_bytes);
        if let Ok(plain) = cipher.decrypt(&nonce, &bytes[12..])
            && plain.len() == 32
        {
            let mut prev_secret: Key = [0_u8; 32];
            prev_secret.copy_from_slice(&plain);
            self.gens[1].1.open_with(prev_secret)?;
        }
        return Ok(());
    }

    /// Write the `chain` blob once both generations are unlocked together.
    fn write_chain(&mut self) -> io::Result<()> {
        if self.gens.len() < 2 {
            return Ok(());
        }
        let (Some(cur_secret), Some(prev_secret)) = (self.gens[0].1.secret(), self.gens[1].1.secret()) else {
            return Ok(());
        };
        let chain_path = self.gens[0].1.root().join("chain");
        if chain_path.exists() {
            return Ok(());
        }
        let key = cache_derive::chain_key(&cur_secret);
        let cipher = Aes256Gcm::new(&key.into());
        let mut nonce_bytes: [u8; 12] = [0_u8; 12];
        getrandom::fill(&mut nonce_bytes).map_err(|error| {
            return io::Error::other(format!("getrandom failed: {error}"));
        })?;
        let nonce = Nonce::from(nonce_bytes);
        let ciphertext = cipher.encrypt(&nonce, prev_secret.as_slice()).map_err(|_| {
            return io::Error::other("AES-256-GCM chain encryption failed");
        })?;
        let mut out: Vec<u8> = Vec::with_capacity(12 + ciphertext.len());
        out.extend_from_slice(&nonce_bytes);
        out.extend_from_slice(&ciphertext);
        return atomic_write(&chain_path, &out);
    }

    /// Compute clusters for `page` under the active working generation.
    pub fn clusters(
        &self,
        page: &[Listed],
    ) -> Vec<u64> {
        return self.cache().clusters(page);
    }

    /// Preload the active working generation's `Stat` records into memory when they fit.
    pub fn preload(&mut self) -> io::Result<bool> {
        return self.cache_mut().preload();
    }

    /// Look up one page using precomputed clusters,
    /// falling through to the other open generation.
    pub fn lookup(
        &mut self,
        view: &[Listed],
        clusters: &[u64],
    ) -> io::Result<Vec<Option<Track>>> {
        let w = self.working_index();
        let mut found = self.gens[w].1.lookup(view, clusters)?;
        if self.gens.len() < 2 {
            return Ok(found);
        }
        let other_idx = 1 - w;
        if !self.gens[other_idx].1.is_open() {
            return Ok(found);
        }
        // Want rows that are missing, unmeasured, or only probe estimates (an older gen may hold exact).
        let want: Vec<usize> = (0..view.len())
            .filter(|idx| {
                return match found[*idx] {
                    None => true,
                    Some(track) => match track.measured {
                        None => true,
                        Some(decision) => decision.kind == DecisionKind::ProbeEstimate,
                    },
                };
            })
            .collect();
        if want.is_empty() {
            return Ok(found);
        }
        let other_clusters = self.gens[other_idx].1.clusters(view);
        let other_found = self.gens[other_idx].1.lookup(view, &other_clusters)?;
        for idx in want {
            let Some(Track {
                content: other_cid,
                measured: Some(other_decision),
            }) = other_found[idx]
            else {
                continue;
            };
            let existing = found[idx];
            let is_upgrade = match existing.and_then(|track| return track.measured) {
                None => true,
                Some(local) => {
                    local.kind == DecisionKind::ProbeEstimate
                        && other_decision.kind != DecisionKind::ProbeEstimate
                }
            };
            if !is_upgrade {
                continue;
            }
            let working_cache = &mut self.gens[w].1;
            if existing.is_none() {
                working_cache.ensure_name(&view[idx], other_cid);
            }
            if let Some(next_ver) = working_cache.next_measure_version(other_cid)? {
                working_cache.put_measurement(
                    view,
                    clusters,
                    idx,
                    other_cid,
                    other_decision,
                    next_ver,
                );
            }
            found[idx] = Some(Track {
                content: other_cid,
                measured: Some(other_decision),
            });
            self.copied += 1;
        }
        return Ok(found);
    }

    /// Convenience wrapper computing clusters for `view` and running [`Library::lookup`].
    pub fn lookup_page(
        &mut self,
        view: &[Listed],
    ) -> io::Result<(Vec<Option<Track>>, Vec<u64>)> {
        let clusters = self.clusters(view);
        let found = self.lookup(view, &clusters)?;
        return Ok((found, clusters));
    }

    /// Resolve a track after reading its content ID.
    pub fn resolve(
        &mut self,
        view: &[Listed],
        clusters: &[u64],
        index: usize,
        content: u128,
    ) -> io::Result<Track> {
        return self.cache_mut().resolve(view, clusters, index, content);
    }

    /// Store a measurement in the working generation.
    pub fn put_measurement(
        &mut self,
        view: &[Listed],
        clusters: &[u64],
        index: usize,
        content: u128,
        decision: Decision,
        version: u16,
    ) {
        self.cache_mut()
            .put_measurement(view, clusters, index, content, decision, version);
    }

    /// Flush unsaved records in the working generation.
    pub fn save(&mut self) -> io::Result<()> {
        return self.cache_mut().save();
    }

    /// Update locks for an entire unit in the working generation.
    pub fn relock(
        &mut self,
        view: &[Listed],
        fresh: &[bool],
        contents: &[Option<u128>],
    ) -> io::Result<u64> {
        return self.cache_mut().relock(view, fresh, contents);
    }

    /// Seal the selected track path under the working generation's secret.
    pub fn seal_session_selected(
        &self,
        plaintext: &[u8],
    ) -> Option<Vec<u8>> {
        let secret = self.cache().secret()?;
        return cache_flow::seal_session_selected(&secret, plaintext).ok();
    }

    /// Open a sealed selected track path using whichever retained generation is open.
    pub fn open_session_selected(
        &self,
        sealed: &[u8],
    ) -> Option<Vec<u8>> {
        for (_, cache) in &self.gens {
            if let Some(secret) = cache.secret()
                && let Some(plain) = cache_flow::open_session_selected(&secret, sealed)
            {
                return Some(plain);
            }
        }
        return None;
    }

    /// Compute an opaque reference for plain state files under the working generation's secret.
    pub fn opaque_ref(
        &self,
        content: u128,
    ) -> Option<[u8; 16]> {
        let secret = self.cache().secret()?;
        return Some(cache_flow::opaque_ref(&secret, content));
    }
}
