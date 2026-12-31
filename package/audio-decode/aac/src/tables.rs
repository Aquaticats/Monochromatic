//! What:
//!     The fixed Huffman codebooks of AAC spectral and scalefactor decoding:
//!     eleven spectral books and one differential scalefactor book.
//!     Each book is two parallel arrays,
//!     one of codewords and one of their bit lengths,
//!     where entry `i` is the next codeword to read for symbol `i`.
//!     For example a one-bit code is `0` at length 1,
//!     so the next bit alone selects that symbol and no longer code starts with it.
//! Why:
//!     The encoder and decoder must agree on every codeword,
//!     because a different table would turn the same bits into different spectral coefficients and change the sound.
//!     The values are transcribed from ISO/IEC 14496-3 Tables 4.A.2 through
//!     4.A.13 and checked in the test below for entry count,
//!     prefix freedom and Kraft sum,
//!     so a transcription error fails the build's tests instead of silently mis-decoding a song.
//!     Every spectral book is a complete prefix code whose Kraft sum is 1,
//!     meaning the probabilities of all leaves fill the code tree exactly.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export interface HuffBook { codewords: Uint32Array; bitLengths: Uint8Array; }
//! export const SPECTRAL_BOOKS: HuffBook[] = [/* ... */];
//! export const SCALEFACTOR_BOOK: HuffBook = { /* ... */ };
//! ```

/// What:
///     `HuffBook` is this package's read-only lookup structure for one Huffman table,
///     built from a codeword array and a length array;
///     its sibling `HashMap<u32, T>` would allocate per entry and hash on every symbol,
///     while a table-driven prefix decoder needs direct indexing.
/// Why:
///     Both the spectral books and the scalefactor book share one type,
///     so the decoder can take any book by reference.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { HuffBook } from '../huffman.ts';
/// ```
use crate::huffman::HuffBook;

/// What:
///     The unsigned bit patterns of AAC spectral codebook 1
///     (81 entries),
///     entry `i` paired with `BITS1[i]` in ISO/IEC 14496-3 Table 4.A.2.
///     The number is stored as a `u32` because `HuffBook` indexes 32-bit codewords;
///     its siblings `u8` and `u16` cannot hold the 16-bit codeword codebook 3 contains.
/// Why:
///     The decoder peeks one codeword of this book and compares it with these patterns,
///     so the array order must match the symbol order the standard assigns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CODES1: readonly number[] = [/* 81 codewords */];
/// ```
static CODES1: &[u32] = &[
    0x7f8, 0x1f1, 0x7fd, 0x3f5, 0x068, 0x3f0, 0x7f7, 0x1ec, 0x7f5, 0x3f1, 0x072, 0x3f4, 0x074,
    0x011, 0x076, 0x1eb, 0x06c, 0x3f6, 0x7fc, 0x1e1, 0x7f1, 0x1f0, 0x061, 0x1f6, 0x7f2, 0x1ea,
    0x7fb, 0x1f2, 0x069, 0x1ed, 0x077, 0x017, 0x06f, 0x1e6, 0x064, 0x1e5, 0x067, 0x015, 0x062,
    0x012, 0x000, 0x014, 0x065, 0x016, 0x06d, 0x1e9, 0x063, 0x1e4, 0x06b, 0x013, 0x071, 0x1e3,
    0x070, 0x1f3, 0x7fe, 0x1e7, 0x7f3, 0x1ef, 0x060, 0x1ee, 0x7f0, 0x1e2, 0x7fa, 0x3f3, 0x06a,
    0x1e8, 0x075, 0x010, 0x073, 0x1f4, 0x06e, 0x3f7, 0x7f6, 0x1e0, 0x7f9, 0x3f2, 0x066, 0x1f5,
    0x7ff, 0x1f7, 0x7f4,
];
/// What:
///     The bit length of each entry of `CODES1`,
///     81 bytes in the same order,
///     from ISO/IEC 14496-3 Table 4.A.2.
///     `u8` holds lengths from 1 to 16,
///     while its siblings `u32` and `usize` would widen the cache footprint the hot Huffman loop reads.
/// Why:
///     Table-driven decoding shifts the peeked window by this length to advance the reader,
///     so each codeword and its length must share an index.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BITS1: readonly number[] = [/* 81 lengths */];
/// ```
static BITS1: &[u8] = &[
    11, 9, 11, 10, 7, 10, 11, 9, 11, 10, 7, 10, 7, 5, 7, 9, 7, 10, 11, 9, 11, 9, 7, 9, 11, 9, 11,
    9, 7, 9, 7, 5, 7, 9, 7, 9, 7, 5, 7, 5, 1, 5, 7, 5, 7, 9, 7, 9, 7, 5, 7, 9, 7, 9, 11, 9, 11, 9,
    7, 9, 11, 9, 11, 10, 7, 9, 7, 5, 7, 9, 7, 10, 11, 9, 11, 10, 7, 9, 11, 9, 11,
];

/// What:
///     The unsigned bit patterns of AAC spectral codebook 2
///     (81 entries),
///     entry `i` paired with `BITS2[i]` in ISO/IEC 14496-3 Table 4.A.3.
///     The number is stored as a `u32` because `HuffBook` indexes 32-bit codewords;
///     its siblings `u8` and `u16` cannot hold the 16-bit codeword codebook 3 contains.
/// Why:
///     The decoder peeks one codeword of this book and compares it with these patterns,
///     so the array order must match the symbol order the standard assigns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CODES2: readonly number[] = [/* 81 codewords */];
/// ```
static CODES2: &[u32] = &[
    0x1f3, 0x06f, 0x1fd, 0x0eb, 0x023, 0x0ea, 0x1f7, 0x0e8, 0x1fa, 0x0f2, 0x02d, 0x070, 0x020,
    0x006, 0x02b, 0x06e, 0x028, 0x0e9, 0x1f9, 0x066, 0x0f8, 0x0e7, 0x01b, 0x0f1, 0x1f4, 0x06b,
    0x1f5, 0x0ec, 0x02a, 0x06c, 0x02c, 0x00a, 0x027, 0x067, 0x01a, 0x0f5, 0x024, 0x008, 0x01f,
    0x009, 0x000, 0x007, 0x01d, 0x00b, 0x030, 0x0ef, 0x01c, 0x064, 0x01e, 0x00c, 0x029, 0x0f3,
    0x02f, 0x0f0, 0x1fc, 0x071, 0x1f2, 0x0f4, 0x021, 0x0e6, 0x0f7, 0x068, 0x1f8, 0x0ee, 0x022,
    0x065, 0x031, 0x002, 0x026, 0x0ed, 0x025, 0x06a, 0x1fb, 0x072, 0x1fe, 0x069, 0x02e, 0x0f6,
    0x1ff, 0x06d, 0x1f6,
];
/// What:
///     The bit length of each entry of `CODES2`,
///     81 bytes in the same order,
///     from ISO/IEC 14496-3 Table 4.A.3.
///     `u8` holds lengths from 1 to 16,
///     while its siblings `u32` and `usize` would widen the cache footprint the hot Huffman loop reads.
/// Why:
///     Table-driven decoding shifts the peeked window by this length to advance the reader,
///     so each codeword and its length must share an index.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BITS2: readonly number[] = [/* 81 lengths */];
/// ```
static BITS2: &[u8] = &[
    9, 7, 9, 8, 6, 8, 9, 8, 9, 8, 6, 7, 6, 5, 6, 7, 6, 8, 9, 7, 8, 8, 6, 8, 9, 7, 9, 8, 6, 7, 6, 5,
    6, 7, 6, 8, 6, 5, 6, 5, 3, 5, 6, 5, 6, 8, 6, 7, 6, 5, 6, 8, 6, 8, 9, 7, 9, 8, 6, 8, 8, 7, 9, 8,
    6, 7, 6, 4, 6, 8, 6, 7, 9, 7, 9, 7, 6, 8, 9, 7, 9,
];

