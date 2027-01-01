// SPDX-License-Identifier: LGPL-3.0-or-later
//! Check WAVE format tags,
//! integer precision and floating point limits.

/// Use the same independent test headers as the playback and seek tests.
use super::{
    Cursor,
    ErrorKind,
    FLOAT,
    PCM,
    WaveReader,
    decode,
    extensible,
    prefix,
    rejects,
    wave,
};

#[test]
fn packed_signed_pcm_preserves_endianness_sign_and_channel_order() {
    // Minimum, negative one, positive one and half-scale.
    let bytes = [0, 0, 0x80, 0xff, 0xff, 0xff, 1, 0, 0, 0, 0, 0x40];
    let step = 1.0 / (1_u32 << 23) as f32;
    assert_eq!(
        decode(&prefix(PCM, 24, 2), &bytes),
        [-1.0, -step, step, 0.5]
    );
    assert_eq!(decode(&prefix(PCM, 32, 1), &i32::MIN.to_le_bytes()), [-1.0]);
    assert_eq!(
        decode(&prefix(PCM, 64, 1), &(i64::MIN / 2).to_le_bytes()),
        [-0.5]
    );
}

#[test]
fn extensible_integer_precision_ignores_low_padding_bits() {
    let bytes = [0xff, 0, 0, 0xc0, 0xff, 0, 0, 0x40];
    assert_eq!(decode(&extensible(PCM, 32, 24), &bytes), [-0.5, 0.5]);
    assert_eq!(decode(&extensible(PCM, 8, 0), &[0, 128]), [-1.0, 0.0]);
    // 32 significant bits of 32 keep every bit; 1 of 32 keeps only the sign bit.
    let full = [i32::MIN.to_le_bytes(), 0x4000_0000_i32.to_le_bytes()].concat();
    assert_eq!(decode(&extensible(PCM, 32, 32), &full), [-1.0, 0.5]);
    let sign_only = [i32::MIN.to_le_bytes(), 0x7fff_ffff_i32.to_le_bytes()].concat();
    assert_eq!(decode(&extensible(PCM, 32, 1), &sign_only), [-1.0, 0.0]);
}

#[test]
fn g711_preserves_stereo_order_silence_and_seek_positions() {
    // FFmpeg n9.1 decoded these G.711 codewords to signed 16-bit samples.
    // The pair 0x55 and 0xd5 brackets A-law silence. Mu-law has two exact zeros.
    const BYTES: &[u8] = &[0, 0x55, 0x7f, 0x80, 0xd5, 0xff];
    const ALAW: u16 = 6;
    const MULAW: u16 = 7;
    for (tag, samples) in [
        (ALAW, [-5504_i16, -8, -848, 5504, 8, 848]),
        (MULAW, [-32124, -716, 0, 32124, 716, 0]),
    ] {
        let expected = samples.map(|value| return f32::from(value) / -f32::from(i16::MIN));
        let mut format = prefix(tag, 8, 2);
        // Ordinary WAVEFORMATEX terminates with a zero extension length.
        format.extend_from_slice(&0_u16.to_le_bytes());
        assert_eq!(decode(&format, BYTES), expected);
        let extended = extensible(tag, 8, 8);
        let file = wave(&[(b"fmt ", &extended), (b"data", BYTES)]);
        let mut reader = WaveReader::open(Cursor::new(file)).expect("extensible G.711");
        assert_eq!(reader.bits_per_sample(), u8::BITS);
        assert!(!reader.is_float());
        let width = usize::from(reader.channels());
        assert_eq!(reader.frames(), (BYTES.len() / width) as u64);
        assert_eq!(
            reader.bit_rate_bps(),
            u64::from(reader.rate()) * width as u64 * u64::from(u8::BITS)
        );
        reader.seek_to_frame(1).expect("one frame, two bytes");
        assert_eq!(
            reader.read_frames(usize::MAX).expect("seek tail"),
            &expected[width..]
        );
        for malformed in [prefix(tag, 16, 1), extensible(tag, 8, 7)] {
            rejects(
                &wave(&[(b"fmt ", &malformed), (b"data", BYTES)]),
                ErrorKind::Unsupported,
            );
        }
    }
}

