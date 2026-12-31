// SPDX-License-Identifier: LGPL-3.0-or-later
//! What:
//!     Locate audio after ID3v2 and APEv2 tags and leading zero padding.
//!     This is a framing step only:
//!     a candidate signature still has to pass its ordinary format reader
//!     before the caller gives up the original handle.
//! Why:
//!     Tagged files must open by their audio signature rather than their extension,
//!     and a refused candidate must return the handle at the exact byte where the probe began.
//!     Tag sizes and footer handling share the FFmpeg n9.1 ID3v2 port in `mp3_timing.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function locate(input: ReadSeek): Promise<[bigint, Uint8Array] | undefined>;
//! ```

/// What:
///     `std::io` is Rust's standard input and output module.
///     `io` is the module path for `io::Result` and `io::Error`,
///     `ErrorKind` names the broad error category behind an `io::Error`,
///     `Read` and `Seek` are the traits a byte source implements,
///     and `SeekFrom` names an absolute or relative cursor target.
/// Why:
///     This framing step works on any file or memory source,
///     and restoring the absolute offset also works for a stream embedded in a larger source.
///     The error category lets a paused provider's `WouldBlock` pass through
///     while a truncated signature turns into "no signature" instead of an error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a thrown Error with a `kind`, and a file handle with read() and seek().
/// ```
use std::io::{
    self,
    ErrorKind,
    Read,
    Seek,
    SeekFrom,
};

/// What:
///     `PADDING_LIMIT: u64` is the maximum distance this scanner searches through zero bytes.
/// Why:
///     The same maximum search distance as the previous Symphonia reader's
///     `ProbeOptions::default().max_probe_depth` in `symphonia-core/src/formats/probe.rs`.
///     ID3 payloads have their own declared lengths and are skipped without scanning,
///     so only damaged all-zero data reaches this bound.
///     `u64` matches file offsets and the byte count of a whole stream;
///     its siblings `usize` depend on the machine and `u32` cannot address files over four gigabytes.
const PADDING_LIMIT: u64 = 1024 * 1024;
/// What:
///     `SIGNATURE: usize` is the number of bytes read as a candidate signature.
/// Why:
///     A file type box includes a four-byte length before its `ftyp` signature,
///     so eight bytes cover both the length and the marker.
///     `usize` is the slice length type;
///     its siblings `u32` and `u64` would need casts at each slice access.
const SIGNATURE: usize = 8;

/// What:
///     The `tags` module holds APEv2 and ID3v1 record parsing in a sibling file.
/// Why:
///     Trailing tags are a separate concern from locating leading audio,
///     and the same parsers also answer Ogg and MP4 boundary checks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as tags from './prefix_tags.ts';
/// ```
#[path = "prefix_tags.rs"]
mod tags;
/// What:
///     `ApeHeader` is the checked APEv2 extent and its stored item counts,
///     `ape_header` parses a record without reading its payload,
///     `read_ape_header` and `read_ape_footer` validate both ends and restore the cursor,
///     and `trailing_start` finds a complete trailer's start offset.
/// Why:
///     File details and container readers need the same checked tag boundaries,
///     so this module re-exports the sibling's public surface.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { ApeHeader, apeHeader, readApeFooter, readApeHeader, trailingStart } from './prefix_tags.ts';
/// ```
pub use tags::{
    ApeHeader,
    ape_header,
    read_ape_footer,
    read_ape_header,
    trailing_start,
};

/// What:
///     `Padding` is the shared counter of zero bytes skipped before audio or tags.
///     One value is reused for the whole file so an intervening tag cannot reset the search.
///     `#[derive(Default)]` generates the zero-initialised `Padding::default()` constructor.
/// Why:
///     A damaged source with megabytes of zeros must hit one limit across tags and padding,
///     not reset its allowance after every tag.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Padding { skipped = 0n; }
/// ```
#[derive(Default)]
pub struct Padding {
    /// Number of zero bytes already skipped before this record,
    /// excluding tag and atom headers.
    /// `u64` is the absolute file offset width,
    /// matching `PADDING_LIMIT`.
    skipped: u64,
}