/// What:
///     The unsigned bit patterns of AAC spectral codebook 3
///     (81 entries),
///     entry `i` paired with `BITS3[i]` in ISO/IEC 14496-3 Table 4.A.4.
///     The number is stored as a `u32` because `HuffBook` indexes 32-bit codewords;
///     its siblings `u8` and `u16` cannot hold the 16-bit codeword codebook 3 contains.
/// Why:
///     The decoder peeks one codeword of this book and compares it with these patterns,
///     so the array order must match the symbol order the standard assigns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CODES3: readonly number[] = [/* 81 codewords */];
/// ```
static CODES3: &[u32] = &[
    0x0000, 0x0009, 0x00ef, 0x000b, 0x0019, 0x00f0, 0x01eb, 0x01e6, 0x03f2, 0x000a, 0x0035, 0x01ef,
    0x0034, 0x0037, 0x01e9, 0x01ed, 0x01e7, 0x03f3, 0x01ee, 0x03ed, 0x1ffa, 0x01ec, 0x01f2, 0x07f9,
    0x07f8, 0x03f8, 0x0ff8, 0x0008, 0x0038, 0x03f6, 0x0036, 0x0075, 0x03f1, 0x03eb, 0x03ec, 0x0ff4,
    0x0018, 0x0076, 0x07f4, 0x0039, 0x0074, 0x03ef, 0x01f3, 0x01f4, 0x07f6, 0x01e8, 0x03ea, 0x1ffc,
    0x00f2, 0x01f1, 0x0ffb, 0x03f5, 0x07f3, 0x0ffc, 0x00ee, 0x03f7, 0x7ffe, 0x01f0, 0x07f5, 0x7ffd,
    0x1ffb, 0x3ffa, 0xffff, 0x00f1, 0x03f0, 0x3ffc, 0x01ea, 0x03ee, 0x3ffb, 0x0ff6, 0x0ffa, 0x7ffc,
    0x07f2, 0x0ff5, 0xfffe, 0x03f4, 0x07f7, 0x7ffb, 0x0ff7, 0x0ff9, 0x7ffa,
];
/// What:
///     The bit length of each entry of `CODES3`,
///     81 bytes in the same order,
///     from ISO/IEC 14496-3 Table 4.A.4.
///     `u8` holds lengths from 1 to 16,
///     while its siblings `u32` and `usize` would widen the cache footprint the hot Huffman loop reads.
/// Why:
///     Table-driven decoding shifts the peeked window by this length to advance the reader,
///     so each codeword and its length must share an index.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BITS3: readonly number[] = [/* 81 lengths */];
/// ```
static BITS3: &[u8] = &[
    1, 4, 8, 4, 5, 8, 9, 9, 10, 4, 6, 9, 6, 6, 9, 9, 9, 10, 9, 10, 13, 9, 9, 11, 11, 10, 12, 4, 6,
    10, 6, 7, 10, 10, 10, 12, 5, 7, 11, 6, 7, 10, 9, 9, 11, 9, 10, 13, 8, 9, 12, 10, 11, 12, 8, 10,
    15, 9, 11, 15, 13, 14, 16, 8, 10, 14, 9, 10, 14, 12, 12, 15, 11, 12, 16, 10, 11, 15, 12, 12,
    15,
];

/// What:
///     The unsigned bit patterns of AAC spectral codebook 4
///     (81 entries),
///     entry `i` paired with `BITS4[i]` in ISO/IEC 14496-3 Table 4.A.5.
///     The number is stored as a `u32` because `HuffBook` indexes 32-bit codewords;
///     its siblings `u8` and `u16` cannot hold the 16-bit codeword codebook 3 contains.
/// Why:
///     The decoder peeks one codeword of this book and compares it with these patterns,
///     so the array order must match the symbol order the standard assigns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CODES4: readonly number[] = [/* 81 codewords */];
/// ```
static CODES4: &[u32] = &[
    0x007, 0x016, 0x0f6, 0x018, 0x008, 0x0ef, 0x1ef, 0x0f3, 0x7f8, 0x019, 0x017, 0x0ed, 0x015,
    0x001, 0x0e2, 0x0f0, 0x070, 0x3f0, 0x1ee, 0x0f1, 0x7fa, 0x0ee, 0x0e4, 0x3f2, 0x7f6, 0x3ef,
    0x7fd, 0x005, 0x014, 0x0f2, 0x009, 0x004, 0x0e5, 0x0f4, 0x0e8, 0x3f4, 0x006, 0x002, 0x0e7,
    0x003, 0x000, 0x06b, 0x0e3, 0x069, 0x1f3, 0x0eb, 0x0e6, 0x3f6, 0x06e, 0x06a, 0x1f4, 0x3ec,
    0x1f0, 0x3f9, 0x0f5, 0x0ec, 0x7fb, 0x0ea, 0x06f, 0x3f7, 0x7f9, 0x3f3, 0xfff, 0x0e9, 0x06d,
    0x3f8, 0x06c, 0x068, 0x1f5, 0x3ee, 0x1f2, 0x7f4, 0x7f7, 0x3f1, 0xffe, 0x3ed, 0x1f1, 0x7f5,
    0x7fe, 0x3f5, 0x7fc,
];
/// What:
///     The bit length of each entry of `CODES4`,
///     81 bytes in the same order,
///     from ISO/IEC 14496-3 Table 4.A.5.
///     `u8` holds lengths from 1 to 16,
///     while its siblings `u32` and `usize` would widen the cache footprint the hot Huffman loop reads.
/// Why:
///     Table-driven decoding shifts the peeked window by this length to advance the reader,
///     so each codeword and its length must share an index.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BITS4: readonly number[] = [/* 81 lengths */];
/// ```
static BITS4: &[u8] = &[
    4, 5, 8, 5, 4, 8, 9, 8, 11, 5, 5, 8, 5, 4, 8, 8, 7, 10, 9, 8, 11, 8, 8, 10, 11, 10, 11, 4, 5,
    8, 4, 4, 8, 8, 8, 10, 4, 4, 8, 4, 4, 7, 8, 7, 9, 8, 8, 10, 7, 7, 9, 10, 9, 10, 8, 8, 11, 8, 7,
    10, 11, 10, 12, 8, 7, 10, 7, 7, 9, 10, 9, 11, 11, 10, 12, 10, 9, 11, 11, 10, 11,
];

