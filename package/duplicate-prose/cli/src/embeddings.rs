//! What:
//!     The `embed` command:
//!     it reads every passage once through `listing`,
//!     keeps one text per SHA-256,
//!     loads every stored vector hash for `voyage-4-large`,
//!     prints the count and cost estimate,
//!     and embeds only the texts that have no vector yet,
//!     one request at a time.
//! Why:
//!     Paying Voyage only for texts without a vector makes a rerun after a stop cheap,
//!     and storing each answer with its cost before the next request keeps every payment.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // embeddings.ts
//! // embedPassages(output: Writable, estimateOnly: boolean): void
//! ```

/// Import the vector collection that quantizes each returned float vector to signed bytes.
/// What:
///     `monochromatic_nearest_vectors::Vectors` owns vectors of one width and turns each float vector into 1024 signed bytes;
///     its sibling `bytes_of` reads those bytes back.
/// Why:
///     One place owns the rounding rule,
/// so the later neighbour search reads exactly the bytes it expects.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Vectors } from '@monochromatic-dev/nearest-vectors-core';
/// ```
use monochromatic_nearest_vectors::Vectors;
/// Import the SHA-256 hasher and its trait.
/// What:
///     `sha2::Sha256` hashes bytes into 32-byte SHA-256 digests and `Digest` gives it the `digest` method;
///     its siblings are `Sha1` and `Sha512` with different digest lengths.
/// Why:
///     Each vector is keyed by the SHA-256 of its passage text,
/// the plan's chosen text fingerprint.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createHash } from 'node:crypto';
/// ```
use sha2::{
    Digest,
    Sha256,
};
/// Import the unordered set that deduplicates passage texts.
/// What:
///     `HashSet` keeps unique keys with no order;
///     its sibling `BTreeSet` keeps sorted order and `Vec` keeps duplicates.
/// Why:
///     A seen-hash set skips a repeated passage text while the missing list itself keeps source order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: new Set<K>().
/// ```
use std::collections::HashSet;
/// Import the double-ended queue that holds request ranges waiting to be sent.
/// What:
///     `VecDeque` is a growable list that pushes and pops at both ends;
///     its sibling `Vec` only does that cheaply at one end.
/// Why:
///     Splitting a refused batch puts its two halves back at the front to keep source order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: const queue: Array<Range> = []; queue.unshift(...).
/// ```
use std::collections::VecDeque;
/// Import the environment lookup for the key and the endpoint override.
/// What:
///     `std::env::var` reads one named environment variable into an owned `String`;
///     its sibling `var_os` keeps non-UTF-8 values.
/// Why:
///     The key arrives as `DUPLICATE_PROSE_VOYAGE_API_KEY` and tests override the endpoint through another variable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: process.env.NAME.
/// ```
use std::env;
/// Import the writer trait so the command can write its summary to standard output or a test buffer.
/// What:
///     `Write` is the trait of anything that accepts bytes and reports write failures;
///     its sibling `BufWriter` adds a buffer around another writer.
/// Why:
///     Taking any writer lets tests call the library and inspect the printed summary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: NodeJS.WritableStream.
/// ```
use std::io::Write;
/// Import the owned path type for the database file.
/// What:
///     `PathBuf` owns a file-system path;
///     its sibling `Path` borrows one and `String` is text rather than an OS path.
/// Why:
///     The database path is built once and lent to the read-only and writing open calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: string paths.
/// ```
use std::path::PathBuf;

