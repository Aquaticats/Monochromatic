//! Checks that the buffered ADTS length scan agrees with the playback parser.
//! Every header bit and every legal 13-bit frame length are compared.

use super::{
    ADTS_PREFIX,
    Header,
    MAX_BYTES,
};

/// Verify the buffered length scan against the full playback parser.
/// Change each bit alone,
/// then exercise every legal 13-bit length field
/// with and without the optional two-byte checksum,
/// including short frames.
#[test]
fn buffered_lengths_match_the_playback_parser() {
    let data = include_bytes!("../../../music-player/desktop-app/fixture/seek.aac");
    let first = Header::parse(data).expect("ADTS");
    let check = |bytes: &[u8]| {
        let expected = Header::parse(bytes)
            .filter(|other| return first.compatible(other))
            .map(|other| return other.bytes);
        assert_eq!(first.next_length(bytes), expected, "{bytes:?}");
    };
    for size in 0..ADTS_PREFIX {
        check(&first.prefix[..size]);
    }
    for index in 0..ADTS_PREFIX {
        for bit in 0..u8::BITS {
            let mut header = first.prefix;
            header[index] ^= 1 << bit;
            check(&header);
        }
    }
    for absent in [0, 1] {
        for bytes in 0..=MAX_BYTES {
            let mut header = first.prefix;
            header[1] = (header[1] & !1) | absent;
            header[3] = (header[3] & !3) | (bytes >> 11) as u8;
            header[4] = (bytes >> 3) as u8;
            header[5] = (header[5] & 31) | (bytes << 5) as u8;
            check(&header);
        }
    }
}
