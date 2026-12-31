//! What:
//!     Tests for the Huffman decoder in `huffman.rs` and its split files.
//!     They check the two-level codebook lookup against the bit-by-bit scan on every codeword of every ISO book,
//!     check every ISO book is complete and prefix-free,
//!     decode hand-written pair and quad examples,
//!     and compare both fused dequantizing paths and the fast table decoder against their reference implementations.
//!     For example the hand-written pair test feeds `000` plus sign bits `10` and expects `(-1, +1)`.
//! Why:
//!     Huffman decoding runs on every frame and its lookup tables are optimisations over a simple definition;
//!     sweeping every codeword and tens of thousands of random granules proves the fast paths stay bit-identical.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('MP3 Huffman decoder', () => {
//!   it('matches the bit-by-bit scan on every codeword');
//!   it('matches the reference decoder on random granules');
//! });
//! ```

    /// What:
    ///     `super::*` brings the Huffman module's re-exported functions and types into scope.
    /// Why:
    ///     The tests call both public entry points and the module's test-visible helpers.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// import * as huffman from './huffman.ts';
    /// ```
    use super::*;
    /// What:
    ///     `BitReader` is the slow MSB-first bit cursor used to feed hand-written bit patterns to the reference readers.
    ///     Its sibling `BitWriter` below packs test tokens into bytes.
    /// Why:
    ///     The tests compare a reader at the same bit position for the fast and linear codebook lookups.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// import { BitReader } from '../bitio.ts';
    /// ```
    use crate::bitio::BitReader;
    /// What:
    ///     `BlockType` names long and start and short and stop window shapes;
    ///     `GRANULE_LINES` is the fixed 576 spectrum size;
    ///     `GranuleSideInfo` is the side information the tests fill with generated fields.
    /// Why:
    ///     The region and fused-decode tests need block types and side information to build trial granules.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// import { BlockType, GRANULE_LINES, GranuleSideInfo } from '../frame.ts';
    /// ```
    use crate::frame::{
        BlockType,
        GRANULE_LINES,
        GranuleSideInfo,
    };
    /// What:
    ///     `FrameHeader` carries the sample rate and version fields set per trial;
    ///     `MpegVersion` names the MPEG-1 and MPEG-2 and MPEG-2.5 versions.
    /// Why:
    ///     The sweep tests vary sample rate and version to cover every scalefactor table.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// import { FrameHeader, MpegVersion } from '../header.ts';
    /// ```
    use crate::header::{
        FrameHeader,
        MpegVersion,
    };
    /// What:
    ///     `tables` provides the long-band offset tables used by the region boundary test.
    /// Why:
    ///     The expected region boundaries are entries in that table for the chosen rate.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// import * as tables from '../tables.ts';
    /// ```
    use crate::tables;
    /// What:
    ///     `PAIR_TABLES` holds all 32 ISO pair codebooks;
    ///     `QUAD_A` and `QUAD_B` are the two count1 quad codebooks.
    /// Why:
    ///     The codebook tests walk every pair table and both quad tables.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// import { PAIR_TABLES, QUAD_A, QUAD_B } from '../codebooks.ts';
    /// ```
    use super::super::codebooks::{
        PAIR_TABLES,
        QUAD_A,
        QUAD_B,
    };
    /// What:
    ///     `ScaleFactors` holds long and short scalefactors for generated fused-decode trials.
    /// Why:
    ///     The fused paths multiply decoded values by these scales and the reference path uses the same values.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// import { ScaleFactors } from '../scalefactors.ts';
    /// ```
    use super::super::scalefactors::ScaleFactors;

    /// What:
    ///     `pack(tokens)` turns a list of `(value, bit_count)` pairs into big-endian bytes using `BitWriter`.
    ///     `&[(u32, u32)]` borrows the token list;
    ///     its sibling `Vec<(u32, u32)>` would own a copy.
    /// Why:
    ///     Hand-written bit streams need a way to place exact bit fields in order for decoding tests.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function pack(tokens: [number, number][]): Uint8Array {
    ///   const w = new BitWriter();
    ///   for (const [v, n] of tokens) w.write(v, n);
    ///   return w.finish();
    /// }
    /// ```
    fn pack(tokens: &[(u32, u32)]) -> Vec<u8> {
        // What:
        //     `w` is a `BitWriter`;
        //     the loop writes each token's low `n` bits and `w.finish()` returns the packed bytes.
        // Why:
        //     Every hand-written test fixture starts by packing tokens into the byte slice the decoder reads.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const w = new BitWriter();
        // for (const [v, n] of tokens) w.write(v, n);
        // return w.finish();
        // ```
        let mut w = crate::bitio::BitWriter::new();
        for &(v, n) in tokens {
            w.write(v, n);
        }
        return w.finish();
    }

    /// What:
    ///     `long_lut_matches_linear_scan` checks the two-level codebook lookup against the whole-book scan
    ///     on every ISO book plus a synthetic book with unmatched prefixes.
    ///     Each trial feeds a codeword or a random window followed by random bits and compares the symbol and bits consumed.
    ///     The synthetic `GAP` book leaves unmatched `1...` windows so the no-match path is reached too.
    /// Why:
    ///     Production uses the two-level lookup for long codewords;
    ///     the slow scan is its definition and must agree on every window including failures.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// test('long_lut matches linear scan', () => { /* compare decodeIndex and decodeLinear */ });
    /// ```
    #[test]
    #[cfg_attr(
        miri,
        ignore = "exhaustive: too slow to interpret under Miri (> 55 min)"
    )]
    fn long_lut_matches_linear_scan() {
        /// What:
        ///     `GAP_C` holds four synthetic codewords with lengths `GAP_L` that leave most `1...` windows unmatched.
        /// Why:
        ///     The complete ISO books never exercise the failure path where no codeword matches.
        static GAP_C: [u16; 4] = [
            0,
            0b10_0000_0000_0000,
            0b10_0000_0000_0001,
            0b110_0000_0000_0000,
        ];
        /// What:
        ///     `GAP_L` holds the four bit lengths matching `GAP_C`.
        /// Why:
        ///     The synthetic codebook needs its length array beside its codewords.
        static GAP_L: [u8; 4] = [1, 14, 14, 15];
        /// What:
        ///     `GAP` is the synthetic `HuffBook` built from `GAP_C` and `GAP_L`.
        /// Why:
        ///     It supplies unmatched windows that the ISO books cannot produce.
        static GAP: HuffBook = HuffBook::new(&GAP_C, &GAP_L);
        // What:
        //     `books` chains the book of every pair table with the two quad books and `GAP`;
        //     `.iter().map(|t| return &t.book)` borrows each pair table's codebook.
        // Why:
        //     One exhaustive loop checks every codebook the decoder can use.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const books = [...PAIR_TABLES.map(t => t.book), QUAD_A.book, QUAD_B.book, GAP];
        // ```
        let books = PAIR_TABLES.iter().map(|t| return &t.book).chain([
            &super::super::codebooks::QUAD_A.book,
            &super::super::codebooks::QUAD_B.book,
            &GAP,
        ]);
        // What:
        //     `s` is a deterministic 32-bit random state;
        //     `rng` is a closure that advances it with a multiply and add and returns the new state.
        //     The `move` keyword moves `s` into the closure so only the closure owns it.
        // Why:
        //     A fixed seed makes failures reproducible and avoids needing an external random source.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let s = 0x6A09E667;
        // const rng = () => (s = (Math.imul(s, 1664525) + 1013904223) >>> 0);
        // ```
        let mut s = 0x6A09_E667u32;
        let mut rng = move || {
            s = s.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            return s;
        };
        // What:
        //     `long_hits` and `misses` count how many windows exercised each escape outcome.
        // Why:
        //     The final assertions prove the fixture reached both long codes and no-match cases.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let longHits = 0; let misses = 0;
        // ```
        let (mut long_hits, mut misses) = (0usize, 0usize);
        // What:
        //     `for book in books` visits every codebook value in the chain;
        //     empty books are skipped because they have no codewords to match.
        // Why:
        //     Only nonempty books define codeword windows.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const book of books) { if (book.codes.length === 0) continue; }
        // ```
        for book in books {
            if book.codes.is_empty() {
                continue;
            }
            // What:
            //     `windows` starts with 4000 random 32-bit patterns and then `u32::MAX` all-ones;
            //     `.map(|_| return rng()).collect()` fills the vector from the generator.
            // Why:
            //     Random windows cover ordinary prefixes and all-ones reaches the longest unmatched prefix.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const windows = Array.from({ length: 4000 }, () => rng());
            // windows.push(0xFFFFFFFF);
            // ```
            let mut windows: Vec<u32> = (0..4000).map(|_| return rng()).collect();
            windows.push(u32::MAX);
            // What:
            //     `book.codes.iter().zip(book.lens)` walks each code with its length;
            //     for a nonempty code it pushes a window whose top bits are that codeword followed by random low bits.
            // Why:
            //     Every real codeword must decode to itself even when random bits follow it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (let i = 0; i < book.codes.length; i++) {
            //   const [code, len] = [book.codes[i], book.lens[i]];
            //   if (len > 0) windows.push((code << (32 - len)) | (rng() >>> len));
            // }
            // ```
            for (&code, &len) in book.codes.iter().zip(book.lens) {
                if len > 0 {
                    let len_bits = u32::from(len);
                    windows.push((u32::from(code) << (32 - len_bits)) | (rng() >> len_bits));
                }
            }
            // What:
            //     `for w in windows` tests each window;
            //     `bytes` concatenates the window's big-endian bytes with eight random trailing bytes;
            //     `a` and `b` are two `BitReader`s at the same start position.
            // Why:
            //     Both decoders must see identical bits and report identical consumed positions.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (const w of windows) {
            //   const bytes = concat(u32ToBeBytes(w), u32ToBeBytes(rng()));
            //   const a = new BitReader(bytes); const b = new BitReader(bytes);
            // }
            // ```
            for w in windows {
                let bytes = [w.to_be_bytes(), rng().to_be_bytes()].concat();
                let (mut a, mut b) = (BitReader::new(&bytes), BitReader::new(&bytes));
                // What:
                //     `fast = book.decode_index(&mut a)` runs the first-level lookup plus long escape;
                //     `slow = book.decode_linear(&mut b)` runs the bit-by-bit oracle.
                //     The two `assert_eq!` calls compare the symbol and the bit position;
                //     a `match` counts whether the symbol was a long code or a miss.
                // Why:
                //     This is the bit-exact gate for the fast codebook lookup.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const fast = book.decodeIndex(a);
                // const slow = book.decodeLinear(b);
                // assert.equal(fast, slow);
                // assert.equal(a.bitPos(), b.bitPos());
                // ```
                let fast = book.decode_index(&mut a);
                let slow = book.decode_linear(&mut b);
                assert_eq!(fast, slow, "symbol for window {w:#010x}");
                assert_eq!(
                    a.bit_pos(),
                    b.bit_pos(),
                    "bits consumed for window {w:#010x}"
                );
                // What:
                //     `match fast` checks the `Some(i)` guard for a long symbol or the `None` variant for a miss;
                //     `_` ignores short symbols.
                // Why:
                //     The test must prove its own fixture reached both escape outcomes.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (fast !== undefined && book.lens[fast] > book.lutBits) longHits++;
                // else if (fast === undefined) misses++;
                // ```
                match fast {
                    Some(i) if book.lens[i] > book.lut_bits => long_hits += 1,
                    None => misses += 1,
                    _ => {}
                }
            }
        }
        // What:
        //     The two assertions require more than a thousand long codewords and at least one miss.
        // Why:
        //     Without both outcomes the test would not cover the paths it is meant to gate.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // assert.ok(longHits > 1000); assert.ok(misses > 0);
        // ```
        assert!(long_hits > 1000, "{long_hits} long codewords decoded");
        assert!(misses > 0, "no invalid prefix exercised");
    }

    /// What:
    ///     `all_codebooks_complete_and_prefix_free` checks every ISO pair and quad book is complete and prefix-free.
    ///     A complete book has Kraft sum one and no codeword starts another codeword.
    /// Why:
    ///     These checks catch a mistranscribed or missing codeword before real audio decodes to noise.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// test('all codebooks complete and prefix free', () => {
    ///   for (const t of PAIR_TABLES) if (t.dim !== 0) assert(isComplete(t.book));
    /// });
    /// ```
    #[test]
    fn all_codebooks_complete_and_prefix_free() {
        // What:
        //     `for (n, t) in PAIR_TABLES.iter().enumerate()` walks every pair table with its index;
        //     empty tables with `dim == 0` are skipped;
        //     `k = t.book.kraft_sum()` and `is_prefix_free()` are asserted against one and true.
        // Why:
        //     Every used pair book must satisfy the standard's complete prefix-code property.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let n = 0; n < PAIR_TABLES.length; n++) {
        //   const t = PAIR_TABLES[n];
        //   if (t.dim === 0) continue;
        //   assert(Math.abs(t.book.kraftSum() - 1) < 1e-9);
        //   assert(t.book.isPrefixFree());
        // }
        // ```
        for (n, t) in PAIR_TABLES.iter().enumerate() {
            if t.dim == 0 {
                continue;
            }
            let k = t.book.kraft_sum();
            assert!((k - 1.0).abs() < 1e-9, "pair table {n}: Kraft = {k}");
            assert!(t.book.is_prefix_free(), "pair table {n} not prefix-free");
        }
        // What:
        //     The loop over `[("A", &QUAD_A), ("B", &QUAD_B)]` checks the two count1 books the same way.
        // Why:
        //     The quad tables are built from the same codebook type and must be complete too.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const [name, q] of [['A', QUAD_A], ['B', QUAD_B]]) {
        //   assert(Math.abs(q.book.kraftSum() - 1) < 1e-9);
        //   assert(q.book.isPrefixFree());
        // }
        // ```
        for (name, q) in [("A", &QUAD_A), ("B", &QUAD_B)] {
            let k = q.book.kraft_sum();
            assert!((k - 1.0).abs() < 1e-9, "count1 table {name}: Kraft = {k}");
            assert!(
                q.book.is_prefix_free(),
                "count1 table {name} not prefix-free"
            );
        }
    }

    /// What:
    ///     `pair_decode_with_signs` decodes two hand-written pairs from real table 1.
    ///     `000` followed by sign bits `10` must read `(-1, +1)`;
    ///     `1` alone must read `(0, 0)` with no sign bits.
    /// Why:
    ///     The fixture pins sign order and the zero-value no-sign rule on a known ISO codeword.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// test('pair decode with signs', () => {
    ///   const bits = pack([[0b000, 3], [1, 1], [0, 1]]);
    ///   assert.deepEqual(PAIR_TABLES[1].read(new BitReader(bits)), [-1, 1]);
    /// });
    /// ```
    #[test]
    fn pair_decode_with_signs() {
        // What:
        //     `bits` packs codeword `000` then sign bits `1` and `0`;
        //     `r` reads it and `PAIR_TABLES[1].read(&mut r)` returns `(-1, 1)`.
        // Why:
        //     The first nonzero sign is the `x` sign and the second is the `y` sign.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const bits = pack([[0b000, 3], [1, 1], [0, 1]]);
        // assert.deepEqual(PAIR_TABLES[1].read(new BitReader(bits)), [-1, 1]);
        // ```
        let bits = pack(&[(0b000, 3), (1, 1), (0, 1)]);
        let mut r = BitReader::new(&bits);
        assert_eq!(PAIR_TABLES[1].read(&mut r), (-1, 1));
        // What:
        //     `zero_bits` packs the one-bit codeword `1`;
        //     `zero_reader` reads it and expects `(0, 0)` with no sign bits consumed.
        // Why:
        //     A pair of zeros encodes with no sign field in the stream.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const zeroBits = pack([[0b1, 1]]);
        // assert.deepEqual(PAIR_TABLES[1].read(new BitReader(zeroBits)), [0, 0]);
        // ```
        let zero_bits = pack(&[(0b1, 1)]);
        let mut zero_reader = BitReader::new(&zero_bits);
        assert_eq!(PAIR_TABLES[1].read(&mut zero_reader), (0, 0));
    }

    /// What:
    ///     `books_of_a_family_have_one_table` checks that `fast_pair(t)` returns the same table as `build_pair(PAIR_TABLES[t])` for every index.
    ///     Tables 16 through 23 share one table and tables 24 through 31 share another because they differ only in linbits width.
    /// Why:
    ///     Sharing a flat table across a family saves memory and build time only if the shared table is identical.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// test('books of a family have one table', () => {
    ///   PAIR_TABLES.forEach((table, t) => {
    ///     const own = buildPair(table); const shared = fastPair(t);
    ///     assert.deepEqual(own, shared);
    ///   });
    /// });
    /// ```
    #[test]
    fn books_of_a_family_have_one_table() {
        // What:
        //     The loop walks every pair table index `t`;
        //     `own` is freshly built and `shared` comes from the family cache;
        //     both `bits` and `lut` are asserted equal.
        // Why:
        //     The test would catch a family mapping that shares tables across different books or linbits rules.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let t = 0; t < PAIR_TABLES.length; t++) {
        //   const own = buildPair(PAIR_TABLES[t]);
        //   const shared = fastPair(t);
        //   assert.equal(own.bits, shared.bits);
        //   assert.deepEqual(own.lut, shared.lut);
        // }
        // ```
        for (t, table) in PAIR_TABLES.iter().enumerate() {
            let (own, shared) = (build_pair(table), fast_pair(t));
            assert_eq!(own.bits, shared.bits, "table {t}");
            assert_eq!(own.lut, shared.lut, "table {t}");
        }
    }

    /// What:
    ///     `pair_decode_with_linbits` decodes a synthetic 2 by 2 table with `linbits = 4`.
    ///     The codeword `000` means `(1, 1)`;
    ///     the escape bits add 4 to `x` and 1 to `y`;
    ///     the signs make the result `(5, -2)`.
    /// Why:
    ///     A small table exercises the linbits escape order and both sign bits without depending on a large ISO book.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// test('pair decode with linbits', () => {
    ///   const tl = { book: new HuffBook([1, 1, 1, 0], [1, 3, 2, 3]), dim: 2, linbits: 4 };
    ///   const bits = pack([[0b000, 3], [0b0100, 4], [0, 1], [0b0001, 4], [1, 1]]);
    ///   assert.deepEqual(tl.read(new BitReader(bits)), [5, -2]);
    /// });
    /// ```
    #[test]
    fn pair_decode_with_linbits() {
        /// What:
        ///     `TL` is a synthetic `PairTable` with four codewords and a 4-bit linbits escape.
        /// Why:
        ///     A tiny known table makes the escape arithmetic easy to check by hand.
        static TL: PairTable = PairTable {
            book: HuffBook::new(&[0b1, 0b001, 0b01, 0b000], &[1, 3, 2, 3]),
            dim: 2,
            linbits: 4,
        };
        // What:
        //     `bits` packs `000` then the four-bit escape `0100` then sign `0` then escape `0001` then sign `1`;
        //     `r` reads it and `TL.read(&mut r)` must return `(5, -2)`.
        // Why:
        //     `x` becomes `1 + 4 = 5` and `y` becomes `1 + 1 = 2` then the signs produce `+5` and `-2`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const bits = pack([[0b000, 3], [0b0100, 4], [0, 1], [0b0001, 4], [1, 1]]);
        // assert.deepEqual(TL.read(new BitReader(bits)), [5, -2]);
        // ```
        let bits = pack(&[(0b000, 3), (0b0100, 4), (0, 1), (0b0001, 4), (1, 1)]);
        let mut r = BitReader::new(&bits);
        assert_eq!(TL.read(&mut r), (5, -2));
    }

    /// What:
    ///     `quad_decode_bits_and_signs` decodes count1 table B's codeword for index 10 with sign bits `10`.
    ///     Index 10 has magnitudes `(1, 0, 1, 0)` so the result is `(-1, 0, 1, 0)`.
    /// Why:
    ///     It pins the table B complement codeword and the order of sign bits across four values.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// test('quad decode bits and signs', () => {
    ///   const bits = pack([[0b0101, 4], [1, 1], [0, 1]]);
    ///   assert.deepEqual(QUAD_B.read(new BitReader(bits)), [-1, 0, 1, 0]);
    /// });
    /// ```
    #[test]
    fn quad_decode_bits_and_signs() {
        // What:
        //     `bits` packs `0101` then sign bits `1` and `0`;
        //     `r` reads it and `QUAD_B.read(&mut r)` must return `(-1, 0, 1, 0)`.
        // Why:
        //     Only the first and third values are nonzero so only those two sign bits are read.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const bits = pack([[0b0101, 4], [1, 1], [0, 1]]);
        // assert.deepEqual(QUAD_B.read(new BitReader(bits)), [-1, 0, 1, 0]);
        // ```
        let bits = pack(&[(0b0101, 4), (1, 1), (0, 1)]);
        let mut r = BitReader::new(&bits);
        assert_eq!(QUAD_B.read(&mut r), (-1, 0, 1, 0));
    }

    /// What:
    ///     `mono_44k()` returns a mono 44.1 kHz MPEG-1 frame header used as a starting point for generated trials.
    /// Why:
    ///     The tests vary only sample rate and version on this template and the decoder needs a valid header.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function mono44k(): FrameHeader {
    ///   return { version: MpegVersion.V1, sampleRate: 44100, channelMode: ChannelMode.Mono, /* ... */ };
    /// }
    /// ```
    fn mono_44k() -> FrameHeader {
        // What:
        //     `FrameHeader { ... }` constructs the struct literal with MPEG-1 and 44.1 kHz and Mono and other fields set;
        //     `return FrameHeader { ... };` returns it from the helper.
        // Why:
        //     Most decode tests need the same valid header and only a few override sample rate or version.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { version: MpegVersion.V1, crcProtected: false, bitrateKbps: 128, sampleRate: 44100, /* ... */ };
        // ```
        return FrameHeader {
            version: crate::header::MpegVersion::V1,
            crc_protected: false,
            bitrate_kbps: 128,
            sample_rate: 44100,
            padding: false,
            channel_mode: crate::frame::ChannelMode::Mono,
            copyright: false,
            original: false,
            emphasis: 0,
        };
    }

    /// What:
    ///     `ZERO_QUAD` packs table B's codeword `1111` in four bits for the zero quad `(0, 0, 0, 0)`.
    ///     It is expressed as a `(u32, u32)` tuple of value and bit length.
    /// Why:
    ///     The straddling tests build long runs of zero quads and need the same fixture token repeated.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const ZERO_QUAD = [0b1111, 4];
    /// ```
    const ZERO_QUAD: (u32, u32) = (0b1111, 4);

    /// What:
    ///     `count1_quad_straddling_the_budget_is_dropped` checks a quad that starts inside the bit budget and ends past it is dropped.
    ///     The budget is 6 bits and the dropped quad writes `(-1, 0, 0, 0)` at lines 4 through 7.
    ///     The decoded count must stop at line 4 and the cursor must still end at bit 6.
    /// Why:
    ///     FFmpeg and minimp3 drop a straddling count1 quad;
    ///     keeping it leaves spurious values at the spectrum top.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// test('straddling count1 quad is dropped', () => {
    ///   const [out, nz] = decode(bits, pos, 6, mono44k(), gi);
    ///   assert.equal(out[4], 0); assert.equal(nz, 4); assert.equal(pos.value, 6);
    /// });
    /// ```
    #[test]
    fn count1_quad_straddling_the_budget_is_dropped() {
        // What:
        //     `bits` packs a zero quad then a `(-1, 0, 0, 0)` quad then two more zero quads;
        //     `gi` selects count1 table B;
        //     `pos` starts at zero and `decode(..., 6, ...)` decodes with a 6-bit budget.
        //     The assertions check line 4 stayed zero and `nz` is 4 and `pos` ended at 6.
        // Why:
        //     The `(-1, 0, 0, 0)` quad starts before bit 6 and ends at bit 9 so the straddling rule must undo it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const bits = pack([ZERO_QUAD, [0b0111, 4], [1, 1], ZERO_QUAD, ZERO_QUAD]);
        // const [out, nz] = decode(bits, pos, 6, mono44k(), gi);
        // assert.equal(out[4], 0); assert.equal(nz, 4);
        // ```
        let bits = pack(&[ZERO_QUAD, (0b0111, 4), (1, 1), ZERO_QUAD, ZERO_QUAD]);
        let gi = GranuleSideInfo {
            count1table_select: true,
            ..Default::default()
        };
        let mut pos = 0;
        let (out, nz) = decode(&bits, &mut pos, 6, &mono_44k(), &gi);
        assert_eq!(out[4], 0, "the straddling quad must not be decoded");
        assert_eq!(nz, 4);
        assert_eq!(pos, 6, "the cursor still ends at the granule's budget");
    }

    /// What:
    ///     `count1_quad_reaching_line_576_is_kept_even_if_it_overruns` checks that the last quad filling line 572 through 575 is kept even when it ends past the budget.
    ///     One hundred forty-three zero quads fill lines 0 through 571 and the last quad writes a one at line 572.
    /// Why:
    ///     The loop stops on the 576-line limit before the bit budget is rechecked;
    ///     the straddling drop must not remove this final quad.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// test('quad reaching line 576 is kept', () => {
    ///   const [out, nz] = decode(bits, pos, 574, mono44k(), gi);
    ///   assert.equal(out[572], 1); assert.equal(nz, 576);
    /// });
    /// ```
    #[test]
    fn count1_quad_reaching_line_576_is_kept_even_if_it_overruns() {
        // What:
        //     `toks` starts with 143 copies of `ZERO_QUAD` and extends with a `(1, 0, 0, 0)` quad;
        //     `bits` packs them and `decode` runs with a 574-bit budget.
        //     The assertions expect `out[572]` to be one and `nz` to be 576.
        // Why:
        //     The final quad must survive because the line limit stopped the loop.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const toks = Array(143).fill(ZERO_QUAD); toks.push([0b0111, 4], [0, 1]);
        // const [out, nz] = decode(pack(toks), pos, 574, mono44k(), gi);
        // assert.equal(out[572], 1); assert.equal(nz, 576);
        // ```
        let mut toks = vec![ZERO_QUAD; 143];
        toks.extend([(0b0111, 4), (0, 1)]);
        let bits = pack(&toks);
        let gi = GranuleSideInfo {
            count1table_select: true,
            ..Default::default()
        };
        let mut pos = 0;
        let (out, nz) = decode(&bits, &mut pos, 574, &mono_44k(), &gi);
        assert_eq!(out[572], 1, "a quad that completes the spectrum is kept");
        assert_eq!(nz, 576);
    }

    /// What:
    ///     `lut_matches_linear_for_every_codeword` checks the first-level LUT and linear scan on every codeword of every book.
    ///     Each code is followed by one of four trailing bit patterns so escapes and the buffer boundary are exercised.
    ///     For each trial it compares symbol and bits consumed and verifies the consumed length equals the codeword length.
    /// Why:
    ///     This is the bit-exact gate that the LUT matches the codebook definition for every legal codeword.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// test('LUT matches linear for every codeword', () => {
    ///   for (const book of allBooks) for each codeword { assert(LUT === linear); }
    /// });
    /// ```
    #[test]
    #[cfg_attr(
        miri,
        ignore = "end-to-end / exhaustive: too slow to interpret under Miri (> 5 min)"
    )]
    fn lut_matches_linear_for_every_codeword() {
        /// What:
        ///     `check(book)` walks every codeword of one `HuffBook`.
        ///     For each codeword and trailing filler it packs the bits with `BitWriter` and compares the two decoders.
        /// Why:
        ///     One helper lets the test run the same check over every pair and quad book.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// function check(book: HuffBook): void { /* compare both decoders per codeword */ }
        /// ```
        fn check(book: &HuffBook) {
            // What:
            //     `for (i, &len) in book.lens.iter().enumerate()` gives each code length and symbol index;
            //     zero-length slots are skipped.
            // Why:
            //     Every nonempty codebook entry is a legal codeword that the LUT must decode.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (let i = 0; i < book.lens.length; i++) { const len = book.lens[i]; if (len === 0) continue; }
            // ```
            for (i, &len) in book.lens.iter().enumerate() {
                if len == 0 {
                    continue;
                }
                let code = book.codes[i];
                // What:
                //     `filler` walks four fixed trailing patterns;
                //     `w` is a `BitWriter` that writes the codeword and 24 filler bits;
                //     `bits` finishes the packed bytes.
                // Why:
                //     Different trailing bits put the following fields into different prefix states.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // for (const filler of [0, 0xFFFFFFFF, 0xAAAAAAAA, 0x55555555]) {
                //   const w = new BitWriter(); w.write(code, len); w.write(filler, 24);
                //   const bits = w.finish();
                // }
                // ```
                for &filler in &[0u32, 0xFFFF_FFFF, 0xAAAA_AAAA, 0x5555_5555] {
                    let mut w = crate::bitio::BitWriter::new();
                    w.write(u32::from(code), u32::from(len));
                    w.write(filler, 24);
                    let bits = w.finish();
                    // What:
                    //     `rl` and `ru` are two readers over the same bytes;
                    //     `sym_lin` decodes with the linear scan and `sym_lut` with the LUT.
                    //     The assertions require the linear scan to find index `i` and both decoders to agree on symbol and bits.
                    // Why:
                    //     Comparing both symbol and bit position catches a LUT that decodes correctly but skips the wrong number of bits.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const rl = new BitReader(bits); const symLin = book.decodeLinear(rl);
                    // const ru = new BitReader(bits); const symLut = book.decodeIndex(ru);
                    // assert.equal(symLin, i); assert.equal(symLut, symLin); assert.equal(ru.bitPos(), rl.bitPos());
                    // ```
                    let mut rl = BitReader::new(&bits);
                    let sym_lin = book.decode_linear(&mut rl);
                    let mut ru = BitReader::new(&bits);
                    let sym_lut = book.decode_index(&mut ru);
                    assert_eq!(sym_lin, Some(i), "linear must decode its own codeword");
                    assert_eq!(sym_lut, sym_lin, "LUT vs linear symbol (book idx {i})");
                    assert_eq!(
                        ru.bit_pos(),
                        rl.bit_pos(),
                        "LUT vs linear bits consumed (book idx {i})"
                    );
                    assert_eq!(rl.bit_pos(), len as usize, "consumed == codeword length");
                }
            }
        }
        // What:
        //     The first loop checks every nonempty pair book and then both quad books.
        // Why:
        //     All books the decoder selects are covered.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const t of PAIR_TABLES) if (t.dim !== 0) check(t.book);
        // check(QUAD_A.book); check(QUAD_B.book);
        // ```
        for t in &PAIR_TABLES {
            if t.dim != 0 {
                check(&t.book);
            }
        }
        check(&QUAD_A.book);
        check(&QUAD_B.book);
    }

    /// What:
    ///     `region_bounds_long_and_short` checks the boundary rules for long and pure short and start blocks.
    ///     A long block with counts 7 and 2 must return boundaries 36 and 62;
    ///     a pure short block returns 36 and 200;
    ///     a start block returns the eighth long-band offset which differs at 22050 Hz.
    /// Why:
    ///     The region table selection depends on these boundaries and the LSF-start rule fixed a real decoding bug.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// test('region bounds long and short', () => {
    ///   assert.deepEqual(regionBounds(gi, sfb, 200, 44100), [36, 62]);
    /// });
    /// ```
    #[test]
    fn region_bounds_long_and_short() {
        // What:
        //     `sfb` borrows the 44.1 kHz long-band offset table and `gi` sets counts 7 and 2 and big_values 100.
        // Why:
        //     `sfb[8]` is 36 and `sfb[11]` is 62 at 44.1 kHz so the expected tuple is hand-checkable.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const sfb = tables.sfbLongOffsets(44100);
        // let gi = { bigValues: 100, region0Count: 7, region1Count: 2 };
        // ```
        let sfb = tables::sfb_long_offsets(44100);
        let mut gi = GranuleSideInfo {
            big_values: 100,
            region0_count: 7,
            region1_count: 2,
            ..Default::default()
        };
        assert_eq!(region_bounds(&gi, sfb, 200, 44100), (36, 62));
        // What:
        //     `gi.window_switching = true; gi.block_type = BlockType::Short;` switches to a pure short block;
        //     `region_bounds` then returns 36 and 200 because region 2 is empty.
        // Why:
        //     Pure short blocks use the first three short-band offsets as region 0.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // gi.windowSwitching = true; gi.blockType = BlockType.Short;
        // assert.deepEqual(regionBounds(gi, sfb, 200, 44100), [36, 200]);
        // ```
        gi.window_switching = true;
        gi.block_type = BlockType::Short;
        assert_eq!(region_bounds(&gi, sfb, 200, 44100), (36, 200));
        // What:
        //     `BlockType::Start` keeps the second region empty in the same way;
        //     the final assertion checks the 22050 Hz start boundary equals that rate's eighth long-band offset.
        // Why:
        //     The eighth long-band offset is 36 at 44.1 kHz but differs at LSF rates.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // gi.blockType = BlockType.Start;
        // assert.deepEqual(regionBounds(gi, sfb, 200, 44100), [36, 200]);
        // assert.equal(regionBounds(gi, tables.sfbLongOffsets(22050), 200, 22050)[0], tables.sfbLongOffsets(22050)[8]);
        // ```
        gi.block_type = BlockType::Start;
        assert_eq!(region_bounds(&gi, sfb, 200, 44100), (36, 200));
        assert_eq!(
            region_bounds(&gi, tables::sfb_long_offsets(22050), 200, 22050).0,
            tables::sfb_long_offsets(22050)[8] as usize
        );
    }

    /// What:
    ///     `fused_short_blocks_match_two_pass` compares `decode_dequant_short` with `decode` followed by `requantize::apply_coded`.
    ///     It builds 20,000 random short and mixed granules over every sample rate and checks rzero count and cursor and bits of every output line.
    ///     It also checks the dirty top watermark is no higher than the reference top and that lines above it are zero.
    /// Why:
    ///     The fused short path reorders values on the way out;
    ///     the bit-exact sweep proves its reorder and scaling match the two-pass path.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// test('fused short blocks match two pass', () => {
    ///   for (let trial = 0; trial < 20000; trial++) { /* compare fused and two-pass */ }
    /// });
    /// ```
    #[test]
    #[cfg_attr(miri, ignore = "randomised sweep: too slow to interpret under Miri")]
    #[allow(clippy::cast_possible_truncation)]
    fn fused_short_blocks_match_two_pass() {
        // What:
        //     `s` seeds a xorshift64 generator and `rnd(n)` returns a value below `n`.
        //     The closure captures `s` and updates it on each call.
        // Why:
        //     Deterministic random granules cover many field combinations without storing fixtures.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let s = 0x9E3779B97F4A7C15n;
        // const rnd = (n: bigint) => (s = xorshift(s)) % n;
        // ```
        let mut s = 0x9E37_79B9_7F4A_7C15u64;
        let mut rnd = move |n: u64| {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            return s % n;
        };
        // What:
        //     `rates` lists the nine MPEG sample rates with their versions;
        //     `hdr` starts as the mono 44.1 kHz template.
        // Why:
        //     Mixed and short block band widths differ by sample rate and version.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const rates = [[44100, MpegVersion.V1], /* ... */];
        // let hdr = mono44k();
        // ```
        let rates = [
            (44100, MpegVersion::V1),
            (48000, MpegVersion::V1),
            (32000, MpegVersion::V1),
            (22050, MpegVersion::V2),
            (24000, MpegVersion::V2),
            (16000, MpegVersion::V2),
            (11025, MpegVersion::V2_5),
            (12000, MpegVersion::V2_5),
            (8000, MpegVersion::V2_5),
        ];
        let mut hdr = mono_44k();
        // What:
        //     `for trial in 0..20_000u32` runs the random sweep;
        //     each trial picks a rate and version and builds a `GranuleSideInfo` with random fields and short block type.
        // Why:
        //     One trial compares one random fused decode against the two-pass decode.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let trial = 0; trial < 20000; trial++) {
        //   [hdr.sampleRate, hdr.version] = rates[rnd(9)];
        //   const gi = { /* random side info */ };
        // }
        // ```
        for trial in 0..20_000u32 {
            (hdr.sample_rate, hdr.version) = rates[rnd(9) as usize];
            let gi = GranuleSideInfo {
                big_values: rnd(320) as u16,
                global_gain: rnd(256) as u8,
                table_select: [rnd(32) as u8, rnd(32) as u8, rnd(32) as u8],
                region0_count: rnd(16) as u8,
                region1_count: rnd(8) as u8,
                count1table_select: rnd(2) == 1,
                window_switching: true,
                block_type: BlockType::Short,
                mixed_block: rnd(3) == 0,
                subblock_gain: [rnd(8) as u8, rnd(8) as u8, rnd(8) as u8],
                preflag: rnd(2) == 1,
                scalefac_scale: rnd(2) == 1,
                ..Default::default()
            };
            // What:
            //     `sf` is a default `ScaleFactors` whose long and short arrays are filled with random small bytes.
            // Why:
            //     The fused and two-pass paths must agree under every scalefactor value.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const sf = new ScaleFactors();
            // for (const arr of [sf.long, ...sf.short]) for (let i = 0; i < arr.length; i++) arr[i] = rnd(16);
            // ```
            let mut sf = ScaleFactors::default();
            for v in &mut sf.long {
                *v = rnd(16) as u8;
            }
            for v in sf.short.iter_mut().flatten() {
                *v = rnd(16) as u8;
            }
            // What:
            //     `main` is a random byte vector of up to 600 bytes;
            //     `start` is a random starting bit and `end` is a random budget end beyond it.
            //     `p` and `q` are two bit cursors starting at the same `start`.
            // Why:
            //     Both paths must start at the same bit and see the same random payload.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const main = Uint8Array.from({ length: Number(rnd(600)) }, () => Number(rnd(256)));
            // const start = Number(rnd(64)); const end = start + Number(rnd(4096));
            // let p = start; let q = start;
            // ```
            let main: Vec<u8> = (0..rnd(600)).map(|_| return rnd(256) as u8).collect();
            let start = rnd(64) as usize;
            let end = start + rnd(4096) as usize;
            let (mut p, mut q) = (start, start);
            let mut out = [0f32; GRANULE_LINES];
            // What:
            //     `decode_dequant_short` fills `out` with the fused path and returns `(nz, top)`;
            //     `decode` produces `coeffs` and `want_nz` for the reference path;
            //     `apply_coded` fills `want` and returns `want_top`.
            //     The assertions compare counts and cursors and every bit pattern and check the watermark invariant.
            // Why:
            //     This is the D16 accuracy gate for short blocks.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const [nz, top] = decodeDequantShort(main, p, end, hdr, gi, sf, out);
            // const [coeffs, wantNz] = decode(main, q, end, hdr, gi);
            // const wantTop = applyCoded(hdr, gi, sf, coeffs, wantNz, want);
            // assert.equal(nz, wantNz); assert.equal(p, q);
            // assert.deepEqual(out.map(toBits), want.map(toBits));
            // ```
            let (nz, top) = decode_dequant_short(&main, &mut p, end, &hdr, &gi, &sf, &mut out);
            let (coeffs, want_nz) = decode(&main, &mut q, end, &hdr, &gi);
            let mut want = [0f32; GRANULE_LINES];
            let want_top =
                super::super::requantize::apply_coded(&hdr, &gi, &sf, &coeffs, want_nz, &mut want);
            assert_eq!((nz, p), (want_nz, q), "trial {trial}");
            assert!(top <= want_top && want[top..].iter().all(|x| return x.to_bits() == 0));
            assert_eq!(
                out.map(f32::to_bits),
                want.map(f32::to_bits),
                "trial {trial}"
            );
        }
    }

    /// What:
    ///     `fused_dequant_matches_two_pass` compares `decode_dequant_long` with `decode` followed by `requantize::apply`.
    ///     It runs 20,000 random long and start and stop and mixed granules over every sample rate,
    ///     with several byte patterns and random gains and scalefactors,
    ///     and compares the rzero count and cursor and every output bit pattern.
    /// Why:
    ///     The fused long path must produce exactly the two-pass floats because listeners and tests hear their bits.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// test('fused dequant matches two pass', () => {
    ///   for (let trial = 0; trial < 20000; trial++) { /* compare fused and two-pass */ }
    /// });
    /// ```
    #[test]
    #[cfg_attr(miri, ignore = "randomised sweep: too slow to interpret under Miri")]
    #[allow(clippy::cast_possible_truncation)]
    fn fused_dequant_matches_two_pass() {
        // What:
        //     `s` and `rnd` are the same deterministic xorshift64 generator as the short-block sweep.
        // Why:
        //     Random trials are reproducible and cover many block and table combinations.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let s = 0xD1B54A32D192ED03n;
        // const rnd = (n: bigint) => (s = xorshift(s)) % n;
        // ```
        let mut s = 0xD1B5_4A32_D192_ED03u64;
        let mut rnd = move |n: u64| {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            return s % n;
        };
        // What:
        //     `rates` lists the nine sample rates and `blocks` lists long and start and stop;
        //     `hdr` starts as the mono 44.1 kHz template and `coded` counts decoded lines.
        // Why:
        //     The sweep must reach both the long and mixed block rules and enough coded lines to be meaningful.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const rates = [44100, 48000, 32000, 22050, 24000, 16000, 11025, 12000, 8000];
        // const blocks = [BlockType.Long, BlockType.Start, BlockType.Stop];
        // let hdr = mono44k(); let coded = 0;
        // ```
        let rates = [44100, 48000, 32000, 22050, 24000, 16000, 11025, 12000, 8000];
        let blocks = [BlockType::Long, BlockType::Start, BlockType::Stop];
        let mut hdr = mono_44k();
        let mut coded = 0usize;
        // What:
        //     The trial loop picks a sample rate and block type and fills a random `GranuleSideInfo`;
        //     `window_switching` is true for start and stop and false for long.
        // Why:
        //     Every long-window block type and every rate must go through the fused path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let trial = 0; trial < 20000; trial++) {
        //   hdr.sampleRate = rates[rnd(9)]; const bt = blocks[rnd(3)];
        //   const gi = { /* random long or mixed side info */ };
        // }
        // ```
        for trial in 0..20_000u32 {
            hdr.sample_rate = rates[rnd(rates.len() as u64) as usize];
            let bt = blocks[rnd(3) as usize];
            let gi = GranuleSideInfo {
                big_values: rnd(320) as u16,
                global_gain: rnd(256) as u8,
                table_select: [rnd(32) as u8, rnd(32) as u8, rnd(32) as u8],
                region0_count: rnd(16) as u8,
                region1_count: rnd(8) as u8,
                count1table_select: rnd(2) == 1,
                window_switching: bt != BlockType::Long,
                block_type: bt,
                mixed_block: bt != BlockType::Long && rnd(2) == 1,
                preflag: rnd(2) == 1,
                scalefac_scale: rnd(2) == 1,
                ..Default::default()
            };
            // What:
            //     `sf` receives random long scalefactors.
            // Why:
            //     Long blocks read only the long scalefactor array.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const sf = new ScaleFactors();
            // for (let i = 0; i < sf.long.length; i++) sf.long[i] = rnd(16);
            // ```
            let mut sf = ScaleFactors::default();
            for v in &mut sf.long {
                *v = rnd(16) as u8;
            }
            // What:
            //     `main` builds a random payload whose mode cycles among sparse and all-zero and all-one bytes;
            //     `start` and `end` pick a bit window and `pa` and `pb` are identical cursors.
            //     `got` starts filled with ones to prove the fused long path overwrites the whole output.
            // Why:
            //     The modes exercise short codewords and escapes and truncation.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const main = Uint8Array.from({ length: Number(rnd(520)) }, (_, i) => modeByte(trial, i));
            // const start = Number(rnd(80)); const end = start + Number(rnd(4200));
            // let pa = start; let pb = start; const got = new Float32Array(GRANULE_LINES).fill(1);
            // ```
            let len = rnd(520) as usize;
            let main: Vec<u8> = (0..len)
                .map(|_| match trial % 4 {
                    0 => return (rnd(256) & rnd(256) & rnd(256)) as u8,
                    1 => return 0xFF,
                    _ => return rnd(256) as u8,
                })
                .collect();
            let start = rnd(80) as usize;
            let end = start + rnd(4200) as usize;
            let (mut pa, mut pb) = (start, start);
            let mut got = [1f32; GRANULE_LINES];
            // What:
            //     `na` is the fused rzero count;
            //     `decode` and `requantize::apply` fill `coeffs` and `want` for the two-pass reference;
            //     `nb` is its rzero count.
            //     The assertions compare counts and cursors and every line's bits; `coded += na` accumulates coverage.
            // Why:
            //     This is the D16 accuracy gate for long blocks.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const na = decodeDequantLong(main, pa, end, hdr, gi, sf, got);
            // const [coeffs, nb] = decode(main, pb, end, hdr, gi);
            // apply(hdr, gi, sf, coeffs, nb, want);
            // assert.equal(na, nb); assert.equal(pa, pb);
            // for (let i = 0; i < GRANULE_LINES; i++) assert.equal(toBits(got[i]), toBits(want[i]));
            // ```
            let na = decode_dequant_long(&main, &mut pa, end, &hdr, &gi, &sf, &mut got);
            let (coeffs, nb) = decode(&main, &mut pb, end, &hdr, &gi);
            let mut want = [0f32; GRANULE_LINES];
            crate::decode::requantize::apply(&hdr, &gi, &sf, &coeffs, nb, &mut want);
            assert_eq!(na, nb, "rzero count, trial {trial}");
            assert_eq!(pa, pb, "cursor, trial {trial}");
            for i in 0..GRANULE_LINES {
                assert_eq!(
                    got[i].to_bits(),
                    want[i].to_bits(),
                    "line {i}, trial {trial}"
                );
            }
            coded += na;
        }
        // What:
        //     `assert!(coded > 500_000, ...)` requires the sweep to have decoded many lines.
        // Why:
        //     A sweep that stopped hitting coded paths early would prove little.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // assert.ok(coded > 500000);
        // ```
        assert!(coded > 500_000, "{coded} coded lines");
    }

    /// What:
    ///     `fast_decode_matches_reference` compares the shipping table decoder `decode` with `decode_reference`.
    ///     It runs 40,000 random trials over every table and region and block type and data mode including truncated data,
    ///     and compares all 576 coefficients and the rzero count and the cursor.
    ///     It also requires the sweep to reach many coded lines and escaped values above 15.
    /// Why:
    ///     This is the D9 gate proving the fast path is bit-identical to the original decoder on hostile input.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// test('fast decode matches reference', () => {
    ///   for (let trial = 0; trial < 40000; trial++) { /* compare decode and decodeReference */ }
    /// });
    /// ```
    #[test]
    #[cfg_attr(miri, ignore = "randomised sweep: too slow to interpret under Miri")]
    #[allow(clippy::cast_possible_truncation)]
    fn fast_decode_matches_reference() {
        // What:
        //     `s` and `rnd` are the deterministic xorshift64 generator;
        //     `rates` lists the nine sample rates and `blocks` lists all four block types;
        //     `hdr` starts as the mono 44.1 kHz template.
        // Why:
        //     The sweep must cover every sample rate and every window shape and table selection.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let s = 0x9E3779B97F4A7C15n;
        // const rnd = (n: bigint) => (s = xorshift(s)) % n;
        // const rates = [44100, /* ... */]; const blocks = [BlockType.Long, /* ... */];
        // let hdr = mono44k();
        // ```
        let mut s = 0x9E37_79B9_7F4A_7C15u64;
        let mut rnd = move |n: u64| {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            return s % n;
        };
        let rates = [44100, 48000, 32000, 22050, 24000, 16000, 11025, 12000, 8000];
        let blocks = [
            BlockType::Long,
            BlockType::Start,
            BlockType::Short,
            BlockType::Stop,
        ];
        let mut hdr = mono_44k();
        let (mut coded, mut long_codes) = (0usize, 0usize);
        // What:
        //     The trial loop picks a rate and builds random side information with random region counts and tables and block shape;
        //     `ws` decides window switching and `mixed_block` applies only to switched blocks.
        // Why:
        //     Every table and region layout and block type must be exercised by random bits.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let trial = 0; trial < 40000; trial++) {
        //   hdr.sampleRate = rates[rnd(9)]; const ws = rnd(3) === 0;
        //   const gi = { /* random side info */ };
        // }
        // ```
        for trial in 0..40_000u32 {
            hdr.sample_rate = rates[rnd(rates.len() as u64) as usize];
            let ws = rnd(3) == 0;
            let gi = GranuleSideInfo {
                big_values: rnd(320) as u16,
                table_select: [rnd(32) as u8, rnd(32) as u8, rnd(32) as u8],
                region0_count: rnd(16) as u8,
                region1_count: rnd(8) as u8,
                count1table_select: rnd(2) == 1,
                window_switching: ws,
                block_type: if ws {
                    blocks[rnd(4) as usize]
                } else {
                    BlockType::Long
                },
                mixed_block: ws && rnd(2) == 1,
                ..Default::default()
            };
            // What:
            //     `len` picks a random payload length;
            //     `mode` cycles through five data shapes from all-zero and all-one through sparse bytes to random;
            //     `main` is the collected byte vector.
            // Why:
            //     Sparse and all-one data reach long codewords and escapes while zero and truncated data reach edge rules.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const len = Number(rnd(520)); const mode = trial % 5;
            // const main = Uint8Array.from({ length: len }, () => modeByte(mode, rnd));
            // ```
            let len = rnd(520) as usize;
            let mode = trial % 5;
            let main: Vec<u8> = (0..len)
                .map(|_| match mode {
                    0 => return 0,
                    1 => return 0xFF,
                    2 => return (rnd(256) & rnd(256) & rnd(256)) as u8,
                    _ => return rnd(256) as u8,
                })
                .collect();
            // What:
            //     `start` and `end` pick a bit window and `pa` and `pb` are identical cursors.
            //     `a` and `na` are the fast result; `b` and `nb` are the reference result.
            //     The assertions compare rzero counts and cursors and whole coefficient arrays;
            //     the counters accumulate coded lines and values above 15.
            // Why:
            //     This is the D9 whole-decoder equivalence gate.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const start = Number(rnd(80)); const end = start + Number(rnd(4200));
            // let pa = start; let pb = start;
            // const [a, na] = decode(main, pa, end, hdr, gi);
            // const [b, nb] = decodeReference(main, pb, end, hdr, gi);
            // assert.equal(na, nb); assert.equal(pa, pb); assert.deepEqual(a, b);
            // ```
            let start = rnd(80) as usize;
            let end = start + rnd(4200) as usize;
            let (mut pa, mut pb) = (start, start);
            let (a, na) = decode(&main, &mut pa, end, &hdr, &gi);
            let (b, nb) = decode_reference(&main, &mut pb, end, &hdr, &gi);
            assert_eq!(na, nb, "rzero count, trial {trial}");
            assert_eq!(pa, pb, "cursor, trial {trial}");
            assert!(a == b, "coefficients, trial {trial}");
            coded += na;
            long_codes += a.iter().filter(|&&c| return c.unsigned_abs() > 15).count();
        }
        // What:
        //     The final assertions require over a million coded lines and over ten thousand escaped values.
        // Why:
        //     They prove the random sweep actually reached the long-code and escape paths it exists to test.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // assert.ok(coded > 1000000); assert.ok(longCodes > 10000);
        // ```
        assert!(coded > 1_000_000, "{coded} coded lines");
        assert!(long_codes > 10_000, "{long_codes} escaped values");
    }
