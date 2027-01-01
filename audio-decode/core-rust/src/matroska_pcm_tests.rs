// SPDX-License-Identifier: LGPL-3.0-or-later
//! Check Matroska PCM integer and float layouts against known sample values.
//! The demuxer's sample clock is not involved,
//! so a failure here points at byte order or trim arithmetic alone.

/// Use the same EBML cursor and PCM layout parser the reader calls.
use super::{
    Input,
    Pcm,
};
/// A seekable in-memory source lets the layout reader parse a short Audio element.
use std::io::Cursor;

/// Exercise the signed endpoints and asymmetric byte order independently of the demuxer.
#[test]
fn pcm_integer_and_float_layouts_decode_and_trim_whole_frames() {
    // One positive, one negative and one near-zero sample for every stored width.
    let signed = [-16384_i16, 8192, -1];
    for (id, bits, data) in [
        (
            // Little-endian signed 16-bit words in RFC 9559 sample order.
            b"A_PCM/INT/LIT".as_slice(),
            16,
            signed
                .into_iter()
                .flat_map(i16::to_le_bytes)
                .collect::<Vec<_>>(),
        ),
        (
            // The same values stored big-endian.
            b"A_PCM/INT/BIG",
            16,
            signed.into_iter().flat_map(i16::to_be_bytes).collect(),
        ),
        (
            // Packed 24-bit little-endian samples, low byte first.
            b"A_PCM/INT/LIT",
            24,
            signed
                .into_iter()
                .flat_map(|v| {
                    let [a, b] = v.to_le_bytes();
                    return [0, a, b];
                })
                .collect(),
        ),
        (
            // Packed 24-bit big-endian samples, high byte first.
            b"A_PCM/INT/BIG",
            24,
            signed
                .into_iter()
                .flat_map(|v| {
                    let [a, b] = v.to_be_bytes();
                    return [a, b, 0];
                })
                .collect(),
        ),
        (
            // 32-bit little-endian words holding the samples in the upper bits.
            b"A_PCM/INT/LIT",
            32,
            signed
                .into_iter()
                .flat_map(|v| return (i32::from(v) << 16).to_le_bytes())
                .collect(),
        ),
        (
            // The same 32-bit samples big-endian.
            b"A_PCM/INT/BIG",
            32,
            signed
                .into_iter()
                .flat_map(|v| return (i32::from(v) << 16).to_be_bytes())
                .collect(),
        ),
        (
            // Single-precision floats scaled to the signed 16-bit range.
            b"A_PCM/FLOAT/IEEE",
            32,
            signed
                .into_iter()
                .flat_map(|v| return (f32::from(v) / 32768.0).to_le_bytes())
                .collect(),
        ),
        (
            // Double-precision floats with the same values.
            b"A_PCM/FLOAT/IEEE",
            64,
            signed
                .into_iter()
                .flat_map(|v| return (f64::from(v) / 32768.0).to_le_bytes())
                .collect(),
        ),
    ] {
        // The BitsPerSample element `0x6264` is the only field Pcm::read needs.
        let layout = [0x62, 0x64, 0x81, bits];
        let mut input = Input::open(Cursor::new(layout)).expect("input");
        let format = Pcm::read(&mut input, Some((0, layout.len() as u64)), id).expect("PCM layout");
        assert_eq!(
            format.frames(data.len()).expect("frames"),
            signed.len() as u32
        );
        // Dropping the first and last frame leaves the middle sample alone.
        assert_eq!(format.decode(&data, 0, 1).expect("prefix"), [-0.5, 0.25]);
        assert_eq!(format.decode(&data, 1, 1).expect("middle"), [0.25]);
        // Zero bytes and a partial frame are invalid packet lengths.
        assert!(format.frames(0).is_err());
        assert!(format.frames(data.len() - 1).is_err());
    }
}
