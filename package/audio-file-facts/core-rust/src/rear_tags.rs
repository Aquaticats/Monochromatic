//! What:
//!     APEv2 fields before and after the sound,
//!     plus ID3v1 footers at the end of a file.
//!     ID3v1 may follow an APE footer.
//!     Its fixed fields only fill display labels that no other tag filled.
//! Why:
//!     Both formats sit outside the main container.
//!     A leading APEv2 tag is read before the signature is dispatched,
//!     and a trailing APEv2 or ID3v1 tag is read after the container.
//!     The file access test counts the reads this tail probe makes,
//!     so both possible footers are inspected through one tail read in the usual case.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function readRearTags(input: ReadSeek, facts: AudioFileFacts): void { /* ... */ }
//! ```

/// What:
///     `crate` names this package's own library.
///     From it this file imports the ID3v1 genre table,
///     the picture recorder,
///     the public facts record,
///     the shared picture size limit,
///     the tag record limits and text writers,
///     and the tag text byte limit.
/// Why:
///     APEv2 fields become tag records and pictures through the same helpers as every other format,
///     and ID3v1 genre bytes are looked up in the one shared genre table.
///     The size limits keep a malformed tag from allocating without bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { genre } from './id3v1.rs';
/// import { addPicture } from './picture_facts.rs';
/// import { addText, addTextFrom } from './tags.rs';
/// ```
use crate::{
    id3v1::genre,
    picture_facts::add_picture,
    public_types::AudioFileFacts,
    reading::VISUAL_BYTES_LIMIT,
    tags::{
        MAX_TAG_RECORDS,
        add_text,
        add_text_from,
    },
    wave_info::TAG_BYTES_LIMIT,
};
/// What:
///     `std::io` is Rust's standard input and output module.
///     `io` is the module path used as `io::Result`.
///     `Read` is the trait for reading bytes,
///     `Seek` is the trait for moving a cursor,
///     and `SeekFrom` names an absolute or relative position.
///     Their siblings are `BufRead` and `Write`;
///     this file only reads and seeks.
/// Why:
///     The tail reader seeks to the end of the file,
///     reads one small block and optionally seeks back to the start of an APE footer's payload.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a readable handle and a seek request.
/// ```
use std::io::{
    self,
    Read,
    Seek,
    SeekFrom,
};

/// What:
///     `ID3_BYTES: usize` is the fixed length of an ID3v1 tag in bytes,
///     128.
///     `usize` is the machine's unsigned memory-sized integer.
///     Its siblings `u32` and `u16` are fixed-width,
///     and `usize` matches the slice lengths indexed below.
/// Why:
///     ID3v1's fixed layout fills the last 128 bytes of a file.
///     The layout ends with the genre byte and the ID3v1.1 separator and track number,
///     so the slice boundaries in `legacy` use this length.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ID3_BYTES = 128;
/// ```
const ID3_BYTES: usize = 128;
/// What:
///     `APE_FOOTER: usize` is the length of an APEv2 footer or header record in bytes,
///     32.
///     `usize` matches slice indexing and the subtraction from the tag size field.
/// Why:
///     The APETAGEX signature and reserved bytes fill a 32-byte record.
///     The APE size field includes the footer but excludes an optional header,
///     so the payload length is the size minus this record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const APE_FOOTER = 32;
/// ```
const APE_FOOTER: usize = 32;

/// What:
///     `is_zero_byte` reports whether a borrowed byte is the zero terminator.
///     `byte: &u8` is one byte borrowed from a slice iterator.
/// Why:
///     Several APEv2 fields end at a zero byte.
///     Passing this named function to an iterator avoids repeating the same closure at each call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isZeroByte(byte: number): boolean { return byte === 0; }
/// ```
fn is_zero_byte(byte: &u8) -> bool {
    // Compare through the shared borrow without copying.
    return *byte == 0;
}

