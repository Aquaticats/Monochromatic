//! Time-lock and fallback unlock steps for one cache generation (behind `service`).

/// Import the cache type and shared constants this module extends.
use super::{
    Cache,
    FAMILY_LOCKS,
    Listed,
    Opened,
};
/// Import key derivation helpers.
use crate::cache_derive::{
    self,
    Key,
};
/// Import Opus format classification for lock recovery.
use crate::cache_content::Format;
/// Import time and Opus lock helpers.
use crate::cache_locks;
/// Import the segment store and its configuration.
use crate::cache_store::{
    Config,
    Store,
};

/// Import the map type caching Opus content lookups.
use std::collections::HashMap;
/// Import filesystem reads for lock and check files.
use std::fs;
/// Import the standard I/O result type.
use std::io;

/// Import the folder grouping and pass-through helpers.
use super::units::{
    groups,
    pass_through,
};

/// Time-lock lookup and the keystore and Opus fallback unlock path.
impl Cache {
    /// Open a unit's lock store directory.
    pub(super) fn open_lock_store(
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
        let all_groups = groups(view);
        let skipped = pass_through(view, &all_groups);
        for (folder, indices) in all_groups {
            if skipped.contains(&folder) {
                continue;
            }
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
        let skipped = pass_through(view, &deep);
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
                if skipped.contains(folder) {
                    continue;
                }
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

}
