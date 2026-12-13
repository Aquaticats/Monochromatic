//! What:
//! The one delta shape this reader confirms for itself:
//! a commit stored as a single `OFS_DELTA` whose base is a complete commit of the same pack.
//! Why:
//! Git stores a commit's delta over another commit,
//! and the pack holds both entries whole,
//! so the bytes of the proof are already in the reader's hands:
//! the base's whole stream,
//! the delta's whole stream,
//! and a result that Git's commit parser accepts and that hashes to the name the index lists.
//! The owner's rule is "Invoke real git as rarely as possible.",
//! and the extra start is one the pack makes unnecessary.
//! Every other delta is refused with the explanation this reader gave before,
//! which leaves the answer to Git:
//! a base named by object (`REF_DELTA`),
//! a base that is itself a delta,
//! a base that is not a commit,
//! a stream that does not end or holds fewer bytes than its header declares,
//! a result larger than this reader confirms,
//! and a body that is not a well-formed commit of that name.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function deltaDelegation(kind: number, offset: number): string;
//! function offsetDeltaIsCommit(pack: number, offset: number, name: Uint8Array): boolean  // throws: ask Git
//! ```

/// What:
/// `apply_delta` rebuilds the object a delta describes from the base's bytes.
/// Why:
/// The delta's format is one concern of its own,
/// and it lives in a file of its own.
use super::applying_a_git_delta::apply_delta;
/// What:
/// `At` is a reader of a pack file from a fixed offset,
/// which the inflater reads through.
/// Why:
/// The base has no entry of its own in the pack index,
/// so its stream is read from the offset the delta names.
use super::packed_commit::At;
/// What:
/// The constants and the readers of the object reader this file uses:
/// the bound on one object's bytes (`MAX_COMMIT_BYTES`),
/// the length of an object name (`OBJECT_NAME_BYTES`),
/// the length of a pack header (`PACK_HEADER_BYTES`),
/// the entry types of a complete commit and of an offset delta,
/// the whole-stream inflater (`inflate_complete`),
/// the check of Git's commit parser (`looks_like_commit`),
/// and a positioned read of the pack (`read_at`).
/// Why:
/// A delta is confirmed only by reading the same limits and the same checks the complete-commit path uses.
use super::{
    MAX_COMMIT_BYTES,
    OBJECT_NAME_BYTES,
    PACK_HEADER_BYTES,
    PACK_TYPE_COMMIT,
    PACK_TYPE_OFS_DELTA,
    inflate_complete,
    looks_like_commit,
    read_at,
};
/// What:
/// `File` is an open pack file,
/// whose bytes `read_at` reads at an offset.
/// Why:
/// The pack was opened and checked once by the caller,
/// and every read here is made from that one descriptor.
use std::fs::File;

/// What:
/// `pub(crate) fn delta_delegation(kind: u8, offset: u64) -> String` words a delta this reader leaves to Git:
/// the entry's byte offset,
/// the encoding it was stored in,
/// and what Git must do.
/// Why:
/// The warning a declined choice prints carries this text,
/// and one wording serves every delta case,
/// so a run that delegates says the same thing whether the entry is one this reader proves or one it does not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const deltaDelegation = (kind: number, offset: number): string =>
///   `the entry at byte offset ${offset} is stored as a delta (${kindName(kind)}). Git must reconstruct the object to check whether it is a commit`;
/// ```
pub(crate) fn delta_delegation(
    kind: u8,
    offset: u64,
) -> String {
    // What: `let encoding: &str = if ... { "OFS_DELTA" } else { "REF_DELTA" };` names the encoding from the entry's type (a borrowed `&str`; siblings: `String`, an owned text).
    // Why: A reader needs the word Git's pack format uses for the base it must follow.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const encoding = kind === OFS_DELTA ? 'OFS_DELTA' : 'REF_DELTA';
    // ```
    let encoding: &str = if kind == PACK_TYPE_OFS_DELTA {
        "OFS_DELTA"
    } else {
        "REF_DELTA"
    };
    // What: `format!` builds an owned `String` from a template; `{offset}` and `{encoding}` are filled in.
    // Why: The message names the entry the reader declined, which is the one thing a person repairing a repository needs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `the entry at byte offset ${offset} is stored as a delta (${encoding}). Git must reconstruct the object to check whether it is a commit`;
    // ```
    return format!(
        "the entry at byte offset {offset} is stored as a delta ({encoding}). \
         Git must reconstruct the object to check whether it is a commit"
    );
}

