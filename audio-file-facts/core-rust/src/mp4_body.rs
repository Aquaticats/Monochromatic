//! What:
//!     One MP4 box body as either a borrowed byte slice or a byte range in a file.
//!     An MP4 file is a tree of boxes,
//!     each with a size and a four-byte type,
//!     and a small movie can sit in memory while a large one must be read by offset.
//! Why:
//!     Use the same ISO size checks as playback.
//!     Large files never require loading sample tables or cover artwork simply to find a sibling text tag,
//!     so a file body is represented by its range and read only when data is requested.
//!     The reader also works after an external tag prepended to the MP4,
//!     keeping box-relative offsets relative to the file type box.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type Body = { kind: 'file'; range: [bigint, bigint] } | { kind: 'memory'; bytes: Uint8Array };
//! export class Relative { constructor(source: ReadSeek, origin: bigint) {} }
//! ```

/// What:
///     `super::invalid` builds an `io::Error` with kind `InvalidData` and a fixed reason.
/// Why:
///     Every malformed size or offset in this file reports the same data-error category,
///     and reusing the parent helper keeps the message wording identical.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { invalid } from './mp4.ts';
/// ```
use super::invalid;
/// What:
///     `monochromatic_audio_decode::mp4::boxes` is the shared bounded box iterator for in-memory slices,
///     and `monochromatic_audio_decode::mp4::header` reads one box header at an absolute file offset.
/// Why:
///     Box size rules (32-bit,
///     extended 64-bit and open-ended) must match playback,
///     so this file uses the same box helpers instead of repeating the ISO/IEC 14496-12 section 4.2 rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { boxes, header } from '../../../audio-decode/core-rust/src/mp4_boxes.ts';
/// ```
use monochromatic_audio_decode::mp4::{
    boxes,
    header,
};
/// What:
///     `std::borrow::Cow` is Rust's copy-on-write container:
///     it holds either a borrowed `&'a [u8]` without copying or an owned `Vec<u8>`.
///     Its siblings `&[u8]` cannot own read bytes and `Vec<u8>` always owns them.
///     `std::io` provides `io::Result` and `io::Error`,
///     `Read` yields bytes and `Seek` moves the cursor with a `SeekFrom` position or offset.
///     `std::ops::Range<u64>` is a half-open `{ start, end }` byte range.
/// Why:
///     A metadata field inside an in-memory movie can be borrowed from it,
///     while one inside a file range must be allocated after reading,
///     and the caller handles both with one `Cow` value.
///     The range is `Range<u64>` because MP4 box offsets are unsigned 64-bit file positions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Uint8Array views borrow and copies own; Node's fs handle seeks with { kind, offset }.
/// type Range = { start: bigint; end: bigint };
/// ```
use std::{
    borrow::Cow,
    io::{
        self,
        Read,
        Seek,
        SeekFrom,
    },
    ops::Range,
};

/// What:
///     `Body` is either a range in a file or a borrowed slice of an in-memory movie.
///     `File(Range<u64>)` carries the absolute byte range of the box payload;
///     `Memory(&'a [u8])` borrows a slice of the movie bytes that live for `'a`.
///     An enum with data is Rust's tagged union:
///     a `Body` value is exactly one of the two variants.
///     Its siblings `Box<[u8]>` and `Vec<u8>` own their bytes,
///     which a file range cannot do and a borrowed slice need not.
///     `#[derive(Clone)]` writes the code that duplicates the value,
///     copying either the two offsets or the borrowed slice reference.
/// Why:
///     The MP4 reader opens both small movies copied into memory and large movies left on disk,
///     and every child lookup should work on both without a separate code path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Body = { kind: 'file'; range: [bigint, bigint] } | { kind: 'memory'; bytes: Uint8Array };
/// ```
#[derive(Clone)]
pub(super) enum Body<'a> {
    /// A byte range in the underlying file.
    File(
        /// The half-open absolute byte range of this box payload in the file.
        Range<u64>,
    ),
    /// A borrowed slice of an in-memory movie.
    Memory(
        /// The borrowed payload bytes.
        &'a [u8],
    ),
}

