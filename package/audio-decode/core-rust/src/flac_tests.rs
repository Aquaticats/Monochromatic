//! Exercise actual player recordings and construct small FLAC frames for uncommon field combinations.

/// What:
/// exercise the public decoder and inspect the parsed header.
/// Why:
/// a fixture that opens successfully still needs verification at the sample boundary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { decodeFrame, frameHeader } from "./flac";
/// import * as header from "./flac_header";
/// ```
use super::{
    decode_frame,
    frame_header,
    header,
};

/// What:
/// compare all packets of the player's 32-bit recording with independent sample controls.
/// Why:
/// a broken channel sign,
/// lost side bit or wrong block length changes the output.
/// The packet offsets come from `ffprobe -show_entries packet=pos,size`.
/// Sample controls come from `ffmpeg -i loud-32-bit-mid-side.flac -f s32le -` on FFmpeg n9.1.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test("loud stereo", () => assert.deepEqual(samples.slice(0, 4), expected));
/// ```
#[test]
fn player_loud_stereo_has_the_reference_edges_and_peak() {
    // `include_bytes!` embeds the shared player fixture in the test binary.
    let file =
        include_bytes!("../../../music-player/desktop-app/fixture/loud-32-bit-mid-side.flac");
    // Measured packet boundaries include the frame checksum and exclude FLAC metadata.
    let boundaries = [8304, 31312, 54329, file.len()];
    // The player gets a continuous sequence of interleaved stereo samples.
    let mut samples = Vec::new();
    // `windows` supplies adjacent start/end pairs without special handling for the final packet.
    for (number, range) in boundaries.windows(2).enumerate() {
        // Borrow the whole packet, without its neighbors.
        let packet = &file[range[0]..range[1]];
        // A fixture with an invalid header fails the test immediately.
        let parsed = frame_header(packet, 32).expect("loud FLAC header");
        // Verify the actual encoding, so replacing the fixture with independent stereo cannot pass.
        assert_eq!(parsed.assignment, header::MID_SIDE);
        assert_eq!(parsed.number, number as u64);
        assert_eq!(parsed.channels, 2);
        assert_eq!(parsed.sample_rate, 48_000);
        // Preserve all samples through the final short block.
        samples.extend(decode_frame(packet, 32).expect("loud FLAC frame"));
    }
    // FFmpeg n9.1 reports 12000 samples per channel in this fixture.
    assert_eq!(samples.len(), 12_000 * 2);
    // Convert the signed 32-bit reference to the player's exact float precision.
    let scale = (1_u64 << 31) as f32;
    // Compare the initial pairs and last pair against the reference.
    let start = [1_345_116, 1_813_919, 120_092_859, 119_631_067];
    let end = [-117_476_875, -117_655_120];
    // `map` transforms a fixed array without building a second recording.
    assert_eq!(
        samples[..start.len()],
        start.map(|n| return n as f32 / scale)
    );
    // End at the actual last sample rather than the nominal full block length.
    assert_eq!(
        samples[samples.len() - end.len()..],
        end.map(|n| return n as f32 / scale)
    );
    // The largest absolute value in the signed reference is its most negative sample.
    let peak = samples.iter().copied().map(f32::abs).fold(0.0, f32::max);
    assert_eq!(peak, 2_063_524_614_i32 as f32 / scale);
}

/// Check the first packet of the player's mono recording,
/// including negative 24-bit values.
/// The byte range and PCM integers come from `ffprobe -show_packets` and `ffmpeg -f s24le`.
#[test]
fn player_mono_preserves_signed_twenty_four_bit_samples() {
    // Compile-time fixture access works in the package sandbox.
    let file = include_bytes!("../../../music-player/desktop-app/fixture/seek.flac");
    // Use the demuxed first packet, independently measured with FFprobe.
    let first = &file[8256..8256 + 2926];
    // Zero asks the decoder to use the explicit width in the frame.
    let samples = decode_frame(first, 0).expect("mono fixture");
    let scale = (1_u32 << 23) as f32;
    // FFmpeg produced these signed integers at the beginning of the first block.
    let start = [-1_627_893, -1_267_503, 1_654_503, -2_022_275];
    assert_eq!(
        samples[..start.len()],
        start.map(|n| return n as f32 / scale)
    );
}