/// What:
///     The `impl Padding` block exposes the file-details scan
///     that stops before metadata as well as audio.
/// Why:
///     File details must read the tag fields that playback can skip,
///     so it uses the same zero-padding scanner with tag skipping turned off.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Methods on the Padding counter.
/// ```
impl Padding {
    /// What:
    ///     `next_record` finds the next record at or after `origin` while keeping `self.skipped` across calls.
    ///     It stops at an ID3v2 or APEv2 header as well as at an audio signature,
    ///     leaves the input positioned at the returned offset when it finds one,
    ///     and restores `origin` when it declines.
    /// Why:
    ///     File details needs the next record's header bytes to read its fields,
    ///     while playback skips those same tags and keeps searching for audio.
    ///
    /// # Errors
    ///
    /// A read or seek failure is returned to the caller,
    /// except a truncated signature or malformed tag,
    /// which answers no record.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// nextRecord(input: ReadSeek, origin: bigint): Promise<[bigint, Uint8Array] | undefined>;
    /// ```
    pub fn next_record(
        &mut self,
        input: &mut (impl Read + Seek),
        origin: u64,
    ) -> io::Result<Option<(u64, [u8; SIGNATURE])>> {
        // Run the shared scanner with tag skipping disabled for metadata readers.
        return position_at(input, origin, self, false);
    }
}

/// What:
///     `LENGTH_ZEROS: usize` is the largest number of leading zero bytes an MP4 box length can have.
///     A four-byte length may begin with up to three zeros,
///     even when those bytes fall inside leading file padding.
/// Why:
///     The scanner backtracks that many length bytes when an `ftyp` box follows zero padding,
///     and `size_of::<u32>() - 1` derives the count from the box length width.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LENGTH_ZEROS = 3;
/// ```
const LENGTH_ZEROS: usize = size_of::<u32>() - 1;

/// What:
///     `is_nonzero` reports whether a borrowed byte is not zero.
/// Why:
///     Both the signature window and the padding chunk scan use the same
///     predicate to find the first non-zero byte through `position`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isNonzero = (byte: number): boolean => byte !== 0;
/// ```
fn is_nonzero(byte: &u8) -> bool {
    return *byte != 0;
}

