//! Manifest and segment writes for a segment store (behind `service`).

/// Import the store types and manifest constants this module extends.
use super::{
    MANIFEST_HEAD,
    Seg,
    Store,
    sync_dir,
};
/// Import segment naming and key helpers.
use super::segment_format::{
    build_seg_cipher,
    new_seg_id,
    rec_id,
    seg_file,
};
/// Import the streaming level writer.
use super::segment_writer::LevelWriter;
/// Import hex formatting for segment ids.
use crate::cache_derive::hex;

/// Import the map type grouping segments by size tier.
use std::collections::HashMap;
/// Import filesystem helpers for manifests and segments.
use std::fs;
/// Import standard I/O types and the write trait.
use std::io::{
    self,
    Write,
};
/// Import path types for renamed segment files.
use std::path::PathBuf;
/// Import XXH3-64 for manifest checksums.
use twox_hash::XxHash3_64;

/// Manifest and segment writes for a store.
impl Store {
    /// Write the alternating `manifest-a` / `manifest-b` file with XXH3-64 check line.
    pub(super) fn write_manifest(
        &mut self,
        sync: bool,
    ) -> io::Result<()> {
        self.seq += 1;
        let mut body = format!("{MANIFEST_HEAD} {}\n", self.seq);
        for seg in &self.segs {
            body.push_str(&hex(&seg.id.to_be_bytes()));
            for arr_levels in &seg.levels {
                body.push(' ');
                let counts: Vec<String> = arr_levels
                    .iter()
                    .map(|val| return val.to_string())
                    .collect();
                body.push_str(&counts.join(","));
            }
            body.push('\n');
        }
        let checksum = XxHash3_64::oneshot(body.as_bytes());
        body.push_str(&format!("check {checksum:016x}\n"));
        let name = if self.seq.is_multiple_of(2) {
            "manifest-a"
        } else {
            "manifest-b"
        };
        let tmp_path = self.dir.join(format!("{name}.tmp"));
        let mut file = fs::File::create(&tmp_path)?;
        file.write_all(body.as_bytes())?;
        self.stats.written_bytes += body.len() as u64;
        if sync {
            file.sync_all()?;
            self.stats.fsyncs += 1;
        }
        fs::rename(&tmp_path, self.dir.join(name))?;
        if sync {
            sync_dir(&self.dir)?;
            self.stats.fsyncs += 1;
        }
        return Ok(());
    }

    /// Write one new segment from raw per-array record byte slices.
    fn write_segment(
        &mut self,
        arrays: &[Vec<u8>],
        sync: bool,
    ) -> io::Result<Seg> {
        let seg_id = new_seg_id()?;
        let cipher = build_seg_cipher(&self.cfg.key, seg_id);
        let mut levels: Vec<Vec<u64>> = Vec::with_capacity(arrays.len());
        let mut renames: Vec<(PathBuf, PathBuf)> = Vec::new();
        for (arr_idx, bytes) in arrays.iter().enumerate() {
            let rec_len = self.cfg.rec_lens[arr_idx];
            let count = bytes.len() / rec_len;
            let mut order: Vec<u32> = (0..count as u32).collect();
            order.sort_unstable_by_key(|idx| {
                let start = (*idx as usize) * rec_len;
                return rec_id(&bytes[start..]);
            });
            let mut writer = LevelWriter::new(&self.dir, seg_id, self.cfg.family, arr_idx, 0, rec_len)?;
            for idx in order {
                let start = (idx as usize) * rec_len;
                writer.push(&bytes[start..start + rec_len], seg_id, &cipher, &mut self.stats)?;
            }
            let (arr_counts, arr_renames) = writer.finish(&cipher, &mut self.stats, sync)?;
            levels.push(arr_counts);
            renames.extend(arr_renames);
        }
        for (tmp_path, final_path) in renames {
            fs::rename(tmp_path, final_path)?;
        }
        let mut files: Vec<Vec<fs::File>> = Vec::with_capacity(levels.len());
        for (arr_idx, arr_levels) in levels.iter().enumerate() {
            let mut arr_files: Vec<fs::File> = Vec::with_capacity(arr_levels.len());
            for lvl_idx in 0..arr_levels.len() {
                arr_files.push(fs::File::open(seg_file(&self.dir, seg_id, arr_idx, lvl_idx))?);
            }
            files.push(arr_files);
        }
        return Ok(Seg {
            id: seg_id,
            cipher,
            levels,
            files,
        });
    }

    /// Save unsaved records as a new segment and merge any tier that reaches `fan_in` segments.
    pub fn save(
        &mut self,
        arrays: &[Vec<u8>],
    ) -> io::Result<()> {
        if arrays.iter().all(|arr| return arr.is_empty()) {
            return Ok(());
        }
        let seg = self.write_segment(arrays, false)?;
        self.segs.push(seg);
        self.write_manifest(false)?;
        while self.cfg.merge {
            let fan = self.cfg.fan_in;
            let mut by_tier: HashMap<u32, Vec<usize>> = HashMap::new();
            for (seg_idx, seg_ref) in self.segs.iter().enumerate() {
                let mut total_rows: u64 = 0;
                for lvl in &seg_ref.levels {
                    total_rows += lvl[0];
                }
                let tier = (total_rows.max(1) as f64).log(fan as f64).floor() as u32;
                by_tier.entry(tier).or_default().push(seg_idx);
            }
            let target = by_tier
                .into_iter()
                .filter(|(_, indices)| return indices.len() >= fan)
                .min_by_key(|(tier, _)| return *tier);
            let Some((_, indices)) = target else {
                break;
            };
            self.merge(&indices[..fan])?;
        }
        return Ok(());
    }

    /// Replace all existing segments with a single synced segment (used by lock rebuilds).
    pub fn replace_all(
        &mut self,
        arrays: &[Vec<u8>],
    ) -> io::Result<()> {
        let seg = self.write_segment(arrays, true)?;
        let old: Vec<(u128, Vec<Vec<u64>>)> = self
            .segs
            .iter()
            .map(|existing| return (existing.id, existing.levels.clone()))
            .collect();
        self.segs = vec![seg];
        self.write_manifest(true)?;
        self.drop_cache();
        for (old_id, old_levels) in old {
            for (arr_idx, arr_levels) in old_levels.iter().enumerate() {
                for lvl_idx in 0..arr_levels.len() {
                    let _ = fs::remove_file(seg_file(&self.dir, old_id, arr_idx, lvl_idx));
                }
            }
        }
        return Ok(());
    }

}