/// What:
/// write signed or unsigned fields in FLAC's most-significant-bit-first order.
/// Why:
/// controlled residuals can force arithmetic and validation branches that encoders avoid.
/// A pair is (field width,
/// low bits of the value).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function frame(channels: number, count: number, fields: [number, bigint][]): Uint8Array;
/// ```
fn frame(
    assignment: u8,
    count: u8,
    fields: &[(u8, i64)],
) -> Vec<u8> {
    // Fixed-block sync, explicit one-byte block size, rate and depth from STREAMINFO, frame zero.
    let mut packet = vec![0xff, 0xf8, 0x60, assignment << 4, 0, count - 1];
    // Use a valid header to reach the payload parser.
    packet.push(header::crc8(&packet));
    // A new byte starts with a zero fill for any padding at the end.
    let mut used = 0;
    for &(width, value) in fields {
        // Store only the requested low bits, in descending significance.
        for shift in (0..width).rev() {
            if used == 0 {
                packet.push(0);
            }
            // A field can cross a byte boundary.
            let byte = packet.last_mut().expect("field byte");
            // Write this bit through the mutable byte reference.
            *byte |= (((value >> shift) & 1) as u8) << (7 - used);
            used = (used + 1) % 8;
        }
    }
    // Append the frame CRC in big-endian order.
    packet.extend(header::crc16(&packet).to_be_bytes());
    return packet;
}

/// Every missing byte,
/// either bad checksum and any nonzero padding must invalidate the packet.
#[test]
fn corrupt_packets_do_not_yield_partial_samples() {
    // One 12-bit constant leaves half a byte of mandatory zero padding.
    let clean = frame(0, 1, &[(8, 0), (12, -1024)]);
    assert_eq!(decode_frame(&clean, 12).expect("clean constant"), [-0.5]);
    for length in 0..clean.len() {
        // Includes a full header followed by a missing body or missing footer.
        assert!(decode_frame(&clean[..length], 12).is_err());
    }
    // Corrupt just the frame checksum.
    let mut damaged = clean.clone();
    *damaged.last_mut().expect("footer") ^= 1;
    assert!(frame_header(&damaged, 12).is_ok());
    assert!(decode_frame(&damaged, 12).is_err());
    // Corrupt a header byte while retaining a valid sync word.
    damaged[4] ^= 1;
    assert!(frame_header(&damaged, 12).is_err());
    // Both malformed payloads still have matching checksums.
    let padding = frame(0, 1, &[(8, 0), (12, -1024), (1, 1)]);
    assert!(decode_frame(&padding, 12).is_err());
    let trailing = frame(0, 1, &[(8, 0), (12, -1024), (8, 0)]);
    assert!(decode_frame(&trailing, 12).is_err());
}

/// Verify reversal of every stereo assignment using both signs of a full-width difference.
#[test]
fn stereo_restores_the_extra_side_bit_and_rounds_negative_odd_differences_down() {
    // Two opposite full-scale pairs need all 33 bits. The small pair tests exact rounding.
    let high = i64::from(i32::MAX);
    let low = i64::from(i32::MIN);
    let side = high - low;
    // A verbatim subframe begins with the seven-bit coding method one, then no wasted bits.
    let left = [(8, 2), (32, high), (32, low), (32, 0)];
    let right = [(8, 2), (32, low), (32, high), (32, 1)];
    let average = [(8, 2), (32, -1), (32, -1), (32, 0)];
    let difference = [(8, 2), (33, side), (33, -side), (33, -1)];
    for (assignment, a, b) in [
        (header::LEFT_SIDE, left, difference),
        (header::RIGHT_SIDE, difference, right),
        (header::MID_SIDE, average, difference),
    ] {
        // The same actual sample pairs must result from each wire representation.
        let packet = frame(assignment, 3, &[a, b].concat());
        let decoded = decode_frame(&packet, 32).expect("wide stereo");
        assert_eq!(decoded, [1.0, -1.0, -1.0, 1.0, 0.0, 1.0 / -low as f32]);
    }
    // This side and left sample imply a right sample outside signed 8-bit range.
    let overflow = frame(header::LEFT_SIDE, 1, &[(8, 0), (8, 127), (8, 0), (9, -1)]);
    assert!(decode_frame(&overflow, 8).is_err());
}

