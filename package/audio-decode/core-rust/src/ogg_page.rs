// SPDX-License-Identifier: LGPL-3.0-or-later
//! What:
//!     Read and verify one Ogg logical stream in page order.
//!     RFC 3533 section 6 defines the 27-byte page header,
//!     its flag bits,
//!     field positions and CRC checksum.
//!     A page that fails its checksum,
//!     has reserved flags or breaks the page sequence is rejected,
//!     and the reader fails on a gap instead of searching for another capture pattern.
//! Why:
//!     Missing or damaged pages make the measured playback level unreliable,
//!     so one verified page at a time is the foundation for every Ogg reader in this crate.
//!     Rust adaptation of FFmpeg n9.1 `libavformat/oggdec.c ogg_read_page` on 2026-12-31
//!     (Luca Barbato,
//!     copyright (C) 2005 Michael Ahlberg and Måns Rullgård,
//!     original MIT notice in NOTICE.md).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function invalid(reason: string): Error { return Object.assign(new Error(reason), { kind: 'InvalidData' }); }
//! function checksum(parts: Uint8Array[]): number { /* Ogg CRC-32 with zeroed checksum field */ }
//! class Page { /* parsed page header fields, laces and body */ }
//! class Pages<R> { /* owning source with serial and expected sequence */ }
//! ```

/// What:
///     `std::io` is Rust's standard input and output module.
///     `io` is the module path for `io::Result` and `io::Error`,
///     and `Read` is the trait a byte source implements (like a stream reader in TypeScript).
/// Why:
///     This file reads bytes from any `Read` source and reports malformed pages and short reads
///     through the crate's shared `io::Error` type.
///     In TypeScript these are built-in `Uint8Array`/stream APIs and a thrown `Error`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import:
/// // bytes = new Uint8Array(buffer);
/// // throw Object.assign(new Error("Ogg page checksum mismatch"), { kind: "InvalidData" });
/// ```
use std::io::{
    self,
    Read,
};

/// What:
///     `invalid` builds an `io::Error` whose error kind is `InvalidData` from a fixed message.
///     Its argument is `&'static str`,
///     a borrowed string literal that lives for the whole program,
///     sibling of an owned `String`;
///     a fixed message needs no allocation.
/// Why:
///     An input failure (disk or network) and a damaged stream require different handling:
///     the player treats `InvalidData` as a broken file rather than a device problem.
///     `String` would allocate on every rejected page for a message that is always one of a few constants.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function invalid(reason: string): Error {
///   return Object.assign(new Error(reason), { kind: 'InvalidData' });
/// }
/// ```
pub(crate) fn invalid(reason: &'static str) -> io::Error {
    // What:
    //     `io::Error::new(io::ErrorKind::InvalidData, reason)` constructs an I/O error carrying
    //     the `InvalidData` category and the fixed message.
    // Why:
    //     Every format check in the Ogg reader reports damage through this one category and message shape.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Object.assign(new Error(reason), { kind: "InvalidData" });
    // ```
    return io::Error::new(io::ErrorKind::InvalidData, reason);
}

/// What:
///     `CONTINUED: u8 = 1` is bit 0 (`0x01`) of the RFC 3533 section 6 header-type byte:
///     it says the first packet on this page continues from the previous page.
///     `u8` is an unsigned 8-bit integer,
///     sibling of `u16`,
///     `u32` and `i32`;
///     it matches the one-byte header flag field,
///     while wider types would not match the bytes on the wire.
/// Why:
///     Naming the bit lets the parser reject reserved bits and build the page's boolean flags.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CONTINUED = 0x01;
/// ```
const CONTINUED: u8 = 1;
/// What:
///     `START: u8 = 2` is bit 1 (`0x02`) of the header-type byte:
///     it says this is the first page of a logical stream.
/// Why:
///     A stream must begin with a start-flagged page,
///     and a repeated start flag inside one stream is invalid.
const START: u8 = 2;
/// What:
///     `END: u8 = 4` is bit 2 (`0x04`) of the header-type byte:
///     it says this is the last page of a logical stream.
/// Why:
///     Playback stops after this page and treats its granule as the recording's final position.
const END: u8 = 4;
/// What:
///     `HEADER_BYTES: usize = 27` is the fixed size in bytes of an Ogg page header
///     before its segment table:
///     4 capture bytes,
///     1 version byte,
///     1 header-type byte,
///     8 granule bytes,
///     4 serial bytes,
///     4 sequence bytes,
///     4 CRC bytes and 1 segment-count byte.
///     `usize` is the machine's pointer-sized unsigned integer,
///     sibling of `u32`,
///     `u64` and `isize`;
///     it is the type Rust uses for array lengths and slice indices,
///     so `[0u8; HEADER_BYTES]` compiles,
///     while `u32` or `u64` would need casts everywhere.
/// Why:
///     The reader allocates a fixed header array of exactly this size and reads the header in one call.
///     RFC 3533 section 6 places the segment count at byte 26,
///     so the fixed part ends after 27 bytes.
pub(crate) const HEADER_BYTES: usize = 27;
/// What:
///     `MAX_PAGE: usize` is 27 header bytes plus the largest possible segment table:
///     RFC 3533 section 6 permits at most 255 segments,
///     each length byte followed by up to 255 body bytes.
///     `u8::MAX as usize` converts the one-byte maximum 255 to the index width for the arithmetic.
/// Why:
///     Bounding every read window to one maximum page keeps the tail probe and seek search memory-safe
///     and guarantees that any complete page fits inside one window.
///     `u8::MAX` expresses the format's limit instead of a magic number.
pub(crate) const MAX_PAGE: usize = HEADER_BYTES + u8::MAX as usize * (1 + u8::MAX as usize);

/// What:
///     `PACKET_LIMIT: usize` is 16 MiB,
///     the largest partial Ogg packet this reader accepts across continuation pages,
///     including artwork and setup tables.
/// Why:
///     The existing player accepted up to 16 MiB per partial Ogg packet
///     (Symphonia's `symphonia-format-ogg/src/logical.rs` `LogicalStream::MAX_PACKET_LEN`),
///     and retaining that bound keeps giant cover art or crafted stream sizes from exhausting memory.
///     `usize` is used because the limit is compared with `Vec<u8>::len()` and slice lengths.
///     16 * 1024 * 1024 is the measured bound retained from the previous player,
///     not a number chosen by this port.
pub(crate) const PACKET_LIMIT: usize = 16 * 1024 * 1024;

