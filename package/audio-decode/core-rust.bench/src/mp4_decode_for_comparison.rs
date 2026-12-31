//! Measure the MP4 container replacement with the decoder used for each codec.
//! Use the existing AAC-LC and ALAC decoders with independently parsed configuration.

use monochromatic_audio_decode::{
    aac,
    mp4::{
        Codec,
        Reader,
    },
    opus,
};
use std::io::Cursor;
use symphonia::core::{
    codecs::audio::{
        AudioCodecParameters,
        AudioDecoder,
        AudioDecoderOptions,
        well_known::{
            CODEC_ID_AAC,
            CODEC_ID_ALAC,
        },
    },
    packet::PacketRef,
    units::{
        Duration,
        Timestamp,
    },
};

/// Use each decoder's own output or one reusable planar conversion buffer.
enum Decoder {
    Opus(opus::Decoder),
    HighEfficiency(Box<aac::Decoder>),
    Existing(Box<dyn AudioDecoder>, Vec<f32>),
}

impl Decoder {
    fn samples(
        &mut self,
        payload: &[u8],
    ) -> &[f32] {
        return match self {
            Self::Opus(decoder) => decoder.decode_borrowed(payload).expect("Opus samples"),
            Self::HighEfficiency(decoder) => decoder
                .decode_borrowed(payload, 0, 0)
                .expect("HE-AAC samples"),
            Self::Existing(decoder, buffer) => {
                let packet = PacketRef::new(0, Timestamp::new(0), Duration::ZERO, payload);
                decoder
                    .decode_ref(&packet)
                    .expect("reference PCM")
                    .copy_to_vec_interleaved(buffer);
                buffer
            }
        };
    }
}

/// What:
/// Decode untrimmed packets,
/// then let the new clock intersect the output.
/// Why:
/// AAC can declare a shortened final packet,
/// whereas ALAC can decode a shorter one.
/// In TypeScript,
/// `return decoder.decode(packet).slice(from,to)`.
pub(super) fn play(
    bytes: &[u8],
    first: bool,
) -> Vec<f32> {
    let mut reader = Reader::try_open(Cursor::new(bytes), bytes.len())
        .unwrap_or_else(|(_, e)| panic!("MP4: {e}"));
    let info = reader.description();
    let channels = usize::from(info.channels);
    let mut decode = match info.codec {
        Codec::Opus => {
            let header = [b"OpusHead".as_slice(), &info.config].concat();
            let layout = if channels == 1 {
                opus::Channels::Mono
            } else {
                opus::Channels::Stereo
            };
            let decoder =
                opus::Decoder::for_track(layout, Some(opus::Header::PrefixedDOps(&header)))
                    .expect("Opus");
            Decoder::Opus(decoder)
        }
        Codec::HeAac => {
            let decoder = aac::Decoder::open(&info.config).expect("HE-AAC");
            Decoder::HighEfficiency(Box::new(decoder))
        }
        Codec::Aac | Codec::Alac => {
            let mut params = AudioCodecParameters::new();
            let id = if info.codec == Codec::Aac {
                CODEC_ID_AAC
            } else {
                CODEC_ID_ALAC
            };
            params
                .for_codec(id)
                .with_sample_rate(info.rate)
                .with_extra_data(info.config.clone());
            let decoder = symphonia::default::get_codecs()
                .make_audio_decoder(&params, &AudioDecoderOptions::default().gapless(false))
                .expect("reference codec");
            Decoder::Existing(decoder, Vec::new())
        }
    };
    let mut complete = Vec::new();
    while let Some(packet) = reader.next_packet().expect("packet") {
        let number = packet.number;
        let samples = decode.samples(packet.bytes);
        let frames = u32::try_from(samples.len() / channels).expect("frame count");
        let timing = reader.clock().packet(number, frames).expect("valid clock");
        if timing.frames == 0 {
            continue;
        }
        let start = timing.trim_start as usize * channels;
        let end = samples.len() - timing.trim_end as usize * channels;
        if first {
            return samples[start..end].to_vec();
        }
        complete.extend_from_slice(&samples[start..end]);
    }
    return complete;
}
