//! Rebuilding the lock stores of one cache unit (behind `service`).
//!
//! What:
//! the `Cache::relock` method that updates the locks for a whole unit,
//! keeps a renamed unit's folder,
//! and removes folders the unit table no longer names.
//! Why:
//! lock rebuilding is its own part of the cache generation and lives apart so each file stays within the code-line budget.

/// Import the random helper.
use super::rand_u64;
/// Import the places a test stops a renewal at.
#[cfg(test)]
use super::unit_folders::StopAfter;
/// Import what the table keeps for a unit and how a unit is recognized.
use super::unit_folders::{
    UnitEntry,
    file_sketch,
    listing_digest,
    same_unit,
};
/// Import the folder grouping helpers and sealed units writer.
use super::units::{
    groups,
    pass_through,
    read_units,
    unit_key,
    write_units,
};
/// Import the cache type this module extends and the listing type it reads.
use super::{
    Cache,
    Listed,
};
/// Import Opus format classification for lock rebuilds.
use crate::cache_content::Format;
/// Import time and Opus lock helpers.
use crate::cache_locks;
/// Import the standard I/O result type.
use std::io;

/// Rebuilding the locks of one cache unit.
impl Cache {
    /// Update locks for an **entire unit** (never pass a single page,
    /// or `last` count flips).
    /// Rebuilds whole once stored locks would pass twice a fresh build,
    /// or when the unit is new under this name.
    ///
    /// Each unit keeps one folder:
    /// a unit renamed by a changed file keeps its folder,
    /// which is rewritten through `Store::replace_all`,
    /// so a kill or power loss leaves its old or its new locks.
    /// After the unit table is written,
    /// every folder under `locks/` that no entry of it names is removed.
    /// A table that cannot be read or written leaves every folder in place.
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
        // What:     The table, read at the first renewal. `take()` moves it out and leaves "nothing" behind;
        //           `match` takes the held one, else reads the file, and `?` returns a read error at once.
        // Why:      A table that cannot be read must not count as empty: every folder would then go.
        //           Any failure before the table is written leaves "nothing", so the next renewal reads it anew.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const units = this.units ?? readUnits(root, lib); this.units = undefined;
        // ```
        let mut units = match self.units.take() {
            Some(held) => held,
            None => read_units(&self.root, &lib)?,
        };
        // What:     The names this unit had before. `filter` keeps the entries that pass, `map` takes each name;
        //           `|(key, entry)|` takes a map entry apart, and `**key` reads through two references.
        // Why:      A changed file can rename a unit; its folder under an old name is still its folder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const earlier = [...units].filter(([key, e]) => key !== uk && sameUnit(e.sketch, sketch)).map(([key]) => key);
        // ```
        let earlier: Vec<[u8; 16]> = units
            .iter()
            .filter(|(key, entry)| return **key != uk && same_unit(&entry.sketch, &sketch))
            .map(|(key, _entry)| return *key)
            .collect();
        let any_fresh = fresh.iter().any(|is_fresh| return *is_fresh);
        // `get` answers the entry or nothing; `is_none_or` is "nothing, or the test holds".
        let changed = any_fresh
            || units
                .get(&uk)
                .is_none_or(|entry| return entry.digest != digest);
        if !changed && earlier.is_empty() {
            self.units = Some(units);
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
                            digest: cache_locks::member_digest(
                                file.size,
                                file.mtime_ns,
                                file.btime_ns,
                            ),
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
        // What:     The unit's folder: under its name, else under a name it had, else a new one.
        //           `map` acts only on a found value, and `or_else` tries the next source only when there was
        //           none, as TS `??` does.
        // Why:      Keeping the folder means no moment without one.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const dirId = units.get(uk)?.dirId ?? units.get(earlier[0])?.dirId ?? randomU64();
        // ```
        let known: Option<u64> = units
            .get(&uk)
            .or_else(|| return earlier.first().and_then(|key| return units.get(key)))
            .map(|entry| return entry.dir_id);
        let dir_id = match known {
            Some(dir) => dir,
            None => rand_u64()?,
        };
        self.lock_stores.remove(&dir_id);
        let mut store = self.open_lock_store(dir_id)?;
        let mut records_bytes = build_records(true);
        let existing_count = store.records(0);
        // With no row marked fresh, as when a file is gone, the appended records are the root folder's alone:
        // locks over the whole unit, without writing every folder's again.
        let full = existing_count == 0
            || !units.contains_key(&uk)
            || existing_count + (records_bytes.len() / cache_locks::REC_LEN) as u64
                > 2 * fresh_total;
        if full {
            records_bytes = build_records(false);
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
        // The table stops naming the unit under its earlier names, so their folders are no longer named.
        for key in &earlier {
            units.remove(key);
        }
        units.insert(
            uk,
            UnitEntry {
                dir_id,
                digest,
                sketch,
            },
        );
        write_units(&self.root, &lib, &units)?;
        #[cfg(test)]
        if self.stop_after == Some(StopAfter::Tabled) {
            return Err(io::Error::other("stopped after the table"));
        }
        // Only now, with the whole unit written and named, do folders nothing names go.
        self.remove_unnamed_folders(&units);
        self.units = Some(units);
        return Ok(written);
    }
}