/// What:
///     `GENERATOR: u32 = 0x04c1_1db7` is the Ogg CRC-32 polynomial from RFC 3533 section 6.
///     The digits are grouped with underscores for readability;
///     the value is hexadecimal.
/// Why:
///     The unreflected polynomial is the single constant that defines this checksum variant.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GENERATOR = 0x04c11db7;
/// ```
const GENERATOR: u32 = 0x04c1_1db7;

/// What:
///     `make_crc_table` precomputes the 256-entry lookup table for the Ogg CRC-32 checksum at compile time.
///     `const fn` marks a function Rust can evaluate during compilation,
///     so the table costs no startup time.
///     The return type `[u32; 256]` is a fixed array of 256 unsigned 32-bit integers,
///     sibling of `Vec<u32>` and `&[u32]`;
///     its length is fixed by the byte alphabet,
///     so it lives inline.
///     The CRC polynomial in RFC 3533 section 6 is the non-reflected `0x04c11db7`,
///     and the table entry for a byte is that byte shifted into the top eight bits and reduced
///     one bit at a time through the polynomial.
/// Why:
///     A page can carry 255 segments of 255 bytes,
///     and a lookup table avoids doing eight polynomial reductions for every byte read during playback,
///     which the crate's earlier checksum measurements showed matters on a long seek file.
///     `Vec<u32>` would need allocation and mutable initialization at run time;
///     `&[u32]` cannot be returned by value from a compile-time constructor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function makeCrcTable(): Uint32Array {
///   const table = new Uint32Array(256);
///   const GENERATOR = 0x04c11db7;
///   for (let index = 0; index < 256; index++) {
///     let value = index << 24;
///     for (let bit = 0; bit < 8; bit++) {
///       const carry = (value & 0x80000000) !== 0;
///       value = (value << 1) >>> 0;
///       if (carry) value = (value ^ GENERATOR) >>> 0;
///     }
///     table[index] = value;
///   }
///   return table;
/// }
/// ```
const fn make_crc_table() -> [u32; 256] {
    // What:
    //     `let mut table = [0; 256];` creates a writable fixed array of 256 zeros,
    //     whose element type `u32` is inferred from the return type.
    // Why:
    //     Each byte value gets its own precomputed CRC step.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const table = new Uint32Array(256);
    // ```
    let mut table = [0; 256];
    // What:
    //     `let mut index = 0;` is the loop counter over all 256 byte values;
    //     `while index < table.len()` repeats until it reaches the array length.
    // Why:
    //     A table needs one entry for every eight-bit input value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let index = 0; index < table.length; index++) {
    // ```
    let mut index = 0;
    while index < table.len() {
        // What:
        //     `(index as u32) << (u32::BITS - u8::BITS)` casts the index to `u32`
        //     and shifts it left by 24 bits (32 minus 8), placing the byte in the top eight bits.
        //     `<<` is bitwise left shift, like `<<` in TypeScript, and `u32::BITS` is the constant 32.
        //     `as u32` is a bit-preserving widening cast because `index` is bounded below 256.
        //     `let mut value` makes the shifting working value writable;
        //     `let mut bit = 0;` counts the eight reduction steps.
        // Why:
        //     The CRC processes bits from the most significant end of the 32-bit register,
        //     and the table generator shifts each byte to the top before reducing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let value = (index << 24) >>> 0;
        // let bit = 0;
        // ```
        let mut value = (index as u32) << (u32::BITS - u8::BITS);
        let mut bit = 0;
        // What:
        //     `while bit < u8::BITS` runs eight times, once for each bit of the byte.
        // Why:
        //     A CRC table entry is the byte's polynomial remainder after eight bit steps.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // while (bit < 8) {
        // ```
        while bit < u8::BITS {
            // What:
            //     `let carry = value & (1 << (u32::BITS - 1)) != 0;` tests whether the top bit
            //     (bit 31, the sign bit of the register) is set.
            //     `&` is bitwise AND, `1 << 31` builds the mask `0x8000_0000`, and `!= 0` turns the mask into a boolean.
            // Why:
            //     Shifting left drops the top bit, and if it was set the polynomial must be XORed back in.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const carry = (value & 0x80000000) !== 0;
            // ```
            let carry = value & (1 << (u32::BITS - 1)) != 0;
            // What:
            //     `value <<= 1` shifts the register left one bit,
            //     and `if carry { value ^= GENERATOR; }` XORs the polynomial into the low bits.
            //     `<<=` and `^=` are compound bitwise assignments, like `value = (value << 1) >>> 0`.
            //     The `if` runs only when the shifted-out top bit was set.
            // Why:
            //     This is the polynomial division step that defines the table entry.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // value = (value << 1) >>> 0;
            // if (carry) value = (value ^ GENERATOR) >>> 0;
            // ```
            value <<= 1;
            if carry {
                value ^= GENERATOR;
            }
            // What:
            //     `bit += 1` advances the bit counter for the next reduction step.
            // Why:
            //     Exactly eight steps reduce one input byte.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // bit++;
            // ```
            bit += 1;
        }
        // What:
        //     `table[index] = value;` stores the finished entry, and `index += 1` advances to the next byte.
        // Why:
        //     The loop fills every table entry once.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // table[index] = value;
        // index++;
        // ```
        table[index] = value;
        index += 1;
    }
    // What:
    //     `return table;` hands the completed array back as the function's result.
    // Why:
    //     The caller stores it in a static table used by the checksum function.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return table;
    // ```
    return table;
}
/// What:
///     `BLOCK: usize` is the number of bytes processed together in one checksum block:
///     15 on x86-64 builds with the AVX2 target feature,
///     and 16 everywhere else.
///     `cfg!(all(target_arch = "x86_64", target_feature = "avx2"))` is a compile-time boolean
///     asking whether the target architecture and enabled CPU feature match.
/// Why:
///     On the Ryzen 9 7950X with x86-64-v3 code generation,
///     a 16-byte group compiled into lane insertions and a horizontal reduction;
///     over 60,000 packets from repeated `seek.opus` pages the median scan took 1.25 times
///     the fork's time with 16 bytes and 0.91 with 15.
///     The 16-byte group remains faster than the fork on generic x86-64 and Apple M1.
///     The block size feeds both the contribution table and the checksum loop.
///     These are measurements from the checksum commit,
///     not numbers chosen by this port.
///     In TS the closest equivalent is a fixed constant controlling the unrolled loop width.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BLOCK = isX86_64WithAvx2 ? 15 : 16;
/// ```
const BLOCK: usize = if cfg!(all(target_arch = "x86_64", target_feature = "avx2")) {
    15
} else {
    16
};

