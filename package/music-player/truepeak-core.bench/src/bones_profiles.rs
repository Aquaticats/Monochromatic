//! The FLAC byte-profile extractor for the bucket report's side file.
//!
//! What:
//!  walks every loud long FLAC of a corpus through `truepeak_core::flac_bones_profile`
//!  and writes one `{"path", "slotSecs", "bytes"}` row per track.
//! Why:
//!  `--buckets` seeds the lossless probe from that file,
//!  so the bytes come from the same framing walk playback seeds its probe with.

/// Imports the directory entry point for reading a track's bytes.
use std::fs;
/// Imports the output file handle.
use std::fs::File;
/// Imports the buffered writer,
///  the error kind that marks a vanished track,
///  and the `Write` trait its methods need.
use std::io::{
    BufWriter,
    ErrorKind,
    Write,
};

/// Imports `anyhow`'s result alias,
///  its `Context` trait,
///  and the macro that carries a usage string.
use anyhow::{
    Context,
    Result,
    anyhow,
};
/// Imports serde's derive so a row writes itself as one JSON line.
use serde::Serialize;
/// Imports the shared frame walk,
///  the slot width it spreads bytes over,
///  and the policy type the target selection reads.
use truepeak_core::{
    BONES_SLOT_SECS,
    Policy,
    flac_bones_profile,
};

/// Imports the corpus track record.
use crate::corpus::Track;
/// Imports the bench's one dBTP conversion for the loudness cutoff.
use crate::levels::peak_dbtp_or_silence;

/// The flag that selects the extraction:
///  `--bones <out.jsonl>`.
pub const BONES_FLAG: &str = "--bones";
/// How to call the extraction,
///  carried by every argument error it can raise.
const USAGE: &str = "usage: truepeak-core-bench <tracks.jsonl> --bones <out.jsonl>";

/// One written profile row,
///  the shape `--buckets` parses.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ProfileLine {
    /// Track path,
    ///  the corpus join key.
    path: String,
    /// Seconds covered by each slot,
    ///  the walk's own width.
    slot_secs: f64,
    /// Compressed bytes per slot,
    ///  rounded to whole bytes.
    bytes: Vec<u64>,
}

/// The path written after `--bones`.
fn output_path(args: &[String]) -> Result<&str> {
    let Some(position) = args.iter().position(|arg| return arg == BONES_FLAG) else {
        return Err(anyhow!(USAGE));
    };
    let Some(value) = args.get(position + 1) else {
        return Err(anyhow!(USAGE));
    };
    if value.starts_with('-') {
        return Err(anyhow!(USAGE));
    }
    return Ok(value.as_str());
}

/// Whether a corpus track is one the walk profiles:
///  a long loud lossless FLAC.
fn is_target(
    track: &Track,
    policy: &Policy,
) -> bool {
    let lossless = track.path.to_lowercase().ends_with(".flac");
    let long = track.duration_secs > policy.short_scan_max_secs;
    let loud = peak_dbtp_or_silence(f64::from(track.full_peak)) > policy.ceiling_dbtp;
    return lossless && long && loud;
}

/// Round each slot's spread weight to the nearest whole byte.
fn whole_bytes(profile: &[f64]) -> Vec<u64> {
    return profile
        .iter()
        .map(|&weight| return weight.round() as u64)
        .collect();
}

/// Extract the FLAC byte profiles the `--buckets` report joins and print the counts.
pub fn report_bones(
    tracks: &[Track],
    args: &[String],
) -> Result<()> {
    let out_path = output_path(args)?;
    let policy = truepeak_core::default_policy();
    // Create the output before the first read, so a bad path fails at once.
    let file = File::create(out_path)
        .with_context(|| return format!("bones: cannot create {out_path}"))?;
    let mut writer = BufWriter::new(file);
    let mut written = 0usize;
    let mut missing = 0usize;
    let mut unparseable = 0usize;
    for track in tracks {
        if !is_target(track, &policy) {
            continue;
        }
        let buf = match fs::read(&track.path) {
            Ok(buf) => buf,
            Err(error) if error.kind() == ErrorKind::NotFound => {
                missing += 1;
                continue;
            }
            Err(error) => {
                return Err(anyhow!("bones: cannot read {}: {error}", track.path));
            }
        };
        let profile = match flac_bones_profile(&buf) {
            Ok(profile) => profile,
            Err(error) => {
                tracing::warn!(path = %track.path, cause = %error.message, "bones profile failed");
                unparseable += 1;
                continue;
            }
        };
        let row = ProfileLine {
            path: track.path.clone(),
            slot_secs: BONES_SLOT_SECS,
            bytes: whole_bytes(&profile),
        };
        serde_json::to_writer(&mut writer, &row)
            .with_context(|| return format!("bones: cannot write {out_path}"))?;
        writer
            .write_all(b"\n")
            .with_context(|| return format!("bones: cannot write {out_path}"))?;
        written += 1;
    }
    writer
        .flush()
        .with_context(|| return format!("bones: cannot flush {out_path}"))?;
    println!(
        "bones profiles: {written} written ({missing} missing on disk, {unparseable} unparseable) -> {out_path}"
    );
    return Ok(());
}