/// What:
///     `find` reads candidate eight-byte records from `origin` onward,
///     skips tags when `skip_tags` is true,
///     and returns the first offset and signature that names audio or,
///     for a metadata reader,
///     the first tag or audio header.
///     `padding` carries the shared zero-skip counter into the scan.
/// Why:
///     One loop handles both playback (skip tags) and file details (stop at tags)
///     so the two callers cannot disagree about which bytes precede the audio.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function find(
///   input: ReadSeek,
///   offset: bigint,
///   padding: Padding,
///   skipTags: boolean,
/// ): Promise<[bigint, Uint8Array] | undefined>;
/// ```
fn find(
    input: &mut (impl Read + Seek),
    mut offset: u64,
    padding: &mut Padding,
    skip_tags: bool,
) -> io::Result<Option<(u64, [u8; SIGNATURE])>> {
    // What:
    //     `[0; SIGNATURE]` creates a fixed array of eight zero bytes on the stack.
    //     `let mut bytes` lets each loop iteration refill it with `read_exact`.
    // Why:
    //     Eight bytes are enough to hold a four-byte length plus a four-byte `ftyp` marker
    //     or any other container signature.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let bytes = new Uint8Array(8);
    // ```
    let mut bytes = [0; SIGNATURE];
    // `&mut bytes` lends the array as a writable slice;
    // `read_exact` fills all eight bytes or returns a short-read error.
    input.read_exact(&mut bytes)?;
    // Loop until a candidate is returned or the padding bound is exceeded.
    loop {
        if skip_tags && &bytes == tags::APE {
            // What:
            //     `&bytes == tags::APE` compares the eight signature bytes with the `APETAGEX` marker.
            //     `tags::after_header` validates the paired header and footer without reading artwork
            //     and returns the next offset.
            //     `let Some(end) = ... else { return Ok(None); }` returns no record for an invalid tag.
            // Why:
            //     An APEv2 tag can be larger than the replay window,
            //     and its declared size jumps straight over the payload.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (skipTags && equals(bytes, APE)) {
            //   const end = await afterApeHeader(input, offset);
            //   if (end === undefined) return undefined;
            //   offset = end;
            //   await input.readExact(bytes);
            //   continue;
            // }
            // ```
            let Some(end) = tags::after_header(input, offset)? else {
                return Ok(None);
            };
            offset = end;
            input.read_exact(&mut bytes)?;
            continue;
        }
        if &bytes[4..] == b"ftyp" || (bytes[0] != 0 && (!skip_tags || !bytes.starts_with(b"ID3"))) {
            // What:
            //     `&bytes[4..]` lends the last four bytes of the signature window.
            //     The condition accepts a file type box marker anywhere at offset four,
            //     or any nonzero-starting record when tag skipping is off or the record is not ID3.
            // Why:
            //     An MP4 length prefix can start with zero bytes and the `ftyp` box still marks the file,
            //     while a metadata reader must stop at an ID3 header before decoding either.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (ascii(bytes.subarray(4)) === 'ftyp'
            //   || (bytes[0] !== 0 && (!skipTags || !startsWith(bytes, 'ID3'))))
            //   return [offset, bytes];
            // ```
            return Ok(Some((offset, bytes)));
        }
        if bytes.starts_with(b"ID3") {
            // What:
            //     `first_after_id3` reads the ID3v2 header and seeks to the first byte after the tag,
            //     returning that offset and the first eight bytes at the new position.
            //     `SeekFrom::Start(offset)` puts the cursor back before calling it,
            //     because the signature read above already advanced eight bytes.
            // Why:
            //     The ID3 parser expects to start at the tag marker itself,
            //     and a declared synchsafe size skips the payload without buffering it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // await input.seek(offset);
            // const [payload, prefix] = await firstAfterId3(input, offset);
            // offset = payload;
            // bytes.set(prefix.subarray(0, prefix.length));
            // await input.readExact(bytes.subarray(prefix.length));
            // continue;
            // ```
            input.seek(SeekFrom::Start(offset))?;
            let (payload, prefix) = crate::mp3::first_after_id3(input, offset)?;
            offset = payload;
            // `copy_from_slice` copies the returned prefix bytes into the front of the signature buffer.
            bytes[..prefix.len()].copy_from_slice(&prefix);
            // Read the remaining signature bytes after the part the ID3 helper already returned.
            input.read_exact(&mut bytes[prefix.len()..])?;
            continue;
        }
        // Scan only padding,
        // never arbitrary payload for an accidental frame sync.
        // What:
        //     `bytes.iter().position(is_nonzero)` finds the first non-zero byte index,
        //     and `.unwrap_or(bytes.len())` answers eight when the whole window is zero.
        // Why:
        //     The number of leading zero bytes is how far the next record starts,
        //     and eight means the zero run continues beyond this window.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let zeros = bytes.findIndex(isNonzero);
        // if (zeros === -1) zeros = bytes.length;
        // ```
        let mut zeros = bytes.iter().position(is_nonzero).unwrap_or(bytes.len());
        if zeros == SIGNATURE {
            // Read at most one KiB at a time from a damaged all-zero source.
            // `[0; 1024]` is a fixed chunk on the stack,
            // used only to find the first non-zero byte of a long zero run.
            let mut chunk = [0; 1024];
            loop {
                let used = padding.skipped + zeros as u64;
                let maximum = PADDING_LIMIT + LENGTH_ZEROS as u64;
                if used > maximum {
                    return Ok(None);
                }
                let available = (maximum - used + 1) as usize;
                let limit = available.min(chunk.len());
                // What:
                //     `input.read(&mut chunk[..limit])` reads up to `limit` bytes.
                //     `match` handles the result:
                //     `Ok(0)` is EOF,
                //     `Ok(count)` records progress,
                //     an interrupted read retries,
                //     and any other error propagates.
                // Why:
                //     A pipe may interrupt a read between pieces of a download,
                //     and a truncated all-zero file must stop naturally instead of looping forever.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // let count: number;
                // try {
                //   count = await input.read(chunk.subarray(0, limit));
                // } catch (error) {
                //   if (error.kind === 'Interrupted') continue;
                //   throw error;
                // }
                // if (count === 0) return undefined;
                // ```
                let count = match input.read(&mut chunk[..limit]) {
                    Ok(0) => return Ok(None),
                    Ok(count) => count,
                    Err(error) if error.kind() == ErrorKind::Interrupted => continue,
                    Err(error) => return Err(error),
                };
                if let Some(nonzero) = chunk[..count].iter().position(is_nonzero) {
                    // Count the zero bytes up to the first non-zero byte in this chunk.
                    zeros += nonzero;
                    break;
                }
                // The whole chunk was zero; count it and read the next chunk.
                zeros += count;
            }
        }
        // What:
        //     `offset.checked_add(zeros as u64)` adds the skip distance without wrapping,
        //     and the `let Some(next) = ... else { return Err(...); }` returns an invalid-data error on overflow.
        // Why:
        //     A wrapped offset would seek back to the start of the file and loop forever.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const next = offset + BigInt(zeros);
        // if (next > 0xffffffffffffffffn) throw invalidData('padding offset overflow');
        // offset = next;
        // ```
        let Some(next) = offset.checked_add(zeros as u64) else {
            return Err(io::Error::new(
                ErrorKind::InvalidData,
                "padding offset overflow",
            ));
        };
        offset = next;
        // Move the cursor to the first non-zero byte and read the next candidate signature.
        input.seek(SeekFrom::Start(offset))?;
        input.read_exact(&mut bytes)?;
        // Restore length bytes only when the next signature really is
        // a file type box.
        // Do not search through arbitrary stream data.
        // What:
        //     `for back in 1..=zeros.min(LENGTH_ZEROS)` tries each possible count of length bytes
        //     that the zero run swallowed.
        //     `bytes[at..].starts_with(b"ftyp")` checks whether the marker starts at that index.
        //     `copy_within(..SIGNATURE - back, back)` shifts the read bytes right inside the buffer,
        //     and `bytes[..back].fill(0)` puts the swallowed zero length bytes back in front.
        // Why:
        //     The file type box length is part of the MP4 signature,
        //     so the returned offset must include those leading zeros even when they fell in padding.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let back = 1; back <= Math.min(zeros, LENGTH_ZEROS); back++) {
        //   const at = 4 - back;
        //   if (startsWith(bytes.subarray(at), 'ftyp')) {
        //     bytes.copyWithin(back, 0, 8 - back);
        //     bytes.fill(0, 0, back);
        //     offset -= BigInt(back);
        //     zeros -= back;
        //     break;
        //   }
        // }
        // ```
        for back in 1..=zeros.min(LENGTH_ZEROS) {
            let at = size_of::<u32>() - back;
            if bytes[at..].starts_with(b"ftyp") {
                bytes.copy_within(..SIGNATURE - back, back);
                bytes[..back].fill(0);
                offset -= back as u64;
                zeros -= back;
                break;
            }
        }
        // Keep the shared counter across tags and across calls to `next_record`.
        padding.skipped += zeros as u64;
        if padding.skipped > PADDING_LIMIT {
            return Ok(None);
        }
    }
}