/// What:
///     The unsigned bit patterns of AAC spectral codebook 5
///     (81 entries),
///     entry `i` paired with `BITS5[i]` in ISO/IEC 14496-3 Table 4.A.6.
///     The number is stored as a `u32` because `HuffBook` indexes 32-bit codewords;
///     its siblings `u8` and `u16` cannot hold the 16-bit codeword codebook 3 contains.
/// Why:
///     The decoder peeks one codeword of this book and compares it with these patterns,
///     so the array order must match the symbol order the standard assigns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CODES5: readonly number[] = [/* 81 codewords */];
/// ```
static CODES5: &[u32] = &[
    0x1fff, 0x0ff7, 0x07f4, 0x07e8, 0x03f1, 0x07ee, 0x07f9, 0x0ff8, 0x1ffd, 0x0ffd, 0x07f1, 0x03e8,
    0x01e8, 0x00f0, 0x01ec, 0x03ee, 0x07f2, 0x0ffa, 0x0ff4, 0x03ef, 0x01f2, 0x00e8, 0x0070, 0x00ec,
    0x01f0, 0x03ea, 0x07f3, 0x07eb, 0x01eb, 0x00ea, 0x001a, 0x0008, 0x0019, 0x00ee, 0x01ef, 0x07ed,
    0x03f0, 0x00f2, 0x0073, 0x000b, 0x0000, 0x000a, 0x0071, 0x00f3, 0x07e9, 0x07ef, 0x01ee, 0x00ef,
    0x0018, 0x0009, 0x001b, 0x00eb, 0x01e9, 0x07ec, 0x07f6, 0x03eb, 0x01f3, 0x00ed, 0x0072, 0x00e9,
    0x01f1, 0x03ed, 0x07f7, 0x0ff6, 0x07f0, 0x03e9, 0x01ed, 0x00f1, 0x01ea, 0x03ec, 0x07f8, 0x0ff9,
    0x1ffc, 0x0ffc, 0x0ff5, 0x07ea, 0x03f3, 0x03f2, 0x07f5, 0x0ffb, 0x1ffe,
];
/// What:
///     The bit length of each entry of `CODES5`,
///     81 bytes in the same order,
///     from ISO/IEC 14496-3 Table 4.A.6.
///     `u8` holds lengths from 1 to 16,
///     while its siblings `u32` and `usize` would widen the cache footprint the hot Huffman loop reads.
/// Why:
///     Table-driven decoding shifts the peeked window by this length to advance the reader,
///     so each codeword and its length must share an index.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BITS5: readonly number[] = [/* 81 lengths */];
/// ```
static BITS5: &[u8] = &[
    13, 12, 11, 11, 10, 11, 11, 12, 13, 12, 11, 10, 9, 8, 9, 10, 11, 12, 12, 10, 9, 8, 7, 8, 9, 10,
    11, 11, 9, 8, 5, 4, 5, 8, 9, 11, 10, 8, 7, 4, 1, 4, 7, 8, 11, 11, 9, 8, 5, 4, 5, 8, 9, 11, 11,
    10, 9, 8, 7, 8, 9, 10, 11, 12, 11, 10, 9, 8, 9, 10, 11, 12, 13, 12, 12, 11, 10, 10, 11, 12, 13,
];

/// What:
///     The unsigned bit patterns of AAC spectral codebook 6
///     (81 entries),
///     entry `i` paired with `BITS6[i]` in ISO/IEC 14496-3 Table 4.A.7.
///     The number is stored as a `u32` because `HuffBook` indexes 32-bit codewords;
///     its siblings `u8` and `u16` cannot hold the 16-bit codeword codebook 3 contains.
/// Why:
///     The decoder peeks one codeword of this book and compares it with these patterns,
///     so the array order must match the symbol order the standard assigns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CODES6: readonly number[] = [/* 81 codewords */];
/// ```
static CODES6: &[u32] = &[
    0x7fe, 0x3fd, 0x1f1, 0x1eb, 0x1f4, 0x1ea, 0x1f0, 0x3fc, 0x7fd, 0x3f6, 0x1e5, 0x0ea, 0x06c,
    0x071, 0x068, 0x0f0, 0x1e6, 0x3f7, 0x1f3, 0x0ef, 0x032, 0x027, 0x028, 0x026, 0x031, 0x0eb,
    0x1f7, 0x1e8, 0x06f, 0x02e, 0x008, 0x004, 0x006, 0x029, 0x06b, 0x1ee, 0x1ef, 0x072, 0x02d,
    0x002, 0x000, 0x003, 0x02f, 0x073, 0x1fa, 0x1e7, 0x06e, 0x02b, 0x007, 0x001, 0x005, 0x02c,
    0x06d, 0x1ec, 0x1f9, 0x0ee, 0x030, 0x024, 0x02a, 0x025, 0x033, 0x0ec, 0x1f2, 0x3f8, 0x1e4,
    0x0ed, 0x06a, 0x070, 0x069, 0x074, 0x0f1, 0x3fa, 0x7ff, 0x3f9, 0x1f6, 0x1ed, 0x1f8, 0x1e9,
    0x1f5, 0x3fb, 0x7fc,
];
/// What:
///     The bit length of each entry of `CODES6`,
///     81 bytes in the same order,
///     from ISO/IEC 14496-3 Table 4.A.7.
///     `u8` holds lengths from 1 to 16,
///     while its siblings `u32` and `usize` would widen the cache footprint the hot Huffman loop reads.
/// Why:
///     Table-driven decoding shifts the peeked window by this length to advance the reader,
///     so each codeword and its length must share an index.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BITS6: readonly number[] = [/* 81 lengths */];
/// ```
static BITS6: &[u8] = &[
    11, 10, 9, 9, 9, 9, 9, 10, 11, 10, 9, 8, 7, 7, 7, 8, 9, 10, 9, 8, 6, 6, 6, 6, 6, 8, 9, 9, 7, 6,
    4, 4, 4, 6, 7, 9, 9, 7, 6, 4, 4, 4, 6, 7, 9, 9, 7, 6, 4, 4, 4, 6, 7, 9, 9, 8, 6, 6, 6, 6, 6, 8,
    9, 10, 9, 8, 7, 7, 7, 7, 8, 10, 11, 10, 9, 9, 9, 9, 9, 10, 11,
];

