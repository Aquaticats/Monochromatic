// SPDX-License-Identifier: LGPL-3.0-or-later
//! Construct each byte layout independently of the parser.
//! The extended rate and FVER bytes come from FFmpeg n9.1 writing a 48 kHz AIFF-C file.

use super::{
    Access,
    Opened,
    Track,
};
use std::io::{
    Cursor,
    Read,
    Seek,
};

/// Construct an IFF parent with a pad byte outside each odd child.
fn form(
    kind: &[u8; 4],
    chunks: &[(&[u8; 4], &[u8])],
) -> Vec<u8> {
    let mut body = kind.to_vec();
    for (id, payload) in chunks {
        body.extend_from_slice(*id);
        body.extend_from_slice(&(payload.len() as u32).to_be_bytes());
        body.extend_from_slice(payload);
        if !payload.len().is_multiple_of(2) {
            body.push(0);
        }
    }
    let mut bytes = b"FORM".to_vec();
    bytes.extend_from_slice(&(body.len() as u32).to_be_bytes());
    bytes.extend(body);
    return bytes;
}

/// The plain COMM fields are identical in AIFF and AIFF-C.
fn common(
    channels: u16,
    frames: u32,
    bits: u16,
) -> Vec<u8> {
    let mut bytes = channels.to_be_bytes().to_vec();
    bytes.extend_from_slice(&frames.to_be_bytes());
    bytes.extend_from_slice(&bits.to_be_bytes());
    bytes.extend_from_slice(&[0x40, 0x0e, 0xbb, 0x80, 0, 0, 0, 0, 0, 0]);
    return bytes;
}

/// An SSND with zero offset and no block alignment.
fn sound(data: &[u8]) -> Vec<u8> {
    let mut bytes = vec![0; 2 * size_of::<u32>()];
    bytes.extend_from_slice(data);
    return bytes;
}

/// A stereo frame with the named compression tag and an empty Pascal string.
fn compressed(
    codec: &[u8; 4],
    bits: u16,
    data: &[u8],
) -> Vec<u8> {
    let mut fields = common(2, 1, bits);
    fields.extend_from_slice(codec);
    fields.extend_from_slice(&[0, 0]);
    let version = 0xa280_5140_u32.to_be_bytes();
    return form(
        b"AIFC",
        &[
            (b"FVER", &version),
            (b"COMM", &fields),
            (b"SSND", &sound(data)),
        ],
    );
}

/// Require the native path before inspecting any samples.
fn open<R: Read + Seek>(
    source: R,
    access: Access,
) -> Box<Track<R>> {
    let Opened::Ready(track) = Opened::open(source, access).expect("AIFF probe") else {
        panic!("expected an AIFF track");
    };
    assert!(matches!(*track, Track::Aiff(_)));
    assert!(!track.has_video());
    return track;
}

/// A rejected file remains usable by another probe at the same initial offset.
fn reject(
    file: &[u8],
    access: Access,
) {
    let prefix = b"held file prefix";
    let mut source = Cursor::new([prefix.as_slice(), file].concat());
    source.set_position(prefix.len() as u64);
    let Opened::Other(remaining) = Opened::open(source, access).expect("probe") else {
        panic!("unexpected AIFF acceptance");
    };
    assert_eq!(remaining.position(), prefix.len() as u64);
    assert_eq!(&remaining.get_ref()[prefix.len()..], file);
}

#[test]
fn signed_aiff_samples_are_left_aligned_in_whole_bytes() {
    for (bits, payload) in [
        (8, &[0x80, 0x40][..]),
        (12, &[0x80, 0x0f, 0x40, 0x0f]),
        (20, &[0x80, 0, 0x0f, 0x40, 0, 0x0f]),
        (32, &[0x80, 0, 0, 0, 0x40, 0, 0, 0]),
    ] {
        let bytes = form(
            b"AIFF",
            &[(b"COMM", &common(2, 1, bits)), (b"SSND", &sound(payload))],
        );
        let mut track = open(Cursor::new(bytes), Access::Complete);
        assert_eq!(track.rate(), 48_000);
        assert_eq!(track.channels(), 2);
        assert_eq!(track.duration_secs(), 1.0 / 48_000.0);
        assert_eq!(track.largest_packet_bytes(), payload.len() as u64);
        assert_eq!(track.next_chunk().expect("stereo"), [-1.0, 0.5]);
        assert!(track.next_chunk().expect("end").is_empty());
    }
}