/// What:
///     `locate` reads eight bytes at the payload start,
///     leaving the source positioned there,
///     and returns `None` after restoring the original offset when no signature is accepted.
///     The caller must also restore that offset if a subsequent format probe declines.
/// Why:
///     A normal open starts at an unknown cursor,
///     so this wrapper records the origin before delegating to `locate_at`.
///
/// # Errors
///
/// Returns failures reading or repositioning the source,
/// while truncated or malformed prefixes answer `None`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function locate(input: ReadSeek): Promise<[bigint, Uint8Array] | undefined> {
///   const origin = await input.position();
///   return locateAt(input, origin);
/// }
/// ```
pub fn locate(input: &mut (impl Read + Seek)) -> io::Result<Option<(u64, [u8; SIGNATURE])>> {
    let origin = input.stream_position()?;
    return locate_at(input, origin);
}

/// What:
///     `locate_at` is `locate` with an origin the caller already recorded.
/// Why:
///     The shared playback probe reads the cursor once for its own rewind,
///     so passing that position avoids asking the drive for it twice.
///
/// # Errors
///
/// Returns the same storage and positioning failures as `locate`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function locateAt(input: ReadSeek, origin: bigint): Promise<[bigint, Uint8Array] | undefined>;
/// ```
pub fn locate_at(
    input: &mut (impl Read + Seek),
    origin: u64,
) -> io::Result<Option<(u64, [u8; SIGNATURE])>> {
    // Run the tag-skipping scan with a fresh padding counter for this one lookup.
    return position_at(input, origin, &mut Padding::default(), true);
}