/// What:
///     The unsigned bit patterns of AAC spectral codebook 7
///     (64 entries),
///     entry `i` paired with `BITS7[i]` in ISO/IEC 14496-3 Table 4.A.8.
///     The number is stored as a `u32` because `HuffBook` indexes 32-bit codewords;
///     its siblings `u8` and `u16` cannot hold the 16-bit codeword codebook 3 contains.
/// Why:
///     The decoder peeks one codeword of this book and compares it with these patterns,
///     so the array order must match the symbol order the standard assigns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CODES7: readonly number[] = [/* 64 codewords */];
/// ```
static CODES7: &[u32] = &[
    0x000, 0x005, 0x037, 0x074, 0x0f2, 0x1eb, 0x3ed, 0x7f7, 0x004, 0x00c, 0x035, 0x071, 0x0ec,
    0x0ee, 0x1ee, 0x1f5, 0x036, 0x034, 0x072, 0x0ea, 0x0f1, 0x1e9, 0x1f3, 0x3f5, 0x073, 0x070,
    0x0eb, 0x0f0, 0x1f1, 0x1f0, 0x3ec, 0x3fa, 0x0f3, 0x0ed, 0x1e8, 0x1ef, 0x3ef, 0x3f1, 0x3f9,
    0x7fb, 0x1ed, 0x0ef, 0x1ea, 0x1f2, 0x3f3, 0x3f8, 0x7f9, 0x7fc, 0x3ee, 0x1ec, 0x1f4, 0x3f4,
    0x3f7, 0x7f8, 0xffd, 0xffe, 0x7f6, 0x3f0, 0x3f2, 0x3f6, 0x7fa, 0x7fd, 0xffc, 0xfff,
];
/// What:
///     The bit length of each entry of `CODES7`,
///     64 bytes in the same order,
///     from ISO/IEC 14496-3 Table 4.A.8.
///     `u8` holds lengths from 1 to 16,
///     while its siblings `u32` and `usize` would widen the cache footprint the hot Huffman loop reads.
/// Why:
///     Table-driven decoding shifts the peeked window by this length to advance the reader,
///     so each codeword and its length must share an index.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BITS7: readonly number[] = [/* 64 lengths */];
/// ```
static BITS7: &[u8] = &[
    1, 3, 6, 7, 8, 9, 10, 11, 3, 4, 6, 7, 8, 8, 9, 9, 6, 6, 7, 8, 8, 9, 9, 10, 7, 7, 8, 8, 9, 9,
    10, 10, 8, 8, 9, 9, 10, 10, 10, 11, 9, 8, 9, 9, 10, 10, 11, 11, 10, 9, 9, 10, 10, 11, 12, 12,
    11, 10, 10, 10, 11, 11, 12, 12,
];

/// What:
///     The unsigned bit patterns of AAC spectral codebook 8
///     (64 entries),
///     entry `i` paired with `BITS8[i]` in ISO/IEC 14496-3 Table 4.A.9.
///     The number is stored as a `u32` because `HuffBook` indexes 32-bit codewords;
///     its siblings `u8` and `u16` cannot hold the 16-bit codeword codebook 3 contains.
/// Why:
///     The decoder peeks one codeword of this book and compares it with these patterns,
///     so the array order must match the symbol order the standard assigns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CODES8: readonly number[] = [/* 64 codewords */];
/// ```
static CODES8: &[u32] = &[
    0x00e, 0x005, 0x010, 0x030, 0x06f, 0x0f1, 0x1fa, 0x3fe, 0x003, 0x000, 0x004, 0x012, 0x02c,
    0x06a, 0x075, 0x0f8, 0x00f, 0x002, 0x006, 0x014, 0x02e, 0x069, 0x072, 0x0f5, 0x02f, 0x011,
    0x013, 0x02a, 0x032, 0x06c, 0x0ec, 0x0fa, 0x071, 0x02b, 0x02d, 0x031, 0x06d, 0x070, 0x0f2,
    0x1f9, 0x0ef, 0x068, 0x033, 0x06b, 0x06e, 0x0ee, 0x0f9, 0x3fc, 0x1f8, 0x074, 0x073, 0x0ed,
    0x0f0, 0x0f6, 0x1f6, 0x1fd, 0x3fd, 0x0f3, 0x0f4, 0x0f7, 0x1f7, 0x1fb, 0x1fc, 0x3ff,
];
/// What:
///     The bit length of each entry of `CODES8`,
///     64 bytes in the same order,
///     from ISO/IEC 14496-3 Table 4.A.9.
///     `u8` holds lengths from 1 to 16,
///     while its siblings `u32` and `usize` would widen the cache footprint the hot Huffman loop reads.
/// Why:
///     Table-driven decoding shifts the peeked window by this length to advance the reader,
///     so each codeword and its length must share an index.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BITS8: readonly number[] = [/* 64 lengths */];
/// ```
static BITS8: &[u8] = &[
    5, 4, 5, 6, 7, 8, 9, 10, 4, 3, 4, 5, 6, 7, 7, 8, 5, 4, 4, 5, 6, 7, 7, 8, 6, 5, 5, 6, 6, 7, 8,
    8, 7, 6, 6, 6, 7, 7, 8, 9, 8, 7, 6, 7, 7, 8, 8, 10, 9, 7, 7, 8, 8, 8, 9, 9, 10, 8, 8, 8, 9, 9,
    9, 10,
];

