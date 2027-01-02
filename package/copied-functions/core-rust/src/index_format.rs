//! What:
//!     The fixed layout and integrity checks of an index file.
//! Why:
//!     Writers and readers in this crate must agree byte for byte,
//!     and every place a reader trusts carries its own checksum so a changed byte is refused.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // index-format.ts
//! // Header, path record, place record, and hash helpers.
//! ```

/// What:
///     The stable hasher used for body checksums and index integrity checks.
/// Why:
///     The same bytes must hash the same in every build and on every machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createHash } from 'node:crypto';
/// ```
use rustc_stable_hash::StableSipHasher128;
/// What:
///     The standard trait that provides `write` and `finish` on the hasher.
/// Why:
///     The hasher methods are trait methods,
///     so the trait must be in scope.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: hash.update(bytes) and hash.digest()
/// ```
use std::hash::Hasher;

/// What:
///     The first eight bytes of every index file.
/// Why:
///     A reader refuses unrelated bytes before reading any field.
pub(crate) const INDEX_MAGIC: [u8; 8] = *b"MCFIDX\0\0";
/// What:
///     The format version written and accepted by this crate.
/// Why:
///     An index of another format version is no index this crate can read.
pub(crate) const FORMAT_VERSION: u32 = 1;
/// What:
///     The size in bytes of the fixed header.
/// Why:
///     The header ends where the commit text starts.
pub(crate) const HEADER_SIZE: usize = 88;
/// What:
///     The size in bytes of one sorted place record.
/// Why:
///     Binary search jumps to a record by multiplying its index by this size.
pub(crate) const PLACE_RECORD_SIZE: usize = 32;
/// What:
///     The offset of the checksum inside a place record.
/// Why:
///     The first twenty-four bytes are hashed and the last eight hold the checksum.
pub(crate) const PLACE_CHECKSUM_OFFSET: usize = 24;
/// What:
///     How many bytes of a place record the record checksum covers.
/// Why:
///     The checksum field itself stands after the fields it protects.
pub(crate) const PLACE_HASHED_LENGTH: usize = 24;
/// What:
///     The offset of the magic bytes in the header.
/// Why:
///     Decoding names each header field by its fixed offset.
const HEADER_MAGIC_OFFSET: usize = 0;
/// What:
///     The offset of the format version in the header.
/// Why:
///     Decoding names each header field by its fixed offset.
const HEADER_VERSION_OFFSET: usize = 8;
/// What:
///     The offset of the reserved field in the header.
/// Why:
///     A reserved field must stay zero so old bytes cannot be read as new fields.
const HEADER_RESERVED_OFFSET: usize = 12;
/// What:
///     The offset of the total file length in the header.
/// Why:
///     Reading checks it against the reader's length to catch cuts and extensions.
const HEADER_TOTAL_LENGTH_OFFSET: usize = 16;
/// What:
///     The offset of the commit range start in the header.
/// Why:
///     The commit text sits between the header and the path records.
const HEADER_COMMIT_OFFSET_OFFSET: usize = 24;
/// What:
///     The offset of the commit range length in the header.
/// Why:
///     A reader must know how many opaque bytes to carry.
const HEADER_COMMIT_LENGTH_OFFSET: usize = 32;
/// What:
///     The offset of the commit checksum in the header.
/// Why:
///     A changed commit byte must not come back as another commit.
const HEADER_COMMIT_CHECKSUM_OFFSET: usize = 40;
/// What:
///     The offset of the place count in the header.
/// Why:
///     Binary search needs the number of sorted records.
const HEADER_PLACE_COUNT_OFFSET: usize = 48;
/// What:
///     The offset of the places section start in the header.
/// Why:
///     Binary search reads records at this base offset.
const HEADER_PLACES_OFFSET_OFFSET: usize = 56;
/// What:
///     The offset of the paths section start in the header.
/// Why:
///     A place points into this section by absolute byte offset.
const HEADER_PATHS_OFFSET_OFFSET: usize = 64;
/// What:
///     The offset of the paths section length in the header.
/// Why:
///     Every path record must end inside this range.
const HEADER_PATHS_LENGTH_OFFSET: usize = 72;
/// What:
///     The offset of the header checksum in the header.
/// Why:
///     The checksum covers every header field before it.
const HEADER_CHECKSUM_OFFSET: usize = 80;
/// What:
///     A domain string kept apart from the path and place checksum domains.
/// Why:
///     Bytes hashed for one role must not collide with bytes hashed for another.
const HEADER_HASH_DOMAIN: &[u8] = b"monochromatic-copied-functions/index/header/v1\n";
/// What:
///     A domain string for the opaque commit bytes.
/// Why:
///     The header checksum and the commit checksum protect different bytes.
const COMMIT_HASH_DOMAIN: &[u8] = b"monochromatic-copied-functions/index/commit/v1\n";
/// What:
///     A domain string for one place record's fields.
/// Why:
///     The header checksum and the commit checksum protect different bytes.
const PLACE_HASH_DOMAIN: &[u8] = b"monochromatic-copied-functions/index/place/v1\n";
/// What:
///     A domain string for one path record's length and bytes.
/// Why:
///     The header checksum and the commit checksum protect different bytes.
const PATH_HASH_DOMAIN: &[u8] = b"monochromatic-copied-functions/index/path/v1\n";

