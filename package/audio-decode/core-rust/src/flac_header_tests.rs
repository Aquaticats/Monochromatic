//! Test header parsing separately from the subframes,
//! as a stream scanner would use it.

/// What:
/// read the header and calculate its checksum independently of frame decoding.
/// Why:
/// malformed field controls need a valid checksum to distinguish parser errors.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { crc8, frameHeader } from "./flac_header";
/// ```
use super::{
    crc8,
    frame_header,
};

/// What:
/// append a checksum to a test prefix,
/// retaining exactly the bytes a scanner needs.
/// Why:
/// one-byte truncations must fail even without attempting to decode audio.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checked(prefix: Uint8Array) { return Uint8Array.of(...prefix, crc8(prefix)); }
/// ```
fn checked(prefix: &[u8]) -> Vec<u8> {
    // Own a variable-length copy to add the checksum without changing the caller's array.
    let mut packet = prefix.to_vec();
    packet.push(crc8(prefix));
    return packet;
}

/// Verify variable-block numbering and the maximum 36-bit sample offset in a seven-byte field.
#[test]
fn sample_index_can_exceed_the_fixed_block_frame_number_limit() {
    // Variable-block sync, 192 samples, STREAMINFO rate, eight independent 32-bit channels.
    let mut prefix = vec![0xff, 0xf9, 0x10, 0x7e, 0xfe];
    // Six continuation bytes carry six payload bits each. All are set.
    prefix.extend([0xbf; 6]);
    // Borrow the finished header just for parsing. No caller-supplied depth is needed.
    let parsed = frame_header(&checked(&prefix), 0).expect("36-bit sample number");
    // The largest legal sample index must survive without rounding to float.
    assert_eq!(parsed.number, (1_u64 << 36) - 1);
    assert!(parsed.variable_block_size);
    assert_eq!(parsed.channels, 8);
    assert_eq!(parsed.bits_per_sample, 32);
    assert_eq!(parsed.samples, 192);
    assert_eq!(parsed.sample_rate, 0);
    // Include both the prefix and its checksum in the scanner's skip distance.
    assert_eq!(parsed.header_bytes, prefix.len() + 1);
    // The same index is illegal for a fixed-block stream.
    prefix[1] = 0xf8;
    assert!(frame_header(&checked(&prefix), 32).is_err());
}

/// Compact and explicit rate codes measure samples per second in different units.
#[test]
fn rate_fields_follow_the_frame_number_and_extended_block_length() {
    // Each entry supplies the four-bit rate code and any accompanying bytes.
    let rates: &[(u8, &[u8])] = &[
        (10, &[]),
        (12, &[48]),
        (13, &48_000_u16.to_be_bytes()),
        (14, &4_800_u16.to_be_bytes()),
    ];
    for &(code, extra) in rates {
        // Two-byte frame number 128, followed by the big-endian block length minus one.
        let mut prefix = vec![0xff, 0xf8, 0x70 | code, 0, 0xc2, 0x80, 0xff, 0xfe];
        prefix.extend_from_slice(extra);
        // Missing depth in the header resolves against STREAMINFO, including odd widths.
        let packet = checked(&prefix);
        let parsed = frame_header(&packet, 17).expect("extended block and clock");
        assert!(!parsed.variable_block_size);
        assert_eq!(parsed.number, 128);
        assert_eq!(parsed.samples, 65535);
        assert_eq!(parsed.sample_rate, 48_000);
        assert_eq!(parsed.bits_per_sample, 17);
        // A scanner must wait for the full prefix, including the last checksum byte.
        for length in 0..packet.len() {
            assert!(frame_header(&packet[..length], 17).is_err());
        }
    }
}

/// Header width and STREAMINFO must agree,
/// and either can supply the width on its own.
#[test]
fn missing_reserved_or_conflicting_sample_widths_are_rejected() {
    // Code zero delegates to the stream. Widths outside FLAC's 4 through 32 range are invalid.
    let implicit = checked(&[0xff, 0xf8, 0x10, 0, 0]);
    assert!(frame_header(&implicit, 4).is_ok());
    for width in [0, 3, 33] {
        assert!(frame_header(&implicit, width).is_err());
    }
    // A three-bit precision code of four means 16-bit samples.
    let explicit = checked(&[0xff, 0xf8, 0x10, 4 << 1, 0]);
    assert!(frame_header(&explicit, 0).is_ok());
    assert!(frame_header(&explicit, 16).is_ok());
    assert!(frame_header(&explicit, 24).is_err());
}

/// Guard against false sync words in audio when searching for a subsequent header.
#[test]
fn invalid_header_fields_fail_even_with_recomputed_checksums() {
    // Control prefix with 192 samples and a single independent channel.
    let control = [0xff, 0xf8, 0x10, 0, 0];
    assert!(frame_header(&checked(&control), 16).is_ok());
    // Each malformed prefix is otherwise complete through its final CRC byte.
    let cases: &[(&str, &[u8])] = &[
        ("sync", &[0xff, 0xfa, 0x10, 0, 0]),
        ("reserved channel", &[0xff, 0xf8, 0x10, 0xb0, 0]),
        ("reserved depth", &[0xff, 0xf8, 0x10, 6, 0]),
        ("reserved low bit", &[0xff, 0xf8, 0x10, 1, 0]),
        ("reserved block", &[0xff, 0xf8, 0, 0, 0]),
        ("oversized block", &[0xff, 0xf8, 0x70, 0, 0, 0xff, 0xff]),
        ("reserved rate", &[0xff, 0xf8, 0x1f, 0, 0]),
        ("explicit zero rate", &[0xff, 0xf8, 0x1c, 0, 0, 0]),
        ("stray continuation", &[0xff, 0xf8, 0x10, 0, 0x80]),
        ("invalid prefix", &[0xff, 0xf8, 0x10, 0, 0xff]),
        ("invalid continuation", &[0xff, 0xf8, 0x10, 0, 0xc2, 0xc0]),
        ("overlong number", &[0xff, 0xf8, 0x10, 0, 0xc0, 0x80]),
    ];
    for &(name, prefix) in cases {
        // The error message identifies the specific control if a case is accepted.
        assert!(frame_header(&checked(prefix), 16).is_err(), "{name}");
    }
}
