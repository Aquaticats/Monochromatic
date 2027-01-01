//! Measurement lookup and `Stat` record queueing for one cache generation (behind `service`).

/// Import the cache type and shared constants this module extends.
use super::{
    ARRAY_MEASURE,
    Cache,
    Listed,
};
/// Import key derivation helpers.
use crate::cache_derive;
/// Import record encoding and decoding helpers.
use crate::cache_record::{
    self,
    Kind,
    StoredDecision,
};

/// Import the standard I/O result type.
use std::io;

/// Measurement lookup and `Stat` record queueing.
impl Cache {
    /// Look up newest measurement records for a slice of optional content IDs.
    pub(super) fn lookup_measurements(
        &mut self,
        contents: &[Option<u128>],
    ) -> io::Result<Vec<Option<(u16, StoredDecision)>>> {
        let lib = self.lib.expect("cache must be unlocked");
        let mut out: Vec<Option<(u16, StoredDecision)>> = vec![None; contents.len()];
        let Some(measure) = self.measure.as_mut() else {
            return Ok(out);
        };
        let inputs: Vec<Option<Vec<u8>>> = contents
            .iter()
            .map(|cid_opt| {
                return cid_opt.map(|cid| return cache_derive::measure_input(cid, self.identity));
            })
            .collect();
        let mut iter = (0..contents.len())
            .filter(|idx| return inputs[*idx].is_some())
            .map(|idx| {
                let input = inputs[idx].as_deref().unwrap_or(&[]);
                let id = cache_record::derive(Kind::Measure, &lib, input).id;
                return (id, idx as u64);
            });
        measure.batch_until(
            ARRAY_MEASURE,
            &mut iter,
            &mut |tag, recs| {
                let idx = tag as usize;
                let Some(input) = inputs[idx].as_deref() else {
                    return false;
                };
                match cache_record::pick(Kind::Measure, &lib, input, recs) {
                    Some((_, val)) => {
                        return StoredDecision::from_bytes(&val)
                            .is_some_and(StoredDecision::is_final);
                    }
                    None => return false,
                }
            },
            &mut |tag, recs| {
                let idx = tag as usize;
                let Some(input) = inputs[idx].as_deref() else {
                    return;
                };
                if let Some((ver, val)) = cache_record::pick(Kind::Measure, &lib, input, recs)
                    && let Some(stored) = StoredDecision::from_bytes(&val)
                {
                    out[idx] = Some((ver, stored));
                }
            },
        )?;
        return Ok(out);
    }

    /// Queue a `Stat` record for `file`.
    pub(super) fn put_stat(
        &mut self,
        file: &Listed,
        cluster: u64,
        content: u128,
        measured: Option<(u16, StoredDecision)>,
    ) {
        let lib = self.lib.expect("cache must be unlocked");
        let input = cache_derive::stat_input(file.size, file.mtime_ns, &file.name);
        let version = match measured {
            Some((ver, _)) => ver.saturating_add(1),
            None => 0,
        };
        let derived = cache_record::derive(Kind::Stat, &lib, &input);
        let id = cache_record::stat_id(cluster, &derived);
        let val = cache_record::stat_value(content, measured.map(|(_, stored)| return stored));
        self.unsaved_stat.extend(cache_record::encode_at(
            Kind::Stat,
            &lib,
            &input,
            &val,
            version,
            id,
        ));
    }
}