/// What:
///     The unsigned bit patterns of AAC spectral codebook 9
///     (169 entries),
///     entry `i` paired with `BITS9[i]` in ISO/IEC 14496-3 Table 4.A.10.
///     The number is stored as a `u32` because `HuffBook` indexes 32-bit codewords;
///     its siblings `u8` and `u16` cannot hold the 16-bit codeword codebook 3 contains.
/// Why:
///     The decoder peeks one codeword of this book and compares it with these patterns,
///     so the array order must match the symbol order the standard assigns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CODES9: readonly number[] = [/* 169 codewords */];
/// ```
static CODES9: &[u32] = &[
    0x0000, 0x0005, 0x0037, 0x00e7, 0x01de, 0x03ce, 0x03d9, 0x07c8, 0x07cd, 0x0fc8, 0x0fdd, 0x1fe4,
    0x1fec, 0x0004, 0x000c, 0x0035, 0x0072, 0x00ea, 0x00ed, 0x01e2, 0x03d1, 0x03d3, 0x03e0, 0x07d8,
    0x0fcf, 0x0fd5, 0x0036, 0x0034, 0x0071, 0x00e8, 0x00ec, 0x01e1, 0x03cf, 0x03dd, 0x03db, 0x07d0,
    0x0fc7, 0x0fd4, 0x0fe4, 0x00e6, 0x0070, 0x00e9, 0x01dd, 0x01e3, 0x03d2, 0x03dc, 0x07cc, 0x07ca,
    0x07de, 0x0fd8, 0x0fea, 0x1fdb, 0x01df, 0x00eb, 0x01dc, 0x01e6, 0x03d5, 0x03de, 0x07cb, 0x07dd,
    0x07dc, 0x0fcd, 0x0fe2, 0x0fe7, 0x1fe1, 0x03d0, 0x01e0, 0x01e4, 0x03d6, 0x07c5, 0x07d1, 0x07db,
    0x0fd2, 0x07e0, 0x0fd9, 0x0feb, 0x1fe3, 0x1fe9, 0x07c4, 0x01e5, 0x03d7, 0x07c6, 0x07cf, 0x07da,
    0x0fcb, 0x0fda, 0x0fe3, 0x0fe9, 0x1fe6, 0x1ff3, 0x1ff7, 0x07d3, 0x03d8, 0x03e1, 0x07d4, 0x07d9,
    0x0fd3, 0x0fde, 0x1fdd, 0x1fd9, 0x1fe2, 0x1fea, 0x1ff1, 0x1ff6, 0x07d2, 0x03d4, 0x03da, 0x07c7,
    0x07d7, 0x07e2, 0x0fce, 0x0fdb, 0x1fd8, 0x1fee, 0x3ff0, 0x1ff4, 0x3ff2, 0x07e1, 0x03df, 0x07c9,
    0x07d6, 0x0fca, 0x0fd0, 0x0fe5, 0x0fe6, 0x1feb, 0x1fef, 0x3ff3, 0x3ff4, 0x3ff5, 0x0fe0, 0x07ce,
    0x07d5, 0x0fc6, 0x0fd1, 0x0fe1, 0x1fe0, 0x1fe8, 0x1ff0, 0x3ff1, 0x3ff8, 0x3ff6, 0x7ffc, 0x0fe8,
    0x07df, 0x0fc9, 0x0fd7, 0x0fdc, 0x1fdc, 0x1fdf, 0x1fed, 0x1ff5, 0x3ff9, 0x3ffb, 0x7ffd, 0x7ffe,
    0x1fe7, 0x0fcc, 0x0fd6, 0x0fdf, 0x1fde, 0x1fda, 0x1fe5, 0x1ff2, 0x3ffa, 0x3ff7, 0x3ffc, 0x3ffd,
    0x7fff,
];
/// What:
///     The bit length of each entry of `CODES9`,
///     169 bytes in the same order,
///     from ISO/IEC 14496-3 Table 4.A.10.
///     `u8` holds lengths from 1 to 16,
///     while its siblings `u32` and `usize` would widen the cache footprint the hot Huffman loop reads.
/// Why:
///     Table-driven decoding shifts the peeked window by this length to advance the reader,
///     so each codeword and its length must share an index.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BITS9: readonly number[] = [/* 169 lengths */];
/// ```
static BITS9: &[u8] = &[
    1, 3, 6, 8, 9, 10, 10, 11, 11, 12, 12, 13, 13, 3, 4, 6, 7, 8, 8, 9, 10, 10, 10, 11, 12, 12, 6,
    6, 7, 8, 8, 9, 10, 10, 10, 11, 12, 12, 12, 8, 7, 8, 9, 9, 10, 10, 11, 11, 11, 12, 12, 13, 9, 8,
    9, 9, 10, 10, 11, 11, 11, 12, 12, 12, 13, 10, 9, 9, 10, 11, 11, 11, 12, 11, 12, 12, 13, 13, 11,
    9, 10, 11, 11, 11, 12, 12, 12, 12, 13, 13, 13, 11, 10, 10, 11, 11, 12, 12, 13, 13, 13, 13, 13,
    13, 11, 10, 10, 11, 11, 11, 12, 12, 13, 13, 14, 13, 14, 11, 10, 11, 11, 12, 12, 12, 12, 13, 13,
    14, 14, 14, 12, 11, 11, 12, 12, 12, 13, 13, 13, 14, 14, 14, 15, 12, 11, 12, 12, 12, 13, 13, 13,
    13, 14, 14, 15, 15, 13, 12, 12, 12, 13, 13, 13, 13, 14, 14, 14, 14, 15,
];