/// Import the passage visitor from the listing module.
/// What:
///     `visit_passages` runs the tracked-file scan and calls its closure once per passage;
///     its sibling `list_passages` prints JSON lines from the same scan.
/// Why:
///     The embedding command needs the same passages and exclusions without printing them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { visitPassages } from './listing.ts';
/// ```
use crate::listing::visit_passages;
/// Import the passage record type.
/// What:
///     `Passage` carries the normalized text and source line numbers of one paragraph or list item.
/// Why:
///     The visitor closure receives one passage at a time and hashes its text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Passage } from './passages.ts';
/// ```
use crate::passages::Passage;
/// Import the versioned SQLite store and the path to its file.
/// What:
///     `database_path` finds `<root>/.duplicate-prose.local.dir/index.sqlite`,
///     `VectorStore` reads stored hashes and writes one transaction per answer,
///     and `StoredVector` pairs a hash with its quantized bytes.
/// Why:
///     The embedding command reads which texts are stored,
///     then stores each answer and its cost in one transaction.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { databasePath, StoredVector, VectorStore } from './vector_store.ts';
/// ```
use crate::vector_store::{
    StoredVector,
    VectorStore,
    database_path,
};
/// Import the Voyage client and its constants.
/// What:
///     `VoyageClient` sends one batch with retries,
///     `VoyageFailure` separates a too-large refusal from a final stop,
///     and the constants name the model,
/// width,
/// limits,
/// key variable,
/// endpoint and price rule.
/// Why:
///     The command needs each of those values without repeating any Voyage number or variable name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { costUsDollars, estimatedTokensForText, priceFor, VoyageClient, VoyageFailure, VOYAGE_API_KEY_ENV, VOYAGE_ENDPOINT_ENV, VOYAGE_EMBEDDINGS_URL, VOYAGE_MODEL, VOYAGE_VECTOR_WIDTH, MAX_TEXTS_PER_REQUEST, MAX_TOKENS_PER_REQUEST } from './voyage_api.ts';
/// ```
use crate::voyage_api::{
    MAX_TEXTS_PER_REQUEST,
    MAX_TOKENS_PER_REQUEST,
    VOYAGE_API_KEY_ENV,
    VOYAGE_EMBEDDINGS_URL,
    VOYAGE_ENDPOINT_ENV,
    VOYAGE_MODEL,
    VOYAGE_VECTOR_WIDTH,
    VoyageClient,
    VoyageFailure,
    cost_us_dollars,
    estimated_tokens_for_text,
    price_for,
};

/// What:
///     One unique passage text that still lacks a vector,
///     with its hash and token estimate.
/// Why:
///     The request loop needs the text to send,
///     the hash to store the answer under and the estimate to size batches.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type MissingText = { hash: Uint8Array; text: string; estimatedTokens: number };
/// ```
struct MissingText {
    /// The SHA-256 digest of the passage text,
    /// which keys the vector row.
    hash: [u8; 32],
    /// The normalized passage text sent to Voyage.
    text: String,
    /// The estimated token count used for batching and the printed estimate.
    estimated_tokens: usize,
}

/// What:
///     Computes the 32-byte SHA-256 digest of one passage text.
/// Why:
///     The vector is looked up by model and this hash,
///     so the same text always maps to the same stored vector.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hashOfText(text: string): Uint8Array {
///   return createHash('sha256').update(text, 'utf8').digest();
/// }
/// ```
pub(crate) fn hash_of_text(text: &str) -> [u8; 32] {
    // `Sha256::digest` hashes the UTF-8 bytes of the passage text into a digest value.
    let digest = Sha256::digest(text.as_bytes());
    // `.into()` converts the digest's byte array into a fixed `[u8; 32]` array.
    return digest.into();
}

/// What:
///     Computes one text's hash and token estimate together.
/// Why:
///     The speed test times the per-passage work the scan does without repeating either call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hashAndEstimate(text: string): [Uint8Array, number] {
///   return [hashOfText(text), estimatedTokensForText(text)];
/// }
/// ```
#[cfg(test)]
pub(crate) fn hash_and_estimate(text: &str) -> ([u8; 32], usize) {
    // The pair keeps the hash first and the estimate second, matching `MissingText`'s fields.
    return (hash_of_text(text), estimated_tokens_for_text(text));
}