/// What:
///     Copies `N` bytes at `offset` out of `bytes`,
///     or returns nothing when the range is short.
///     `const N: usize` is a compile-time length (its sibling `usize` is a run-time number).
/// Why:
///     Header and record parsers read fixed-width little-endian fields without indexing past the end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function bytesArray(bytes: Uint8Array, offset: number, length: number): Uint8Array | undefined
/// ```
fn bytes_array<const N: usize>(
    bytes: &[u8],
    offset: usize,
) -> Option<[u8; N]> {
    let end = offset.checked_add(N)?;
    let slice = bytes.get(offset..end)?;
    return <[u8; N]>::try_from(slice).ok();
}

/// What:
///     Reads one 32-bit little-endian number at `offset`,
///     or returns nothing when the range is short.
/// Why:
///     The header version and reserved fields are 32-bit numbers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function u32At(bytes: Uint8Array, offset: number): number | undefined
/// ```
pub(crate) fn u32_at(
    bytes: &[u8],
    offset: usize,
) -> Option<u32> {
    return bytes_array::<4>(bytes, offset).map(u32::from_le_bytes);
}

/// What:
///     Reads one 64-bit little-endian number at `offset`,
///     or returns nothing when the range is short.
/// Why:
///     Lengths,
///     offsets and checksums are 64-bit numbers so large indexes and any path bytes fit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function u64At(bytes: Uint8Array, offset: number): bigint | undefined
/// ```
pub(crate) fn u64_at(
    bytes: &[u8],
    offset: usize,
) -> Option<u64> {
    return bytes_array::<8>(bytes, offset).map(u64::from_le_bytes);
}

/// What:
///     Writes one 64-bit little-endian number at `offset` inside `bytes`.
/// Why:
///     Header fields sit at fixed offsets and are written into one fixed buffer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeU64At(bytes: Uint8Array, offset: number, value: bigint): void
/// ```
fn write_u64_at(
    bytes: &mut [u8],
    offset: usize,
    value: u64,
) {
    bytes[offset..offset + 8].copy_from_slice(&value.to_le_bytes());
}

/// What:
///     Hashes one domain string and one byte range with the stable hasher.
/// Why:
///     Header,
///     commit,
///     place and path checksums use one code path and their own domain strings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function integrityHash(domain: Uint8Array, bytes: Uint8Array): bigint
/// ```
fn integrity_hash(
    domain: &[u8],
    bytes: &[u8],
) -> u64 {
    let mut hasher = StableSipHasher128::new();
    hasher.write(domain);
    hasher.write(bytes);
    return Hasher::finish(&hasher);
}

/// What:
///     Hashes one path record's length bytes and path bytes.
/// Why:
///     Length is hashed separately from the path bytes so two different splits cannot hash alike.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hashPathRecordPrefix(lengthBytes: Uint8Array, path: Uint8Array): bigint
/// ```
pub(crate) fn hash_path_record_prefix(
    length_bytes: &[u8; 8],
    path: &[u8],
) -> u64 {
    let mut hasher = StableSipHasher128::new();
    hasher.write(PATH_HASH_DOMAIN);
    hasher.write(length_bytes);
    hasher.write(path);
    return Hasher::finish(&hasher);
}