/// What:
///     `Relative<'a, R>` wraps a source so that offsets are counted from the MP4 file's own first byte rather than the physical file's.
///     `source` is a mutable borrow of the wrapped reader,
///     and `origin` is the physical byte offset where the MP4 starts.
/// Why:
///     APE and ID3 tags prepended to a complete recording move the media bytes and every box together,
///     while QuickTime chapter and audio chunk offsets still refer to the original file.
///     Subtracting the origin on reads and adding it on absolute seeks gives box walking a coordinate system starting at the file type box.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Relative<R> {
///   constructor(public source: R, public origin: bigint) {}
///   read(bytes: Uint8Array): number { return this.source.read(bytes); }
///   seek(to: SeekPos): bigint { /* add origin to start, subtract origin from result */ }
/// }
/// ```
pub(super) struct Relative<'a, R> {
    /// The wrapped source.
    pub(super) source: &'a mut R,
    /// The physical byte offset where the MP4 file begins.
    pub(super) origin: u64,
}

/// What:
///     The `impl Read for Relative` block forwards byte reads to the wrapped source.
/// Why:
///     `headers` and `data` call `Read::read_exact` through this adapter,
///     so the adapter must remain a valid `Read` implementation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // methods on Relative
/// ```
impl<R: Read> Read for Relative<'_, R> {
    /// What:
    ///     `read` fills `bytes` from the wrapped source and returns how many bytes were read.
    ///     `&mut self` borrows the adapter mutably because reading moves the source's cursor,
    ///     and `&mut [u8]` lends the destination buffer for writing.
    /// Why:
    ///     Reads do not need origin adjustment;
    ///     only absolute offsets do,
    ///     so forwarding straight to the source keeps the buffer path cheap.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// read(bytes: Uint8Array): number { return this.source.read(bytes); }
    /// ```
    fn read(
        &mut self,
        bytes: &mut [u8],
    ) -> io::Result<usize> {
        // `self.source.read(bytes)?` forwards the read and propagates a device error.
        return self.source.read(bytes);
    }
}

/// What:
///     The `impl Seek for Relative` block translates positions between the MP4 coordinate system and the physical file.
/// Why:
///     The box reader seeks to absolute MP4 offsets and body reads seek to range starts,
///     so every `Start` seek must add the origin and every returned position must subtract it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // methods on Relative
/// ```
impl<R: Seek> Seek for Relative<'_, R> {
    /// What:
    ///     `seek` moves the wrapped source to `to` and returns the new position relative to the MP4 origin.
    ///     `to` is a `SeekFrom`:
    ///     `Start` is an MP4-relative offset,
    ///     while `Current` and `End` pass through unchanged because they are already relative.
    /// Why:
    ///     An absolute seek to a recorded box offset must land at the same byte even after an external tag moved the MP4,
    ///     and returning the origin-relative position keeps callers from seeing the physical offset.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// seek(to: SeekPos): bigint {
    ///   const physical = to.kind === 'start' ? { kind: 'start', offset: to.offset + this.origin } : to;
    ///   const position = this.source.seek(physical);
    ///   if (position < this.origin) throw invalid('position before the MP4 file');
    ///   return position - this.origin;
    /// }
    /// ```
    fn seek(
        &mut self,
        to: SeekFrom,
    ) -> io::Result<u64> {
        // What:
        //     `match to` converts a `Start` offset by adding `origin` with overflow checking.
        //     `checked_add` returns `Option<u64>`:
        //     `Some(offset)` is a fitting sum and `None` is an overflow.
        //     `let Some(offset) else` returns the fixed offset-overflow error instead of wrapping.
        //     Other `SeekFrom` variants move relative to the current position or the end and pass through as `to`.
        // Why:
        //     A corrupt offset near `u64::MAX` must be rejected rather than wrapping to a low byte.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const physical = to.kind === 'start'
        //   ? { kind: 'start', offset: addChecked(to.offset, this.origin) }
        //   : to;
        // ```
        let physical = match to {
            // `SeekFrom::Start(offset)` carries an absolute MP4-relative byte offset.
            SeekFrom::Start(offset) => {
                // `self.origin.checked_add(offset)` checks for overflow before adding.
                let Some(physical) = self.origin.checked_add(offset) else {
                    // `Err(invalid(...))` wraps the fixed error in the failure variant of `io::Result`.
                    return Err(invalid("MP4 offset overflow"));
                };
                SeekFrom::Start(physical)
            }
            // Other seek forms are already relative and need no origin translation.
            _ => to,
        };
        // `self.source.seek(physical)?` moves the wrapped source and returns its physical position.
        let position = self.source.seek(physical)?;
        // `position.checked_sub(self.origin)` converts the physical position back to MP4-relative coordinates.
        // A position before the MP4 origin means the caller sought outside this file.
        let Some(relative) = position.checked_sub(self.origin) else {
            return Err(invalid("position before the MP4 file"));
        };
        // `Ok(relative)` wraps the MP4-relative position in the success variant.
        return Ok(relative);
    }
}