/// What:
///     The unsigned bit patterns of AAC spectral codebook 10
///     (169 entries),
///     entry `i` paired with `BITS10[i]` in ISO/IEC 14496-3 Table 4.A.11.
///     The number is stored as a `u32` because `HuffBook` indexes 32-bit codewords;
///     its siblings `u8` and `u16` cannot hold the 16-bit codeword codebook 3 contains.
/// Why:
///     The decoder peeks one codeword of this book and compares it with these patterns,
///     so the array order must match the symbol order the standard assigns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CODES10: readonly number[] = [/* 169 codewords */];
/// ```
static CODES10: &[u32] = &[
    0x022, 0x008, 0x01d, 0x026, 0x05f, 0x0d3, 0x1cf, 0x3d0, 0x3d7, 0x3ed, 0x7f0, 0x7f6, 0xffd,
    0x007, 0x000, 0x001, 0x009, 0x020, 0x054, 0x060, 0x0d5, 0x0dc, 0x1d4, 0x3cd, 0x3de, 0x7e7,
    0x01c, 0x002, 0x006, 0x00c, 0x01e, 0x028, 0x05b, 0x0cd, 0x0d9, 0x1ce, 0x1dc, 0x3d9, 0x3f1,
    0x025, 0x00b, 0x00a, 0x00d, 0x024, 0x057, 0x061, 0x0cc, 0x0dd, 0x1cc, 0x1de, 0x3d3, 0x3e7,
    0x05d, 0x021, 0x01f, 0x023, 0x027, 0x059, 0x064, 0x0d8, 0x0df, 0x1d2, 0x1e2, 0x3dd, 0x3ee,
    0x0d1, 0x055, 0x029, 0x056, 0x058, 0x062, 0x0ce, 0x0e0, 0x0e2, 0x1da, 0x3d4, 0x3e3, 0x7eb,
    0x1c9, 0x05e, 0x05a, 0x05c, 0x063, 0x0ca, 0x0da, 0x1c7, 0x1ca, 0x1e0, 0x3db, 0x3e8, 0x7ec,
    0x1e3, 0x0d2, 0x0cb, 0x0d0, 0x0d7, 0x0db, 0x1c6, 0x1d5, 0x1d8, 0x3ca, 0x3da, 0x7ea, 0x7f1,
    0x1e1, 0x0d4, 0x0cf, 0x0d6, 0x0de, 0x0e1, 0x1d0, 0x1d6, 0x3d1, 0x3d5, 0x3f2, 0x7ee, 0x7fb,
    0x3e9, 0x1cd, 0x1c8, 0x1cb, 0x1d1, 0x1d7, 0x1df, 0x3cf, 0x3e0, 0x3ef, 0x7e6, 0x7f8, 0xffa,
    0x3eb, 0x1dd, 0x1d3, 0x1d9, 0x1db, 0x3d2, 0x3cc, 0x3dc, 0x3ea, 0x7ed, 0x7f3, 0x7f9, 0xff9,
    0x7f2, 0x3ce, 0x1e4, 0x3cb, 0x3d8, 0x3d6, 0x3e2, 0x3e5, 0x7e8, 0x7f4, 0x7f5, 0x7f7, 0xffb,
    0x7fa, 0x3ec, 0x3df, 0x3e1, 0x3e4, 0x3e6, 0x3f0, 0x7e9, 0x7ef, 0xff8, 0xffe, 0xffc, 0xfff,
];
/// What:
///     The bit length of each entry of `CODES10`,
///     169 bytes in the same order,
///     from ISO/IEC 14496-3 Table 4.A.11.
///     `u8` holds lengths from 1 to 16,
///     while its siblings `u32` and `usize` would widen the cache footprint the hot Huffman loop reads.
/// Why:
///     Table-driven decoding shifts the peeked window by this length to advance the reader,
///     so each codeword and its length must share an index.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BITS10: readonly number[] = [/* 169 lengths */];
/// ```
static BITS10: &[u8] = &[
    6, 5, 6, 6, 7, 8, 9, 10, 10, 10, 11, 11, 12, 5, 4, 4, 5, 6, 7, 7, 8, 8, 9, 10, 10, 11, 6, 4, 5,
    5, 6, 6, 7, 8, 8, 9, 9, 10, 10, 6, 5, 5, 5, 6, 7, 7, 8, 8, 9, 9, 10, 10, 7, 6, 6, 6, 6, 7, 7,
    8, 8, 9, 9, 10, 10, 8, 7, 6, 7, 7, 7, 8, 8, 8, 9, 10, 10, 11, 9, 7, 7, 7, 7, 8, 8, 9, 9, 9, 10,
    10, 11, 9, 8, 8, 8, 8, 8, 9, 9, 9, 10, 10, 11, 11, 9, 8, 8, 8, 8, 8, 9, 9, 10, 10, 10, 11, 11,
    10, 9, 9, 9, 9, 9, 9, 10, 10, 10, 11, 11, 12, 10, 9, 9, 9, 9, 10, 10, 10, 10, 11, 11, 11, 12,
    11, 10, 9, 10, 10, 10, 10, 10, 11, 11, 11, 11, 12, 11, 10, 10, 10, 10, 10, 10, 11, 11, 12, 12,
    12, 12,
];

