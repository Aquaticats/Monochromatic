    use super::*;
    use crate::bitio::BitReader;
    use crate::frame::{
        BlockType,
        GRANULE_LINES,
        GranuleSideInfo,
    };
    use crate::header::{
        FrameHeader,
        MpegVersion,
    };
    use crate::tables;
    use super::super::codebooks::{
        PAIR_TABLES,
        QUAD_A,
        QUAD_B,
    };
    use super::super::scalefactors::ScaleFactors;

    /// Build a main-data buffer from a list of (value,
    /// bit-length) tokens.
    fn pack(tokens: &[(u32, u32)]) -> Vec<u8> {
        let mut w = crate::bitio::BitWriter::new();
        for &(v, n) in tokens {
            w.write(v, n);
        }
        return w.finish();
    }

    /// The two-level escape path against the whole-book scan it replaced,
    /// on
    /// every book:
    /// each codeword followed by random bits,
    /// random windows,
    /// and
    /// all-ones windows (prefixes that head no codeword).
    /// Same symbol,
    /// same bits
    /// consumed,
    /// including the `max_len` bits a no-match consumes.
    #[test]
    #[cfg_attr(
        miri,
        ignore = "exhaustive: too slow to interpret under Miri (> 55 min)"
    )]
    fn long_lut_matches_linear_scan() {
        // The ISO books are complete codes, so no window misses them. This one is
        // not: `0`, then two 14-bit codewords under the `1` prefix and a 15-bit one
        // under another, leaving most `1...` windows (all-ones included) unmatched,
        // in both a block that has codewords and prefixes that have none.
        static GAP_C: [u16; 4] = [
            0,
            0b10_0000_0000_0000,
            0b10_0000_0000_0001,
            0b110_0000_0000_0000,
        ];
        static GAP_L: [u8; 4] = [1, 14, 14, 15];
        static GAP: HuffBook = HuffBook::new(&GAP_C, &GAP_L);
        let books = PAIR_TABLES.iter().map(|t| return &t.book).chain([
            &super::super::codebooks::QUAD_A.book,
            &super::super::codebooks::QUAD_B.book,
            &GAP,
        ]);
        let mut s = 0x6A09_E667u32;
        let mut rng = move || {
            s = s.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            return s;
        };
        let (mut long_hits, mut misses) = (0usize, 0usize);
        for book in books {
            if book.codes.is_empty() {
                continue;
            }
            let mut windows: Vec<u32> = (0..4000).map(|_| return rng()).collect();
            windows.push(u32::MAX);
            for (&code, &len) in book.codes.iter().zip(book.lens) {
                if len > 0 {
                    let len_bits = u32::from(len);
                    windows.push((u32::from(code) << (32 - len_bits)) | (rng() >> len_bits));
                }
            }
            for w in windows {
                let bytes = [w.to_be_bytes(), rng().to_be_bytes()].concat();
                let (mut a, mut b) = (BitReader::new(&bytes), BitReader::new(&bytes));
                // The whole decode (first level, then the escape path), as
                // production runs it; `decode_long` alone only sees escapes.
                let fast = book.decode_index(&mut a);
                let slow = book.decode_linear(&mut b);
                assert_eq!(fast, slow, "symbol for window {w:#010x}");
                assert_eq!(
                    a.bit_pos(),
                    b.bit_pos(),
                    "bits consumed for window {w:#010x}"
                );
                match fast {
                    Some(i) if book.lens[i] > book.lut_bits => long_hits += 1,
                    None => misses += 1,
                    _ => {}
                }
            }
        }
        // The fixture must reach both outcomes the escape path exists for.
        assert!(long_hits > 1000, "{long_hits} long codewords decoded");
        assert!(misses > 0, "no invalid prefix exercised");
    }

    #[test]
    fn all_codebooks_complete_and_prefix_free() {
        // Every canonical ISO codebook must be a complete (Kraft = 1) prefix code.
        for (n, t) in PAIR_TABLES.iter().enumerate() {
            if t.dim == 0 {
                continue; // tables 0, 4, 14 are unused/empty
            }
            let k = t.book.kraft_sum();
            assert!((k - 1.0).abs() < 1e-9, "pair table {n}: Kraft = {k}");
            assert!(t.book.is_prefix_free(), "pair table {n} not prefix-free");
        }
        for (name, q) in [("A", &QUAD_A), ("B", &QUAD_B)] {
            let k = q.book.kraft_sum();
            assert!((k - 1.0).abs() < 1e-9, "count1 table {name}: Kraft = {k}");
            assert!(
                q.book.is_prefix_free(),
                "count1 table {name} not prefix-free"
            );
        }
    }

    #[test]
    fn pair_decode_with_signs() {
        // Real table 1: codeword "000" → (1,1); each non-zero gets a sign bit.
        // sign x = 1 (negative), sign y = 0 (positive) → (-1, 1).
        let bits = pack(&[(0b000, 3), (1, 1), (0, 1)]);
        let mut r = BitReader::new(&bits);
        assert_eq!(PAIR_TABLES[1].read(&mut r), (-1, 1));

        // Codeword "1" → (0,0), no sign bits.
        let zero_bits = pack(&[(0b1, 1)]);
        let mut zero_reader = BitReader::new(&zero_bits);
        assert_eq!(PAIR_TABLES[1].read(&mut zero_reader), (0, 0));
    }

    /// [`fast_pair`] gives books 16 to 31 two tables between them.
    #[test]
    fn books_of_a_family_have_one_table() {
        for (t, table) in PAIR_TABLES.iter().enumerate() {
            let (own, shared) = (build_pair(table), fast_pair(t));
            assert_eq!(own.bits, shared.bits, "table {t}");
            assert_eq!(own.lut, shared.lut, "table {t}");
        }
    }

    #[test]
    fn pair_decode_with_linbits() {
        // A synthetic 2×2 table with linbits=4: (1,1) is "000"; x==max(1) so read
        // 4 linbits then sign; same for y.
        static TL: PairTable = PairTable {
            book: HuffBook::new(&[0b1, 0b001, 0b01, 0b000], &[1, 3, 2, 3]),
            dim: 2,
            linbits: 4,
        };
        // (1,1) code "000"; x: +5 via linbits 0b0100=4 → x=1+4=5, sign 0 → +5;
        // y: linbits 0b0001=1 → y=1+1=2, sign 1 → -2.
        let bits = pack(&[(0b000, 3), (0b0100, 4), (0, 1), (0b0001, 4), (1, 1)]);
        let mut r = BitReader::new(&bits);
        assert_eq!(TL.read(&mut r), (5, -2));
    }

    #[test]
    fn quad_decode_bits_and_signs() {
        // count1 table B codes index i as the 4 bits of 15-i. Index 10 = (1,0,1,0)
        // → codeword 0b0101; then v=1 sign1→-1, x=1 sign0→+1.
        let bits = pack(&[(0b0101, 4), (1, 1), (0, 1)]);
        let mut r = BitReader::new(&bits);
        assert_eq!(QUAD_B.read(&mut r), (-1, 0, 1, 0));
    }

    fn mono_44k() -> FrameHeader {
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

    /// count1 table B codes quad index i as the 4 bits of 15-i,
    /// so the zero quad
    /// is `1111` and (1,0,0,0) is `0111` plus one sign bit.
    const ZERO_QUAD: (u32, u32) = (0b1111, 4);

    #[test]
    fn count1_quad_straddling_the_budget_is_dropped() {
        // Budget 6 bits: the zero quad ends at bit 4, then a (-1,0,0,0) quad starts
        // inside the budget and ENDS at bit 9 -- past it. FFmpeg and minimp3 drop it.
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

    #[test]
    fn count1_quad_reaching_line_576_is_kept_even_if_it_overruns() {
        // 143 zero quads fill lines 0..572; the 144th starts at bit 572, inside a
        // 574-bit budget, and ends at 577. The loop stops on the LINE limit, which
        // FFmpeg tests before the bit position, so this quad is kept.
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

    /// The LUT decode must be bit-identical to the reference linear scan:
    /// for
    /// every codeword in every book,
    /// both return the same symbol and consume the
    /// same number of bits — under several trailing-bit contexts (so escapes and
    /// the buffer boundary are exercised).
    /// This is the bit-exact gate for the LUT.
    #[test]
    #[cfg_attr(
        miri,
        ignore = "end-to-end / exhaustive: too slow to interpret under Miri (> 5 min)"
    )]
    fn lut_matches_linear_for_every_codeword() {
        fn check(book: &HuffBook) {
            for (i, &len) in book.lens.iter().enumerate() {
                if len == 0 {
                    continue;
                }
                let code = book.codes[i];
                for &filler in &[0u32, 0xFFFF_FFFF, 0xAAAA_AAAA, 0x5555_5555] {
                    let mut w = crate::bitio::BitWriter::new();
                    w.write(u32::from(code), u32::from(len));
                    w.write(filler, 24); // plenty of trailing bits to peek into
                    let bits = w.finish();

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
        for t in &PAIR_TABLES {
            if t.dim != 0 {
                check(&t.book);
            }
        }
        check(&QUAD_A.book);
        check(&QUAD_B.book);
    }

    #[test]
    fn region_bounds_long_and_short() {
        use crate::frame::GranuleSideInfo;
        let sfb = tables::sfb_long_offsets(44100);
        // Long: region0_count=7, region1_count=2 → i1=8 (sfb[8]=36), i2=11 (sfb[11]=62).
        let mut gi = GranuleSideInfo {
            big_values: 100,
            region0_count: 7,
            region1_count: 2,
            ..Default::default()
        };
        assert_eq!(region_bounds(&gi, sfb, 200, 44100), (36, 62));
        // Pure short window-switched: region0 fixed at 36.
        gi.window_switching = true;
        gi.block_type = BlockType::Short;
        assert_eq!(region_bounds(&gi, sfb, 200, 44100), (36, 200));
        // Start/Stop: region0 = sfb_long[8] (36 at 44.1 kHz, but rate-specific for LSF).
        gi.block_type = BlockType::Start;
        assert_eq!(region_bounds(&gi, sfb, 200, 44100), (36, 200));
        assert_eq!(
            region_bounds(&gi, tables::sfb_long_offsets(22050), 200, 22050).0,
            tables::sfb_long_offsets(22050)[8] as usize
        );
    }

    /// D16 gate:
    /// the fused long-block decode+dequant equals `decode` followed
    /// by `requantize::apply`,
    /// as f32 bit patterns,
    /// with the same rzero count
    /// and cursor -- every long-window block type (mixed flag too),
    /// all gains,
    /// scalefactors,
    /// preflag and `scalefac_scale`,
    /// at every sample rate.
    /// Short and mixed blocks at every rate,
    /// over random bits:
    /// the values,
    /// the rzero
    /// count and the untouched top against decoding and requantizing in turn.
    #[test]
    #[cfg_attr(miri, ignore = "randomised sweep: too slow to interpret under Miri")]
    #[allow(clippy::cast_possible_truncation)] // `rnd(n)` is below `n`
    fn fused_short_blocks_match_two_pass() {
        let mut s = 0x9E37_79B9_7F4A_7C15u64;
        let mut rnd = move |n: u64| {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            return s % n;
        };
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
            let mut sf = ScaleFactors::default();
            for v in &mut sf.long {
                *v = rnd(16) as u8;
            }
            for v in sf.short.iter_mut().flatten() {
                *v = rnd(16) as u8;
            }
            let main: Vec<u8> = (0..rnd(600)).map(|_| return rnd(256) as u8).collect();
            let start = rnd(64) as usize;
            let end = start + rnd(4096) as usize;
            let (mut p, mut q) = (start, start);
            let mut out = [0f32; GRANULE_LINES];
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

    #[test]
    #[cfg_attr(miri, ignore = "randomised sweep: too slow to interpret under Miri")]
    // Test-only: `rnd(n)` is below `n`, which fits every target type.
    #[allow(clippy::cast_possible_truncation)]
    fn fused_dequant_matches_two_pass() {
        let mut s = 0xD1B5_4A32_D192_ED03u64;
        let mut rnd = move |n: u64| {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            return s % n;
        };
        let rates = [44100, 48000, 32000, 22050, 24000, 16000, 11025, 12000, 8000];
        let blocks = [BlockType::Long, BlockType::Start, BlockType::Stop];
        let mut hdr = mono_44k();
        let mut coded = 0usize;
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
            let mut sf = ScaleFactors::default();
            for v in &mut sf.long {
                *v = rnd(16) as u8;
            }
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
        assert!(coded > 500_000, "{coded} coded lines");
    }

    /// D9 gate:
    /// the table decode must equal the reference decode -- the same 576
    /// coefficients,
    /// the same rzero count and the same cursor -- for every table,
    /// region layout and block type,
    /// on random,
    /// all-zero,
    /// all-one and truncated
    /// main data (the last exercises the zero-past-the-end rule),
    /// with budgets that
    /// end anywhere,
    /// including inside a codeword.
    #[test]
    #[cfg_attr(miri, ignore = "randomised sweep: too slow to interpret under Miri")]
    // Test-only: `rnd(n)` is below `n`, which fits every target type.
    #[allow(clippy::cast_possible_truncation)]
    fn fast_decode_matches_reference() {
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
            let len = rnd(520) as usize;
            let mode = trial % 5;
            let main: Vec<u8> = (0..len)
                .map(|_| match mode {
                    0 => return 0,
                    1 => return 0xFF,
                    // Sparse ones: long runs of short codewords and small values.
                    2 => return (rnd(256) & rnd(256) & rnd(256)) as u8,
                    _ => return rnd(256) as u8,
                })
                .collect();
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
        // The sweep must actually reach the coded paths, linbits escapes included.
        assert!(coded > 1_000_000, "{coded} coded lines");
        assert!(long_codes > 10_000, "{long_codes} escaped values");
    }