/// What:
///     `zero_position` finds the first zero byte in a borrowed slice.
///     `bytes: &[u8]` is the slice to search.
///     It returns `Option<usize>`:
///     `Some` carries the byte index and `None` means no zero byte was found.
/// Why:
///     Each APEv2 key and the ID3v1 text fields end at a zero byte.
///     One search helper keeps the same rule for every field.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function zeroPosition(bytes: Uint8Array): number | undefined {
///   const index = bytes.indexOf(0);
///   return index === -1 ? undefined : index;
/// }
/// ```
fn zero_position(bytes: &[u8]) -> Option<usize> {
    // `position` walks the slice in order and returns the first index where the named test is true.
    return bytes.iter().position(is_zero_byte);
}

/// What:
///     `legacy` turns one complete 128-byte ID3v1 tag into low-priority tag records.
///     `tags: &[u8]` is the borrowed 128-byte tag slice.
///     `facts: &mut AudioFileFacts` is the facts record that receives the fields.
///     Every field is added with the ID3v1 priority flag,
///     so the ordering step lets it fill only labels that no other tag filled.
/// Why:
///     ID3v1 stores fixed-width Latin-1 fields at fixed offsets.
///     The tag is the oldest and least detailed kind,
///     so it must never overwrite a modern title or artist.
///     Its genre byte indexes the shared ID3v1 genre table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function legacy(tags: Uint8Array, facts: AudioFileFacts): void {
///   const indexed = tags[125] === 0;
///   const commentEnd = indexed ? 125 : 127;
///   for (const [key, bytes] of FIELDS) addTrimmedText(facts, key, bytes, true);
///   if (indexed) addTextFrom(facts.tagRecords, 'TRACK', String(tags[126]), true);
///   const genreName = genre(tags[127]);
///   if (genreName) addTextFrom(facts.tagRecords, 'GENRE', genreName, true);
/// }
/// ```
fn legacy(
    tags: &[u8],
    facts: &mut AudioFileFacts,
) {
    // Preserve explicit zero as the previous reader did for a padded ID3v1.1 comment.
    // The separator distinguishes it from free text.
    let indexed = tags[125] == 0;
    // ID3v1.1 replaces the last two comment bytes with the separator and track number.
    let comment_end = if indexed { 125 } else { 127 };
    // Walk the fixed fields and their byte ranges inside the 128-byte tag.
    // `&tags[3..33]` is a borrowed sub-slice, and the key is a borrowed string literal.
    for (key, bytes) in [
        ("TITLE", &tags[3..33]),
        ("ARTIST", &tags[33..63]),
        ("ALBUM", &tags[63..93]),
        ("YEAR", &tags[93..97]),
        ("COMMENT", &tags[97..comment_end]),
    ] {
        // Find the first zero byte that ends the padded field; `unwrap_or` falls back to the full width.
        let end = zero_position(bytes).unwrap_or(bytes.len());
        // Borrow the meaningful part of the field before a terminator.
        let field = &bytes[..end];
        // An all-zero field carries no value.
        if field.is_empty() {
            continue;
        }
        // ID3v1 uses Latin-1.
        // Borrow the common ASCII case but still interpret bytes above 127 individually even for valid UTF-8.
        if field.is_ascii() {
            // `from_utf8` succeeds for ASCII; `expect` would panic only if is_ascii lied.
            let ascii = std::str::from_utf8(field).expect("ASCII field");
            // Record the ASCII title or artist as an owned cleaned string with ID3v1 priority.
            add_text_from(&mut facts.tag_records, key, ascii, true);
        } else {
            // Map each Latin-1 byte to the Unicode code point with the same value.
            let text = field.iter().copied().map(char::from).collect::<String>();
            // Record the decoded field with ID3v1 priority.
            add_text_from(&mut facts.tag_records, key, &text, true);
        }
    }
    // An ID3v1.1 tag stores a track number in the last comment byte before the genre.
    if indexed {
        // Convert the one-byte track number to owned text and record it with ID3v1 priority.
        add_text_from(
            &mut facts.tag_records,
            "TRACK",
            &tags[126].to_string(),
            true,
        );
    }
    // The final byte is an index into the ID3v1 genre table; unknown indices have no name.
    if let Some(name) = genre(tags[127]) {
        // Record the named genre with ID3v1 priority.
        add_text_from(&mut facts.tag_records, "GENRE", name, true);
    }
}

