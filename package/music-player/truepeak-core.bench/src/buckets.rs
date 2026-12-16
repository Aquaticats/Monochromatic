//! The bucket-first composite:
//!  per-provenance coverage and margin,
//!  with the FLAC bones-guided probe.
//!
//! Buckets come from embedded tags (codec,
//!  store IDs,
//!  iTunNORM,
//!  youtube provenance);
//!  a track missing from the tag sweep falls back to its file extension,
//!  which can mark it FLAC or bare but never store- or youtube-tagged.
//!  Their zoom tails diverge hard:
//!  FLAC's frame sizes track signal level
//! (lossless bits follow residual entropy),
//!  so a bones-guided probe keeps FLAC accurate at a fraction of the decode cost,
//!  and the freed seconds buy the risky untagged-lossy bucket more coverage.
//!  Perceptual codecs' byte profiles were measured useless for this
//! (bits follow busyness,
//!  not height),
//!  so lossy buckets use the plain frontier zoom.

/// Imports the corpus track record.
use crate::corpus::Track;
/// Imports the bench's one dBTP conversion.
use crate::levels::peak_dbtp_or_silence;
/// Imports the bridge to the production probe selection.
use crate::probe_bins::select_over_bin_peaks;
/// Imports the tag and profile join maps.
use std::collections::HashMap;
/// Imports the line-by-line side-file readers.
use std::fs::File;
/// Imports buffered reading so the side files stream.
use std::io::{
    BufRead,
    BufReader,
};
/// Imports the borrowed path type for side-file locations.
use std::path::Path;

/// Imports `anyhow` helpers for application-level error returns.
use anyhow::{
    Context,
    Result,
};
/// Imports serde's derive so side-file rows parse straight from each JSON line.
use serde::Deserialize;
/// Imports the shared dB conversion,
///  the policy,
///  the engine's bucket types,
///  and the production selection's grid.
use truepeak_core::{
    BucketProbe,
    Policy,
    ProbeGrid,
    TrackProvenance,
};

/// One row of the embedded-tag sweep (analysis/tags-sweep.mjs output).
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct TagRow {
    /// Track path,
    ///  the join key against the corpus.
    path: String,
    /// Audio codec name from ffprobe (`flac`,
    ///  `opus`,
    ///  `aac`,
    ///  `mp3`).
    codec: Option<String>,
    /// Whether store identifiers (ISRC/UPC/content ids) are embedded.
    #[serde(default)]
    has_store_ids: bool,
    /// Whether an iTunNORM tag is embedded.
    #[serde(default)]
    has_itun_norm: bool,
    /// Whether a youtube provenance tag (purl or youtube comment) is embedded.
    #[serde(default)]
    has_purl: bool,
}

/// Seconds covered by one profile slot when the row predates the width field.
const DEFAULT_SLOT_SECONDS: f64 = 1.0 / 10.0;
/// Fraction of a slot added to its start to read its centre time.
const SLOT_CENTER_FRACTION: f64 = 1.0 / 2.0;

/// The profile slot width for rows that predate the `slotSecs` field.
fn default_slot_seconds() -> f64 {
    return DEFAULT_SLOT_SECONDS;
}

/// One row of the FLAC frame-size profile file (the `--bones` extractor's output).
#[derive(Deserialize)]
struct ProfileRow {
    /// Track path,
    ///  the join key against the corpus.
    path: String,
    /// Seconds covered by each profile slot;
    ///  defaults to the collector slot width for rows that predate the field.
    #[serde(rename = "slotSecs", default = "default_slot_seconds")]
    slot_secs: f64,
    /// Compressed bytes per slot from the CRC-verified frame walk.
    bytes: Vec<u64>,
}

/// The hottest profile slots for one track,
///  with the width each slot covers.
#[derive(Clone, Debug)]
pub struct BonesProfile {
    /// Seconds covered by one slot in the profile.
    slot_secs: f64,
    /// The hottest slot indices,
    ///  in descending byte order.
    slots: Vec<usize>,
}

