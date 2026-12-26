//! The bucket composite's printed report.
//!
//! What:
//!  loads the tag and FLAC-profile side files,
//!  evaluates the shipped bucket table over the corpus,
//!  and prints the budget,
//!  the per-bucket dials,
//!  and the letter's clamp measures.
//! Why:
//!  the committed,
//!  reproducible evaluation of the bucket-first answer lives apart from the
//!  bucket math so each file stays under the line limit.

/// Imports the bucket types,
/// loaders,
/// probes and evaluation from the bucket module.
use crate::buckets::{
    Bucket,
    BucketRow,
    bucket_probe,
    evaluate_buckets,
    load_bones,
    load_buckets,
};
/// Imports the corpus track record.
use crate::corpus::Track;
/// Imports `anyhow`'s result alias and `Context` trait for the missing-argument message.
use anyhow::{
    Context,
    Result,
};
/// Imports the per-path maps the loaders return.
use std::collections::HashMap;
/// Imports the borrowed path type for the side-file locations.
use std::path::Path;

/// What:
///     `fn side_arguments(args: &[String]) -> Vec<&String>` returns the non-flag
///     arguments after the corpus path,
///     in order.
/// Why:
///     The report reads the tag sweep and the optional profile file from these
///     positional arguments without a filtering closure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sideArguments(args: string[]): string[] {
///   const side: string[] = [];
///   for (let i = 2; i < args.length; i++) if (!args[i].startsWith('--')) side.push(args[i]);
///   return side;
/// }
/// ```
fn side_arguments(args: &[String]) -> Vec<&String> {
    // What:     `Vec::new()` creates an empty owned growable array of borrowed
    //           argument strings (`&String`), whose siblings are `&str` and `String`.
    // Why:      The report only reads the paths, so borrowing avoids copies.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const side: string[] = [];
    // ```
    let mut side: Vec<&String> = Vec::new();
    // What:     `for arg in args.iter().skip(2)` walks every argument after the
    //           first two (program name and corpus path).
    // Why:      Positional side files start at argument slot two.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const arg of args.slice(2)) {
    // ```
    for arg in args.iter().skip(2) {
        if !arg.starts_with("--") {
            // What:     `side.push(arg)` appends the borrowed argument reference.
            // Why:      Keep the side-file order as given.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // side.push(arg);
            // ```
            side.push(arg);
        }
    }
    // What:     `return side` hands back the borrowed side arguments.
    // Why:      The caller reads the tag path and optional profile path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return side;
    // ```
    return side;
}