/// What:
///     `word` reads a little-endian 32-bit word from the first four bytes of `bytes`.
///     `bytes: &[u8]` is a borrowed byte slice already known to hold at least four bytes.
///     It returns `u32`,
///     an unsigned 32-bit integer.
/// Why:
///     APEv2 record fields are eight bytes of two little-endian 32-bit words.
///     This file uses it for the value length and kind flags and for the footer's size and item count.
///     The callers slice to at least four bytes before calling,
///     so the conversion to a four-byte array cannot fail.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function word(bytes: Uint8Array): number {
///   return new DataView(bytes.buffer, bytes.byteOffset, 4).getUint32(0, true);
/// }
/// ```
fn word(bytes: &[u8]) -> u32 {
    // `bytes[..4]` borrows four bytes; `try_into` makes a [u8; 4] for the little-endian decoder.
    return u32::from_le_bytes(bytes[..4].try_into().expect("checked footer field"));
}

/// What:
///     `items` reads length-prefixed APEv2 values from one already bounded tag payload.
///     `mut bytes: &[u8]` is the remaining payload slice,
///     which this function advances item by item.
///     `count: u32` is the item count declared by the APE header or footer.
///     `facts: &mut AudioFileFacts` is the facts record that receives each field.
/// Why:
///     Each APEv2 item starts with an eight-byte header:
///     a little-endian value length and a flags word whose bits one and two hold the item kind.
///     The key is a zero-terminated Latin-1 name and the value is exactly that many bytes.
///     A key terminator or value length cannot consume bytes from the next file region,
///     so malformed records end the loop without panicking.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function items(bytes: Uint8Array, count: number, facts: AudioFileFacts): void {
///   let rest = bytes;
///   for (let i = 0; i < count && rest.length >= 8; i++) {
///     const len = readU32(rest, 0);
///     const kind = (readU32(rest, 4) >> 1) & 3;
///     const fields = rest.subarray(8);
///     const end = fields.indexOf(0);
///     if (end < 0) break;
///     const value = fields.subarray(end + 1, end + 1 + len);
///     rest = fields.subarray(end + 1 + len);
///     /* interpret kind 0 text, 1 binary or cover art, 2 external link */
///   }
/// }
/// ```
fn items(
    mut bytes: &[u8],
    count: u32,
    facts: &mut AudioFileFacts,
) {
    // Walk at most the declared item count.
    for _ in 0..count {
        // Stop at a truncated item header or once the global tag record cap is reached.
        if bytes.len() < 8 || facts.tag_records.len() >= MAX_TAG_RECORDS {
            break;
        }
        // The first word is the value length in bytes; widen u32 to usize for slice arithmetic.
        let len = word(bytes) as usize;
        // The flags word's bits one and two select the item kind: 0 text, 1 binary or art, 2 external.
        let kind = (word(&bytes[4..]) >> 1) & 3;
        // Everything after the eight-byte item header holds the key and value.
        let fields = &bytes[8..];
        // Find the zero byte ending the key; a missing terminator means the payload is truncated.
        let Some(end) = zero_position(fields) else {
            break;
        };
        // Split the value of declared length from the remaining items; `split_at_checked` returns None on overflow.
        let Some((value, rest)) = fields[end + 1..].split_at_checked(len) else {
            break;
        };
        // Advance the cursor to the next item before any branch below may continue.
        bytes = rest;
        // The key must be valid UTF-8; an invalid key skips this item and keeps reading.
        let Ok(key) = std::str::from_utf8(&fields[..end]) else {
            continue;
        };
        // `match` chooses how to interpret the value by its kind bits.
        match kind {
            // Kinds zero and two hold text values; kind two is an external link and still text.
            0 | 2 if len <= TAG_BYTES_LIMIT => {
                // APEv2 text values can hold several zero-separated strings.
                for part in value.split(is_zero_byte) {
                    // APE's YEAR field becomes the release date row while other keys stay as written.
                    let label = if key.eq_ignore_ascii_case("year") {
                        "RELEASE_DATE"
                    } else {
                        key
                    };
                    // Decode the part lossily and record it as display text.
                    add_text(
                        &mut facts.tag_records,
                        label,
                        &String::from_utf8_lossy(part),
                    );
                }
            }
            // Kind one is binary; the cover art keys carry the picture bytes after a zero-terminated name.
            1 if key.to_ascii_lowercase().starts_with("cover art") => {
                // Find the zero byte ending the cover's file name.
                let Some(name_end) = zero_position(value) else {
                    continue;
                };
                // Everything after that terminator is the encoded image.
                let picture = &value[name_end + 1..];
                // The key's parenthetical role maps to the shared APIC picture-type code.
                let role = if key.eq_ignore_ascii_case("cover art (front)") {
                    3
                } else if key.eq_ignore_ascii_case("cover art (back)") {
                    4
                } else {
                    0
                };
                // Record the picture facts with no MIME type so the image header guesses the format.
                add_picture(facts, picture, "", role);
            }
            // Other binary values are summarized by their byte length instead of retaining the bytes.
            1 => add_text(&mut facts.tag_records, key, &format!("{len} bytes")),
            // Kind three is reserved and ignored.
            _ => {}
        }
    }
}

