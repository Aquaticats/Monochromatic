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
pub(crate) fn bucket_probe(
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

/// What:
///     `fn byte_count_descending(left: &(u64, usize), right: &(u64, usize))`
///     compares two `(byte count, slot index)` pairs,
///     heavier byte count first.
/// Why:
///     `load_bones` sorts profile slots with one named comparator instead of
///     the closure the closure rule reports;
///     ties stay in slot order because
///     `sort_by` is stable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function byteCountDescending(a: [number, number], b: [number, number]): number {
///   return b[0] - a[0];
/// }
/// ```
fn byte_count_descending(
    left: &(u64, usize),
    right: &(u64, usize),
) -> std::cmp::Ordering {
    // What:     `.cmp` compares the right pair's byte count against the left's,
    //           returning `Ordering::Less`, `Equal` or `Greater` (TS `-1 | 0 | 1`).
    // Why:      Descending order puts the hottest slot first.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return right[0] - left[0];
    // ```
    return right.0.cmp(&left.0);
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
        // What:     `Vec::with_capacity` allocates room for one `(u64, usize)` pair
        //           per slot; the pair is a tuple type (TS `[number, number]`).
        // Why:      Sorting pairs carries each slot's byte count beside its index,
        //           so the comparator needs no closure over `row`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const weighted: [number, number][] = [];
        // ```
        let mut weighted: Vec<(u64, usize)> = Vec::with_capacity(row.bytes.len());
        // What:     `for (index, &byte_count) in row.bytes.iter().enumerate()` borrows
        //           each byte count and pairs it with its enumerated index.
        // Why:      Build the pairs in original slot order before sorting.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // row.bytes.forEach((byteCount, index) => weighted.push([byteCount, index]));
        // ```
        for (index, &byte_count) in row.bytes.iter().enumerate() {
            weighted.push((byte_count, index));
        }
        // What:     `.sort_by(byte_count_descending)` orders pairs with the named
        //           comparator; no closure stands at the call.
        // Why:      Hottest slots must come first for the truncation below.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // weighted.sort(byteCountDescending);
        // ```
        weighted.sort_by(byte_count_descending);
        // What:     `Vec::with_capacity` reserves room for at most `top` indices;
        //           `usize` matches slice indexing widths (`u32`/`u64` would need casts).
        // Why:      The result holds only the kept slot indices.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const order: number[] = [];
        // ```
        let mut order: Vec<usize> = Vec::with_capacity(top.min(weighted.len()));
        // What:     `for &(_, index) in weighted.iter().take(top)` walks at most the
        //           first `top` pairs and copies out only each slot index.
        // Why:      Keep the hottest slots in sorted order, dropping the byte counts.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const [, index] of weighted.slice(0, top)) order.push(index);
        // ```
        for &(_, index) in weighted.iter().take(top) {
            order.push(index);
        }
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
    // What:     `let hot_bins: Option<Vec<usize>> = ...` holds either the converted
    //           slot indices or `None` when no profile exists; `Option` is Rust's
    //           may-be-missing value (TS `number[] | undefined`).
    // Why:      A `match` replaces the `bones.map(...)` closure so the profile and
    //           track are read directly in the arm.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let hotBins: number[] | undefined = undefined;
    // ```
    let hot_bins: Option<Vec<usize>> = match bones {
        Some(profile) => {
            // What:     `Vec::with_capacity(profile.slots.len())` reserves one bin
            //           index per profile slot; `usize` indexes slices.
            // Why:      Convert every hot slot into the corpus bin covering it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const converted: number[] = [];
            // ```
            let mut converted: Vec<usize> = Vec::with_capacity(profile.slots.len());
            // What:     `for &slot in &profile.slots` borrows the slot list and copies
            //           each `usize` index out of the borrow.
            // Why:      Each slot needs one bin conversion.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (const slot of profile.slots) {
            // ```
            for &slot in &profile.slots {
                let centre_secs: f64 =
                    (slot as f64 + SLOT_CENTER_FRACTION) * profile.slot_secs;
                // What:     `.floor() as usize` rounds the quotient down and converts
                //           to a slice index width.
                // Why:      Map the slot's centre time to the corpus bin containing it.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // converted.push(Math.floor(centreSecs / track.binSeconds));
                // ```
                converted.push((centre_secs / track.bin_seconds).floor() as usize);
            }
            // What:     `Some(converted)` wraps the list as the present Option variant.
            // Why:      Tell `ProbeGrid` bones seeding is available.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return converted;
            // ```
            Some(converted)
        }
        // What:     `None` is the absent Option variant.
        // Why:      No bones profile means no hot-bin seed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return undefined;
        // ```
        None => None,
    };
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
    // What:     `let mut decoded = 0.0f64` starts the running sum; `f64` is a
    //           64-bit float (TS `number`); the alternatives `f32`/`i64` cannot
    //           hold the exact sums this budget compares.
    // Why:      Short tracks add their length here and long tracks add below.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let decoded = 0;
    // ```
    let mut decoded = 0.0f64;
    // What:     `Vec::new()` creates an empty owned growable array of `BucketRow`
    //           (TS `BucketRow[]`); siblings `&[BucketRow]` and `[BucketRow; N]` are
    //           fixed or borrowed.
    // Why:      One row per long track is what the report measures.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rows: BucketRow[] = [];
    // ```
    let mut rows = Vec::new();
    // What:     `for track in tracks` borrows each `Track` in corpus order.
    // Why:      Short tracks pay their length; long tracks probe once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const track of tracks) {
    // ```
    for track in tracks {
        if track.duration_secs <= policy.short_scan_max_secs {
            decoded += track.duration_secs;
            continue;
        }
        // What:     `match buckets.get(&track.path).copied()` inspects the copied
        //           bucket option; `Some` means the tag sweep knew the track.
        // Why:      A track missing from the sweep falls back to its extension.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const bucket = buckets.get(track.path) ?? bucketFromExtension(track.path);
        // ```
        let bucket = match buckets.get(&track.path).copied() {
            Some(bucket) => bucket,
            None => bucket_from_extension(&track.path),
        };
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
