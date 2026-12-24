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
/// Import what the table keeps for a unit and how a unit is recognized.
use super::unit_folders::{
    UnitEntry,
    file_sketch,
    listing_digest,
    same_unit,
};
/// Import the places a test stops a renewal at.
#[cfg(test)]
use super::unit_folders::StopAfter;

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
    /// Rebuilds whole once stored locks would pass twice a fresh build,
    /// when the unit is new under this name,
    /// or when its lengths and times changed and no row is marked fresh.
    ///
    /// Each unit keeps one folder:
    /// a unit renamed by a changed file keeps its folder,
    /// which is rewritten through `Store::replace_all`,
    /// so a kill or power loss leaves its old or its new locks.
    /// Other folders of the unit are removed only after that write.
    /// Nothing is forced to the disk:
    /// locks are made again from the secret.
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
        let digest = listing_digest(&lib, view);
        let sketch = file_sketch(&lib, view);
        // What:     The names this unit had before. `filter` keeps the entries that pass, `map` takes each name;
        //           `|(key, entry)|` takes a map entry apart, and `**key` reads through two references.
        // Why:      A changed file can rename a unit; its folder under an old name is still its folder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const earlier = [...units].filter(([key, e]) => key !== uk && sameUnit(e.sketch, sketch)).map(([key]) => key);
        // ```
        let earlier: Vec<[u8; 16]> = self
            .units
            .iter()
            .filter(|(key, entry)| return **key != uk && same_unit(&entry.sketch, &sketch))
            .map(|(key, _entry)| return *key)
            .collect();
        let any_fresh = fresh.iter().any(|is_fresh| return *is_fresh);
        // `get` answers the entry or nothing; `is_none_or` is "nothing, or the test holds".
        let changed = any_fresh
            || self.units.get(&uk).is_none_or(|entry| return entry.digest != Some(digest));
        if !changed && earlier.is_empty() {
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
        let build_records = |only_changed: bool, with_opus: bool| -> Vec<u8> {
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
                // Folders from before are recognized by time locks alone:
                // Opus locks of the same files are the same under other times, in another unit.
                if !with_opus {
                    continue;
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
        // What:     The unit's folder: under its name, else under a name it had, else a folder from before that
        //           holds some of its records, else a new one. `map` acts only on a found value, and
        //           `or_else` tries the next source only when there was none, as TS `??` does.
        // Why:      Keeping the folder means no moment without one.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const known = units.get(uk)?.dirId ?? units.get(earlier[0])?.dirId ?? folderFromBefore();
        // ```
        let known: Option<u64> = self
            .units
            .get(&uk)
            .or_else(|| return earlier.first().and_then(|key| return self.units.get(key)))
            .map(|entry| return entry.dir_id);
        // Folders no entry with a sample names are from before: an entry without one, or no entry.
        let sampled: Vec<u64> = self
            .units
            .values()
            .filter(|entry| return !entry.sketch.is_empty())
            .map(|entry| return entry.dir_id)
            .collect();
        let time_locks = build_records(false, false);
        let mut from_before: Vec<(u64, Option<usize>)> = self
            .lock_dirs()
            .into_iter()
            .filter(|dir| return !sampled.contains(dir) && Some(*dir) != known)
            .map(|dir| return (dir, self.shared_records(dir, &time_locks)))
            .filter(|(_dir, shared)| return shared.is_none_or(|count| return count > 0))
            .collect();
        // The folder holding most of the unit's records comes last, where `pop` takes it.
        from_before.sort_by_key(|(_dir, shared)| return *shared);
        let adopted: Option<u64> = if known.is_none() && from_before.last().is_some_and(|found| return found.1.is_some()) {
            from_before.pop().map(|found| return found.0)
        } else {
            None
        };
        let dir_id = match known.or(adopted) {
            Some(dir) => dir,
            None => rand_u64()?,
        };
        self.lock_stores.remove(&dir_id);
        let mut store = self.open_lock_store(dir_id)?;
        let mut records_bytes = build_records(true, true);
        let existing_count = store.records(0);
        let full = existing_count == 0
            || !any_fresh
            || !self.units.contains_key(&uk)
            || existing_count + (records_bytes.len() / cache_locks::REC_LEN) as u64 > 2 * fresh_total;
        if full {
            records_bytes = build_records(false, true);
        }
        let written = (records_bytes.len() / cache_locks::REC_LEN) as u64;
        if full {
            store.replace_all(&[records_bytes])?;
        } else {
            store.save(&[records_bytes])?;
        }
        #[cfg(test)]
        if self.stop_after == Some(StopAfter::Written) {
            return Err(io::Error::other("stopped after the write"));
        }
        // Only now, with the whole unit written, do its other folders go.
        for (dir, _shared) in from_before {
            if dir != dir_id && self.remove_lock_dir(dir) {
                self.units.retain(|_key, entry| return entry.dir_id != dir);
            }
        }
        for key in earlier {
            // `remove` hands the entry out, so a folder that would not go can be put back.
            let Some(entry) = self.units.remove(&key) else {
                continue;
            };
            if entry.dir_id != dir_id && !self.remove_lock_dir(entry.dir_id) {
                self.units.insert(key, entry);
            }
        }
        #[cfg(test)]
        if self.stop_after == Some(StopAfter::Removed) {
            return Err(io::Error::other("stopped after the removal"));
        }
        self.units.insert(uk, UnitEntry {
            dir_id,
            digest: Some(digest),
            sketch,
        });
        write_units(&self.root, &lib, &self.units)?;
        return Ok(written);
    }
}