/// What:
///     The unsigned bit patterns of AAC spectral codebook 11
///     (289 entries),
///     entry `i` paired with `BITS11[i]` in ISO/IEC 14496-3 Table 4.A.12.
///     The number is stored as a `u32` because `HuffBook` indexes 32-bit codewords;
///     its siblings `u8` and `u16` cannot hold the 16-bit codeword codebook 3 contains.
/// Why:
///     The decoder peeks one codeword of this book and compares it with these patterns,
///     so the array order must match the symbol order the standard assigns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CODES11: readonly number[] = [/* 289 codewords */];
/// ```
static CODES11: &[u32] = &[
    0x000, 0x006, 0x019, 0x03d, 0x09c, 0x0c6, 0x1a7, 0x390, 0x3c2, 0x3df, 0x7e6, 0x7f3, 0xffb,
    0x7ec, 0xffa, 0xffe, 0x38e, 0x005, 0x001, 0x008, 0x014, 0x037, 0x042, 0x092, 0x0af, 0x191,
    0x1a5, 0x1b5, 0x39e, 0x3c0, 0x3a2, 0x3cd, 0x7d6, 0x0ae, 0x017, 0x007, 0x009, 0x018, 0x039,
    0x040, 0x08e, 0x0a3, 0x0b8, 0x199, 0x1ac, 0x1c1, 0x3b1, 0x396, 0x3be, 0x3ca, 0x09d, 0x03c,
    0x015, 0x016, 0x01a, 0x03b, 0x044, 0x091, 0x0a5, 0x0be, 0x196, 0x1ae, 0x1b9, 0x3a1, 0x391,
    0x3a5, 0x3d5, 0x094, 0x09a, 0x036, 0x038, 0x03a, 0x041, 0x08c, 0x09b, 0x0b0, 0x0c3, 0x19e,
    0x1ab, 0x1bc, 0x39f, 0x38f, 0x3a9, 0x3cf, 0x093, 0x0bf, 0x03e, 0x03f, 0x043, 0x045, 0x09e,
    0x0a7, 0x0b9, 0x194, 0x1a2, 0x1ba, 0x1c3, 0x3a6, 0x3a7, 0x3bb, 0x3d4, 0x09f, 0x1a0, 0x08f,
    0x08d, 0x090, 0x098, 0x0a6, 0x0b6, 0x0c4, 0x19f, 0x1af, 0x1bf, 0x399, 0x3bf, 0x3b4, 0x3c9,
    0x3e7, 0x0a8, 0x1b6, 0x0ab, 0x0a4, 0x0aa, 0x0b2, 0x0c2, 0x0c5, 0x198, 0x1a4, 0x1b8, 0x38c,
    0x3a4, 0x3c4, 0x3c6, 0x3dd, 0x3e8, 0x0ad, 0x3af, 0x192, 0x0bd, 0x0bc, 0x18e, 0x197, 0x19a,
    0x1a3, 0x1b1, 0x38d, 0x398, 0x3b7, 0x3d3, 0x3d1, 0x3db, 0x7dd, 0x0b4, 0x3de, 0x1a9, 0x19b,
    0x19c, 0x1a1, 0x1aa, 0x1ad, 0x1b3, 0x38b, 0x3b2, 0x3b8, 0x3ce, 0x3e1, 0x3e0, 0x7d2, 0x7e5,
    0x0b7, 0x7e3, 0x1bb, 0x1a8, 0x1a6, 0x1b0, 0x1b2, 0x1b7, 0x39b, 0x39a, 0x3ba, 0x3b5, 0x3d6,
    0x7d7, 0x3e4, 0x7d8, 0x7ea, 0x0ba, 0x7e8, 0x3a0, 0x1bd, 0x1b4, 0x38a, 0x1c4, 0x392, 0x3aa,
    0x3b0, 0x3bc, 0x3d7, 0x7d4, 0x7dc, 0x7db, 0x7d5, 0x7f0, 0x0c1, 0x7fb, 0x3c8, 0x3a3, 0x395,
    0x39d, 0x3ac, 0x3ae, 0x3c5, 0x3d8, 0x3e2, 0x3e6, 0x7e4, 0x7e7, 0x7e0, 0x7e9, 0x7f7, 0x190,
    0x7f2, 0x393, 0x1be, 0x1c0, 0x394, 0x397, 0x3ad, 0x3c3, 0x3c1, 0x3d2, 0x7da, 0x7d9, 0x7df,
    0x7eb, 0x7f4, 0x7fa, 0x195, 0x7f8, 0x3bd, 0x39c, 0x3ab, 0x3a8, 0x3b3, 0x3b9, 0x3d0, 0x3e3,
    0x3e5, 0x7e2, 0x7de, 0x7ed, 0x7f1, 0x7f9, 0x7fc, 0x193, 0xffd, 0x3dc, 0x3b6, 0x3c7, 0x3cc,
    0x3cb, 0x3d9, 0x3da, 0x7d3, 0x7e1, 0x7ee, 0x7ef, 0x7f5, 0x7f6, 0xffc, 0xfff, 0x19d, 0x1c2,
    0x0b5, 0x0a1, 0x096, 0x097, 0x095, 0x099, 0x0a0, 0x0a2, 0x0ac, 0x0a9, 0x0b1, 0x0b3, 0x0bb,
    0x0c0, 0x18f, 0x004,
];
/// What:
///     The bit length of each entry of `CODES11`,
///     289 bytes in the same order,
///     from ISO/IEC 14496-3 Table 4.A.12.
///     `u8` holds lengths from 1 to 16,
///     while its siblings `u32` and `usize` would widen the cache footprint the hot Huffman loop reads.
/// Why:
///     Table-driven decoding shifts the peeked window by this length to advance the reader,
///     so each codeword and its length must share an index.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BITS11: readonly number[] = [/* 289 lengths */];
/// ```
static BITS11: &[u8] = &[
    4, 5, 6, 7, 8, 8, 9, 10, 10, 10, 11, 11, 12, 11, 12, 12, 10, 5, 4, 5, 6, 7, 7, 8, 8, 9, 9, 9,
    10, 10, 10, 10, 11, 8, 6, 5, 5, 6, 7, 7, 8, 8, 8, 9, 9, 9, 10, 10, 10, 10, 8, 7, 6, 6, 6, 7, 7,
    8, 8, 8, 9, 9, 9, 10, 10, 10, 10, 8, 8, 7, 7, 7, 7, 8, 8, 8, 8, 9, 9, 9, 10, 10, 10, 10, 8, 8,
    7, 7, 7, 7, 8, 8, 8, 9, 9, 9, 9, 10, 10, 10, 10, 8, 9, 8, 8, 8, 8, 8, 8, 8, 9, 9, 9, 10, 10,
    10, 10, 10, 8, 9, 8, 8, 8, 8, 8, 8, 9, 9, 9, 10, 10, 10, 10, 10, 10, 8, 10, 9, 8, 8, 9, 9, 9,
    9, 9, 10, 10, 10, 10, 10, 10, 11, 8, 10, 9, 9, 9, 9, 9, 9, 9, 10, 10, 10, 10, 10, 10, 11, 11,
    8, 11, 9, 9, 9, 9, 9, 9, 10, 10, 10, 10, 10, 11, 10, 11, 11, 8, 11, 10, 9, 9, 10, 9, 10, 10,
    10, 10, 10, 11, 11, 11, 11, 11, 8, 11, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 11, 11, 11, 11,
    11, 9, 11, 10, 9, 9, 10, 10, 10, 10, 10, 10, 11, 11, 11, 11, 11, 11, 9, 11, 10, 10, 10, 10, 10,
    10, 10, 10, 10, 11, 11, 11, 11, 11, 11, 9, 12, 10, 10, 10, 10, 10, 10, 10, 11, 11, 11, 11, 11,
    11, 12, 12, 9, 9, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 9, 5,
];

