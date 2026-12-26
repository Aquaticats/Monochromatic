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
    // What:     `let mut position: Option<usize> = None;` declares the index of
    //           `--bones` once found; `Some`/`None` are the present/absent variants
    //           of Option, a value that may be missing (TS `number | undefined`).
    // Why:      The loop below searches the arguments without a closure, and the
    //           binding carries "found at this index" to the check after it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let position: number | undefined = undefined;
    // ```
    let mut position: Option<usize> = None;
    // What:     `for (index, arg) in args.iter().enumerate()` walks the argument
    //           list with a counter; `args.iter()` borrows each `String` as `&String`.
    // Why:      We need both the index (to read the path after the flag) and the
    //           argument text (to recognise the flag).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [index, arg] of args.entries()) {
    // ```
    for (index, arg) in args.iter().enumerate() {
        if arg == BONES_FLAG {
            // What:     `Some(index)` wraps the found index as a present Option.
            // Why:      Tell the code after the loop where the flag stood.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // position = index;
            // ```
            position = Some(index);
            break;
        }
    }
    // What:     `let Some(flag_index) = position else { ... }` is Rust's let-else:
    //           it binds the present value under a new name and returns early in
    //           the absent case. The sibling type `usize` is the native index width
    //           (`u32`/`u64` would need casts for `args.get`).
    // Why:      A missing flag means the usage error; a new name keeps the Option
    //           binding from being shadowed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (position === undefined) return Err(USAGE);
    // const flagIndex = position;
    // ```
    let Some(flag_index) = position else {
        return Err(anyhow!(USAGE));
    };
    let Some(value) = args.get(flag_index + 1) else {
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

/// What:
///     `fn rounded_byte(weight: &f64) -> u64` rounds one slot's spread weight to
///     the nearest whole byte.
///     The borrow (`&f64`) lets the caller keep ownership
///     of its profile.
/// Why:
///     `whole_bytes` maps each profile weight through one named step,
///     and a named
///     function replaces the closure the closure rule reports.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function roundedByte(weight: number): number { return Math.round(weight); }
/// ```
fn rounded_byte(weight: &f64) -> u64 {
    // What:     `.round()` rounds to the nearest integer; `as u64` converts the
    //           float to an unsigned 64-bit count (not `usize`/`u32`: the JSON
    //           side file stores bytes in a platform-independent 64-bit field).
    // Why:      Each profile slot holds a fractional spread weight; the side file
    //           stores whole bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Math.round(weight);
    // ```
    return weight.round() as u64;
}

/// What:
///     `fn whole_bytes(profile: &[f64]) -> Vec<u64>` rounds every slot's spread
///     weight to whole bytes,
///     preserving slot order.
/// Why:
///     The `--bones` output joins profile slots by index,
///     so the rounding loop
///     must keep one output entry per input entry in order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function wholeBytes(profile: readonly number[]): number[]
/// ```
fn whole_bytes(profile: &[f64]) -> Vec<u64> {
    // What:     `Vec::with_capacity` creates an owned growable array with room
    //           for every slot; the sibling types are `&[u64]` (borrowed slice)
    //           and `[u64; N]` (fixed length).
    // Why:      The output has one byte count per profile slot, and preallocating
    //           avoids regrowing while the loop pushes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes: number[] = [];
    // ```
    let mut bytes = Vec::with_capacity(profile.len());
    // What:     `for weight in profile` iterates the borrowed slice, giving each
    //           `&f64` element; no index is needed because order is append order.
    // Why:      Push one rounded byte per weight without a closure.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const weight of profile) bytes.push(roundedByte(weight));
    // ```
    for weight in profile {
        bytes.push(rounded_byte(weight));
    }
    // What:     `return bytes` hands the caller the owned `Vec<u64>`. A trailing
    //           expression without semicolon would also return it.
    // Why:      The caller serializes the list in slot order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return bytes;
    // ```
    return bytes;
}

/// Extract the FLAC byte profiles the `--buckets` report joins and print the counts.
pub fn report_bones(
    tracks: &[Track],
    args: &[String],
) -> Result<()> {
    let out_path = output_path(args)?;
    let policy = truepeak_core::default_policy();
    // Create the output before the first read, so a bad path fails at once.
    // What:     `.context(format!(...))` on a `Result` replaces the closure form
    //           `with_context` with an already built message; `?` propagates an
    //           error to the caller after attaching that message.
    // Why:      The closure rule reports the `with_context` closure, while a plain
    //           string keeps the same error text and adds no closure.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const file = tryCreate(outPath, `bones: cannot create ${outPath}`);
    // ```
    let file = File::create(out_path).context(format!("bones: cannot create {out_path}"))?;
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
        // What:     `.context(...)` attaches the write error message without a
        //           closure; `?` returns early on failure.
        // Why:      Same error wording as the removed closure form.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // writeJson(writer, row, `bones: cannot write ${outPath}`);
        // ```
        serde_json::to_writer(&mut writer, &row)
            .context(format!("bones: cannot write {out_path}"))?;
        // What:     `b"\n"` is a byte string literal of one newline byte; `&`
        //           borrows it read-only for `write_all`.
        // Why:      Each JSON row occupies one line.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // writer.write("\n");
        // ```
        writer
            .write_all(b"\n")
            .context(format!("bones: cannot write {out_path}"))?;
        written += 1;
    }
    // What:     `.flush()` pushes buffered bytes to the file and returns a
    //           `Result`; `.context(...)` adds the flush message; `?` propagates it.
    // Why:      A failed final flush must not look like success.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writer.flush(`bones: cannot flush ${outPath}`);
    // ```
    writer
        .flush()
        .context(format!("bones: cannot flush {out_path}"))?;
    println!(
        "bones profiles: {written} written ({missing} missing on disk, {unparseable} unparseable) -> {out_path}"
    );
    return Ok(());
}
