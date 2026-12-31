//! What:
//!     Recover the FLAC sample clock when an encoder could not patch STREAMINFO.
//!     RFC 9639 sections 8.2 and 9 permit a zero total sample count in STREAMINFO,
//!     so a file written to a pipe can arrive without a declared duration.
//!     Each physical frame still gives its absolute sample position and its own block length.
//! Why:
//!     The player shows a duration for a complete file before playback starts,
//!     and an encoder that wrote to a pipe cannot seek back to patch the count.
//!     Reading only a bounded suffix keeps the cost off the time to first sound,
//!     and the frame checksum lets a damaged tail say "unknown" instead of a false duration.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function framesInFile(info: StreamInfo, input: ReadSeek, first: bigint): Promise<bigint | undefined> {
//!   if (info.total !== 0n) return info.total;
//!   return lastFrameSampleEnd(info, input, first);
//! }
//! ```

/// What:
///     `super` names the parent `flac` module.
///     `StreamInfo` is the checked 34-byte STREAMINFO record,
///     `header::crc16` computes the FLAC frame checksum,
///     and `metadata::MAX_ENCODED` and `metadata::MAX_HEADER` bound the bytes a frame can occupy.
///     The checksum covers a whole frame including its two-byte footer,
///     and the bounds come from the three-byte frame-size field and the longest frame header.
/// Why:
///     This file extends `StreamInfo` with the duration lookup,
///     and it needs the same checksum and size limits as the rest of the FLAC reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { StreamInfo } from './flac.ts';
/// import { crc16 } from './flac_header.ts';
/// import { MAX_ENCODED, MAX_HEADER } from './flac_metadata.ts';
/// ```
use super::{
    StreamInfo,
    header::crc16,
    metadata::{
        MAX_ENCODED,
        MAX_HEADER,
    },
};
/// What:
///     `std::io` is Rust's standard input and output module.
///     `io` is the module path itself,
///     used as `io::Result` and `io::Error`;
///     `ErrorKind` names the broad error category behind an `io::Error`.
///     `Read` is the trait that lends bytes,
///     `Seek` is the trait that moves the cursor,
///     and `SeekFrom` names a cursor position to move to.
/// Why:
///     The reader must work on a file,
///     a memory buffer and a playback window alike,
///     and a missing end-seek is told apart from a real drive error through `ErrorKind::Unsupported`.
///     In TS a function would throw an `Error` with a `kind` property and await a file handle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a thrown Error with a `kind`, and a file handle with seek().
/// ```
use std::io::{
    self,
    ErrorKind,
    Read,
    Seek,
    SeekFrom,
};