/// What:
///     The fields of one index header.
/// Why:
///     One struct carries a decoded header to the checks and the open index.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Header = { totalLength: bigint; commitOffset: bigint; commitLength: bigint; commitChecksum: bigint; placeCount: bigint; placesOffset: bigint; pathsOffset: bigint; pathsLength: bigint };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Header {
    /// The whole index length in bytes.
    pub(crate) total_length: u64,
    /// The byte offset where the opaque commit bytes start.
    pub(crate) commit_offset: u64,
    /// The number of opaque commit bytes.
    pub(crate) commit_length: u64,
    /// The stable checksum of the opaque commit bytes.
    pub(crate) commit_checksum: u64,
    /// The number of sorted place records.
    pub(crate) place_count: u64,
    /// The byte offset where the place records start.
    pub(crate) places_offset: u64,
    /// The byte offset where the path records start.
    pub(crate) paths_offset: u64,
    /// The number of bytes of path records.
    pub(crate) paths_length: u64,
}

/// What:
///     Turns a header into its fixed bytes,
///     including the header checksum.
/// Why:
///     The writer emits one buffer and the reader checks exactly that buffer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function encodeHeader(header: Header): Uint8Array
/// ```
impl Header {
    /// What:
    ///     Encodes the header fields and appends their checksum.
    /// Why:
    ///     Every byte before the checksum is protected against a change.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// encode(): Uint8Array
    /// ```
    pub(crate) fn encode(&self) -> [u8; HEADER_SIZE] {
        let mut bytes = [0_u8; HEADER_SIZE];
        bytes[HEADER_MAGIC_OFFSET..HEADER_MAGIC_OFFSET + 8].copy_from_slice(&INDEX_MAGIC);
        let version_bytes = FORMAT_VERSION.to_le_bytes();
        bytes[HEADER_VERSION_OFFSET..HEADER_VERSION_OFFSET + 4].copy_from_slice(&version_bytes);
        write_u64_at(&mut bytes, HEADER_TOTAL_LENGTH_OFFSET, self.total_length);
        write_u64_at(&mut bytes, HEADER_COMMIT_OFFSET_OFFSET, self.commit_offset);
        write_u64_at(&mut bytes, HEADER_COMMIT_LENGTH_OFFSET, self.commit_length);
        write_u64_at(
            &mut bytes,
            HEADER_COMMIT_CHECKSUM_OFFSET,
            self.commit_checksum,
        );
        write_u64_at(&mut bytes, HEADER_PLACE_COUNT_OFFSET, self.place_count);
        write_u64_at(&mut bytes, HEADER_PLACES_OFFSET_OFFSET, self.places_offset);
        write_u64_at(&mut bytes, HEADER_PATHS_OFFSET_OFFSET, self.paths_offset);
        write_u64_at(&mut bytes, HEADER_PATHS_LENGTH_OFFSET, self.paths_length);
        let checksum = integrity_hash(HEADER_HASH_DOMAIN, &bytes[..HEADER_CHECKSUM_OFFSET]);
        write_u64_at(&mut bytes, HEADER_CHECKSUM_OFFSET, checksum);
        return bytes;
    }

    /// What:
    ///     Decodes a header buffer,
    ///     refusing magic,
    ///     version,
    ///     reserved values and checksum mismatches.
    /// Why:
    ///     A damaged or foreign header must yield an unreadable index before any field is trusted.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static decode(bytes: Uint8Array): Header | undefined
    /// ```
    pub(crate) fn decode(bytes: &[u8; HEADER_SIZE]) -> Option<Header> {
        if bytes_array::<8>(bytes, HEADER_MAGIC_OFFSET) != Some(INDEX_MAGIC) {
            return None;
        }
        if u32_at(bytes, HEADER_VERSION_OFFSET) != Some(FORMAT_VERSION) {
            return None;
        }
        if u32_at(bytes, HEADER_RESERVED_OFFSET) != Some(0) {
            return None;
        }
        let stored_checksum = u64_at(bytes, HEADER_CHECKSUM_OFFSET)?;
        let computed_checksum =
            integrity_hash(HEADER_HASH_DOMAIN, &bytes[..HEADER_CHECKSUM_OFFSET]);
        if stored_checksum != computed_checksum {
            return None;
        }
        return Some(Header {
            total_length: u64_at(bytes, HEADER_TOTAL_LENGTH_OFFSET)?,
            commit_offset: u64_at(bytes, HEADER_COMMIT_OFFSET_OFFSET)?,
            commit_length: u64_at(bytes, HEADER_COMMIT_LENGTH_OFFSET)?,
            commit_checksum: u64_at(bytes, HEADER_COMMIT_CHECKSUM_OFFSET)?,
            place_count: u64_at(bytes, HEADER_PLACE_COUNT_OFFSET)?,
            places_offset: u64_at(bytes, HEADER_PLACES_OFFSET_OFFSET)?,
            paths_offset: u64_at(bytes, HEADER_PATHS_OFFSET_OFFSET)?,
            paths_length: u64_at(bytes, HEADER_PATHS_LENGTH_OFFSET)?,
        });
    }
}