/// Recheck the final sample after restoring omitted low bits in each independent channel.
#[test]
fn independent_channels_restore_wasted_bits_even_at_single_bit_precision() {
    // Channel zero omits three bits, channel one omits seven and channel two is unshifted.
    let packet = frame(
        2,
        2,
        &[
            (8, 1),
            (3, 1),
            (5, -8),
            (8, 1),
            (7, 1),
            (1, -1),
            (8, 0),
            (8, 32),
        ],
    );
    let decoded = decode_frame(&packet, 8).expect("wasted bits");
    assert_eq!(decoded, [-0.5, -1.0, 0.25, -0.5, -1.0, 0.25]);
}

/// Fixed order one with a Rice-coded first partition and raw second partition.
#[test]
fn rice_partitions_skip_warmup_only_in_the_first_partition() {
    // Start at 10. The Rice parameter is one, with unary quotient one and remainder zero (+1).
    // The second partition escapes to raw signed three-bit residuals (-2 and +3).
    let fields = [
        (8, 9 << 1),
        (8, 10),
        (2, 0),
        (4, 1),
        (4, 1),
        (2, 1),
        (1, 0),
        (4, 15),
        (5, 3),
        (3, -2),
        (3, 3),
    ];
    let packet = frame(0, 4, &fields);
    let decoded = decode_frame(&packet, 8).expect("partitioned fixed prediction");
    assert_eq!(decoded, [10, 11, 9, 12].map(|n| return n as f32 / 128.0));
}

/// A predictor can consume the entire first partition in older encodings.
/// Its Rice parameter is still present.
/// The second partition contains two zero residuals.
#[test]
fn a_warmup_only_first_partition_still_consumes_its_parameter() {
    // Fixed order two predicts a unit ramp from the two seed values.
    let mut fields = vec![(8, 10 << 1), (8, 1), (8, 2), (2, 0), (4, 1)];
    for parameter in [&[(4, 0)][..], &[(4, 15), (5, 3)][..]] {
        let header = fields.len();
        fields.extend_from_slice(parameter);
        // Escape to zero bits per residual for the second partition.
        fields.extend_from_slice(&[(4, 15), (5, 0)]);
        let packet = frame(0, 4, &fields);
        let actual = decode_frame(&packet, 8).expect("warm-up exactly fits the first partition");
        assert_eq!(
            actual,
            [1, 2, 3, 4].map(|value| return value as f32 / 128.0)
        );
        fields.truncate(header);
    }
}

/// One signed LPC coefficient with a shift and a Rice2 zero-width escape.
#[test]
fn linear_prediction_rounds_negative_values_and_handles_zero_residuals() {
    // Divide the previous value by two. The zero-width escape omits all three residuals.
    let packet = frame(
        0,
        4,
        &[
            (8, 32 << 1),
            (8, -7),
            (4, 1),
            (5, 1),
            (2, 1),
            (2, 1),
            (4, 0),
            (5, 31),
            (5, 0),
        ],
    );
    let decoded = decode_frame(&packet, 8).expect("linear prediction");
    assert_eq!(decoded, [-7, -4, -2, -1].map(|n| return n as f32 / 128.0));
}