/// What:
///     `byte_contributions` builds a table with one row per position inside a `BLOCK`-byte chunk.
///     Row `position` holds,
///     for every byte value,
///     the CRC advance of that byte followed by `BLOCK - 1 - position` zero bytes.
///     The return type `[[u32; 256]; BLOCK]` is a fixed array of `BLOCK` rows of 256 `u32`s,
///     sibling of a nested `Vec<Vec<u32>>` and a borrowed slice;
///     its dimensions are compile-time constants,
///     so it lives inline with no allocation.
///     `const fn` lets the compiler precompute it into the static table used by `checksum`.
/// Why:
///     CRC is linear over XOR,
///     so a block needs only one dependent step instead of `BLOCK` sequential ones.
///     Generating every position from the Ogg polynomial keeps one source of truth for the CRC rule.
///     The last row is the plain byte table from `make_crc_table`,
///     and earlier rows shift it through the polynomial as if the byte were followed by zeros.
///     In TS this is a precomputed `Uint32Array[BLOCK]` built once at module load.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function byteContributions(): Uint32Array[] {
///   const base = makeCrcTable();
///   const result = Array.from({ length: BLOCK }, () => new Uint32Array(256));
///   result[BLOCK - 1] = base;
///   for (let position = BLOCK - 1; position > 0; position--) {
///     for (let index = 0; index < 256; index++) {
///       const previous = result[position][index];
///       const high = previous >>> 24;
///       result[position - 1][index] = ((previous << 8) ^ base[high]) >>> 0;
///     }
///   }
///   return result;
/// }
/// ```
const fn byte_contributions() -> [[u32; 256]; BLOCK] {
    // What:
    //     `let base = make_crc_table();` evaluates the single-byte CRC table at compile time.
    // Why:
    //     Every earlier position in a chunk is derived from the byte table by advancing it through zeros.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const base = makeCrcTable();
    // ```
    let base = make_crc_table();
    // What:
    //     `let mut result = [[0; 256]; BLOCK];` creates the writable two-dimensional fixed array.
    //     `result[BLOCK - 1] = base;` copies the byte table into the last row.
    //     `let mut position = BLOCK - 1;` starts the backward loop from that row.
    // Why:
    //     The last byte of a chunk needs only the byte table, while each earlier byte also needs
    //     the polynomial advance through the zeros after it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const result = Array.from({ length: BLOCK }, () => new Uint32Array(256));
    // result[BLOCK - 1] = base;
    // let position = BLOCK - 1;
    // ```
    let mut result = [[0; 256]; BLOCK];
    result[BLOCK - 1] = base;
    let mut position = BLOCK - 1;
    // What:
    //     `while position > 0` fills rows from the end toward the first.
    // Why:
    //     Each row is computed from the row after it, so the loop walks backward.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (position > 0) {
    // ```
    while position > 0 {
        // What:
        //     `let mut index = 0;` walks the 256 entries of the current row.
        // Why:
        //     Every possible byte value has its own contribution entry.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let index = 0;
        // ```
        let mut index = 0;
        // What:
        //     `while index < base.len()` repeats for all 256 byte values.
        // Why:
        //     The next row must cover the same byte alphabet.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // while (index < 256) {
        // ```
        while index < base.len() {
            // What:
            //     `let previous = result[position][index];` reads the current row's entry for this byte.
            //     `let high = (previous >> (u32::BITS - u8::BITS)) as usize;` extracts its top byte
            //     by shifting right 24 bits and widens it for table indexing.
            //     `result[position - 1][index] = (previous << u8::BITS) ^ base[high];` shifts the entry
            //     left one byte and XORs the byte table entry for the shifted-out top byte.
            //     `>>`, `<<` and `^` are bitwise shift and XOR, and `as usize` is a widening cast.
            // Why:
            //     Advancing the CRC by one zero byte moves the old top byte through the polynomial,
            //     which is exactly one step of the byte table.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const previous = result[position][index];
            // const high = previous >>> 24;
            // result[position - 1][index] = ((previous << 8) ^ base[high]) >>> 0;
            // ```
            let previous = result[position][index];
            let high = (previous >> (u32::BITS - u8::BITS)) as usize;
            result[position - 1][index] = (previous << u8::BITS) ^ base[high];
            // What:
            //     `index += 1` advances to the next byte value.
            // Why:
            //     The loop fills all 256 entries of the row.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // index++;
            // ```
            index += 1;
        }
        // What:
        //     `position -= 1` moves to the preceding row.
        // Why:
        //     The backward loop continues until row zero is filled.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // position--;
        // ```
        position -= 1;
    }
    // What:
    //     `return result;` hands the finished table back to the compiler for the static `TABLE`.
    // Why:
    //     The checksum function reads this table for every block.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return result;
    // ```
    return result;
}
/// What:
///     `TABLE` is the program-lifetime lookup table of CRC contributions:
///     `BLOCK` rows of 256 `u32` entries,
///     computed once at compile time by `byte_contributions`.
///     `static` is a program-lifetime global whose value here is a compile-time constant.
/// Why:
///     Rebuilding the table per page would repeat the same 256-entry work for every page;
///     a static keeps one copy for the whole program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TABLE = byteContributions();
/// ```
static TABLE: [[u32; 256]; BLOCK] = byte_contributions();

