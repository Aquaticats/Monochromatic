//! Record queueing and lock rebuilds for one cache generation (behind `service`).

/// Import the cache types this module extends.
use super::{
    Cache,
    Listed,
    Track,
};
/// Import key derivation helpers.
use crate::cache_derive;
/// Import Opus format classification for lock rebuilds.
use crate::cache_content::Format;
/// Import time and Opus lock helpers.
use crate::cache_locks;
/// Import record encoding and decoding helpers.
use crate::cache_record::{
    self,
    Kind,
    StoredDecision,
};
/// Import the canonical decision type.
use crate::decision::Decision;

/// Import the standard I/O result type.
use std::io;

/// Import the random helper.
use super::rand_u64;
/// Import the folder grouping helpers and sealed units writer.
use super::units::{
    groups,
    pass_through,
    unit_key,
    write_units,
};

/// Record queueing and lock rebuilds for one cache generation.
impl Cache {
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