/// What:
///     The `impl StreamInfo` block adds the missing-duration lookup to the checked stream record.
///     It lives in this file so `flac.rs` keeps only packet decoding and stream validation.
/// Why:
///     Duration recovery reads FLAC frame headers from a byte source,
///     which is the stream record's own concern rather than a player's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Methods added to StreamInfo.
/// ```
impl StreamInfo {
    /// What:
    ///     `frames_in_file` returns the known total sample count,
    ///     or reads a bounded suffix of a complete FLAC file to find the last frame's end.
    ///     It also restores the input cursor to where it started.
    ///     `input` is anything that can read and seek,
    ///     `first` is the byte offset of the first compressed frame,
    ///     and the result is `Some(total)` when the count is known and `None` when it is not.
    /// Why:
    ///     FFmpeg writing FLAC to a pipe cannot seek back and publish a total,
    ///     while a player reading the finished file still needs a duration.
    ///     A shorter final block contributes only its actual sample count,
    ///     and a frame with an invalid header or footer cannot establish a duration.
    ///
    /// # Errors
    ///
    /// Propagates I/O errors,
    /// including cancellation.
    /// If the device cannot seek from the end,
    /// the sample count can still be learned during playback,
    /// so that case returns `None` instead of an error.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// async framesInFile(input: ReadSeek, first: bigint): Promise<bigint | undefined> {
    ///   if (this.total !== 0n) return this.total;
    ///   const saved = await input.position();
    ///   const measured = await this.lastFrame(input, first);
    ///   await input.seek(saved);
    ///   return measured;
    /// }
    /// ```
    pub fn frames_in_file(
        self,
        input: &mut (impl Read + Seek),
        first: u64,
    ) -> io::Result<Option<u64>> {
        // A declared count is already the answer and costs no read.
        if self.total != 0 {
            // What:
            //     `Ok(Some(self.total))` wraps the count in the success variant of `io::Result`
            //     and the present variant of `Option`.
            //     The `?` on the caller's side is the matching propagation shorthand.
            // Why:
            //     The caller must see both "the read succeeded" and "a count exists".
            //     `None` alone would not tell it apart from a failed read.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return this.total;
            // ```
            return Ok(Some(self.total));
        }
        // What:
        //     `input.stream_position()?` asks the source for its current byte offset.
        //     The trailing `?` is Rust's propagation operator:
        //     on `Err` it returns the error from this function,
        //     and on `Ok(value)` it unwraps the value.
        // Why:
        //     Measuring the tail moves the cursor,
        //     and the caller expects a metadata read to leave the cursor unchanged.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const saved = await input.position();
        // ```
        let saved = input.stream_position()?;
        // Run the measurement without returning early,
        // so the cursor restoration below happens on both success and failure.
        let measured = self.last_frame(input, first);
        // What:
        //     `SeekFrom::Start(saved)` names an absolute position,
        //     unlike `SeekFrom::Current` and `SeekFrom::End`, which add a signed delta.
        // Why:
        //     The saved number is always an absolute offset and cannot be negative.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await input.seek(saved);
        // ```
        input.seek(SeekFrom::Start(saved))?;
        // Hand back the measurement result after the cursor is back where it started.
        return measured;
    }

