//! Record queueing for one cache generation (behind `service`).

/// Import the cache types this module extends.
use super::{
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
/// Import the canonical decision type.
use crate::decision::Decision;

/// Import the standard I/O result type.
use std::io;

/// Record queueing for one cache generation.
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
        self.unsaved_name.extend(cache_record::encode(
            Kind::Name,
            &lib,
            &name_in,
            &name_val,
            0,
        ));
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
        self.unsaved_measure.extend(cache_record::encode(
            Kind::Measure,
            &lib,
            &input,
            &val,
            version,
        ));
        self.put_stat(
            &view[index],
            cluster[index],
            content,
            Some((version, stored)),
        );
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
        self.unsaved_measure.extend(cache_record::encode(
            Kind::Measure,
            &lib,
            &input,
            &val,
            next_version,
        ));
        self.put_stat(
            &view[index],
            cluster[index],
            content,
            Some((next_version, stored)),
        );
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
                tracing::warn!(
                    ver,
                    "measurement version exhausted; refusing keystream reuse"
                );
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
}