/// The provenance bucket a track probes under.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Bucket {
    /// Lossless FLAC:
    ///  thin tail,
    ///  bones-guided probe.
    Flac,
    /// Store-tagged lossy (ISRC/UPC/iTunNORM):
    ///  mastered releases.
    Store,
    /// Youtube-provenance lossy:
    ///  loudness-normalized sources.
    Purl,
    /// Untagged lossy:
    ///  the risk bucket that gets the freed coverage.
    Bare,
}

/// The probe dial the SHIPPED policy assigns this bucket.
///
/// What:
///  maps the bench bucket to the engine's provenance selection,
///  so the bench evaluates exactly the table `truepeak_core::default_policy` ships.
///  Why:
///  one source of truth;
///  the bench validates the engine's dials instead of carrying its own copy.
fn bucket_probe(
    policy: &Policy,
    bucket: Bucket,
    bones_present: bool,
) -> BucketProbe {
    let provenance = match bucket {
        Bucket::Flac => TrackProvenance {
            lossless: true,
            ..TrackProvenance::unknown()
        },
        Bucket::Store => TrackProvenance {
            store_tagged: true,
            ..TrackProvenance::unknown()
        },
        Bucket::Purl => TrackProvenance {
            youtube_tagged: true,
            ..TrackProvenance::unknown()
        },
        Bucket::Bare => TrackProvenance::unknown(),
    };
    return provenance.select(&policy.buckets, bones_present);
}

/// Read the tag sweep into a per-path bucket map;
///  tracks missing from the sweep fall back to their file extension.
///
/// What:
///  joins tags-full.jsonl rows to buckets.
///  Why:
///  bucket assignment must be reproducible from the tag sweep side file;
///  the extension fallback covers only the FLAC and bare buckets.
pub fn load_buckets(path: &Path) -> Result<HashMap<String, Bucket>> {
    // Stream rows and reduce each to its bucket.
    let file = File::open(path)?;
    let reader = BufReader::new(file);
    let mut map = HashMap::new();
    for line in reader.lines() {
        let text = line?;
        if text.trim().is_empty() {
            continue;
        }
        let row: TagRow = serde_json::from_str(&text)?;
        let bucket = if row.codec.as_deref() == Some("flac") {
            Bucket::Flac
        } else if row.has_store_ids || row.has_itun_norm {
            Bucket::Store
        } else if row.has_purl {
            Bucket::Purl
        } else {
            Bucket::Bare
        };
        map.insert(row.path, bucket);
    }
    return Ok(map);
}

/// The extension-fallback bucket for tracks the tag sweep missed.
fn bucket_from_extension(path: &str) -> Bucket {
    if path.ends_with(".flac") {
        return Bucket::Flac;
    } else {
        return Bucket::Bare;
    }
}

/// Read the FLAC frame-size profiles into a per-path top-slot list.
///
/// What:
///  keeps only each profile's `top` largest byte slots (the policy's `bones_top_slots`),
///  carrying the slot width the row declares.
///  Why:
///  the probe needs the slot indices and their width to convert them to corpus bins,
///  not the raw profile.
pub fn load_bones(
    path: &Path,
    top: usize,
) -> Result<HashMap<String, BonesProfile>> {
    // Stream rows, sort slot indices by byte count, keep the top few.
    let file = File::open(path)?;
    let reader = BufReader::new(file);
    let mut map = HashMap::new();
    for line in reader.lines() {
        let text = line?;
        if text.trim().is_empty() {
            continue;
        }
        let row: ProfileRow = serde_json::from_str(&text)?;
        let mut order: Vec<usize> = (0..row.bytes.len()).collect();
        order.sort_by(|&a, &b| return row.bytes[b].cmp(&row.bytes[a]));
        order.truncate(top);
        map.insert(
            row.path,
            BonesProfile {
                slot_secs: row.slot_secs,
                slots: order,
            },
        );
    }
    return Ok(map);
}