/// What:
/// `fn entry_header(pack: &File, offset: u64) -> Option<(u8, u64, u64)>` reads one pack entry's type,
/// the size its header declares,
/// and the offset where its zlib stream starts.
/// Why:
/// Both the delta entry and its base start with that header,
/// and a header that ends in the middle of a number is no entry this reader confirms.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function entryHeader(pack: number, offset: number): [number, number, number] | undefined {
///   const first = readAt(pack, offset, 1)[0];
///   const kind = (first >> 4) & 7;
///   let size = first & 15;
///   let shift = 4;
///   let position = offset + 1;
///   let byte = first;
///   while ((byte & 0x80) !== 0) { /* one more seven-bit group */ }
///   return [kind, size, position];
/// }
/// ```
fn entry_header(
    pack: &File,
    offset: u64,
) -> Option<(u8, u64, u64)> {
    // What: `read_at(pack, offset, 1).ok()?[0]` reads the entry's first byte and turns a read failure into "refuse this delta"; `[0]` is the byte itself.
    // Why: The first byte carries the entry's type and the low bits of its size.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const first = readAt(pack, offset, 1)[0];
    // ```
    let first: u8 = read_at(pack, offset, 1).ok()?[0];
    // What: `let kind: u8 = (first >> 4) & 0x7;` shifts the type down and keeps its three bits.
    // Why: Git's pack format packs the type above the size's low four bits.
    let kind: u8 = (first >> 4) & 0x7;
    // What: `let mut size: u64 = u64::from(first & 0x0f);` starts the declared size from the first byte's low four bits (`u64` instead of `u32` because a declared size may name a byte count no `u32` holds).
    // Why: The remaining groups are shifted in below.
    let mut size: u64 = u64::from(first & 0x0f);
    // What: `let mut shift: u32 = 4;` is how far the next group moves.
    // Why: The first byte held four bits of size, and each further byte holds seven.
    let mut shift: u32 = 4;
    // What: `let mut byte: u8 = first;` repeats the first byte so the loop condition reads the same variable as every later byte.
    // Why: The first byte's high bit is the header's own continuation flag.
    let mut byte: u8 = first;
    // What: `let mut position: u64 = offset + 1;` is the offset of the next header byte.
    // Why: Each group read moves it one byte further.
    let mut position: u64 = offset + 1;
    while byte & 0x80 != 0 {
        if shift > 56 {
            // What: `return None;` refuses an entry whose length never ends within a `u64`.
            // Why: This is the same bound the complete-commit path applies to the same header.
            return None;
        }
        // What: `read_at(pack, position, 1).ok()?[0]` reads the next header byte.
        // Why: Its low seven bits are the next group of the declared size.
        byte = read_at(pack, position, 1).ok()?[0];
        // What: `size |= u64::from(byte & 0x7f) << shift;` moves the group into place and adds it to the size.
        // Why: The groups arrive low first.
        size |= u64::from(byte & 0x7f) << shift;
        shift += 7;
        position += 1;
    }
    // What: `Some((kind, size, position))` constructs the present variant of `Option` holding the three values.
    // Why: The header ended, so the stream starts where the reads stopped.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [kind, size, position];
    // ```
    return Some((kind, size, position));
}