/// Every Rice2 parameter,
/// including widths that cross a machine word,
/// must preserve
/// the independently generated signed residual.
/// The predictor order is zero.
#[test]
fn rice_words_and_scalar_tail_agree_for_every_remainder_width() {
    // Thirty-one is the escape parameter. The other codes specify a remainder width.
    for k in 0..31 {
        let mut fields = vec![(8, 8 << 1), (2, 1), (4, 0), (5, k)];
        let mut expected = Vec::new();
        // Exercise multiple refills and short tails at different bit offsets.
        for step in 0..=u8::MAX / 2 {
            // Quotients that cross the register are valid only for short remainders.
            let quotient = if step == 0 && k < 24 { 95 } else { step % 3 };
            // Append a unary run and its terminator separately to allow more than 64 bits.
            for _ in 0..quotient {
                fields.push((1, 0));
            }
            fields.push((1, 1));
            let mask = (1_i64 << k) - 1;
            let tail = (i64::from(step) * 31) & mask;
            fields.push((k as u8, tail));
            let folded = (i64::from(quotient) << k) | tail;
            // Derive signed magnitudes with division rather than the decoder's XOR shortcut.
            let value = if folded % 2 == 0 {
                folded / 2
            } else {
                -(folded / 2) - 1
            };
            expected.push(value as f32 / (1_u64 << 31) as f32);
        }
        let packet = frame(0, expected.len() as u8, &fields);
        assert_eq!(
            decode_frame(&packet, 32).expect("Rice2 values"),
            expected,
            "k={k}"
        );
    }
}

/// Check that alignment shortcuts preserve the signed endpoints and exact byte order.
#[test]
fn aligned_and_unaligned_verbatim_samples_preserve_sign_and_amplitude() {
    for depth in [8_u8, 12, 16, 20, 24, 32] {
        let bound = 1_i64 << (depth - 1);
        // Verbatim coding method, followed by values with and without a sign bit.
        let values = [-bound, -1, 0, 1, bound - 1];
        let mut fields = vec![(8, 2)];
        for value in values {
            fields.push((depth, value));
        }
        let packet = frame(0, values.len() as u8, &fields);
        let expected = values.map(|sample| return sample as f32 / bound as f32);
        assert_eq!(
            decode_frame(&packet, depth).expect("verbatim PCM"),
            expected
        );
    }
}

/// Every packet has a valid checksum so a failure must come from the coded channel itself.
#[test]
fn malformed_subframes_are_rejected_before_using_their_values() {
    // Reference subframe for a channel with two constant samples.
    let clean = frame(0, 2, &[(8, 0), (8, 64)]);
    assert_eq!(decode_frame(&clean, 8).expect("clean control"), [0.5; 2]);
    // Each entry names a distinct invalid field or missing payload.
    let cases: &[(&str, &[(u8, i64)])] = &[
        ("reserved bit", &[(8, 128)]),
        ("reserved type", &[(8, 4)]),
        ("all bits wasted", &[(8, 1), (8, 1)]),
        ("incomplete verbatim", &[(8, 2), (8, 1)]),
        ("order exceeds block", &[(8, 12 << 1)]),
        ("reserved precision", &[(8, 32 << 1), (8, 0), (4, 15)]),
        ("negative shift", &[(8, 32 << 1), (8, 0), (4, 0), (5, -1)]),
        ("reserved method", &[(8, 8 << 1), (2, 2)]),
        ("fractional partition", &[(8, 8 << 1), (2, 0), (4, 2)]),
        (
            "warmup exceeds partition",
            &[(8, 10 << 1), (16, 0), (2, 0), (4, 1)],
        ),
        (
            "the whole block consists only of warmup",
            &[(8, 10 << 1), (16, 0), (2, 0), (4, 0), (4, 0)],
        ),
        (
            "missing unary terminator",
            &[(8, 8 << 1), (2, 0), (4, 0), (4, 0), (16, 0)],
        ),
        (
            "Rice quotient overflow",
            &[(8, 8 << 1), (2, 1), (4, 0), (5, 30), (5, 1)],
        ),
        (
            "reserved residual",
            &[(8, 8 << 1), (2, 1), (4, 0), (5, 30), (4, 1), (30, -1)],
        ),
        (
            "prediction overflow",
            &[(8, 9 << 1), (8, 127), (2, 0), (4, 0), (4, 0), (3, 1)],
        ),
    ];
    for &(name, fields) in cases {
        // A malformed sample must never escape as playable audio.
        let packet = frame(0, 2, fields);
        assert!(decode_frame(&packet, 8).is_err(), "{name}");
    }
}