/// The hybrid probe:
///  optional bones seed slots (each with its neighbour),
///  an even pass,
///  then the production frontier climb;
///  returns the loudest measured bin and decoded secs.
///
/// What:
///  the shipped selection,
///  seeded by byte-rate hot spots converted from profile slots to corpus bins when a profile exists
///  and otherwise climbing from the even pass alone.
/// Why:
///  for lossless codecs the byte profile points at loud passages,
///  so the climb starts on the right hills at a fraction of the coverage,
///  and scoring it through the production selection is what keeps this evidence equal to playback's.
fn hybrid_probe(
    track: &Track,
    coverage: f64,
    even_coverage: f64,
    bones: Option<&BonesProfile>,
) -> (f64, f64) {
    let bins = &track.bin_peaks;
    // Convert each profile slot to the corpus bin covering the slot's own centre time.
    let hot_bins: Option<Vec<usize>> = bones.map(|profile| {
        return profile
            .slots
            .iter()
            .map(|&slot| {
                return (((slot as f64 + SLOT_CENTER_FRACTION) * profile.slot_secs)
                    / track.bin_seconds)
                    .floor() as usize;
            })
            .collect();
    });
    let selection = select_over_bin_peaks(
        ProbeGrid {
            bin_count: bins.len(),
            coverage_fraction: coverage,
            even_coverage_fraction: even_coverage,
            bones_hot_bins: hot_bins.as_deref(),
        },
        bins,
    );
    return (
        f64::from(selection.peak),
        selection.used_bins as f64 * track.bin_seconds,
    );
}

/// One probed long track under the composite:
///  levels,
///  margin,
///  and its bucket.
#[derive(Clone, Debug)]
pub struct BucketRow {
    /// Full-track true peak in dBTP.
    pub full_db: f64,
    /// Loudest decoded bin in dBTP.
    pub probe_db: f64,
    /// The margin its bucket assigns in dB.
    pub margin_db: f64,
    /// The bucket,
    ///  for clamp breakdowns.
    pub bucket: Bucket,
}

/// Print the decided composite's report:
///  budget,
///  three measures,
///  clamp breakdown.
///
/// What:
///  loads the two side files (tag sweep,
///  FLAC profiles),
///  evaluates the decided assignment,
///  and prints the letter's measures.
///  Why:
///  the committed,
///  reproducible evaluation of the bucket-first answer.
pub fn report_buckets(
    tracks: &[Track],
    full_secs: f64,
    target_secs: f64,
    args: &[String],
) -> Result<()> {
    // The side files are the non-flag arguments after the corpus path, in order.
    let side: Vec<&String> = args
        .iter()
        .skip(2)
        .filter(|arg| return !arg.starts_with("--"))
        .collect();
    let tags_path = side.first().context(
        "usage: truepeak-core-bench <corpus> <tags-full.jsonl> [flac-profiles.jsonl] --buckets",
    )?;
    let buckets = load_buckets(Path::new(tags_path))?;
    let policy = truepeak_core::default_policy();
    let bones = match side.get(1) {
        Some(profiles_path) => load_bones(Path::new(profiles_path), policy.bones_top_slots)?,
        None => HashMap::new(),
    };
    let (decoded, rows) = evaluate_buckets(tracks, &policy, &buckets, &bones);
    println!("\nbucket composite (the SHIPPED default_policy table; flac bones-guided):");
    for bucket in [Bucket::Flac, Bucket::Store, Bucket::Purl, Bucket::Bare] {
        let probe = bucket_probe(&policy, bucket, bucket == Bucket::Flac && !bones.is_empty());
        let members = rows
            .iter()
            .filter(|row| return row.bucket == bucket)
            .count();
        println!(
            "  {bucket:?}: coverage={} margin={}dB long_tracks={members}",
            probe.coverage_fraction, probe.probe_margin_db
        );
    }
    println!(
        "decoded={decoded:.0}s ({:.2}% of corpus) target={target_secs:.0}s {}",
        100.0 * decoded / full_secs,
        if decoded <= target_secs {
            "IN BUDGET"
        } else {
            "OVER"
        }
    );
    // The letter's three measures over every track (shorts are exact, zero error).
    let mut clamps: HashMap<Bucket, usize> = HashMap::new();
    let mut quiet_sum = 0.0f64;
    let mut worst_quiet = 0.0f64;
    let mut worst_over = 0.0f64;
    for row in &rows {
        let necessary = (row.full_db - policy.ceiling_dbtp).max(0.0);
        let applied = (row.probe_db + row.margin_db - policy.ceiling_dbtp).max(0.0);
        quiet_sum += (applied - necessary).max(0.0);
        worst_quiet = worst_quiet.max((applied - necessary).max(0.0));
        worst_over = worst_over.max((necessary - applied).max(0.0));
        if row.full_db > policy.ceiling_dbtp
            && row.full_db - row.probe_db - row.margin_db > policy.max_too_loud_db
        {
            *clamps.entry(row.bucket).or_insert(0) += 1;
        }
    }
    let clamp_total: usize = clamps.values().sum();
    println!(
        "clamped={clamp_total} (flac={} store={} purl={} bare={}) avg_quiet={:.3}dB worst_quiet={:.2}dB worst_over={:.2}dB",
        clamps.get(&Bucket::Flac).unwrap_or(&0),
        clamps.get(&Bucket::Store).unwrap_or(&0),
        clamps.get(&Bucket::Purl).unwrap_or(&0),
        clamps.get(&Bucket::Bare).unwrap_or(&0),
        quiet_sum / tracks.len() as f64,
        worst_quiet,
        worst_over,
    );
    return Ok(());
}

