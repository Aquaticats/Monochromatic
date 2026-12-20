//! Page clustering and the page lookup for one cache generation (behind `service`).

/// Import the cache types and array indexes this module extends.
use super::{
    ARRAY_NAME,
    ARRAY_STAT,
    Cache,
    Listed,
    Track,
};
/// Import key derivation helpers.
use crate::cache_derive;
/// Import record encoding and decoding helpers.
use crate::cache_record::{
    self,
    Kind,
    StoredDecision,
};

/// Import the set type used for hinted indices.
use std::collections::HashSet;
/// Import the standard I/O result type.
use std::io;

/// Page clustering and page lookup against the measurement and id stores.
impl Cache {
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

    /// Prefetch one page and report whether its records fit within the configured read size.
    /// When the page is too wide,
    /// nothing is read and the caller narrows to the screen's rows or folders.
    pub fn prefetch_page(
        &mut self,
        cluster: &[u64],
    ) -> io::Result<bool> {
        if self.read_size == 0 || cluster.is_empty() {
            return Ok(true);
        }
        let Some(measure) = self.measure.as_mut() else {
            return Ok(true);
        };
        let cap = self.read_size.min(measure.cache_bytes() / 2);
        if cap == 0 {
            return Ok(true);
        }
        let mut pages: Vec<u64> = cluster.iter().map(|c| return c >> 16).collect();
        pages.sort_unstable();
        pages.dedup();
        if pages.len() > 4 {
            return Ok(false);
        }
        for page_key in pages {
            let too_wide = measure.prefetch_range(
                ARRAY_STAT,
                page_key << 40,
                (page_key + 1) << 40,
                cap,
            )?;
            if too_wide {
                return Ok(false);
            }
        }
        return Ok(true);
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

}
