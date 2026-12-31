//! Compare the Rust decoder with the player's previous C decoder.
//! Generate packets from deterministic noise so both implementations see exactly
//! the same compressed bytes,
//! without an external executable or audio download.

// What: Bring the code under test and the dev-only reference into separate namespaces.
// Why: Accidentally decoding twice with the same implementation would hide regressions.
// In TypeScript, `import * as reference from "opus"`.
use super::{
    Channels,
    Decoder,
    Error,
    RATE,
    decodes_silence,
};
use ::opus as reference;
use std::time::Instant;

// The RFC 6716 section 3.2.1 length limit applies to one encoded frame.
// The longest test packet contains three frames plus framing and length fields.
const FRAME_BYTES: usize = 1_275;
const PACKET_BYTES: usize = 3 * FRAME_BYTES + 2 * 2 + 2;
const FRAMES_PER_SECOND: usize = RATE as usize;
const TWENTY_MS: usize = FRAMES_PER_SECOND / 50;
const TWO_AND_HALF_MS: usize = TWENTY_MS / 8;
const SIXTY_MS: usize = 3 * TWENTY_MS;
const MAX_PACKET_FRAMES: usize = 2 * SIXTY_MS;
const ONE_I16_STEP: f32 = 1.0 / 32_768.0;

/// What:
/// Reproducible noise with a different value in each channel.
/// Why:
/// Identical channels would hide a stereo swap or accidental mono mix.
/// In TypeScript,
/// `state = Math.imul(state, 1664525) + 1013904223 | 0`.
fn noise(
    length: usize,
    state: &mut u32,
) -> Vec<f32> {
    let mut samples = Vec::with_capacity(length);
    for _ in 0..length {
        // Numerical Recipes linear congruential generator, with amplitude below half scale.
        *state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        samples.push((*state as i32 as f32) / (u32::MAX as f32));
    }
    return samples;
}

#[test]
fn the_android_self_test_decodes_a_mono_packet_into_two_silent_channels() {
    assert!(decodes_silence());
}

#[test]
fn required_framing_byte_and_packet_duration_are_checked() {
    let mut decoder = Decoder::new(Channels::Mono).expect("Opus layout");
    assert!(matches!(decoder.decode(&[]), Err(Error::EmptyPacket)));
    // RFC 6716 section 3.2.5, code 3 with a count of 20 ms frames.
    // The maximum packet is valid, one more frame or a count of zero is malformed.
    let toc = 0b11111_0_11;
    let count = (MAX_PACKET_FRAMES / TWENTY_MS) as u8;
    for invalid in [0, count + 1] {
        assert!(matches!(
            decoder.decode(&[toc, invalid]),
            Err(Error::MalformedPacket)
        ));
    }
    let samples = decoder
        .decode(&[toc, count])
        .expect("zero-byte frames are permitted");
    assert_eq!(samples.len(), MAX_PACKET_FRAMES);
}

#[test]
fn reset_discards_predictions_and_keeps_the_output_layout() {
    let mut encoder = reference::Encoder::new(
        RATE,
        reference::Channels::Mono,
        reference::Application::Audio,
    )
    .expect("mono encoder");
    let mut seed = RATE;
    let packet = encoder
        .encode_vec_float(&noise(TWENTY_MS, &mut seed), PACKET_BYTES)
        .expect("test packet");
    let mut decoder = Decoder::new(Channels::Stereo).expect("Opus layout");
    let first = decoder.decode(&packet).expect("first");
    assert_eq!(first.len(), TWENTY_MS * 2);
    assert!(
        first
            .as_chunks::<2>()
            .0
            .iter()
            .all(|[left, right]| return left == right)
    );
    assert_ne!(
        first,
        decoder
            .decode(&packet)
            .expect("with previous packet history")
    );
    decoder.reset();
    assert_eq!(first, decoder.decode(&packet).expect("after seeking"));
}

/// What:
/// Exercise both output layouts across SILK,
/// hybrid and CELT packets.
/// Why:
/// The entropy state catches an incorrect bit interpretation even on near silence.
/// PCM comparisons also catch errors in resampling,
/// channel order and overlap history.
/// In TypeScript,
/// `for (const packet of packets) compare(old.decode(packet), rust.decode(packet))`.
fn compare_stream(
    channels: Channels,
    frames: usize,
    bitrate: i32,
    application: reference::Application,
) -> u32 {
    let (layout, width) = match channels {
        Channels::Mono => (reference::Channels::Mono, 1),
        Channels::Stereo => (reference::Channels::Stereo, 2),
    };
    let mut encoder = reference::Encoder::new(RATE, layout, application).expect("encode");
    encoder
        .set_bitrate(reference::Bitrate::Bits(bitrate))
        .expect("test bitrate");
    let mut old = reference::Decoder::new(RATE, layout).expect("C reference");
    let mut rust = Decoder::new(channels).expect("Opus layout");
    let mut expected = vec![0.0; MAX_PACKET_FRAMES * width];
    let mut state = 93_231;
    let mut modes = 0;
    let mut elapsed = std::time::Duration::ZERO;
    let mut maximum = 0.0f32;
    // Same continuous packet sequence per case as the decoder selection comparison.
    const PACKETS: usize = 128;
    for _ in 0..PACKETS {
        let input = noise(frames * width, &mut state);
        let packet = encoder
            .encode_vec_float(&input, PACKET_BYTES)
            .expect("encode noise");
        // RFC 6716 table 2, five high bits in the table-of-contents byte.
        modes |= match packet[0] >> 3 {
            0..=11 => 1,
            12..=15 => 2,
            _ => 4,
        };
        let produced = old
            .decode_float(&packet, &mut expected, false)
            .expect("reference");
        let start = Instant::now();
        let actual = rust.decode(&packet).expect("Rust");
        elapsed += start.elapsed();
        assert_eq!(produced, frames);
        assert_eq!(actual.len(), produced * width);
        assert_eq!(
            rust.stream.final_range(),
            old.get_final_range().expect("entropy state")
        );
        for (&sample, &control) in actual.iter().zip(&expected) {
            let difference = (sample - control).abs();
            assert!(difference.is_finite());
            maximum = maximum.max(difference);
        }
    }
    eprintln!(
        "Opus {channels:?} {frames} frames at {bitrate} bps, {PACKETS} packets in {elapsed:?}, max error {maximum}"
    );
    assert!(
        maximum < ONE_I16_STEP,
        "largest sample difference {maximum}"
    );
    return modes;
}