/// What:
/// `fn base_distance(pack: &File, start: u64) -> Option<(u64, u64)>` reads the distance an `OFS_DELTA` states back to its base,
/// and the offset where the delta's own zlib stream starts.
/// Why:
/// The distance is a varint with one added to each group,
/// so a reader that decoded it as a plain number would name the wrong entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function baseDistance(pack: number, start: number): [number, number] | undefined {
///   let byte = readAt(pack, start, 1)[0];
///   let distance = byte & 0x7f;
///   let position = start + 1;
///   while ((byte & 0x80) !== 0) {
///     byte = readAt(pack, position, 1)[0];
///     position += 1;
///     distance = ((distance + 1) * 128) | (byte & 0x7f);
///   }
///   return [distance, position];
/// }
/// ```
fn base_distance(
    pack: &File,
    start: u64,
) -> Option<(u64, u64)> {
    // What: `read_at(pack, start, 1).ok()?[0]` reads the first byte of the distance.
    // Why: Its low seven bits are the first group, and its high bit says another follows.
    let mut byte: u8 = read_at(pack, start, 1).ok()?[0];
    // What: `let mut distance: u64 = u64::from(byte & 0x7f);` starts the distance from that first group.
    // Why: Every later group is shifted in by seven bits.
    let mut distance: u64 = u64::from(byte & 0x7f);
    // What: `let mut position: u64 = start + 1;` is where the next group or the delta's stream starts.
    // Why: Each group read moves it one byte further.
    let mut position: u64 = start + 1;
    while byte & 0x80 != 0 {
        // What: `read_at(pack, position, 1).ok()?[0]` reads the next group of the distance.
        // Why: Git's encoding writes the groups high first.
        byte = read_at(pack, position, 1).ok()?[0];
        position += 1;
        // What: `distance.checked_add(1)?.checked_shl(7)? | u64::from(byte & 0x7f)` adds the group's bias, moves the total seven bits up, and adds the new group.
        // Why: This is Git's own decoding of the distance, and the arithmetic gives up rather than wrapping.
        distance = distance.checked_add(1)?.checked_shl(7)? | u64::from(byte & 0x7f);
    }
    // What: `Some((distance, position))` constructs the present variant of `Option` holding the distance and the stream's offset.
    // Why: The distance is read whole, so the delta's own bytes start here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [distance, position];
    // ```
    return Some((distance, position));
}

/// What:
/// `fn inflate_one_entry(pack: &File, start: u64, declared: u64) -> Option<Vec<u8>>` inflates one pack entry's zlib stream in full and requires it to hold exactly the bytes its header declares.
/// Why:
/// A stream that ends early or runs past its declared size is not the entry the pack says it is,
/// and both bounds are the ones the complete-commit path already uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function inflateOneEntry(pack: number, start: number, declared: number): Uint8Array | undefined {
///   const body = inflateComplete(pack, start, declared, MAX_COMMIT_BYTES);
///   return body.length === declared ? body : undefined;
/// }
/// ```
fn inflate_one_entry(
    pack: &File,
    start: u64,
    declared: u64,
) -> Option<Vec<u8>> {
    // What: `usize::try_from(declared).ok()?` turns the declared byte count into the width an allocation takes, giving up when this machine cannot address that many bytes.
    // Why: The inflater bounds its output by this number, and it must not be widened or truncated.
    let wanted: usize = usize::try_from(declared).ok()?;
    // What: `(body, _consumed)` takes the inflated bytes and drops the count of compressed bytes read; `Vec<u8>` is an owned byte buffer (siblings: `&[u8]`, a borrowed view; `[u8; N]`, a fixed-size array).
    // Why: The body's length is checked against the header, and the compressed count is no part of that check.
    let (body, _consumed): (Vec<u8>, u64) =
        inflate_complete(At::starting_at(pack, start), wanted, MAX_COMMIT_BYTES).ok()?;
    if body.len() as u64 != declared {
        // What: `return None;` refuses a stream whose length disagrees with its header.
        // Why: Neither a short stream nor a long one is the entry the pack declared.
        return None;
    }
    // What: `Some(body)` constructs the present variant of `Option`, wrapping the entry's bytes.
    // Why: The entry inflated whole, to exactly the size its header declared.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return body;
    // ```
    return Some(body);
}