/// What:
///     The `impl Body` block walks child boxes and reads a box's payload through either representation.
/// Why:
///     Every MP4 metadata parser works on a `Body` and needs the same child lookup,
///     length,
///     skip and limited-read operations for both memory and file bodies.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // methods on Body
/// ```
impl<'a> Body<'a> {
    /// What:
    ///     `next` reads one child box header and returns its four-byte type with a `Body` for its payload,
    ///     or `None` at the end.
    ///     `&mut self` advances this body's cursor;
    ///     `source` is the mutable source a file body seeks in.
    /// Why:
    ///     Boxes nest:
    ///     a `moov` body yields `trak` bodies and a `meta` body yields an `ilst` body,
    ///     and each returned body has the same representation as its parent.
    ///     The child list is walked by mutating the parent range or slice,
    ///     so visiting children never copies the movie.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// next(source: ReadSeek): [Uint8Array, Body] | undefined {
    ///   if (this.kind === 'memory') return nextInMemory(this.bytes);
    ///   const header = readHeader(source, this.range.start, this.range.end);
    ///   if (!header) return undefined;
    ///   this.range.start = header.body.end;
    ///   return [header.kind, { kind: 'file', range: header.body }];
    /// }
    /// ```
    pub(super) fn next<R: Read + Seek>(
        &mut self,
        source: &mut R,
    ) -> io::Result<Option<([u8; 4], Self)>> {
        // `match self` classifies the body by its representation.
        match self {
            // In-memory body: the shared slice iterator yields the next box type and body slice.
            Self::Memory(bytes) => {
                // `boxes::next(bytes)?` advances the slice and returns `Some((kind, data))` or `None`.
                if let Some((kind, data)) = boxes::next(bytes)? {
                    // `Body::Memory(data)` wraps the borrowed body slice in the memory variant.
                    return Ok(Some((kind, Self::Memory(data))));
                }
                // `Ok(None)` reports the end of this memory body's children.
                return Ok(None);
            }
            // File body: read one header at the current start bounded by the parent end.
            Self::File(range) => {
                // `header(source, range.start, range.end)?` reads the box header from the source.
                // `let Some(item) else` returns `Ok(None)` when the range is at its end.
                let Some(item) = header(source, range.start, range.end)? else {
                    return Ok(None);
                };
                // Move the parent cursor to the end of the child payload so the next call reads the next sibling.
                range.start = item.body.end;
                // `Self::File(item.body)` wraps the child's byte range in the file variant.
                return Ok(Some((item.kind, Self::File(item.body))));
            }
        }
    }

    /// What:
    ///     `child` walks copies of this body's children until one has the requested four-byte `tag`.
    ///     It returns that child's body or `None` when no child matches.
    /// Why:
    ///     MP4 metadata knows the child by its tag,
    ///     and `self.clone()` lets the search advance a copy without consuming the parent's sibling cursor.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// child(source: ReadSeek, tag: Uint8Array): Body | undefined {
    ///   const fields = { ...this };
    ///   while (true) { const next = fields.next(source); if (!next) return undefined; if (equal(next[0], tag)) return next[1]; }
    /// }
    /// ```
    pub(super) fn child<R: Read + Seek>(
        &self,
        source: &mut R,
        tag: &[u8; 4],
    ) -> io::Result<Option<Self>> {
        // `self.clone()` duplicates the body cursor so the original body stays unchanged.
        let mut fields = self.clone();
        while let Some((kind, part)) = fields.next(source)? {
            // `&kind == tag` compares the four-byte box type with the requested tag.
            if &kind == tag {
                // `Ok(Some(part))` returns the matched child body as the present result.
                return Ok(Some(part));
            }
        }
        // `Ok(None)` reports that no child carried the requested tag.
        return Ok(None);
    }