/// What:
///     `leading` validates a leading APEv2 tag before reading its fields.
///     `input` is the buffered source,
///     `start: u64` is the absolute offset of the tag's optional header,
///     and `facts` receives the parsed fields.
///     It returns `io::Result<Option<u64>>`:
///     `Ok(Some(end))` is the offset of the next record after the tag,
///     `Ok(None)` means the bytes there are not a valid paired APEv2 tag,
///     and `Err` is a drive error.
///     On success the cursor is exactly at the next record.
/// Why:
///     A footer alone cannot introduce a stream;
///     a leading tag must have a matching header and footer that agree.
///     The shared prefix validator checks both records and hands back the total extent,
///     so this function only seeks past the header record and reads the payload.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function leading(input: ReadSeek, start: bigint, facts: AudioFileFacts): bigint | undefined {
///   const tag = readApeHeader(input, start);
///   if (!tag) return undefined;
///   const end = checkedAdd(start, tag.bytes);
///   if (end === undefined) return undefined;
///   input.seek(Start(start + APE_FOOTER));
///   const data = readExactly(input, tag.payloadBytes);
///   items(data, tag.items, facts);
///   input.seek(Start(end));
///   return end;
/// }
/// ```
pub(crate) fn leading(
    input: &mut (impl Read + Seek),
    start: u64,
    facts: &mut AudioFileFacts,
) -> io::Result<Option<u64>> {
    // Ask the shared prefix reader for a validated paired header and footer at this offset.
    let Some(tag) = monochromatic_audio_decode::prefix::read_ape_header(input, start)? else {
        return Ok(None);
    };
    // Compute the absolute end offset, rejecting an overflowing claimed length.
    let Some(end) = start.checked_add(tag.bytes) else {
        return Ok(None);
    };
    // The payload starts right after the 32-byte header record; `as u64` widens the constant for the seek.
    input.seek(SeekFrom::Start(start + APE_FOOTER as u64))?;
    // Allocate the payload bounded by the validator's 16 MiB tag cap; widen u32 to usize for the length.
    let mut data = vec![0; tag.payload_bytes as usize];
    // Read the complete payload before parsing any field.
    input.read_exact(&mut data)?;
    // Parse the declared number of items into the facts record.
    items(&data, tag.items, facts);
    // Leave the cursor at the first byte after the tag so the signature probe continues there.
    input.seek(SeekFrom::Start(end))?;
    // Report the next-record offset to the caller.
    return Ok(Some(end));
}