    /// What:
    ///     `last_frame` seeks to the physical end of the source,
    ///     trims recognised trailing tags,
    ///     and searches a growing suffix for the last complete FLAC frame.
    ///     A found frame answers its sample position plus its sample count,
    ///     and every other outcome answers `Ok(None)`.
    /// Why:
    ///     The last frame starts somewhere inside the file,
    ///     and its header records both where its samples start and how many it holds.
    ///     Searching only the tail keeps recovery bounded even when the file is large or the frame is short.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// async lastFrame(input: ReadSeek, first: bigint): Promise<bigint | undefined>;
    /// ```
    fn last_frame(
        self,
        input: &mut (impl Read + Seek),
        first: u64,
    ) -> io::Result<Option<u64>> {
        // What:
        //     `match` branches on the shape of a value.
        //     Here `input.seek(SeekFrom::End(0))` returns `Result<u64, io::Error>`:
        //     `Ok(end)` carries the file length,
        //     the guarded `Err(error) if ...` arm catches one error kind,
        //     and the last `Err(error)` arm catches every other error.
        //     A guard (`if ...`) adds a condition to one arm.
        // Why:
        //     A source without end-seek support is a normal outcome because playback can still
        //     learn the total at EOF,
        //     while a real drive error must reach the caller.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let physical: bigint;
        // try {
        //   physical = await input.seekFromEnd(0n);
        // } catch (error) {
        //   if (error.kind === 'Unsupported') return undefined;
        //   throw error;
        // }
        // ```
        let physical = match input.seek(SeekFrom::End(0)) {
            // `Ok(end)` is the success variant carrying the position after the last byte.
            Ok(end) => end,
            // A source that cannot answer an end position is left to tell the duration during playback.
            Err(error) if error.kind() == ErrorKind::Unsupported => return Ok(None),
            // Every other seek failure is a real error and propagates to the caller.
            Err(error) => return Err(error),
        };
        // Remove any APEv2 or ID3v1 trailer from the byte range before looking for the last frame.
        let end = crate::prefix::trailing_start(input, first, physical)?;
        // What:
        //     `saturating_sub` subtracts and stops at zero instead of panicking or wrapping.
        //     `.min(MAX_ENCODED as u64)` caps the search at FLAC's largest representable frame,
        //     and `as usize` narrows the result for slice indexing.
        //     `usize` is the machine's index width,
        //     preferred here because `Vec` and slice lengths use it;
        //     `u32` and `u64` would need casts at every slice access.
        // Why:
        //     A file shorter than the first frame has no bytes to search,
        //     and a three-byte frame-size field cannot describe a frame larger than `MAX_ENCODED`.
        // Gotcha:
        //     `as` on a float saturates and truncates,
        //     and on integers it silently keeps the low bits;
        //     it is not TS's checked assertion.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const end = trailingStart(input, first, physical);
        // const limit = Math.min(Math.max(end - first, 0n), BigInt(MAX_ENCODED));
        // ```
        let limit = end.saturating_sub(first).min(MAX_ENCODED as u64) as usize;
        // Start at one uncompressed block and grow only when the last
        // frame extends beyond it.
        // A full-size verbatim block also has a frame header,
        // one header per channel and a two-byte footer.
        // What:
        //     `usize::from(self.bits_per_sample)` widens the 8-bit depth to `usize`,
        //     and `.div_ceil(8)` rounds the number of bits up to whole bytes.
        //     `usize` matches the index and arithmetic width used by the slice sizes below;
        //     its siblings `u8`, `u32` and `u64` are narrower or need casts back to `usize`.
        // Why:
        //     A sample width in bits occupies a whole number of bytes per verbatim sample,
        //     so 16 bits take two bytes and 20 bits take three.
        //     `usize::from` is an infallible type conversion from a smaller unsigned integer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const width = Math.ceil(info.bitsPerSample / 8);
        // ```
        let width = usize::from(self.bits_per_sample).div_ceil(8);
        // One extra byte per channel holds a verbatim subframe header at the start of each channel.
        let channel = usize::from(self.max_block) * width + 1;
        // What:
        //     `size_of::<u16>()` is a compile-time constant for the byte size of `u16`, which is two.
        //     Angle brackets supply a generic argument,
        //     which TS writes as `sizeOf<number>()` or simply the number.
        // Why:
        //     The frame footer is always two bytes,
        //     and writing the type instead of a literal states why the number is two.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const raw = MAX_HEADER + channels * channel + 2;
        // ```
        let raw = MAX_HEADER + usize::from(self.channels) * channel + size_of::<u16>();
        // What:
        //     `let mut length` declares a variable that can be reassigned,
        //     and `raw.min(limit)` picks the smaller of the estimated frame size and available bytes.
        //     TypeScript's `let` is the same mutable binding.
        // Why:
        //     The suffix grows by doubling only when the first probe is too short,
        //     and it must never ask for more bytes than the file holds.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let length = Math.min(raw, limit);
        // ```
        let mut length = raw.min(limit);
        // What:
        //     `Vec::new()` allocates an empty growable byte list on the heap.
        //     Its siblings `&[u8]` borrow bytes without owning them,
        //     and `[u8; N]` fixes the length at compile time.
        // Why:
        //     The probe resizes its buffer on each doubling round,
        //     so a borrowed slice cannot hold the bytes and a fixed array would waste stack on the maximum.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const bytes: number[] = [];
        // ```
        let mut bytes = Vec::new();
        // What:
        //     `loop` repeats until an arm inside returns or breaks;
        //     it is TS's `while (true)` without the always-true condition.
        // Why:
        //     The suffix length is unknown until a matching frame is found or the limit is reached.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // while (true) {
        // ```
        loop {
            // What:
            //     `try_reserve` asks the allocator for room for `length - bytes.len()` more bytes and returns
            //     `Result<(), TryReserveError>`.
            //     `.map_err(io::Error::other)?` turns an allocation failure into an I/O error
            //     in `ErrorKind::Other` and then propagates either error.
            // Why:
            //     A huge declared frame could otherwise abort the process when memory is short,
            //     and the caller handles an error more gently than an abort.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // try { bytes.reserve(length - bytes.length); } catch (error) { throw new Error(String(error)); }
            // ```
            bytes
                .try_reserve(length - bytes.len())
                .map_err(io::Error::other)?;
            // Add zero-filled elements until the buffer holds the requested suffix length.
            bytes.resize(length, 0);
            // Seek to the start of the suffix and read it whole; the prefix only comes into view if needed.
            input.seek(SeekFrom::Start(end - length as u64))?;
            // What:
            //     `&mut bytes` lends the vector as a mutable byte slice,
            //     and `read_exact` fills every byte or returns an error.
            //     The leading `&mut` states that the callee may change the buffer.
            //     Its sibling `&bytes` would lend the bytes read-only, which a reader cannot write into.
            // Why:
            //     Seeking moved the source, so the entire suffix must be read before the scan.
            // Gotcha:
            //     `read_exact` reports `UnexpectedEof` on a short file instead of leaving a partial tail.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // await input.seek(end - BigInt(length));
            // bytes = new Array(length);
            // await input.readExact(bytes);
            // ```
            input.read_exact(&mut bytes)?;
            // Search from the footer backwards.
            // Every complete preceding FLAC frame has zero CRC residue,
            // so the most recent valid header wins.
            // What:
            //     `for pattern in iterator` walks every item an iterator yields.
            //     `bytes.iter()` lends each byte as `&u8`,
            //     `.enumerate()` pairs it with its index,
            //     and `.rev()` walks the pairs from the end towards the start.
            //     The pattern `(at, &byte)` binds the index and copies the `u8` out of its borrow.
            //     Its sibling `(at, byte)` would bind `&u8`, requiring a `*byte` at each use.
            // Why:
            //     A frame starts near the end of the file,
            //     so looking backwards finds the final frame with the fewest candidates checked.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (let at = bytes.length - 1; at >= 0; at--) {
            //   const byte = bytes[at];
            // ```
            for (at, &byte) in bytes.iter().enumerate().rev() {
                if byte != 0xff {
                    // A FLAC sync word begins with `0xff`; other bytes cannot start a header.
                    continue;
                }
                // What:
                //     `&bytes[at..]` is a range index that lends the bytes from `at` to the end.
                //     The range `at..` leaves its end open at the vector's length.
                // Why:
                //     The frame checksum covers the header and every byte after it,
                //     so the candidate frame is the remainder of the buffer.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const frame = bytes.subarray(at);
                // ```
                let frame = &bytes[at..];
                // What:
                //     `let Ok(header) = ... else { continue; }` runs the pattern test:
                //     if the header parser answers `Ok`, it binds that value to `header`;
                //     if it answers `Err`, the `else` block runs and skips this candidate.
                //     `continue` jumps to the next byte in the loop.
                // Why:
                //     False sync bytes appear inside compressed audio,
                //     and a candidate that fails header validation is not an error for the whole file.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // let header: FrameHeader;
                // try { header = checkedHeader(frame); } catch { continue; }
                // ```
                let Ok(header) = self.checked_header(frame) else {
                    continue;
                };
                // A candidate whose footer would overlap its header cannot hold a complete frame.
                if frame.len() <= header.header_bytes + size_of::<u16>() {
                    continue;
                }
                // What:
                //     `crc16(frame) != 0` checks the FLAC frame checksum over the candidate suffix.
                //     A complete frame leaves a zero remainder.
                // Why:
                //     A header check alone can match inside compressed audio;
                //     the whole-frame checksum proves the frame is complete to the file end.
                //     When the newest candidate fails here,
                //     an earlier frame would be the wrong one to report,
                //     so the answer is "unknown" rather than a shorter duration.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (crc16(frame) !== 0) return undefined;
                // ```
                if crc16(frame) != 0 {
                    return Ok(None);
                }
                // What:
                //     `self.position(header)` converts a fixed block number or a variable sample number
                //     to the absolute first sample of the frame.
                //     `u64::from(header.samples)` widens the block's sample count,
                //     and the sum is the exclusive end of the frame's samples.
                // Why:
                //     The last frame ends at the total sample count the player needs,
                //     even when the frame itself is shorter than the stream's maximum block.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return BigInt(header.samplePosition) + BigInt(header.blockLength);
                // ```
                return Ok(Some(self.position(header) + u64::from(header.samples)));
            }
            // The whole allowed suffix was searched without a complete final frame.
            if length == limit {
                return Ok(None);
            }
            // Double the suffix length until the last frame is included or the cap is reached.
            length = (length * 2).min(limit);
        }
    }
}
