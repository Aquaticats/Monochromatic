// SPDX-License-Identifier: LGPL-3.0-or-later
//! Matroska PCM has no CodecPrivate initialization record.
//! RFC 9559 section 5.1.4.1.19 supplies the Audio fields.
//! The Matroska codec
//! mappings for A_PCM/INT/LIT,
//! A_PCM/INT/BIG and A_PCM/FLOAT/IEEE supply byte order.
//! Reuse the FFmpeg PCM port's sample normalization and finite float checks.

use super::elements::{
    Input,
    invalid,
    unsupported,
};
use crate::pcm;
use std::io::{
    self,
    Read,
    Seek,
};

/// The previous player's Matroska PCM layouts,
/// including big-endian packed 24-bit audio.
#[derive(Clone, Copy)]
enum Encoding {
    Little16,
    Big16,
    Little24,
    Big24,
    Little32,
    Big32,
    Float32,
    Float64,
}

/// Stored frame geometry is constant,
/// though individual packet lengths can vary.
pub(super) struct Pcm {
    pub(super) rate: u32,
    pub(super) channels: u16,
    /// Learn the initial block geometry for cue timestamps rounded to segment ticks.
    pub(super) step: u32,
    width: usize,
    encoding: Encoding,
}

/// The shared Audio element supplies the PCM and MPEG sample clocks.
pub(super) fn audio_layout(
    input: &mut Input<impl Read + Seek>,
    audio: Option<(u64, u64)>,
) -> io::Result<(u32, u16, u64)> {
    let Some((start, end)) = audio else {
        return Err(invalid("missing Matroska Audio description"));
    };
    let next = input.at;
    input.jump(start)?;
    // RFC 9559 defaults to mono at 8 kHz when those fields are absent.
    let mut rate = 8_000.0;
    let mut channels = 1;
    let mut bits = 0;
    while let Some(field) = input.next(Some(end))? {
        let limit = field.limit()?;
        match field.id {
            0xb5 => {
                rate = match limit - input.at {
                    4 => f64::from(f32::from_be_bytes(input.field(limit)?)),
                    8 => f64::from_be_bytes(input.field(limit)?),
                    _ => return Err(invalid("invalid Matroska sample rate width")),
                }
            }
            0x9f => channels = input.integer(limit, false)?,
            0x6264 => bits = input.integer(limit, false)?,
            _ => {}
        }
        input.skip(limit)?;
    }
    input.jump(next)?;
    if !rate.is_finite()
        || rate < 1.0
        || rate > f64::from(u32::MAX)
        || channels == 0
        || channels > u64::from(u16::MAX)
    {
        return Err(invalid("invalid Matroska audio rate or channel count"));
    }
    return Ok((rate.round() as u32, channels as u16, bits));
}

impl Pcm {
    /// Read the Audio element only for raw PCM.
    /// Other codecs have their own descriptions.
    pub(super) fn read(
        input: &mut Input<impl Read + Seek>,
        audio: Option<(u64, u64)>,
        id: &[u8],
    ) -> io::Result<Self> {
        let (rate, channels, bits) = audio_layout(input, audio)?;
        let encoding = match (id, bits) {
            (b"A_PCM/INT/LIT", 16) => Encoding::Little16,
            (b"A_PCM/INT/BIG", 16) => Encoding::Big16,
            (b"A_PCM/INT/LIT", 24) => Encoding::Little24,
            (b"A_PCM/INT/BIG", 24) => Encoding::Big24,
            (b"A_PCM/INT/LIT", 32) => Encoding::Little32,
            (b"A_PCM/INT/BIG", 32) => Encoding::Big32,
            (b"A_PCM/FLOAT/IEEE", 32) => Encoding::Float32,
            (b"A_PCM/FLOAT/IEEE", 64) => Encoding::Float64,
            _ => return Err(unsupported("unsupported Matroska PCM sample layout")),
        };
        let width = (bits * u64::from(channels) / u64::from(u8::BITS)) as usize;
        return Ok(Self {
            rate,
            channels,
            step: 0,
            width,
            encoding,
        });
    }