/// What:
///     Scans every listed passage and collects each unique text whose hash has no stored vector.
/// Why:
///     Two passages with the same text produce one request entry,
///     and a stored text costs nothing again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function collectMissing(storedHashes: Set<string>): MissingText[] {
///   const seen = new Set<string>();
///   const missing: MissingText[] = [];
///   visitPassages((_path, passage) => {
///     const hash = hashOfText(passage.text);
///     const key = hex(hash);
///     if (seen.has(key)) return;
///     seen.add(key);
///     if (storedHashes.has(key)) return;
///     missing.push({ hash, text: passage.text, estimatedTokens: estimatedTokensForText(passage.text) });
///   });
///   return missing;
/// }
/// ```
fn collect_missing_texts(stored_hashes: &HashSet<[u8; 32]>) -> Result<Vec<MissingText>, String> {
    // `HashSet::new()` remembers every passage hash already considered in this scan.
    let mut seen_hashes: HashSet<[u8; 32]> = HashSet::new();
    // `Vec::new()` makes the missing-text list in source order.
    let mut missing: Vec<MissingText> = Vec::new();
    visit_passages(|_path: &str, passage: &Passage| -> Result<(), String> {
        let hash: [u8; 32] = hash_of_text(passage.text.as_str());
        if !seen_hashes.insert(hash) {
            return Ok(());
        }
        if stored_hashes.contains(&hash) {
            return Ok(());
        }
        let estimated_tokens: usize = estimated_tokens_for_text(passage.text.as_str());
        // `.clone()` makes an owned copy of the borrowed passage text, since the scan drops the passage after this call.
        let text: String = passage.text.clone();
        missing.push(MissingText {
            hash,
            text,
            estimated_tokens,
        });
        // `Ok(())` says this passage was handled and the scan may continue.
        return Ok(());
    })?;
    return Ok(missing);
}

/// What:
///     Splits the missing texts into initial request ranges under the text and token limits.
/// Why:
///     Each request is sent under Voyage's limits,
///     and a real token count above the estimate is split again by the loop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function requestRanges(items: MissingText[]): [number, number][] {
///   const ranges: [number, number][] = [];
///   let start = 0;
///   let tokens = 0;
///   for (let index = 0; index < items.length; index++) {
///     const exceeds = index - start >= MAX_TEXTS_PER_REQUEST
///       || (tokens + items[index].estimatedTokens > MAX_TOKENS_PER_REQUEST && index > start);
///     if (exceeds) { ranges.push([start, index]); start = index; tokens = 0; }
///     tokens += items[index].estimatedTokens;
///   }
///   if (start < items.length) ranges.push([start, items.length]);
///   return ranges;
/// }
/// ```
fn request_ranges(items: &[MissingText]) -> Vec<(usize, usize)> {
    // `Vec::new()` holds each half-open range `[start, end)` of one request.
    let mut ranges: Vec<(usize, usize)> = Vec::new();
    // `start` is the first index of the range being built and `tokens` its estimated token sum.
    let mut start: usize = 0;
    let mut tokens: usize = 0;
    for (index, item) in items.iter().enumerate() {
        let too_many_texts: bool = index - start >= MAX_TEXTS_PER_REQUEST;
        let too_many_tokens: bool =
            index > start && tokens.saturating_add(item.estimated_tokens) > MAX_TOKENS_PER_REQUEST;
        if too_many_texts || too_many_tokens {
            ranges.push((start, index));
            start = index;
            tokens = 0;
        }
        tokens = tokens.saturating_add(item.estimated_tokens);
    }
    if start < items.len() {
        ranges.push((start, items.len()));
    }
    return ranges;
}

/// What:
///     Writes one summary line to the command's output writer.
/// Why:
///     Every summary line shares the same failure message when standard output is closed or full.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeLine(output: Writable, line: string): void {
///   output.write(line + '\n');
/// }
/// ```
fn write_line<W: Write>(
    output: &mut W,
    line: &str,
) -> Result<(), String> {
    // `writeln!` writes the line and its line break and reports a closed or full stream.
    writeln!(output, "{line}").map_err(|error| {
        return format!(
            "standard output: cannot write the embed summary: {error}; check that standard output is open and writable, then run duplicate-prose embed again"
        );
    })?;
    return Ok(());
}