/// What:
///     `read` inspects the end of the file for an optional ID3v1 tag and an APEv2 footer before it.
///     `input` is the buffered source and `facts` receives any fields found.
///     It returns `io::Result<()>`:
///     `Ok(())` also covers finding neither tag,
///     while `Err` reports a drive failure.
/// Why:
///     A slow device should not receive a separate seek and read for each absent tag.
///     One read of the last 160 bytes covers both the 128-byte ID3v1 footer and the 32-byte APEv2 footer,
///     which is the usual case.
///     If an APE footer is present its payload is read and parsed,
///     and ID3v1 is applied last with its low-priority rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function read(input: ReadSeek, facts: AudioFileFacts): void {
///   const end = input.seek(End(0));
///   const tail = readTail(input, end, 160);
///   const id3 = endsWithTag(tail) ? last128(tail) : undefined;
///   const prefix = id3 ? tail.slice(0, tail.length - 128) : tail;
///   readApePayloadWhenFooterMatches(input, start, prefix, facts);
///   if (id3) legacy(id3, facts);
/// }
/// ```
pub(crate) fn read(
    input: &mut (impl Read + Seek),
    facts: &mut AudioFileFacts,
) -> io::Result<()> {
    // Seek to the end to learn the file length.
    let end = input.seek(SeekFrom::End(0))?;
    // `[0; ID3_BYTES + APE_FOOTER]` is a 160-byte fixed array on the stack.
    let mut tail = [0; ID3_BYTES + APE_FOOTER];
    // Start at byte zero for a file shorter than the tail buffer, or at the last 160 bytes otherwise.
    let start = end.saturating_sub(tail.len() as u64);
    // The number of real tail bytes to read; `end - start` fits usize because it is at most the buffer length.
    let length = (end - start) as usize;
    // Seek to the tail start and read exactly those bytes.
    input.seek(SeekFrom::Start(start))?;
    input.read_exact(&mut tail[..length])?;
    // Borrow the bytes actually read; `&` is a read-only borrow.
    let bytes = &tail[..length];
    // `last_chunk` returns the final 128 bytes only when the slice is long enough.
    // Keep those bytes only when they start with TAG.
    let id3 = match bytes.last_chunk::<ID3_BYTES>() {
        Some(candidate) if candidate.starts_with(b"TAG") => Some(candidate),
        _ => None,
    };
    // The APE footer, if present, sits immediately before an ID3v1 tag.
    let prefix = if id3.is_some() {
        &bytes[..length - ID3_BYTES]
    } else {
        bytes
    };
    // Require an APETAGEX signature and a plausible payload size before seeking to read the fields.
    if let Some(footer) = prefix.last_chunk::<APE_FOOTER>()
        && footer.starts_with(b"APETAGEX")
        && let Some(size) = (word(&footer[12..]) as usize).checked_sub(APE_FOOTER)
        && size <= VISUAL_BYTES_LIMIT + TAG_BYTES_LIMIT
        && let Some(begin) = (start + prefix.len() as u64).checked_sub((size + APE_FOOTER) as u64)
    {
        // Seek to the start of the APE payload just before this footer.
        input.seek(SeekFrom::Start(begin))?;
        // Allocate and read the bounded payload.
        let mut data = vec![0; size];
        input.read_exact(&mut data)?;
        // The footer's item count sits at byte sixteen of the record.
        items(&data, word(&footer[16..]), facts);
    }
    // Apply ID3v1 last so its fields can only fill labels still missing.
    if let Some(tags) = id3 {
        legacy(tags, facts);
    }
    // Report that the tail probe finished; finding no tags is not an error.
    return Ok(());
}
