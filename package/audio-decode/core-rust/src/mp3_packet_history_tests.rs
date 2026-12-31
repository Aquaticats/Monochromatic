//! Checks that packet seeks prime the Layer III bit reservoir before synthesis.
//! The middle packet must match sequential decoding after the reservoir refill.

use super::PacketDecoder;

/// FFmpeg n9.1 packet position and size for `seek-8khz.mp3`.
const FIRST: usize = 261;
/// Frame size of the 8 kHz MPEG-2.5 fixture.
const SIZE: usize = 72;

/// The seek history must cover the reservoir and the two synthesis frames.
#[test]
fn packet_seeks_prime_the_bit_reservoir_before_synthesis() {
    let file = include_bytes!("../../../music-player/desktop-app/fixture/seek-8khz.mp3");
    let (packets, _) = file[FIRST..].as_chunks::<SIZE>();
    let mut decoder = PacketDecoder::from_packet(&packets[0]).expect("packet decoder");
    let frames = decoder.frames(&packets[0]).expect("frames");
    assert_eq!(
        decoder
            .single_packet_frames(&packets[0][..4], SIZE)
            .expect("header"),
        Some(frames as u32)
    );
    assert_eq!(
        decoder
            .single_packet_frames(&packets[0][..4], SIZE * 2)
            .expect("multiple"),
        None
    );
    let target = packets.len() / 2;
    let mut expected = Vec::new();
    for packet in &packets[..=target] {
        expected = decoder.decode(packet, 0, 0).expect("sequential decode");
    }
    assert!(decoder.prime(&packets[0]).is_err());
    for bound in [None, Some(SIZE)] {
        decoder.reset();
        let lookback = (decoder.seek_history_frames(bound) / frames) as usize;
        let synthesis = (decoder.synthesis_history_frames() / frames) as usize;
        assert!(lookback > synthesis);
        for packet in &packets[target - lookback..target - synthesis] {
            decoder.prime(packet).expect("preceding main data");
        }
        for packet in &packets[target - synthesis..target] {
            assert!(
                decoder
                    .decode(packet, u64::MAX, 0)
                    .expect("warm-up")
                    .is_empty()
            );
        }
        let actual = decoder.decode(&packets[target], 0, 0).expect("target");
        assert_eq!(actual, expected);
    }
}