/// Compare every byte prefix at every alignment with one unary code at a time.
/// Read past the last residual to catch a partial code consumed by mistake.
#[test]
fn unary_prefixes_preserve_the_next_field_at_every_alignment() {
    use super::bits::Bits;
    let width = u8::BITS as u8;
    for offset in 0..width {
        for byte in u8::MIN..=u8::MAX {
            // A zero prefix followed by set bits exercises a run spanning bytes.
            let mut data = [u8::MAX; size_of::<u64>() * 2];
            let head = (u16::from(byte) << width | u16::from(u8::MAX)) >> offset;
            data[..size_of::<u16>()].copy_from_slice(&head.to_be_bytes());
            let mut fast = Bits::new(&data);
            let mut slow = Bits::new(&data);
            fast.read(offset).expect("leading bits");
            slow.read(offset).expect("leading bits");
            let mut results = [0; u8::BITS as usize];
            fast.rice_partition(0, &mut results).expect("batch");
            for value in results {
                let folded = slow.zeros(u32::MAX).expect("one code");
                let expected = i64::from(folded >> 1) ^ -i64::from(folded & 1);
                assert_eq!(value, expected, "prefix {byte}, offset {offset}");
            }
            assert_eq!(
                fast.read(width).expect("next"),
                slow.read(width).expect("next")
            );
            assert_eq!(fast.unread_bytes(), slow.unread_bytes());
        }
    }
}

/// A pair that crosses the end of a loaded word must leave its second code intact.
/// Compare at every starting bit with the scalar unary and remainder readers.
#[test]
fn wide_rice_pairs_and_odd_tails_stop_at_the_same_bit_as_single_codes() {
    use super::bits::Bits;

    // A rising byte sequence covers long and short quotients.
    // The run of set bits supplies dense pairs with no unary prefix.
    let mut bytes: Vec<_> = (u8::MIN..=u8::MAX).collect();
    bytes.extend([u8::MAX; u8::MAX as usize]);
    for offset in 0..u8::BITS as u8 {
        // Include the single-code widths at either edge of the paired path.
        for width in 15..=25 {
            let mut input = Bits::new(&bytes);
            let mut single = Bits::new(&bytes);
            input.read(offset).expect("prefix");
            single.read(offset).expect("prefix");
            // The upper half of the input remains for the dense pairs and the sentinel.
            let mut values = [0; u8::MAX as usize / 2];
            input
                .rice_partition(width, &mut values)
                .expect("wide residuals");
            for value in values {
                let quotient = single.zeros(u32::MAX >> width).expect("unary quotient");
                let remainder = single.read(width).expect("remainder");
                let folded = (i64::from(quotient) << width) + remainder as i64;
                let magnitude = folded / 2;
                let expected = if folded % 2 == 0 {
                    magnitude
                } else {
                    -magnitude - 1
                };
                assert_eq!(value, expected, "width {width} at offset {offset}");
            }
            let sentinel = u8::BITS as u8;
            assert_eq!(
                input.read(sentinel).expect("next"),
                single.read(sentinel).expect("next")
            );
            assert_eq!(input.unread_bytes(), single.unread_bytes());
        }
    }
}