/// What:
///     `checksum` computes RFC 3533 section 6's page CRC over a list of byte slices.
///     `parts: &[&[u8]]` is a borrowed slice of borrowed byte slices:
///     the outer `&[...]` borrows the list itself and each `&[u8]` borrows one part (header,
///     laces,
///     body),
///     so the caller passes the page pieces without copying or joining them.
///     The header's checksum field must be zero while computing the checksum,
///     so callers zero it first.
/// Why:
///     The Ogg page checksum covers the header (with its checksum field set to zero),
///     the segment table and the body as one continuous stream of bytes.
///     Processing in `BLOCK`-sized chunks with the precomputed contribution table lets several
///     table lookups run independently instead of one dependent lookup per byte.
///     A return of `u32` matches the four-byte stored checksum field.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checksum(parts: Uint8Array[]): number {
///   let crc = 0;
///   for (const part of parts) {
///     // process full BLOCK-sized chunks with the contribution table, then the remainder byte by byte
///   }
///   return crc >>> 0;
/// }
/// ```
pub(crate) fn checksum(parts: &[&[u8]]) -> u32 {
    // What:
    //     `let mut crc = 0u32;` starts the checksum register at zero with an explicit `u32` type.
    // Why:
    //     RFC 3533 section 6 defines the checksum as starting from zero with no final XOR.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let crc = 0;
    // ```
    let mut crc = 0u32;
    // What:
    //     `for &part in parts` loops over each borrowed byte slice by value, since `&[u8]` is Copy.
    // Why:
    //     The page header, segment table and body form one checksum stream in that order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const part of parts) {
    // ```
    for &part in parts {
        // What:
        //     `part.as_chunks::<BLOCK>()` splits the slice into full `BLOCK`-byte chunks and a remainder,
        //     returning `(&[[u8; BLOCK]], &[u8])`.
        //     The const generic `BLOCK` is a compile-time length, so each chunk is a fixed array `[u8; BLOCK]`.
        // Why:
        //     The block algorithm needs exactly `BLOCK` bytes of fixed size to unroll its table lookups;
        //     the remainder is handled by the ordinary byte loop below.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const chunks = fullChunks(part, BLOCK);
        // const remainder = part.subarray(chunks.length * BLOCK);
        // ```
        let (blocks, remainder) = part.as_chunks::<BLOCK>();
        // What:
        //     `for chunk in blocks` iterates over the fixed-size chunk references in order.
        // Why:
        //     Each full chunk is processed in one parallel table step.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const chunk of chunks) {
        // ```
        for chunk in blocks {
            // What:
            //     `let mut mixed = *chunk;` copies the fixed chunk array out of the reference
            //     (the `*` dereferences it) into a writable local array of `BLOCK` bytes.
            //     The loop below XORs the previous CRC's four big-endian bytes into the first four slots.
            // Why:
            //     Injecting the previous CRC as the first four input bytes makes the block contribution
            //     independent of the incoming register, so the four table lookups can run in parallel.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // let mixed = new Uint8Array(chunk);
            // ```
            let mut mixed = *chunk;
            // What:
            //     `mixed.iter_mut().zip(crc.to_be_bytes())` walks the mutable byte slots together with
            //     the four big-endian bytes of the current CRC, stopping at the shorter of the two;
            //     `*slot ^= byte` XORs each CRC byte into its slot through the mutable reference.
            //     `crc.to_be_bytes()` returns a `[u8; 4]` in most-significant-byte-first order.
            // Why:
            //     The CRC register is injected big-endian at the start of the chunk,
            //     which is how the Ogg CRC advances from one block to the next.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const crcBytes = new Uint8Array(new Uint32Array([crc]).buffer).reverse();
            // for (let i = 0; i < 4; i++) mixed[i] ^= crcBytes[i];
            // ```
            for (slot, byte) in mixed.iter_mut().zip(crc.to_be_bytes()) {
                *slot ^= byte;
            }
            // What:
            //     `crc = 0;` clears the register before combining the chunk's column contributions.
            // Why:
            //     Each table row already includes its byte's position weight, so XOR combining them
            //     replaces the sequential register.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // crc = 0;
            // ```
            crc = 0;
            // What:
            //     `TABLE.iter().zip(mixed)` pairs each contribution row with the corresponding byte
            //     of the chunk; `crc ^= row[usize::from(byte)]` XORs the table entry into the register.
            //     The loop has a fixed trip count of `BLOCK`, so the optimizer can issue the lookups independently.
            //     `usize::from(byte)` widens the byte for indexing.
            // Why:
            //     This is the parallel block step that replaces one dependent byte reduction per byte.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (let i = 0; i < BLOCK; i++) crc = (crc ^ TABLE[i][mixed[i]]) >>> 0;
            // ```
            for (row, byte) in TABLE.iter().zip(mixed) {
                crc ^= row[usize::from(byte)];
            }
        }
        // What:
        //     `for &byte in remainder` processes leftover bytes one at a time.
        // Why:
        //     A part shorter than one block or not a whole multiple of `BLOCK` needs the ordinary
        //     sequential byte step to finish its CRC.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const byte of remainder) {
        // ```
        for &byte in remainder {
            // What:
            //     `high = (crc >> (u32::BITS - u8::BITS)) as u8` takes the top byte of the register
            //     by shifting right 24 bits and narrowing to `u8` with `as`;
            //     `crc = (crc << u8::BITS) ^ TABLE[BLOCK - 1][usize::from(high ^ byte)]` shifts the
            //     register left one byte and XORs the byte table entry for the old top byte XOR input byte.
            // Why:
            //     This is the standard table-driven Ogg CRC byte step for the leftover bytes.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const high = crc >>> 24;
            // crc = ((crc << 8) ^ TABLE[BLOCK - 1][high ^ byte]) >>> 0;
            // ```
            let high = (crc >> (u32::BITS - u8::BITS)) as u8;
            crc = (crc << u8::BITS) ^ TABLE[BLOCK - 1][usize::from(high ^ byte)];
        }
    }
    // What:
    //     `return crc;` hands the finished 32-bit checksum back to the page reader.
    // Why:
    //     The caller compares it with the checksum field stored in the page header.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return crc >>> 0;
    // ```
    return crc;
}