/// Evaluate the shipped composite over the corpus.
///
/// What:
///  short tracks full-scan;
///  each long track probes under the SHIPPED policy's
/// bucket coverage (FLAC hybrid when a profile exists) and carries its bucket's margin.
///  Why:
///  one row per track is everything the report needs,
///  and every dial comes from `truepeak_core::default_policy`.
pub fn evaluate_buckets(
    tracks: &[Track],
    policy: &Policy,
    buckets: &HashMap<String, Bucket>,
    bones: &HashMap<String, BonesProfile>,
) -> (f64, Vec<BucketRow>) {
    // Fold each track into the decoded total and its measured row.
    let mut decoded: f64 = tracks
        .iter()
        .filter(|track| return track.duration_secs <= policy.short_scan_max_secs)
        .map(|track| return track.duration_secs)
        .sum();
    let mut rows = Vec::new();
    for track in tracks {
        if track.duration_secs <= policy.short_scan_max_secs {
            continue;
        }
        let bucket = buckets
            .get(&track.path)
            .copied()
            .unwrap_or_else(|| return bucket_from_extension(&track.path));
        let track_bones = if bucket == Bucket::Flac {
            bones.get(&track.path)
        } else {
            None
        };
        let probe = bucket_probe(policy, bucket, track_bones.is_some());
        let even = if track_bones.is_some() {
            policy.bones_even_coverage_fraction
        } else {
            policy.pass1_coverage_fraction.min(probe.coverage_fraction)
        };
        let (peak, used_secs) = hybrid_probe(track, probe.coverage_fraction, even, track_bones);
        decoded += used_secs;
        rows.push(BucketRow {
            full_db: peak_dbtp_or_silence(f64::from(track.full_peak)),
            probe_db: peak_dbtp_or_silence(peak),
            margin_db: probe.probe_margin_db,
            bucket,
        });
    }
    return (decoded, rows);
}

/// What:
///  `#[cfg(test)] #[path = "buckets_tests.rs"] mod tests;`.
///  Test-only submodule in the sibling file,
///  gated to test builds.
/// Why:
///  keep this file to production code;
///  sibling `*_tests.rs` is max-lines exempt.
#[cfg(test)]
#[path = "buckets_tests.rs"]
mod tests;