/// What:
/// `fn reconstructed_body(pack: &File, offset: u64) -> Option<Vec<u8>>` rebuilds the object an `OFS_DELTA` entry stores:
/// its base's bytes found by the distance it states,
/// then the delta applied to them.
/// Why:
/// Every step here is a check the pack makes possible,
/// and the first that does not hold ends the attempt,
/// which leaves the object to Git.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function reconstructedBody(pack: number, offset: number): Uint8Array | undefined {
///   const [, deltaDeclared, afterSize] = entryHeader(pack, offset);
///   const [distance, deltaStart] = baseDistance(pack, afterSize);
///   const baseOffset = offset - distance;
///   const [baseKind, baseDeclared, baseStart] = entryHeader(pack, baseOffset);
///   if (baseKind !== COMMIT) return undefined;
///   const base = inflateOneEntry(pack, baseStart, baseDeclared);
///   const delta = inflateOneEntry(pack, deltaStart, deltaDeclared);
///   return applyDelta(base, delta, MAX_COMMIT_BYTES);
/// }
/// ```
fn reconstructed_body(
    pack: &File,
    offset: u64,
) -> Option<Vec<u8>> {
    // What: `(kind, delta_declared, after_size)` is this entry's type, the size its header declares, and where its own stream starts.
    // Why: An `OFS_DELTA` states its distance after that size and before its stream.
    let (kind, delta_declared, after_size): (u8, u64, u64) = entry_header(pack, offset)?;
    if kind != PACK_TYPE_OFS_DELTA {
        // What: `return None;` refuses an entry that is not the kind this function was chosen for.
        // Why: The caller read the same byte, and agreeing with it here keeps the base's checks separate from the entry's.
        return None;
    }
    // What: `(distance, delta_start)` is how far back the base starts and where this delta's stream starts.
    // Why: The base is an earlier entry of the same pack, which is what `OFS_DELTA` means.
    let (distance, delta_start): (u64, u64) = base_distance(pack, after_size)?;
    // What: `offset.checked_sub(distance)?` is the base's byte offset, giving up when the distance is longer than the pack before it.
    // Why: A base cannot start before the pack does, and a wrapped subtraction would name a later entry.
    let base_offset: u64 = offset.checked_sub(distance)?;
    if distance == 0 || base_offset < PACK_HEADER_BYTES as u64 {
        // What: `return None;` refuses a distance of zero or one that points into the pack's own header.
        // Why: Both name bytes that are no entry, and the reader must not read them as one.
        return None;
    }
    // What: `(base_kind, base_declared, base_start)` is the base entry's type, its declared size, and where its stream starts.
    // Why: A base this reader cannot read whole is one Git must follow.
    let (base_kind, base_declared, base_start): (u8, u64, u64) = entry_header(pack, base_offset)?;
    if base_kind != PACK_TYPE_COMMIT {
        // What: `return None;` leaves every base but a complete commit to Git.
        // Why: A base that is itself a delta is a chain this reader does not follow, and a tree, blob or tag is not the shape this pass proves.
        return None;
    }
    if base_declared > MAX_COMMIT_BYTES || delta_declared > MAX_COMMIT_BYTES {
        // What: `return None;` refuses an entry larger than the bound on one object's bytes.
        // Why: The base and the delta are both read into memory, and both limits are the ones this reader already applies.
        return None;
    }
    // What: `base_body` is the base commit's bytes, inflated whole.
    // Why: The delta copies its bytes out of them.
    let base_body: Vec<u8> = inflate_one_entry(pack, base_start, base_declared)?;
    // What: `delta_bytes` is this entry's delta instructions, inflated whole.
    // Why: A delta that does not end is not one this reader applies.
    let delta_bytes: Vec<u8> = inflate_one_entry(pack, delta_start, delta_declared)?;
    // What: `result_limit: usize = usize::try_from(MAX_COMMIT_BYTES).ok()?;` is the bound the rebuilt object must respect, at the width an allocation takes.
    // Why: The result is built in memory, and this is the same bound the complete-commit path applies to a commit's bytes.
    let result_limit: usize = usize::try_from(MAX_COMMIT_BYTES).ok()?;
    // What: `apply_delta(&base_body, &delta_bytes, result_limit)` rebuilds the object, lending both byte buffers read-only.
    // Why: The result is then checked by Git's commit parser and by its own name.
    return apply_delta(&base_body, &delta_bytes, result_limit);
}