/// What:
///     `Page` is one checksum-verified Ogg page.
///     Each lace in `laces` names a segment length in the contiguous `body`;
///     a segment shorter than 255 bytes ends one packet,
///     even when its length is zero.
///     The flag fields come from RFC 3533 section 6's header-type byte,
///     `serial` and `sequence` from the little-endian header fields,
///     and `granule` is the stream's sample position through the last completed packet,
///     or `-1` when no packet completed on this page.
///     The `pub(crate)` visibility lets sibling Ogg reader files construct and read pages
///     without exposing them outside the crate.
/// Why:
///     Every Ogg reader in this crate consumes this one parsed shape,
///     so checksum,
///     flag and width rules live in one place.
///     The body is owned `Vec<u8>` because a page outlives the read buffer that filled it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Page {
///   first: boolean;
///   serial: number;
///   sequence: number;
///   continued: boolean;
///   last: boolean;
///   granule: bigint;
///   laces: Uint8Array;
///   body: Uint8Array;
/// }
/// ```
pub(crate) struct Page {
    /// What:
    ///     `first: bool` is the page's beginning-of-stream flag (RFC 3533 header-type bit `0x02`).
    ///     `bool` is Rust's boolean type,
    ///     sibling of the integer types;
    ///     it has exactly two values.
    /// Why:
    ///     The stream parser uses it to require a fresh beginning page at a chain reset
    ///     and to reject a repeated start flag inside one stream.
    pub(crate) first: bool,
    /// What:
    ///     `serial: u32` is the logical stream's 32-bit serial number from bytes 14 to 17 of the header,
    ///     stored little-endian on the wire.
    /// Why:
    ///     A reader rejects pages from a different serial so two interleaved streams cannot mix packets.
    pub(crate) serial: u32,
    /// What:
    ///     `sequence: u32` is the page's 32-bit sequence number from bytes 18 to 21,
    ///     which wrapping arithmetic lets run past `u32::MAX` for very long streams.
    /// Why:
    ///     The page parser checks that consecutive pages advance by one,
    ///     so a missing or out-of-order page is detected instead of silently skipped.
    pub(crate) sequence: u32,
    /// What:
    ///     `continued: bool` is the page's continuation flag (header-type bit `0x01`):
    ///     true when the first packet on this page began on the previous page.
    /// Why:
    ///     Packet assembly uses it to check that a page's prefix continues the unfinished packet
    ///     and does not appear without one.
    pub(crate) continued: bool,
    /// What:
    ///     `last: bool` is the page's end-of-stream flag (header-type bit `0x04`).
    /// Why:
    ///     Playback stops after this page and treats its granule as the recording's final position.
    pub(crate) last: bool,
    /// What:
    ///     `granule: i64` is the signed 64-bit granule position from bytes 6 to 13 of the header,
    ///     stored little-endian on the wire.
    ///     Its siblings are `u64` (cannot hold the `-1` sentinel for an incomplete page),
    ///     `i32` (too narrow for long streams) and `usize` (platform-sized and unsigned).
    ///     It is the sample position through the last completed packet on this page,
    ///     or `-1` when no packet completed on the page.
    /// Why:
    ///     The format defines the granule as a signed 64-bit field with `-1` as its sentinel,
    ///     so `i64` matches the wire field exactly and callers convert to `u64` after checking the sign.
    pub(crate) granule: i64,
    /// What:
    ///     `laces: Vec<u8>` owns the page's segment table,
    ///     one byte per segment.
    ///     `Vec<u8>` is a growable heap byte list,
    ///     sibling of borrowed `&[u8]` and fixed `[u8; N]`;
    ///     the segment count is read from the page header at run time,
    ///     so the length is not known at compile time.
    ///     A lace byte of 255 means its segment is full and the packet continues;
    ///     a lace shorter than 255 terminates the current packet.
    /// Why:
    ///     Readers walk the laces to split the page body into packets and to check continuation across pages.
    pub(crate) laces: Vec<u8>,
    /// What:
    ///     `body: Vec<u8>` owns the page's payload bytes,
    ///     the concatenation of every segment named by `laces`.
    ///     It is `Vec<u8>` for the same runtime-length reason as `laces`.
    /// Why:
    ///     Packet assembly copies or moves these bytes into compressed packets,
    ///     and the body must outlive the single `read` call that filled it.
    pub(crate) body: Vec<u8>,
}
/// What:
///     `Pages<R>` owns a byte source together with the stream serial and next sequence number
///     the previous page established.
///     `R` is a generic source type;
///     the caller chooses a file,
///     buffer or limited reader.
///     `bytes_read: u64` counts bytes the underlying source actually returned,
///     and `expected: Option<(u32, u32)>` holds the serial and next expected sequence,
///     or `None` before the first page.
///     `u64` is an unsigned 64-bit integer,
///     sibling of `u32`,
///     `i64` and `usize`;
///     byte counts for long recordings can exceed 32 bits and are non-negative,
///     while `usize` changes width between platforms.
/// Why:
///     A continuation cannot be joined to a packet from a different stream,
///     and page continuity must be checked on the same state that tracks stream position.
///     `Option` represents "no page read yet" without a fake sequence value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Pages<R> {
///   input: R;
///   bytesRead = 0n;
///   expected?: [number, number];
/// }
/// ```
pub(crate) struct Pages<R> {
    /// What:
    ///     `input: R` is the owned underlying byte source.
    /// Why:
    ///     The reader forwards reads to it and hands it back to callers through `into_inner` or on failure.
    pub(crate) input: R,
    /// What:
    ///     `bytes_read: u64` is the total number of bytes the source returned through this wrapper.
    ///     The sibling `usize` would be platform-sized and `u32` too narrow for large recordings.
    /// Why:
    ///     Seek and probe code measures page lengths and header bytes from this counter
    ///     without asking the source for its position on every page.
    pub(crate) bytes_read: u64,
    /// What:
    ///     `expected: Option<(u32, u32)>` is the serial number and next expected sequence number
    ///     of the current logical stream;
    ///     `None` means no page has been accepted yet.
    /// Why:
    ///     The next page must match both,
    ///     except after an end page clears the expectation
    ///     for a chained stream's fresh beginning.
    pub(crate) expected: Option<(u32, u32)>,
}

