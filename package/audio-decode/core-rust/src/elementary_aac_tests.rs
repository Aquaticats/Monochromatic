// SPDX-License-Identifier: LGPL-3.0-or-later
//! Compare complete AAC-LC restarts with fresh decoders,
//! including noise
//! synthesis,
//! previously borrowed output and a partial final access unit.

/// Reuse the transport fixtures,
/// both split and whole.
/// They exercise distinct
/// sample rates and channel configurations.
use super::{
    AAC,
    AAC_MONO,
};
use crate::aac::Decoder;
use rusty_aac_decoder::{
    decode::Decoder as Raw,
    parse_adts,
};

/// Strip the ADTS headers without interpreting any of the AAC coding.
fn split(mut data: &[u8]) -> Vec<&[u8]> {
    let mut blocks = Vec::new();
    while !data.is_empty() {
        let header = parse_adts(data).expect("ADTS header");
        blocks.push(&data[header.header_len..header.frame_length]);
        data = &data[header.frame_length..];
    }
    return blocks;
}

/// MPEG-4 AudioSpecificConfig for AAC-LC,
/// first 48 kHz stereo,
/// then 22.05 kHz mono.
const STREAMS: [(&[u8], [u8; 2]); 2] = [(AAC, [0x11, 0x90]), (AAC_MONO, [0x13, 0x88])];

#[test]
fn rewind_clears_noise_overlap_and_borrowed_output_after_good_and_damaged_packets() {
    for (bytes, config) in STREAMS {
        let packets = split(bytes);
        let mut fresh = Decoder::open(&config).expect("fresh layout");
        let samples: Vec<_> = packets
            .iter()
            .map(|packet| return fresh.decode(packet, 0, 0).expect("fresh packet"))
            .collect();
        let mut playback = Decoder::open(&config).expect("reusable layout");
        for (index, packet) in packets.iter().enumerate() {
            // Repeatedly restart from an arbitrary amount of already decoded audio.
            playback.reset();
            for (block, expected) in packets.iter().zip(&samples).take(index + 1) {
                assert!(playback.decode_borrowed(block, 0, 0).expect("replay") == expected);
            }
            let truncated = &packet[..packet.len() / 2];
            assert!(playback.decode(truncated, 0, 0).is_err());
            playback.reset();
            assert!(playback.decode(packets[0], 0, 0).expect("restart") == samples[0]);
        }
        // Dropping one packet's output must preserve its full synthesis history.
        playback.reset();
        for (index, packet) in packets.iter().enumerate() {
            if index % 2 == 0 {
                assert!(
                    playback
                        .decode(packet, u64::MAX, 0)
                        .expect("overlap")
                        .is_empty()
                );
            } else {
                assert!(playback.decode(packet, 0, 0).expect("output") == samples[index]);
            }
        }
    }
}

#[test]
fn in_place_rewind_is_limited_to_clean_fixed_layout_aac_lc() {
    for (bytes, config) in STREAMS {
        let header = parse_adts(bytes).expect("transport");
        let first = &bytes[header.header_len..header.frame_length];
        let mut raw = Raw::with_stream_config(
            rusty_aac_decoder::config::parse(&config).expect("AAC configuration"),
        )
        .expect("decoder");
        let initial = raw.decode(first, None).expect("valid").samples;
        assert!(raw.rewind_lc());
        assert!(raw.decode(first, None).expect("replay").samples == initial);
        assert!(raw.advance(&first[..first.len() / 2]).is_err());
        assert!(!raw.rewind_lc());
    }
    // The two explicit SBR profiles from the player AAC controls.
    for config in [[0x2b, 0x92, 0x08, 0x00], [0xeb, 0x09, 0x88, 0x00]] {
        let mut raw = Raw::with_stream_config(
            rusty_aac_decoder::config::parse(&config).expect("HE configuration"),
        )
        .expect("HE decoder");
        assert!(!raw.rewind_lc());
    }
}