/// What:
///     `position_at` runs `find`,
///     seeks the source to the found signature offset or back to `origin`,
///     and turns a malformed or truncated prefix into `Ok(None)`.
/// Why:
///     Both lookup functions must leave the cursor predictable:
///     at the candidate when one was found,
///     and at the original position on every refusal or recoverable data error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function positionAt(input, origin, padding, skipTags) {
///   const result = await find(input, origin, padding, skipTags);
///   const resume = result?.kind === 'found' ? result.offset : origin;
///   await input.seek(resume);
///   if (result.kind === 'error' && isDataError(result.error)) return undefined;
///   return result;
/// }
/// ```
fn position_at(
    input: &mut (impl Read + Seek),
    origin: u64,
    padding: &mut Padding,
    skip_tags: bool,
) -> io::Result<Option<(u64, [u8; SIGNATURE])>> {
    // Run the scan without propagating its result yet, so the cursor is restored first.
    let result = find(input, origin, padding, skip_tags);
    // What:
    //     `match &result` borrows the result instead of consuming it,
    //     so the same value can be returned after the seek.
    //     `Ok(Some((start, _)))` binds the found offset and ignores the signature bytes.
    //     `_` covers errors and `None`, both of which resume at `origin`.
    // Why:
    //     The cursor must be restored even when the scan failed halfway through a read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const resume = result?.kind === 'found' ? result.offset : origin;
    // await input.seek(resume);
    // ```
    let resume = match &result {
        Ok(Some((start, _))) => *start,
        _ => origin,
    };
    input.seek(SeekFrom::Start(resume))?;
    // What:
    //     `match result` inspects the owned result after positioning.
    //     The guard `if matches!(error.kind(), InvalidData | UnexpectedEof)` converts
    //     malformed or truncated tags into "no signature",
    //     while any other error (for example a paused provider's `WouldBlock`) returns unchanged.
    // Why:
    //     A corrupt tag prefix is a normal refusal that lets another reader try,
    //     whereas a cancelled read must stop opening immediately.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (result.kind === 'error'
    //   && (result.error.kind === 'InvalidData' || result.error.kind === 'UnexpectedEof'))
    //   return undefined;
    // return result;
    // ```
    return match result {
        Err(error)
            if matches!(
                error.kind(),
                ErrorKind::InvalidData | ErrorKind::UnexpectedEof
            ) =>
        {
            Ok(None)
        }
        other => other,
    };
}

/// What:
///     The `tests` module checks prefix location in a sidecar file.
/// Why:
///     Tests stay beside their code in a separate file under the package rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './prefix_tests.ts';
/// ```
#[cfg(test)]
#[path = "prefix_tests.rs"]
mod tests;

/// What:
///     The `tag_tests` module checks APEv2 and ID3v1 boundaries in a sidecar file.
/// Why:
///     The trailer controls belong beside the prefix scanner without lengthening this module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './prefix_tag_tests.ts';
/// ```
#[cfg(test)]
#[path = "prefix_tag_tests.rs"]
mod tag_tests;