/// What:
///     Hashes the opaque commit bytes with their own domain string.
/// Why:
///     The commit is carried unchanged and a change to it must be noticed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hashCommit(commit: Uint8Array): bigint
/// ```
pub(crate) fn hash_commit(commit: &[u8]) -> u64 {
    return integrity_hash(COMMIT_HASH_DOMAIN, commit);
}

/// What:
///     Checks that the sections of a header tile the file exactly in the writer's order.
/// Why:
///     A wrong offset or length could otherwise make a reader look at another place and answer wrongly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function layoutIsValid(header: Header, readerLength: bigint): boolean
/// ```
pub(crate) fn layout_is_valid(
    header: &Header,
    reader_length: u64,
) -> bool {
    if header.total_length != reader_length {
        return false;
    }
    if header.commit_offset != HEADER_SIZE as u64 {
        return false;
    }
    let Some(paths_offset) = header.commit_offset.checked_add(header.commit_length) else {
        return false;
    };
    if header.paths_offset != paths_offset {
        return false;
    }
    let Some(places_offset) = header.paths_offset.checked_add(header.paths_length) else {
        return false;
    };
    if header.places_offset != places_offset {
        return false;
    }
    let Some(places_length) = header.place_count.checked_mul(PLACE_RECORD_SIZE as u64) else {
        return false;
    };
    let Some(end) = header.places_offset.checked_add(places_length) else {
        return false;
    };
    return end == header.total_length;
}

/// What:
///     One decoded place record:
///     a body checksum,
///     a first line and the offset of its path record.
/// Why:
///     Binary search compares only the checksum and then reads the path for a hit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PlaceRecord = { bodyChecksum: bigint; firstLine: bigint; pathOffset: bigint };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct PlaceRecord {
    /// The body checksum this place is sorted by.
    pub(crate) body_checksum: u64,
    /// The one-based declaration line of the function.
    pub(crate) first_line: u64,
    /// The absolute offset of its path record.
    pub(crate) path_offset: u64,
}

/// What:
///     Builds one place record with its checksum over the first twenty-four bytes.
/// Why:
///     The writer and reader share the exact byte layout of a place record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sealPlace(record: PlaceRecord): Uint8Array
/// ```
pub(crate) fn seal_place(record: PlaceRecord) -> [u8; PLACE_RECORD_SIZE] {
    let mut bytes = [0_u8; PLACE_RECORD_SIZE];
    bytes[0..8].copy_from_slice(&record.body_checksum.to_le_bytes());
    bytes[8..16].copy_from_slice(&record.first_line.to_le_bytes());
    bytes[16..24].copy_from_slice(&record.path_offset.to_le_bytes());
    let checksum = integrity_hash(PLACE_HASH_DOMAIN, &bytes[..PLACE_HASHED_LENGTH]);
    bytes[PLACE_CHECKSUM_OFFSET..PLACE_RECORD_SIZE].copy_from_slice(&checksum.to_le_bytes());
    return bytes;
}

/// What:
///     Decodes one place record and checks its stored checksum.
/// Why:
///     A changed checksum,
///     line or path offset must refuse the record rather than name a wrong place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function unsealPlace(bytes: Uint8Array): PlaceRecord | undefined
/// ```
pub(crate) fn unseal_place(bytes: &[u8; PLACE_RECORD_SIZE]) -> Option<PlaceRecord> {
    let stored_checksum = u64_at(bytes, PLACE_CHECKSUM_OFFSET)?;
    let computed_checksum = integrity_hash(PLACE_HASH_DOMAIN, &bytes[..PLACE_HASHED_LENGTH]);
    if stored_checksum != computed_checksum {
        return None;
    }
    return Some(PlaceRecord {
        body_checksum: u64_at(bytes, 0)?,
        first_line: u64_at(bytes, 8)?,
        path_offset: u64_at(bytes, 16)?,
    });
}