/// What:
///     `fn bucket_member_count(rows: &[BucketRow], bucket: Bucket) -> usize`
///     counts the evaluated long-track rows belonging to one bucket.
/// Why:
///     The report prints one line per bucket;
///     a plain loop replaces the closure
///     the closure rule reports.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function bucketMemberCount(rows: BucketRow[], bucket: Bucket): number {
///   let count = 0;
///   for (const row of rows) if (row.bucket === bucket) count++;
///   return count;
/// }
/// ```
fn bucket_member_count(
    rows: &[BucketRow],
    bucket: Bucket,
) -> usize {
    // What:     `let mut members = 0usize` is a running count; `usize` is the
    //           native index width (`u32`/`u64` would need casts for `.count`).
    // Why:      Count only the rows this bucket covers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let members = 0;
    // ```
    let mut members = 0usize;
    // What:     `for row in rows` borrows each evaluated row in order.
    // Why:      Compare its bucket against the wanted one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const row of rows) if (row.bucket === bucket) members++;
    // ```
    for row in rows {
        if row.bucket == bucket {
            members += 1;
        }
    }
    // What:     `return members` hands the count back to the printer.
    // Why:      The report line names the bucket's long-track count.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return members;
    // ```
    return members;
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
    // What:     `side_arguments(args)` returns the borrowed positional paths;
    //           `side.first()` borrows the first as an Option.
    // Why:      The tag sweep is required and the profile file is optional.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const side = sideArguments(args);
    // ```
    let side = side_arguments(args);
    // What:     `.context("...")?` attaches the usage text when `first()` is None
    //           and propagates the error; `?` returns early on failure.
    // Why:      A missing tag path means the bucket report cannot run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const tagsPath = side[0] ?? throwUsage();
    // ```
    let tags_path = side.first().context(
        "usage: truepeak-core-bench <corpus> <tags-full.jsonl> [flac-profiles.jsonl] --buckets",
    )?;
    // What:     `load_buckets(Path::new(tags_path))` opens and parses the tag file;
    //           `?` propagates a read or parse failure.
    // Why:      Every track's bucket comes from this map.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const buckets = loadBuckets(tagsPath);
    // ```
    let buckets = load_buckets(Path::new(tags_path))?;
    // What:     `truepeak_core::default_policy()` returns the shipped policy table.
    // Why:      The report evaluates exactly the dials production ships.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const policy = defaultPolicy();
    // ```
    let policy = truepeak_core::default_policy();
    // What:     `bones_and_buckets` loads the optional profile map and returns it
    //           beside the bucket map.
    // Why:      Profiles seed the FLAC probe only when the side file is present.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bones = side.length > 1 ? loadBones(side[1], policy.bonesTopSlots) : new Map();
    // ```
    let bones = match side.get(1) {
        Some(profiles_path) => load_bones(Path::new(profiles_path), policy.bones_top_slots)?,
        None => HashMap::new(),
    };
    let (decoded, rows) = evaluate_buckets(tracks, &policy, &buckets, &bones);
    println!("\nbucket composite (the SHIPPED default_policy table; flac bones-guided):");
    // What:     `for bucket in [Bucket::Flac, ...]` walks a fixed array of the four
    //           bucket enum variants.
    // Why:      The report prints one line per bucket in that exact order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const bucket of [Bucket.Flac, Bucket.Store, Bucket.Purl, Bucket.Bare]) {
    // ```
    for bucket in [Bucket::Flac, Bucket::Store, Bucket::Purl, Bucket::Bare] {
        let probe = bucket_probe(&policy, bucket, bucket == Bucket::Flac && !bones.is_empty());
        let members = bucket_member_count(&rows, bucket);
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
    // What:     `HashMap::new()` creates an empty owned hash map from `Bucket` to
    //           clamp counts; `HashMap` is the standard hash table (`BTreeMap`
    //           orders keys and `Vec` indexes; this key is an enum, not an index).
    // Why:      The clamp breakdown names one count per bucket.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const clamps: Map<Bucket, number> = new Map();
    // ```
    let mut clamps: HashMap<Bucket, usize> = HashMap::new();
    let mut quiet_sum = 0.0f64;
    let mut worst_quiet = 0.0f64;
    let mut worst_over = 0.0f64;
    // What:     `for row in &rows` borrows each evaluated row.
    // Why:      Accumulate the three clamp measures over every row.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const row of rows) {
    // ```
    for row in &rows {
        let necessary = (row.full_db - policy.ceiling_dbtp).max(0.0);
        let applied = (row.probe_db + row.margin_db - policy.ceiling_dbtp).max(0.0);
        quiet_sum += (applied - necessary).max(0.0);
        worst_quiet = worst_quiet.max((applied - necessary).max(0.0));
        worst_over = worst_over.max((necessary - applied).max(0.0));
        if row.full_db > policy.ceiling_dbtp
            && row.full_db - row.probe_db - row.margin_db > policy.max_too_loud_db
        {
            // What:     `clamps.entry(row.bucket).or_insert(0)` returns a mutable
            //           reference to the bucket's count (inserting zero if absent);
            //           the leading `*` writes through that reference.
            // Why:      Increment the clamp count for this row's bucket.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // clamps.set(row.bucket, (clamps.get(row.bucket) ?? 0) + 1);
            // ```
            let count = clamps.entry(row.bucket).or_insert(0);
            *count += 1;
        }
    }
    // What:     `clamps.values().sum()` adds every bucket's clamp count; no
    //           closure is needed because `usize` sums itself.
    // Why:      The report prints one total clamp count.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const clampTotal = [...clamps.values()].reduce((a, b) => a + b, 0);
    // ```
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
    // What:     `Ok(())` constructs the success variant of `Result` with the unit
    //           value `()` (TS `void`); it is the function's tail expression.
    // Why:      The report finished without an error.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return;
    // ```
    return Ok(());
}