#[test]
fn header_reports_significant_bits_and_the_full_stored_rate_without_decoding() {
    for (tag, width, precision) in [(PCM, 32, 24), (PCM, 64, 64), (FLOAT, 64, 64)] {
        let format = extensible(tag, width, precision);
        let bytes = wave(&[(b"fmt ", &format), (b"data", &[])]);
        let reader = WaveReader::open(Cursor::new(bytes)).expect("supported PCM");
        assert_eq!(reader.bits_per_sample(), u32::from(precision));
        assert_eq!(reader.is_float(), tag == FLOAT);
        let stored = u64::from(width) * u64::from(reader.channels());
        assert_eq!(reader.bit_rate_bps(), stored * u64::from(reader.rate()));
    }
}

#[test]
fn finite_float_audio_preserves_headroom_and_nonfinite_values_fail() {
    let pair = [(-1.25_f32).to_le_bytes(), 2.0_f32.to_le_bytes()].concat();
    assert_eq!(decode(&extensible(FLOAT, 32, 32), &pair), [-1.25, 2.0]);
    assert_eq!(decode(&prefix(FLOAT, 64, 1), &0.5_f64.to_le_bytes()), [0.5]);
    for bad in [f64::NAN, f64::INFINITY, f64::MAX] {
        let file = wave(&[
            (b"fmt ", &prefix(FLOAT, 64, 1)),
            (b"data", &bad.to_le_bytes()),
        ]);
        let mut reader = WaveReader::open(Cursor::new(file)).expect("float WAVE");
        assert_eq!(
            reader.read_frames(1).expect_err("non-finite").kind(),
            ErrorKind::InvalidData
        );
    }
}

#[test]
fn malformed_and_unknown_layouts_never_produce_pcm() {
    let valid = prefix(PCM, 16, 1);
    let audio = [0, 0];
    rejects(b"RIFX\0\0\0\x04WAVE", ErrorKind::Unsupported);
    rejects(b"RIFF\x04\0\0\0AVI ", ErrorKind::Unsupported);
    rejects(b"RIFF\xff\xff\xff\xffWAVE", ErrorKind::Unsupported);
    rejects(b"RIFF", ErrorKind::UnexpectedEof);
    rejects(&wave(&[(b"data", &audio)]), ErrorKind::InvalidData);
    rejects(&wave(&[(b"fmt ", &valid)]), ErrorKind::InvalidData);
    rejects(
        &wave(&[(b"fmt ", &valid), (b"data", &[0])]),
        ErrorKind::InvalidData,
    );
    for id in [b"fmt ", b"data"] {
        rejects(
            &wave(&[(b"fmt ", &valid), (b"data", &audio), (id, &valid)]),
            ErrorKind::Unsupported,
        );
    }
    let mut bad_rate = valid.clone();
    bad_rate[4..8].fill(0);
    let mut short_extension = extensible(PCM, 16, 16);
    short_extension.pop();
    let mut bad_length = extensible(PCM, 16, 16);
    bad_length[16..18].fill(0xff);
    for format in [
        vec![],
        bad_rate,
        prefix(PCM, 16, 0),
        short_extension,
        bad_length,
    ] {
        rejects(
            &wave(&[(b"fmt ", &format), (b"data", &audio)]),
            ErrorKind::InvalidData,
        );
    }
    let mut unknown = extensible(PCM, 16, 16);
    // FFmpeg wav_read_header recognizes a two-byte codec extension containing one
    // as Cool Edit's floating point variant despite its integer PCM tag.
    let mut cool_edit = prefix(PCM, 32, 1);
    cool_edit.extend_from_slice(&[2, 0, 1, 0]);
    *unknown.last_mut().expect("GUID ending") ^= 1;
    let mut mask = extensible(PCM, 16, 16);
    mask[20..24].fill(0xff);
    let mut packing = valid.clone();
    packing[12..14].copy_from_slice(&1_u16.to_le_bytes());
    for format in [
        cool_edit,
        unknown,
        mask,
        packing,
        prefix(PCM, 12, 1),
        extensible(PCM, 16, 17),
        extensible(FLOAT, 32, 24),
    ] {
        rejects(
            &wave(&[(b"fmt ", &format), (b"data", &audio)]),
            ErrorKind::Unsupported,
        );
    }
}