/// What:
///     The codewords of the AAC differential scalefactor Huffman book,
///     121 entries from ISO/IEC 14496-3 Table 4.A.13.
///     Each symbol is a pair of differential scalefactor values,
///     and `u32` is the type `HuffBook` expects;
///     its siblings `u8` and `u16` would truncate the 19-bit codewords.
/// Why:
///     Scalefactors are delta-coded between bands with this book,
///     so every band's scale factor depends on decoding these codewords in order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SF_CODES: readonly number[] = [/* 121 codewords */];
/// ```
static SF_CODES: &[u32] = &[
    0x3ffe8, 0x3ffe6, 0x3ffe7, 0x3ffe5, 0x7fff5, 0x7fff1, 0x7ffed, 0x7fff6, 0x7ffee, 0x7ffef,
    0x7fff0, 0x7fffc, 0x7fffd, 0x7ffff, 0x7fffe, 0x7fff7, 0x7fff8, 0x7fffb, 0x7fff9, 0x3ffe4,
    0x7fffa, 0x3ffe3, 0x1ffef, 0x1fff0, 0x0fff5, 0x1ffee, 0x0fff2, 0x0fff3, 0x0fff4, 0x0fff1,
    0x07ff6, 0x07ff7, 0x03ff9, 0x03ff5, 0x03ff7, 0x03ff3, 0x03ff6, 0x03ff2, 0x01ff7, 0x01ff5,
    0x00ff9, 0x00ff7, 0x00ff6, 0x007f9, 0x00ff4, 0x007f8, 0x003f9, 0x003f7, 0x003f5, 0x001f8,
    0x001f7, 0x000fa, 0x000f8, 0x000f6, 0x00079, 0x0003a, 0x00038, 0x0001a, 0x0000b, 0x00004,
    0x00000, 0x0000a, 0x0000c, 0x0001b, 0x00039, 0x0003b, 0x00078, 0x0007a, 0x000f7, 0x000f9,
    0x001f6, 0x001f9, 0x003f4, 0x003f6, 0x003f8, 0x007f5, 0x007f4, 0x007f6, 0x007f7, 0x00ff5,
    0x00ff8, 0x01ff4, 0x01ff6, 0x01ff8, 0x03ff8, 0x03ff4, 0x0fff0, 0x07ff4, 0x0fff6, 0x07ff5,
    0x3ffe2, 0x7ffd9, 0x7ffda, 0x7ffdb, 0x7ffdc, 0x7ffdd, 0x7ffde, 0x7ffd8, 0x7ffd2, 0x7ffd3,
    0x7ffd4, 0x7ffd5, 0x7ffd6, 0x7fff2, 0x7ffdf, 0x7ffe7, 0x7ffe8, 0x7ffe9, 0x7ffea, 0x7ffeb,
    0x7ffe6, 0x7ffe0, 0x7ffe1, 0x7ffe2, 0x7ffe3, 0x7ffe4, 0x7ffe5, 0x7ffd7, 0x7ffec, 0x7fff4,
    0x7fff3,
];
/// What:
///     The bit length of each entry of `SF_CODES`,
///     121 bytes in the same order,
///     from ISO/IEC 14496-3 Table 4.A.13.
///     `u8` holds lengths up to 19,
///     while `u32` would waste cache.
/// Why:
///     The scalefactor decoder shifts by this length after reading each difference,
///     and one index must find both the codeword and its length.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SF_BITS: readonly number[] = [/* 121 lengths */];
/// ```
static SF_BITS: &[u8] = &[
    18, 18, 18, 18, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 18, 19, 18, 17, 17,
    16, 17, 16, 16, 16, 16, 15, 15, 14, 14, 14, 14, 14, 14, 13, 13, 12, 12, 12, 11, 12, 11, 10, 10,
    10, 9, 9, 8, 8, 8, 7, 6, 6, 5, 4, 3, 1, 4, 4, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 10, 11, 11,
    11, 11, 12, 12, 13, 13, 13, 14, 14, 16, 15, 16, 15, 18, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19,
    19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19,
];

/// What:
///     `SPECTRAL_BOOKS` holds the twelve spectral book numbers 0 through 11,
///     where index 0 is an empty book for the ZERO codebook that carries no bits,
///     and indices 1 through 11 are `CODESn`/`BITS n` pairs.
///     A fixed array `[HuffBook; 12]` is chosen over a `Vec<HuffBook>`
///     because the count is known from the standard and never changes;
///     its sibling `HashMap<u8, HuffBook>` would add hashing to every lookup.
/// Why:
///     The bitstream names a codebook by its four-bit selection number,
///     so one indexed lookup returns the decoder for that band.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const SPECTRAL_BOOKS: readonly HuffBook[] = [
///   { codewords: [], bitLengths: [] }, /* codebook 0 is empty */
///   /* ... codebooks 1 to 11 ... */
/// ];
/// ```
pub static SPECTRAL_BOOKS: [HuffBook; 12] = [
    HuffBook::new(&[], &[]),
    HuffBook::new(CODES1, BITS1),
    HuffBook::new(CODES2, BITS2),
    HuffBook::new(CODES3, BITS3),
    HuffBook::new(CODES4, BITS4),
    HuffBook::new(CODES5, BITS5),
    HuffBook::new(CODES6, BITS6),
    HuffBook::new(CODES7, BITS7),
    HuffBook::new(CODES8, BITS8),
    HuffBook::new(CODES9, BITS9),
    HuffBook::new(CODES10, BITS10),
    HuffBook::new(CODES11, BITS11),
];

/// The scalefactor codebook (differential scalefactor Huffman).
/// What:
///     The single scalefactor Huffman book built from `SF_CODES` and `SF_BITS`.
///     It is a `static` value because it lives for the whole program and is never rebuilt;
/// the sibling `const` would copy the whole book into each use,
/// and a lazily built `OnceLock` would add a runtime check.
/// Why:
///     Scalefactor decoding happens in every channel of every frame,
///     so the book is built once at compile time and read by reference.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const SCALEFACTOR_BOOK: HuffBook = { codewords: SF_CODES, bitLengths: SF_BITS };
/// ```
pub static SCALEFACTOR_BOOK: HuffBook = HuffBook::new(SF_CODES, SF_BITS);

/// Spectral codebook for codebook number `cb` (1..=11).
/// What:
///     `spectral_book(cb)` returns the Huffman book for the AAC spectral codebook number `cb` (1 through 11),
///     quoting the fixed `SPECTRAL_BOOKS` array.
///     `cb` is a `u8` because the bitstream field is four bits wide,
///     and the returned reference borrows the static table for the program's life;
/// the sibling return `HuffBook` by value would copy two slice descriptors and cannot fail-fast in the same way.
/// Why:
///     The spectral decoder passes a band's codebook number and needs the
///     table for that band without knowing which book variant it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function spectralBook(cb: number): HuffBook {
///   return SPECTRAL_BOOKS[cb];
/// }
/// ```
pub fn spectral_book(cb: u8) -> &'static HuffBook {
    // What:     `&SPECTRAL_BOOKS[cb as usize]` borrows the static book at the index the `u8` codebook number names; `as usize` widens the small count for slice indexing.
    // Why:      The caller only reads the table, and the array lives for the whole program, so a shared reference avoids copying it.
    // Gotcha:   The cast trusts `cb` to be within the twelve entries; callers reach this only after the codebook field was checked.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return SPECTRAL_BOOKS[cb];
    // ```
    return &SPECTRAL_BOOKS[cb as usize];
}

/// What:
///     The unit tests for this file's tables or parser.
/// Why:
///     They check the fixed standard data and parser rules in isolation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// describe('module tests', () => { /* tests */ });
/// ```
/// What:
///     The unit tests for this file live in its own sidecar file `tables_tests.rs`.
/// Why:
///     The linter asks unit tests to stay out of the source file so only decoder code lives here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { describe, expect, it } from 'vitest';
/// describe('tables', () => { /* tests */ });
/// ```
#[cfg(test)]
#[path = "tables_tests.rs"]
mod tests;