/// What:
///     `impl<R: Read> Read for Pages<R>` makes `Pages` itself a byte source
///     by forwarding each read to its inner `input` and counting the bytes returned.
///     In Rust implementing a standard trait here is like making a wrapper object
///     satisfy a reader interface so other helpers can accept it directly.
/// Why:
///     Page reading,
///     tail probes and seek searches call `read_exact` on the `Pages` value,
///     and the wrapper must count every byte the source actually returned,
///     including a partial page before an error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Pages implements Read by forwarding to input.read and adding to bytesRead.
/// ```
impl<R: Read> Read for Pages<R> {
    /// What:
    ///     `read` forwards one read request to `self.input` and adds the returned byte count to `self.bytes_read`.
    ///     `buffer: &mut [u8]` is a borrowed writable byte slice the source fills;
    ///     `io::Result<usize>` carries the byte count on success or an I/O error.
    ///     `saturating_add` adds without wrapping past the maximum `u64`.
    ///     `bytes as u64` widens the returned `usize` count to the counter's type.
    /// Why:
    ///     An interrupted or truncated page may already have consumed some bytes,
    ///     so the counter must include partial reads and never wrap.
    ///     The wrapper must return exactly the count and error the underlying source gave
    ///     so `read_exact` can loop over short reads correctly.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// read(buffer: Uint8Array): { bytesRead: number; error?: Error } {
    ///   const result = this.input.read(buffer);
    ///   if (result.error) return result;
    ///   this.bytesRead += BigInt(result.bytesRead);
    ///   return result;
    /// }
    /// ```
    fn read(
        &mut self,
        buffer: &mut [u8],
    ) -> io::Result<usize> {
        // What:
        //     `let bytes = self.input.read(buffer)?;` asks the inner source to fill `buffer`
        //     and returns the number of bytes actually read, or propagates its error.
        //     `&mut self` borrows the wrapper mutably so the counter can change.
        // Why:
        //     Forwarding preserves the source's short-read and error behavior exactly.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const result = this.input.read(buffer);
        // if (result.error) throw result.error;
        // const bytes = result.bytesRead;
        // ```
        let bytes = self.input.read(buffer)?;
        // What:
        //     `self.bytes_read = self.bytes_read.saturating_add(bytes as u64)` adds the returned
        //     count to the total, clamping at `u64::MAX` instead of overflowing.
        // Why:
        //     Every read the parser makes, including partial failed reads, must be counted for
        //     byte positions and progress limits.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.bytesRead += BigInt(bytes);
        // ```
        self.bytes_read = self.bytes_read.saturating_add(bytes as u64);
        // What:
        //     `Ok(bytes)` wraps the byte count as the success result of `Read::read`.
        // Why:
        //     The caller (`read_exact` or a probe) needs to know how many bytes were filled.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { bytesRead: bytes };
        // ```
        return Ok(bytes);
    }
}

/// What:
///     `impl<R: Read> Pages<R>` adds construction and page-sequencing methods to `Pages`.
/// Why:
///     Creating the wrapper and accepting the next page are the basic operations every Ogg reader and probe uses,
///     independent of seeking.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Methods on Pages<R extends Read>.
/// ```
impl<R: Read> Pages<R> {
    /// What:
    ///     `new` wraps `input` in a `Pages` with zero bytes read and no expected stream yet.
    /// Why:
    ///     No input is consumed until the first page request,
    ///     so a caller can construct a reader before deciding to use it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// constructor(input: R) { this.input = input; this.bytesRead = 0n; this.expected = undefined; }
    /// ```
    pub(crate) fn new(input: R) -> Self {
        // What:
        //     `return Self { input, bytes_read: 0, expected: None };` builds the struct by
        //     shorthand field initialization for `input` and explicit zero and `None` for the rest.
        // Why:
        //     The parser starts at the source's current position with no stream identity yet.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { input, bytesRead: 0n, expected: undefined };
        // ```
        return Self {
            input,
            bytes_read: 0,
            expected: None,
        };
    }

