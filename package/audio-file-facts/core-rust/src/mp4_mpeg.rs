//! What:
//!     Identify MPEG-1 and MPEG-2 audio in an MP4 sample entry.
//!     ISO `mp4a` object types `0x69` and `0x6b` cover several MPEG audio layers,
//!     so the sample entry alone does not say MP1,
//!     MP2 or MP3.
//! Why:
//!     Reading only the first frame header's layer bits identifies the layer without decoding audio.
//!     The chunk offset from the track's own sample table locates that first frame,
//!     and any address outside the declared media data is rejected before reading.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function mpegName(source: ReadSeek, table: Body, data?: Range): string;
//! ```

/// What:
///     `super::body::Body` is the MP4 box body representation,
///     either an in-memory slice or a file byte range.
/// Why:
///     The sample table may be inside a small in-memory movie or a large file movie,
///     and reading its first chunk offset must work for both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Body } from './mp4_body.ts';
/// ```
use super::body::Body;
/// What:
///     `monochromatic_audio_decode::mp4::boxes` provides `field` to read a fixed-width slice and `word` to read a big-endian 32-bit word.
/// Why:
///     Chunk offset tables use the same bounded field reads and endianness as the rest of the MP4 reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { field, word } from '../../../audio-decode/core-rust/src/mp4_boxes.ts';
/// ```
use monochromatic_audio_decode::mp4::boxes::{
    field,
    word,
};
/// What:
///     `std::io` provides `io::Result` and `io::Error`,
///     `Read` yields bytes and `Seek` moves the cursor with a `SeekFrom` position.
///     `std::ops::Range<u64>` is a half-open byte range with `start` and `end`.
/// Why:
///     The first frame is read from a file position,
///     and the declared media data limits which positions are safe to read.
///     In TypeScript,
///     Node's `node:fs` handle and a `{ start: bigint; end: bigint }` object play those roles.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: node:fs handle for reads and seeks, { start: bigint; end: bigint } for ranges.
/// ```
use std::{
    io::{
        self,
        Read,
        Seek,
        SeekFrom,
    },
    ops::Range,
};

/// What:
///     `mpeg_name` reads the first chunk offset from `table` and the first audio frame header at that offset,
///     returning `"MP1"`,
///     `"MP2"`,
///     `"MP3"` or the generic `"MPEG audio"` label.
///     `source` is the file source,
///     `table` is the sample table body,
///     and `data` is the optional `mdat` byte range used to bound the read.
/// Why:
///     A missing chunk table,
///     a zero entry count,
///     an offset outside the media range,
///     or a header that does not start with the MPEG sync bits all leave the layer unknown,
///     so the generic label is safer than guessing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mpegName(source: ReadSeek, table: Body, data?: Range): string {
///   // read first stco/co64 offset and inspect the first MPEG frame header layer bits
///   return 'MPEG audio';
/// }
/// ```
pub(super) fn mpeg_name<R: Read + Seek>(
    source: &mut R,
    table: &Body<'_>,
    data: Option<&Range<u64>>,
) -> io::Result<&'static str> {
    // `GENERIC` is the fallback label when the layer cannot be identified.
    /// What:
    ///     `GENERIC` is the fallback label when the MPEG layer cannot be identified.
    /// Why:
    ///     A missing or unreadable first frame keeps the reader from claiming a specific layer.
    const GENERIC: &str = "MPEG audio";
    // Without declared media data there is no safe range to read a frame header from.
    let Some(media) = data else {
        return Ok(GENERIC);
    };
    // What:
    //     The chunk offset table is either 32-bit `stco` or 64-bit `co64`.
    //     `offsets` is the table body and `width` is the byte size of one offset entry.
    //     Its siblings are `u32` offsets in `stco` and `u64` offsets in `co64`,
    //     and the width says which layout the table uses.
    // Why:
    //     A large file uses 64-bit offsets while an ordinary one uses 32-bit offsets,
    //     and the first entry is read from whichever table is present.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const narrow = table.child(source, 'stco');
    // const wide = narrow ? undefined : table.child(source, 'co64');
    // const [offsets, width] = narrow ? [narrow, 4] : wide ? [wide, 8] : [undefined, 0];
    // ```
    let (offsets, width) = if let Some(narrow) = table.child(source, b"stco")? {
        (narrow, size_of::<u32>())
    } else if let Some(wide) = table.child(source, b"co64")? {
        (wide, size_of::<u64>())
    } else {
        return Ok(GENERIC);
    };
    // A chunk table begins with a version-and-flags word and a 32-bit entry count,
    // followed by at least one offset entry of `width` bytes.
    let length = size_of::<[u32; 2]>() + width;
    if offsets.len() < length as u64 {
        return Ok(GENERIC);
    }
    // Keep only the table header and its first offset entry.
    let part = match offsets {
        // A memory body borrows the prefix of its slice.
        Body::Memory(bytes) => Body::Memory(&bytes[..length]),
        // A file body narrows its range to the prefix.
        Body::File(range) => Body::File(range.start..range.start + length as u64),
    };
    // `part.data(source, length)?` reads the bounded prefix.
    let prefix = part.data(source, length)?;
    // The entry count sits at offset four; zero means there is no first offset to follow.
    if word(&prefix, 4)? == 0 {
        return Ok(GENERIC);
    }
    // What:
    //     The first chunk offset sits at byte eight of the table.
    //     A `co64` entry is a big-endian 64-bit number read with `u64::from_be_bytes`,
    //     while an `stco` entry is a 32-bit `word` widened to `u64`.
    // Why:
    //     Both widths must resolve to the same absolute media byte address so the bound check and seek use one value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const at = width === 8 ? readU64BE(prefix, 8) : BigInt(readU32BE(prefix, 8));
    // ```
    let at = if width == size_of::<u64>() {
        u64::from_be_bytes(field(&prefix, 8)?)
    } else {
        u64::from(word(&prefix, 8)?)
    };
    // A four-byte frame header must lie wholly inside the declared media data.
    let mut header = [0; size_of::<u32>()];
    if !media.contains(&at) || media.end - at < header.len() as u64 {
        return Ok(GENERIC);
    }
    // Seek to the first frame and read its four header bytes exactly.
    source.seek(SeekFrom::Start(at))?;
    source.read_exact(&mut header)?;
    // What:
    //     An MPEG audio frame header starts with eleven set sync bits:
    //     byte zero is `0xff` and the top three bits of byte one are `0xe0`.
    //     The layer bits are the next two bits of byte one:
    //     `01` is Layer III,
    //     `10` is Layer II and `11` is Layer I.
    //     `header[1] >> 1 & 3` extracts those two bits.
    // Why:
    //     Without the sync word the bytes at the chunk offset are not an MPEG frame,
    //     so no layer label is justified.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (header[0] !== 0xff || (header[1] & 0xe0) !== 0xe0) return 'MPEG audio';
    // const layer = (header[1] >> 1) & 3;
    // return layer === 1 ? 'MP3' : layer === 2 ? 'MP2' : layer === 3 ? 'MP1' : 'MPEG audio';
    // ```
    if header[0] != 0xff || header[1] & 0xe0 != 0xe0 {
        return Ok(GENERIC);
    }
    // `match (header[1] >> 1) & 3` maps the two layer bits to the player-facing layer name.
    return Ok(match (header[1] >> 1) & 3 {
        1 => "MP3",
        2 => "MP2",
        3 => "MP1",
        // Layer zero is reserved and leaves the generic label.
        _ => GENERIC,
    });
}