/// What:
///     Flushes the summary writer before requests begin or the command ends.
/// Why:
///     A reader must see the estimate before a long paid request starts,
///     and a closed pipe must fail before finishing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function flushOutput(output: Writable): void {
///   output.flush();
/// }
/// ```
fn flush_output<W: Write>(output: &mut W) -> Result<(), String> {
    // `flush` pushes buffered bytes to the underlying stream.
    output.flush().map_err(|error| {
        return format!(
            "standard output: cannot flush the embed summary: {error}; check that standard output is open and writable, then run duplicate-prose embed again"
        );
    })?;
    return Ok(());
}

/// What:
///     Runs `duplicate-prose embed`,
///     printing the missing count and cost estimate,
///     then asking Voyage only for texts without a stored vector.
/// Why:
///     This is the one library entry point behind the command,
///     and it holds one response's vectors at a time rather than every passage's.
///
/// # Errors
///
/// Returns a message naming the file,
/// command,
/// status or setting and what to do on any failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function embedPassages(output: Writable, estimateOnly: boolean): void
/// ```
pub fn embed_passages<W: Write>(
    output: &mut W,
    estimate_only: bool,
) -> Result<(), String> {
    // Look up the model price first so a model without a price stops before scanning.
    let price = price_for(VOYAGE_MODEL)?;
    let database_file: PathBuf = database_path()?;
    // A missing database file means no stored hashes; an existing newer one is refused here.
    let stored_hashes: HashSet<[u8; 32]> =
        match VectorStore::open_existing_read_only(database_file.as_path())? {
            Some(store) => store.stored_hashes(VOYAGE_MODEL)?,
            // `HashSet::new()` supplies the empty set for a first run.
            None => HashSet::new(),
        };
    let missing: Vec<MissingText> = collect_missing_texts(&stored_hashes)?;
    // `sum` adds each unique missing text's estimated tokens into one total.
    let estimated_tokens: u64 = missing
        .iter()
        .map(|item| return item.estimated_tokens as u64)
        .sum();
    let estimated_dollars: f64 = cost_us_dollars(estimated_tokens, price);
    write_line(
        output,
        format!("texts without a vector: {}", missing.len()).as_str(),
    )?;
    write_line(
        output,
        format!("estimated tokens: {estimated_tokens}").as_str(),
    )?;
    write_line(
        output,
        format!(
            "estimated US dollars: {estimated_dollars:.8} ({} at {} US dollars per million tokens, {}, read on {})",
            price.model,
            price.us_dollars_per_million_tokens,
            price.source_url,
            price.read_on
        )
        .as_str(),
    )?;
    flush_output(output)?;
    if estimate_only {
        return Ok(());
    }
    if missing.is_empty() {
        write_line(output, "tokens spent: 0")?;
        write_line(output, "US dollars spent: 0.00000000")?;
        flush_output(output)?;
        return Ok(());
    }
    // `env::var` reads the stand-in key the owner's `secret run` provides; its form is never checked.
    let key: String = env::var(VOYAGE_API_KEY_ENV).map_err(|error| {
        return format!(
            "{VOYAGE_API_KEY_ENV}: cannot read the Voyage API key: {error}; start the tool with `duplicate-prose embed` in a new terminal or `secret run -- duplicate-prose embed` in an older terminal or from an agent, then run it again"
        );
    })?;
    let endpoint: String = match env::var(VOYAGE_ENDPOINT_ENV) {
        Ok(value) => value,
        // `VarError::NotPresent` means the override is unset, so the real Voyage address is used.
        Err(env::VarError::NotPresent) => VOYAGE_EMBEDDINGS_URL.to_string(),
        Err(env::VarError::NotUnicode(_)) => {
            return Err(format!(
                "{VOYAGE_ENDPOINT_ENV}: the endpoint is not UTF-8 text; remove it or set it to a UTF-8 URL, then run duplicate-prose embed again"
            ));
        }
    };
    let client: VoyageClient = VoyageClient::new(endpoint);
    let mut store: VectorStore = VectorStore::open_for_writing(database_file.as_path())?;
    // `collect` turns the initial request ranges into a queue whose front is the next request.
    let mut pending: VecDeque<(usize, usize)> =
        request_ranges(missing.as_slice()).into_iter().collect();
    let mut spent_tokens: u64 = 0;
    let mut spent_dollars: f64 = 0.0;
    while let Some((start, end)) = pending.pop_front() {
        // `&missing[start..end]` borrows this request's slice of the missing list.
        let request_items: &[MissingText] = &missing[start..end];
        // `texts` lends each text to the request for this one call only.
        let texts: Vec<&str> = request_items
            .iter()
            .map(|item| return item.text.as_str())
            .collect();
        // `Timestamp::now().to_string()` stamps the request in ISO 8601 with an offset.
        let requested_at: String = jiff::Timestamp::now().to_string();
        match client.embed(texts.as_slice(), key.as_str()) {
            Ok(answer) => {
                // `Vectors::with_capacity` reserves the answer's rows at the model's width.
                let mut vectors: Vectors =
                    Vectors::with_capacity(VOYAGE_VECTOR_WIDTH, answer.vectors.len()).map_err(
                        |error| {
                            return format!(
                                "cannot build the vector collection for this answer: {error}; report this defect, then run duplicate-prose embed again"
                            );
                        },
                    )?;
                for (position, embedding) in answer.vectors.iter().enumerate() {
                    // `add_f32` divides by the largest absolute number, multiplies by 127 and rounds half away from zero.
                    vectors.add_f32(embedding.as_slice()).map_err(|error| {
                        return format!(
                            "Voyage API returned an unusable vector at index {position}: {error}; check the model and report this defect, then run duplicate-prose embed again"
                        );
                    })?;
                }
                // `Vec::with_capacity` keeps the stored entries for this one answer only.
                let mut stored: Vec<StoredVector> = Vec::with_capacity(request_items.len());
                for (position, item) in request_items.iter().enumerate() {
                    let bytes: &[i8] = vectors.bytes_of(position).ok_or_else(|| {
                        return format!(
                            "the vector collection has no row {position} for this answer; report this defect, then run duplicate-prose embed again"
                        );
                    })?;
                    // `map` casts each signed byte to the unsigned byte value SQLite stores in a blob.
                    let vector_bytes: Vec<u8> =
                        bytes.iter().map(|value| return *value as u8).collect();
                    stored.push(StoredVector {
                        text_sha256: item.hash,
                        vector_bytes,
                    });
                }
                let request_dollars: f64 = cost_us_dollars(answer.tokens, price);
                // One transaction stores this answer's vectors and its cost row before the next request.
                store.record_embedding_answer(
                    VOYAGE_MODEL,
                    requested_at.as_str(),
                    stored.as_slice(),
                    answer.tokens,
                    request_dollars,
                )?;
                spent_tokens = spent_tokens.saturating_add(answer.tokens);
                spent_dollars += request_dollars;
            }
            Err(VoyageFailure::TooLarge) => {
                if end - start <= 1 {
                    return Err(format!(
                        "Voyage API refused the passage at index {start} as too large even alone; shorten that passage or raise its model's request limit, then run duplicate-prose embed again"
                    ));
                }
                // `middle` splits the refused range into two halves, the first half sent first.
                let middle: usize = start + (end - start) / 2;
                pending.push_front((middle, end));
                pending.push_front((start, middle));
            }
            Err(VoyageFailure::Stop(message)) => {
                return Err(message);
            }
        }
    }
    write_line(output, format!("tokens spent: {spent_tokens}").as_str())?;
    write_line(
        output,
        format!("US dollars spent: {spent_dollars:.8}").as_str(),
    )?;
    flush_output(output)?;
    return Ok(());
}

/// What:
///     The unit controls of the embedding helpers that need no server.
/// Why:
///     They check grouping,
///     ranges,
///     hashing and token estimates directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // embeddings.test.ts
/// ```
#[cfg(test)]
#[path = "embeddings_tests.rs"]
mod tests;