/// What:
/// `pub(crate) fn offset_delta_is_commit(pack: &File, offset: u64, name: &[u8; OBJECT_NAME_BYTES]) -> Result<bool, String>` succeeds with `true` only when the entry at `offset` rebuilds to the whole commit Git's parser accepts and whose name is `name`,
/// and otherwise returns the refusal that leaves the object to Git.
/// Why:
/// This is the same standard the complete-commit path applies:
/// the whole object,
/// Git's commit parser,
/// and the object's own SHA-1 name.
/// A result that fails any of them is not "not a commit",
/// it is unproved,
/// so it is delegated rather than answered `false`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function offsetDeltaIsCommit(pack: number, offset: number, name: Uint8Array): boolean {
///   const body = reconstructedBody(pack, offset);
///   if (body === undefined) throw new Error(deltaDelegation(OFS_DELTA, offset));
///   if (!looksLikeCommit(body) || objectName('commit', body) !== name) throw new Error(deltaDelegation(OFS_DELTA, offset));
///   return true;
/// }
/// ```
pub(crate) fn offset_delta_is_commit(
    pack: &File,
    offset: u64,
    name: &[u8; OBJECT_NAME_BYTES],
) -> Result<bool, String> {
    // What: `let Some(body) = ... else { ... }` continues only when the rebuild produced bytes, and otherwise runs the block that must leave the function.
    // Why: An entry that cannot be rebuilt whole is one Git must read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const body = reconstructedBody(pack, offset);
    // if (body === undefined) throw new Error(deltaDelegation(OFS_DELTA, offset));
    // ```
    let Some(body) = reconstructed_body(pack, offset) else {
        // What: `Err(...)` is the failure variant of `Result` (siblings: `Ok(value)`; `Option<T>`, which carries no reason).
        // Why: The caller prints this reason and asks Git instead.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new Error(...);
        // ```
        return Err(delta_delegation(PACK_TYPE_OFS_DELTA, offset));
    };
    if !looks_like_commit(&body) || crate::git_sha1::object_name("commit", &body) != *name {
        // What: `return Err(...)` refuses a rebuilt body that is not a well-formed commit or not the object named in the index.
        // Why: The name is the whole proof, and Git judges a mismatch instead of the reader refusing it as a commit.
        return Err(delta_delegation(PACK_TYPE_OFS_DELTA, offset));
    }
    // What: `Ok(true)` builds the success variant of `Result`, answering that the entry is the named commit.
    // Why: The reader has seen the whole object, parsed it, and matched its name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return true;
    // ```
    return Ok(true);
}

/// What:
/// A control that the refusal keeps naming the encoding of the entry it declined.
/// Why:
/// The command's log is the only place a person learns why Git was started,
/// and the two encodings are repaired differently.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a refused entry names its encoding and offset', () => { ... });
/// ```
#[cfg(test)]
#[path = "one_offset_delta_commit_tests.rs"]
mod one_offset_delta_commit_tests;