    /// What:
    ///     `next` reads one checksummed page and checks that it continues the same logical stream in page order,
    ///     then records the next expected sequence number.
    ///     It keeps continuity checking separate from `Page::read` so a seek can inspect one page
    ///     without the previous page state.
    /// Why:
    ///     RFC 3533 section 4 requires pages of one logical stream to carry the same serial
    ///     and consecutive sequence numbers;
    ///     a gap or another stream would silently corrupt timing and must be an error.
    ///     A fresh stream must begin with the start flag and not a continuation flag.
    ///
    /// # Errors
    /// Returns `Unsupported` for a page with another stream's serial,
    /// `InvalidData` for a discontinuous sequence,
    /// a repeated start flag or a bad first page,
    /// and propagates page parse and read errors.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// next(): Page {
    ///   const page = Page.read(this);
    ///   if (this.expected !== undefined) {
    ///     const [stream, next] = this.expected;
    ///     if (stream !== page.serial) throw unsupported("Interleaved Ogg streams are unsupported");
    ///     if (page.first || page.sequence !== next) throw invalid("Ogg page sequence is discontinuous");
    ///   } else if (!page.first || page.continued) {
    ///     throw invalid("Ogg input does not begin a logical stream");
    ///   }
    ///   this.expected = [page.serial, (page.sequence + 1) >>> 0];
    ///   return page;
    /// }
    /// ```
    pub(crate) fn next(&mut self) -> io::Result<Page> {
        // What:
        //     `Page::read(self)?` parses one page through this wrapper (which counts bytes read)
        //     and propagates parse or read errors.
        // Why:
        //     Every page-consuming operation needs a verified page before continuity checks.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const page = Page.read(this);
        // ```
        let page = Page::read(self)?;
        // What:
        //     `if let Some((stream, next)) = self.expected` matches the optional expected pair:
        //     `stream` is the previous page's serial and `next` its incremented sequence number.
        // Why:
        //     With a previous page, this page must belong to the same stream and be its immediate successor;
        //     on the first page there is no expected pair and the fresh-stream rules apply instead.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.expected !== undefined) {
        //   const [stream, next] = this.expected;
        // ```
        if let Some((stream, next)) = self.expected {
            // What:
            //     `stream != page.serial` compares the expected stream serial with the page's serial.
            // Why:
            //     Interleaved logical streams would mix compressed packets from different songs,
            //     and this reader only follows one stream.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (stream !== page.serial) throw unsupported("Interleaved Ogg streams are unsupported");
            // ```
            if stream != page.serial {
                return Err(io::Error::new(
                    io::ErrorKind::Unsupported,
                    "Interleaved Ogg streams are unsupported",
                ));
            }
            // What:
            //     `page.first || page.sequence != next` rejects a start flag after the first page
            //     or a sequence number other than the expected next one.
            // Why:
            //     A repeated start flag or a gap breaks Ogg page continuity,
            //     and missing pages would make the playback timing unreliable.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (page.first || page.sequence !== next) throw invalid("Ogg page sequence is discontinuous");
            // ```
            if page.first || page.sequence != next {
                return Err(invalid("Ogg page sequence is discontinuous"));
            }
        } else if !page.first || page.continued {
            // What:
            //     `else if !page.first || page.continued` handles the first page:
            //     it must have the beginning flag and must not claim to continue an earlier packet.
            // Why:
            //     A stream captured from its start begins with a start-flagged, non-continued page;
            //     missing its beginning would leave the first packet incomplete.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // } else if (!page.first || page.continued) throw invalid("Ogg input does not begin a logical stream");
            // ```
            return Err(invalid("Ogg input does not begin a logical stream"));
        }
        // What:
        //     `page.sequence.wrapping_add(1)` increments the sequence number modulo `u32::MAX + 1`,
        //     so a stream whose sequence wraps from the largest unsigned 32-bit value back to zero stays valid.
        //     `self.expected = Some((page.serial, ...))` stores the serial and next expected sequence.
        //     `wrapping_add` matches RFC 3533's modulo-2^32 sequence arithmetic;
        //     ordinary `+` would panic on overflow in debug builds.
        // Why:
        //     The next page must continue this stream at exactly this number.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.expected = [page.serial, (page.sequence + 1) >>> 0];
        // ```
        self.expected = Some((page.serial, page.sequence.wrapping_add(1)));
        // What:
        //     `Ok(page)` returns the verified page as the success value.
        // Why:
        //     The caller receives both the page fields and a reader positioned at the next page.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return page;
        // ```
        return Ok(page);
    }
}
/// What:
///     `impl Page` adds the page reader that parses one page from any byte source.
/// Why:
///     Reading a page is a constructor of the page type,
///     so it lives on `Page`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Static methods on Page.
/// ```
impl Page {
    /// What:
    ///     `read` reads the fixed 27-byte header,
    ///     the segment table and the body,
    ///     checks the capture pattern,
    ///     version,
    ///     flags and CRC checksum,
    ///     and returns the parsed page.
    ///     `input: &mut impl Read` borrows any byte source mutably,
    ///     because reading consumes bytes from it;
    ///     `impl Read` in argument position is a generic bound,
    ///     like a parameter typed `Read` in TypeScript.
    ///     The stream's one-byte segment count bounds the body allocation independently of any packet lengths
    ///     or timestamps in the payload.
    ///     The fixed-width fields are little-endian integers according to RFC 3533 section 6;
    ///     the header checksum field is zeroed while computing the checksum over header,
    ///     laces and body.
    /// Why:
    ///     A page's segment count and laces determine its exact length,
    ///     so reading them in order lets the parser verify the checksum before trusting any content.
    ///     The segment count caps the allocation at 255 laces and 65,025 body bytes,
    ///     which stops a crafted header from requesting a huge allocation.
    ///
    /// # Errors
    /// Returns I/O errors from the source,
    /// including `UnexpectedEof` for a truncated page,
    /// and `InvalidData` when the capture pattern,
    /// version,
    /// flags or checksum is wrong.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static read(input: Read): Page {
    ///   const header = readExactly(input, 27);
    ///   if (magic(header) !== "OggS" || header[4] !== 0) throw invalid("Ogg capture pattern or page version is invalid");
    ///   const flags = header[5];
    ///   if ((flags & ~7) !== 0) throw invalid("Ogg page has reserved flags set");
    ///   const granule = readI64LE(header, 6);
    ///   const serial = readU32LE(header, 14);
    ///   const sequence = readU32LE(header, 18);
    ///   const storedCrc = readU32LE(header, 22);
    ///   const laces = readExactly(input, header[26]);
    ///   const size = laces.reduce((sum, lace) => sum + lace, 0);
    ///   const body = readExactly(input, size);
    ///   header.fill(0, 22, 26);
    ///   if (checksum([header, laces, body]) !== storedCrc) throw invalid("Ogg page checksum mismatch");
    ///   return { first: (flags & 2) !== 0, serial, sequence, continued: (flags & 1) !== 0, last: (flags & 4) !== 0, granule, laces, body };
    /// }
    /// ```
    pub(crate) fn read(input: &mut impl Read) -> io::Result<Self> {
        // What:
        //     `let mut header = [0u8; HEADER_BYTES];` allocates a fixed 27-byte array of zeros for the header.
        //     `u8` is an unsigned 8-bit integer (one byte), `HEADER_BYTES` is 27.
        //     `let mut` makes it writable for `read_exact`.
        // Why:
        //     The header has a fixed width, so a stack array is the exact storage without allocation.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const header = new Uint8Array(27);
        // ```
        let mut header = [0u8; HEADER_BYTES];
        // What:
        //     `input.read_exact(&mut header)?` fills all 27 bytes, looping across short reads
        //     and returning `UnexpectedEof` if the source ends early; `&mut header` lends the array for writing.
        // Why:
        //     A missing or truncated header, including a missing final page, is a read error
        //     before any field is interpreted.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // readExactly(input, header);
        // ```
        input.read_exact(&mut header)?;
        // What:
        //     `&header[..4] != b"OggS"` compares the borrowed first four header bytes with the ASCII magic,
        //     and `header[4] != 0` checks the stream-structure version byte is zero.
        //     `&header[..4]` borrows the byte range as a slice; `b"OggS"` is a static byte string.
        // Why:
        //     RFC 3533 section 6 fixes the capture pattern at bytes 0 to 3 and defines only version zero.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (header[0] !== 0x4f || header[1] !== 0x67 || header[2] !== 0x67 || header[3] !== 0x53 || header[4] !== 0)
        //   throw invalid("Ogg capture pattern or page version is invalid");
        // ```
        if &header[..4] != b"OggS" || header[4] != 0 {
            return Err(invalid("Ogg capture pattern or page version is invalid"));
        }
        // What:
        //     `let flags = header[5];` reads the one-byte header-type flag field.
        //     `flags & !(CONTINUED | START | END) != 0` rejects any bit outside the three defined bits:
        //     `|` combines the defined masks, `!` complements the byte mask, and `&` keeps bits set outside it.
        //     `!` here is bitwise NOT on the byte, not boolean negation.
        // Why:
        //     RFC 3533 section 6 defines only the three low bits; a set reserved bit means an unknown extension
        //     or corruption, so the page is refused instead of silently ignored.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const flags = header[5];
        // if ((flags & ~(1 | 2 | 4)) !== 0) throw invalid("Ogg page has reserved flags set");
        // ```
        let flags = header[5];
        if flags & !(CONTINUED | START | END) != 0 {
            return Err(invalid("Ogg page has reserved flags set"));
        }
        // What:
        //     Each `try_into()` converts a borrowed header byte slice into the fixed array needed by
        //     `from_le_bytes`; `expect(...)` unwraps the conversion because the range width is constant
        //     and cannot fail, naming the field if the invariant ever breaks.
        //     `i64::from_le_bytes(header[6..14]...)` reads the signed 64-bit granule position;
        //     `u32::from_le_bytes(...)` reads the serial at 14..18, sequence at 18..22 and stored CRC at 22..26.
        //     `try_into` is a fallible conversion from a slice to a fixed array, sibling of `as` and `from`.
        // Why:
        //     RFC 3533 section 6 stores multi-byte fields least-significant-byte first,
        //     and each field's width is fixed by its byte range in the 27-byte header.
        //     Using `expect` here documents that a slice of exactly four or eight bytes always converts;
        //     the alternative `unwrap` would not name which field broke.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const view = new DataView(header.buffer);
        // const granule = view.getBigInt64(6, true);
        // const serial = view.getUint32(14, true);
        // const sequence = view.getUint32(18, true);
        // const storedCrc = view.getUint32(22, true);
        // ```
        let granule = i64::from_le_bytes(header[6..14].try_into().expect("granule width"));
        let serial = u32::from_le_bytes(header[14..18].try_into().expect("serial width"));
        let sequence = u32::from_le_bytes(header[18..22].try_into().expect("sequence width"));
        let stored_crc = u32::from_le_bytes(header[22..26].try_into().expect("checksum width"));
        // What:
        //     `let mut laces = vec![0; usize::from(header[26])];` allocates one zero byte per segment
        //     using the one-byte segment count at header offset 26; the count is widened to `usize`.
        //     `vec![value; count]` creates a growable vector of `count` copies of `value`.
        //     `input.read_exact(&mut laces)?` then fills that segment table.
        // Why:
        //     The segment count is at most 255, so the allocation is bounded by the format itself,
        //     and the laces are needed to find how many body bytes follow.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const laces = new Uint8Array(header[26]);
        // readExactly(input, laces);
        // ```
        let mut laces = vec![0; usize::from(header[26])];
        input.read_exact(&mut laces)?;
        // What:
        //     `let mut size = 0usize;` sums the segment lengths into the body size,
        //     and `for &lace in &laces { size += usize::from(lace); }` adds each one as an index width.
        //     `0usize` is an integer literal with an explicit `usize` suffix.
        // Why:
        //     The body length is exactly the sum of the segment table's byte lengths,
        //     and summing before allocating keeps the allocation bounded by at most 65,025 bytes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let size = 0;
        // for (const lace of laces) size += lace;
        // ```
        let mut size = 0usize;
        for &lace in &laces {
            size += usize::from(lace);
        }
        // What:
        //     `let mut body = vec![0; size];` allocates the payload buffer at the computed size,
        //     and `input.read_exact(&mut body)?` fills it or returns an I/O error.
        // Why:
        //     Once the segment table is known, the body has a fixed length and must be read whole
        //     before its checksum can be verified.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const body = new Uint8Array(size);
        // readExactly(input, body);
        // ```
        let mut body = vec![0; size];
        input.read_exact(&mut body)?;
        // What:
        //     `header[22..26].fill(0)` writes zero into the stored checksum field of the borrowed header copy,
        //     because RFC 3533 section 6 computes the checksum with that field zeroed.
        // Why:
        //     The stored checksum cannot cover itself; the sender computed it over a zeroed field.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // header.fill(0, 22, 26);
        // ```
        header[22..26].fill(0);
        // What:
        //     `checksum(&[&header, &laces, &body])` computes the CRC over the three parts in order:
        //     the outer `&[...]` borrows an array of three byte-slice references,
        //     and each `&header`, `&laces`, `&body` borrows one part read-only.
        //     The `!= stored_crc` comparison rejects a mismatch.
        // Why:
        //     A page whose checksum fails is damaged or not really an Ogg page,
        //     and the check covers the header, segment table and body together.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (checksum([header, laces, body]) !== storedCrc) throw invalid("Ogg page checksum mismatch");
        // ```
        if checksum(&[&header, &laces, &body]) != stored_crc {
            return Err(invalid("Ogg page checksum mismatch"));
        }
        // What:
        //     `return Ok(Self { ... })` builds the verified page from the parsed fields:
        //     each flag bit is tested with `flags & BIT != 0`, and the owned laces and body vectors move in.
        // Why:
        //     Callers receive one value containing every field they need,
        //     with the checksum and reserved-bit checks already passed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return {
        //   first: (flags & 2) !== 0, serial, sequence, continued: (flags & 1) !== 0,
        //   last: (flags & 4) !== 0, granule, laces, body,
        // };
        // ```
        return Ok(Self {
            first: flags & START != 0,
            serial,
            sequence,
            continued: flags & CONTINUED != 0,
            last: flags & END != 0,
            granule,
            laces,
            body,
        });
    }
}