#[test]
fn aifc_uses_the_tag_for_byte_order_float_width_and_law() {
    for (tag, bits, payload) in [
        (b"none", 8, &[0x80, 0x40][..]),
        (b"raw ", 8, &[0, 0xc0]),
        (b"twos", 16, &[0x80, 0, 0x40, 0]),
        (b"sowt", 16, &[0, 0x80, 0, 0x40]),
        (b"IN24", 24, &[0x80, 0, 0, 0x40, 0, 0]),
        (b"in32", 32, &[0x80, 0, 0, 0, 0x40, 0, 0, 0]),
        (b"23ni", 32, &[0, 0, 0, 0x80, 0, 0, 0, 0x40]),
    ] {
        let file = compressed(tag, bits, payload);
        let mut track = open(Cursor::new(file), Access::Held);
        assert_eq!(track.next_chunk().expect("stereo"), [-1.0, 0.5], "{tag:?}");
    }
    let single = [(-2.0_f32).to_be_bytes(), 1.25_f32.to_be_bytes()].concat();
    let double = [(-2.0_f64).to_be_bytes(), 1.25_f64.to_be_bytes()].concat();
    for file in [
        compressed(b"fl32", 32, &single),
        compressed(b"FL64", 64, &double),
    ] {
        let mut track = open(Cursor::new(file), Access::Complete);
        assert_eq!(track.next_chunk().expect("finite headroom"), [-2.0, 1.25]);
    }
    // With 16 original bits a compressed frame still has one byte per channel.
    for (tag, peak) in [(b"alaw", 5504.0), (b"ULAW", 32124.0)] {
        let file = compressed(tag, 16, &[0, 0x80]);
        let mut track = open(Cursor::new(file), Access::Complete);
        let magnitude = peak / -f32::from(i16::MIN);
        assert_eq!(track.next_chunk().expect("G.711"), [-magnitude, magnitude]);
    }
}

#[test]
fn malformed_fields_and_unsupported_compression_do_not_claim_the_handle() {
    let valid = common(1, 1, 8);
    let audio = sound(&[0x80]);
    let mut bad_rate = valid.clone();
    bad_rate[8..].fill(0);
    let mut negative = valid.clone();
    negative[8] |= 0x80;
    let mut bad_offset = audio.clone();
    bad_offset[..4].copy_from_slice(&2_u32.to_be_bytes());
    let mut truncated = form(b"AIFF", &[(b"COMM", &valid), (b"SSND", &audio)]);
    truncated.truncate(truncated.len() - 2);
    let mut outside = form(b"AIFF", &[(b"COMM", &valid), (b"SSND", &audio)]);
    outside[4..8].copy_from_slice(&12_u32.to_be_bytes());
    for file in [
        truncated,
        outside,
        compressed(b"ima4", 16, &[0; 68]),
        compressed(
            b"fl32",
            32,
            &[f32::INFINITY.to_be_bytes(), 0.0_f32.to_be_bytes()].concat(),
        ),
        form(b"AIFS", &[(b"COMM", &valid)]),
        form(b"AIFC", &[(b"COMM", &valid)]),
        form(b"AIFF", &[(b"COMM", &valid)]),
        form(b"AIFF", &[(b"COMM", &valid), (b"COMM", &valid)]),
        form(b"AIFF", &[(b"SSND", &audio), (b"SSND", &audio)]),
        form(b"AIFF", &[(b"COMM", &valid), (b"SSND", &bad_offset)]),
        form(b"AIFF", &[(b"COMM", &valid), (b"SSND", &[])]),
    ] {
        reject(&file, Access::Complete);
    }
    for fields in [
        bad_rate,
        negative,
        common(0, 1, 8),
        common(1, 0, 8),
        common(1, 2, 8),
        common(1, 1, 33),
    ] {
        reject(
            &form(b"AIFF", &[(b"COMM", &fields), (b"SSND", &audio)]),
            Access::Complete,
        );
    }
}

#[path = "aiff_stream_tests.rs"]
mod stream;

#[test]
fn common_fields_report_sound_without_reading_an_audio_payload() {
    use super::Description;
    let plain = common(2, 48_000, 20);
    assert!(Description::from_comm(&plain[..plain.len() - 1], false).is_err());
    assert!(Description::from_comm(&plain, true).is_err());
    let pcm = Description::from_comm(&plain, false).expect("AIFF");
    assert_eq!(pcm.rate(), 48_000);
    assert_eq!(pcm.channels(), 2);
    assert_eq!(pcm.duration_secs(), 1.0);
    assert_eq!(pcm.bits_per_sample(), Some(20));
    assert_eq!(pcm.bit_rate_bps(), 48_000 * 2 * 24);
    assert_eq!(pcm.codec_name(), "PCM");
    assert!(!pcm.is_float());
    for (code, name) in [(b"alaw", "A-law"), (b"ulaw", "mu-law")] {
        let fields = [common(1, 48_000, 16), code.to_vec()].concat();
        let law = Description::from_comm(&fields, true).expect("G.711");
        assert_eq!(law.bits_per_sample(), None);
        assert_eq!(law.bit_rate_bps(), 48_000 * 8);
        assert_eq!(law.codec_name(), name);
    }
    let fields = [common(2, 48_000, 64), b"fl64".to_vec()].concat();
    let float = Description::from_comm(&fields, true).expect("float");
    assert!(float.is_float());
    assert_eq!(float.bits_per_sample(), Some(64));
}