#[test]
fn reference_packets_match_in_length_final_range_and_floating_point_audio() {
    use reference::Application::{
        Audio,
        LowDelay,
        Voip,
    };
    // Bitrates from the trial that produced each coding mode in the reference encoder.
    for channels in [Channels::Mono, Channels::Stereo] {
        let mut modes = 0;
        for (frames, bitrate, application) in [
            (TWENTY_MS, 10_000, Voip),
            (TWENTY_MS, 25_000, Voip),
            (TWENTY_MS, 128_000, Audio),
            (TWO_AND_HALF_MS, 128_000, LowDelay),
            (SIXTY_MS, 32_000, Audio),
        ] {
            modes |= compare_stream(channels, frames, bitrate, application);
        }
        assert_eq!(modes, 0b111, "exercise SILK, hybrid and CELT");
    }
}

/// What:
/// Compare both byte orders with the gain control in the previous decoder.
/// Why:
/// Swapping the gain bytes or losing the sign can turn attenuation into amplification.
/// In TypeScript,
/// `reference.setGain(gainQ8); compare(ogg, mp4, reference)`.
#[test]
fn both_header_byte_orders_apply_gain_once_including_after_a_seek() {
    use super::Header;
    let mut encoder = reference::Encoder::new(
        RATE,
        reference::Channels::Mono,
        reference::Application::Audio,
    )
    .expect("mono encoder");
    let mut seed = RATE;
    let packet = encoder
        .encode_vec_float(&noise(TWENTY_MS, &mut seed), PACKET_BYTES)
        .expect("test packet");
    let mut reference =
        reference::Decoder::new(RATE, reference::Channels::Mono).expect("mono decoder");
    let mut expected = vec![0.0; TWENTY_MS];
    let mut bare = Decoder::for_track(Channels::Mono, None).expect("container without extra data");
    let unscaled = bare.decode(&packet).expect("unscaled samples");
    assert!(Decoder::for_track(Channels::Mono, Some(Header::OpusHead(b"OpusHead"))).is_err());
    // Eight fractional bits. Include a fraction so the byte swap matters in both directions.
    const GAIN: i16 = 12 * 256 + 64;
    for gain in [GAIN, -GAIN] {
        reference.reset_state().expect("restart reference");
        reference.set_gain(i32::from(gain)).expect("signed gain");
        assert_eq!(
            reference
                .decode_float(&packet, &mut expected, false)
                .expect("decode"),
            TWENTY_MS
        );
        assert_ne!(expected, unscaled);
        // RFC 7845 section 5.1. One channel, no delay, unspecified input rate and mapping family zero.
        let mut header = b"OpusHead\x01\x01\0\0\0\0\0\0".to_vec();
        let mut mp4 = header.clone();
        mp4[b"OpusHead".len()] = 0;
        header.extend_from_slice(&gain.to_le_bytes());
        mp4.extend_from_slice(&gain.to_be_bytes());
        header.push(0);
        mp4.push(0);
        for record in [Header::OpusHead(&header), Header::PrefixedDOps(&mp4)] {
            let mut decoder =
                Decoder::for_track(Channels::Mono, Some(record)).expect("track header");
            let decoded = decoder.decode(&packet).expect("first packet");
            assert_eq!(decoded.len(), expected.len());
            // RFC 7845 section 5.1 specifies a power of ten. The reference decoder
            // uses a base-two approximation (opus_decoder.c, decode_gain).
            // Check the specified scale exactly, then compare the two implementations
            // in the input units used by the zero-gain control.
            let scale = 10_f64.powf(f64::from(gain) / (20.0 * 256.0)) as f32;
            for ((&sample, &control), &original) in decoded.iter().zip(&expected).zip(&unscaled) {
                assert_eq!(sample, original * scale);
                assert!(
                    (sample - control).abs() / scale < ONE_I16_STEP,
                    "{sample} vs {control}"
                );
            }
            if gain > 0 {
                assert!(decoded.iter().any(|sample| return sample.abs() > 1.0));
            }
            decoder.reset();
            assert_eq!(decoded, decoder.decode(&packet).expect("after seek"));
        }
    }
}