    /// What:
    ///     `len` returns the remaining byte length of this body.
    /// Why:
    ///     The size checks before reading a field need the payload length without reading its bytes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// len(): bigint { return this.kind === 'memory' ? BigInt(this.bytes.length) : this.range.end - this.range.start; }
    /// ```
    pub(super) fn len(&self) -> u64 {
        // `match self` returns the slice length for a memory body and the range difference for a file body.
        return match self {
            // `bytes.len() as u64` widens the memory length to the common offset type.
            Self::Memory(bytes) => bytes.len() as u64,
            // The file body length is its end minus its start.
            Self::File(range) => range.end - range.start,
        };
    }

    /// What:
    ///     `skip` advances the body's start by `count` bytes.
    ///     A FullBox stores a version and flags before its actual children,
    ///     so parsing skips those four bytes before walking children.
    /// Why:
    ///     Meta and freeform boxes begin with a FullBox word that is not a child box,
    ///     and skipping it in either representation keeps child parsing on the same path.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// skip(count: number): void {
    ///   if (this.len() < count) throw invalid('short MP4 metadata header');
    ///   if (this.kind === 'file') this.range.start += BigInt(count);
    ///   else this.bytes = this.bytes.subarray(count);
    /// }
    /// ```
    pub(super) fn skip(
        &mut self,
        count: usize,
    ) -> io::Result<()> {
        // A body shorter than the requested skip is a truncated header.
        if self.len() < count as u64 {
            return Err(invalid("short MP4 metadata header"));
        }
        // Match the representation to advance its cursor.
        match self {
            // A file range moves its start forward.
            Self::File(range) => range.start += count as u64,
            // A memory body drops the skipped prefix from its slice.
            Self::Memory(data) => *data = &data[count..],
        }
        // `Ok(())` reports that the cursor advanced.
        return Ok(());
    }

    /// What:
    ///     `data` reads up to the whole body payload when it fits `limit` bytes,
    ///     returning a borrowed slice for a memory body or an owned buffer for a file body.
    ///     `source` is the source a file body reads from,
    ///     and `limit` is the caller's size allowance for this field.
    /// Why:
    ///     The caller chooses the relevant tag or visual limit,
    ///     and a field larger than that limit is refused before allocation.
    ///     A memory body needs no read,
    ///     while a file body seeks to its range and reads exactly its length.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// data(source: ReadSeek, limit: number): Uint8Array {
    ///   if (this.len() > BigInt(limit)) throw invalid('oversized MP4 metadata field');
    ///   if (this.kind === 'memory') return this.bytes;
    ///   const bytes = new Uint8Array(Number(this.len()));
    ///   source.seek({ kind: 'start', offset: this.range.start });
    ///   source.readExact(bytes);
    ///   return bytes;
    /// }
    /// ```
    pub(super) fn data<R: Read + Seek>(
        &self,
        source: &mut R,
        limit: usize,
    ) -> io::Result<Cow<'a, [u8]>> {
        // A body longer than the caller's limit is refused before reading any bytes.
        if self.len() > limit as u64 {
            return Err(invalid("oversized MP4 metadata field"));
        }
        // Match the representation to borrow or read the bytes.
        match self {
            // A memory body lends its bytes without copying; `Cow::Borrowed` wraps the borrowed slice.
            Self::Memory(bytes) => return Ok(Cow::Borrowed(bytes)),
            // A file body reads its exact byte range into an owned buffer.
            Self::File(range) => {
                // `Vec::new()` creates an empty owned byte list.
                let mut bytes = Vec::new();
                // `try_reserve_exact(...)` reserves exactly the body length and returns an error instead of aborting on allocation failure.
                bytes
                    .try_reserve_exact(self.len() as usize)
                    .map_err(io::Error::other)?;
                // `resize(length, 0)` grows the vector to that length filled with zero bytes.
                bytes.resize(self.len() as usize, 0);
                // `SeekFrom::Start(range.start)` seeks the source to the body's first byte.
                source.seek(SeekFrom::Start(range.start))?;
                // `read_exact(&mut bytes)?` fills the buffer or fails on a short read.
                source.read_exact(&mut bytes)?;
                // `Cow::Owned(bytes)` wraps the newly read buffer as an owned variant.
                return Ok(Cow::Owned(bytes));
            }
        }
    }
}