    /// Every lace must independently contain a whole number of nonempty frames.
    pub(super) fn frames(
        &self,
        bytes: usize,
    ) -> io::Result<u32> {
        if bytes == 0 || !bytes.is_multiple_of(self.width) {
            return Err(invalid("partial or empty Matroska PCM frame"));
        }
        return u32::try_from(bytes / self.width)
            .map_err(|_| return invalid("oversized Matroska PCM packet"));
    }

    /// Trim in sample frames before expanding.
    /// No prior sample contributes to a PCM frame.
    pub(super) fn decode(
        &self,
        data: &[u8],
        front: u32,
        back: u32,
    ) -> io::Result<Vec<f32>> {
        let bytes = &data[front as usize * self.width..data.len() - back as usize * self.width];
        let result = match self.encoding {
            Encoding::Little16 => pcm::signed16(bytes, -1, i16::from_le_bytes),
            Encoding::Big16 => pcm::signed16(bytes, -1, i16::from_be_bytes),
            Encoding::Little24 => pcm::integers(bytes, -1, |[low, middle, high]| {
                return i64::from(i32::from_le_bytes([0, low, middle, high]) >> u8::BITS);
            }),
            Encoding::Big24 => pcm::integers(bytes, -1, |[high, middle, low]| {
                return i64::from(i32::from_be_bytes([high, middle, low, 0]) >> u8::BITS);
            }),
            Encoding::Little32 => {
                pcm::integers(bytes, -1, |word| return i64::from(i32::from_le_bytes(word)))
            }
            Encoding::Big32 => {
                pcm::integers(bytes, -1, |word| return i64::from(i32::from_be_bytes(word)))
            }
            Encoding::Float32 => return pcm::floats(bytes, f32::from_le_bytes),
            Encoding::Float64 => {
                return pcm::floats(bytes, |word| return f64::from_le_bytes(word) as f32);
            }
        };
        return Ok(result);
    }
}

#[cfg(test)]
mod tests {
    use super::{
        Input,
        Pcm,
    };
    use std::io::Cursor;

    /// Exercise the signed endpoints and asymmetric byte order independently of the demuxer.
    #[test]
    fn pcm_integer_and_float_layouts_decode_and_trim_whole_frames() {
        let signed = [-16384_i16, 8192, -1];
        for (id, bits, data) in [
            (
                b"A_PCM/INT/LIT".as_slice(),
                16,
                signed
                    .into_iter()
                    .flat_map(i16::to_le_bytes)
                    .collect::<Vec<_>>(),
            ),
            (
                b"A_PCM/INT/BIG",
                16,
                signed.into_iter().flat_map(i16::to_be_bytes).collect(),
            ),
            (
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
                b"A_PCM/INT/LIT",
                32,
                signed
                    .into_iter()
                    .flat_map(|v| return (i32::from(v) << 16).to_le_bytes())
                    .collect(),
            ),
            (
                b"A_PCM/INT/BIG",
                32,
                signed
                    .into_iter()
                    .flat_map(|v| return (i32::from(v) << 16).to_be_bytes())
                    .collect(),
            ),
            (
                b"A_PCM/FLOAT/IEEE",
                32,
                signed
                    .into_iter()
                    .flat_map(|v| return (f32::from(v) / 32768.0).to_le_bytes())
                    .collect(),
            ),
            (
                b"A_PCM/FLOAT/IEEE",
                64,
                signed
                    .into_iter()
                    .flat_map(|v| return (f64::from(v) / 32768.0).to_le_bytes())
                    .collect(),
            ),
        ] {
            let layout = [0x62, 0x64, 0x81, bits];
            let mut input = Input::open(Cursor::new(layout)).expect("input");
            let format =
                Pcm::read(&mut input, Some((0, layout.len() as u64)), id).expect("PCM layout");
            assert_eq!(
                format.frames(data.len()).expect("frames"),
                signed.len() as u32
            );
            assert_eq!(format.decode(&data, 0, 1).expect("prefix"), [-0.5, 0.25]);
            assert_eq!(format.decode(&data, 1, 1).expect("middle"), [0.25]);
            assert!(format.frames(0).is_err());
            assert!(format.frames(data.len() - 1).is_err());
        }
    }
}
