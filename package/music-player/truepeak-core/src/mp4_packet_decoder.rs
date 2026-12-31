//! Supply AAC-LC and ALAC codecs to the shared MP4 reader.
//! Only this adapter depends on the previous decoder interface.
//! The reader owns timestamps and applies both trims.

use monochromatic_audio_decode::mp4::{
    Codec,
    Description,
};
use monochromatic_audio_decode::mp4_playback::Decoder;
use std::borrow::Cow;
use std::io::{
    self,
    ErrorKind,
};
use symphonia::core::{
    audio::{
        Audio,
        AudioBuffer,
        GenericAudioBufferRef,
        conv::IntoSample,
        sample::Sample,
    },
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

/// Hand the interleaved output allocation directly to the player.
struct Adapter {
    decoder: Box<dyn AudioDecoder>,
    channels: u16,
    rate: u32,
}

/// What:
/// Configure the packet decoder without the old container reader.
/// Why:
/// Both apps must select the same codec for the same sample description.
/// In TypeScript,
/// `return createDecoder(codec, { gapless: false })`.
pub fn create(info: &Description) -> io::Result<Box<dyn Decoder>> {
    let id = match info.codec {
        Codec::Alac => CODEC_ID_ALAC,
        Codec::Aac => CODEC_ID_AAC,
        _ => {
            return Err(io::Error::new(
                ErrorKind::Unsupported,
                "expected MP4 AAC-LC or ALAC",
            ));
        }
    };
    let mut params = AudioCodecParameters::new();
    params
        .for_codec(id)
        .with_sample_rate(info.rate)
        .with_extra_data(info.config.clone());
    let decoder = symphonia::default::get_codecs()
        .make_audio_decoder(&params, &AudioDecoderOptions::default().gapless(false))
        .map_err(|error| return io::Error::new(ErrorKind::Unsupported, error))?;
    return Ok(Box::new(Adapter {
        decoder,
        channels: info.channels,
        rate: info.rate,
    }));
}

/// What:
/// Interleave the common mono and stereo layouts in one allocation.
/// Why:
/// The generic copy zeroes a vector before filling it with a runtime stride.
/// A pair of known-width samples lets LLVM vectorize the whole write.
/// In TypeScript,
/// `return left.flatMap((value, i) => [value, right[i]])`.
fn interleave<T: Sample + IntoSample<f32>>(buffer: &AudioBuffer<T>) -> io::Result<Vec<f32>> {
    let Some(left) = buffer.plane(0) else {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            "missing MP4 audio channel",
        ));
    };
    let Some(right) = buffer.plane(1) else {
        return Ok(left
            .iter()
            .map(|&value| return value.into_sample())
            .collect());
    };
    let pairs: Vec<[f32; 2]> = left
        .iter()
        .zip(right)
        .map(|(&a, &b)| return [a.into_sample(), b.into_sample()])
        .collect();
    return Ok(pairs.into_flattened());
}

impl Decoder for Adapter {
    fn decode_packet(
        &mut self,
        bytes: &[u8],
    ) -> io::Result<Cow<'_, [f32]>> {
        // Neither codec needs packet timing when it delivers the entire decoded block.
        let packet = PacketRef::new(0, Timestamp::new(0), Duration::ZERO, bytes);
        let output = self
            .decoder
            .decode_ref(&packet)
            .map_err(|error| return io::Error::new(ErrorKind::InvalidData, error))?;
        if output.spec().rate() != self.rate
            || output.spec().channels().count() != usize::from(self.channels)
        {
            return Err(io::Error::new(
                ErrorKind::InvalidData,
                "MP4 audio format differs from the track description",
            ));
        }
        let decoded = match output {
            GenericAudioBufferRef::F32(buffer) if self.channels <= 2 => interleave(buffer)?,
            GenericAudioBufferRef::S32(buffer) if self.channels <= 2 => interleave(buffer)?,
            _ => {
                let mut samples = Vec::new();
                output.copy_to_vec_interleaved(&mut samples);
                samples
            }
        };
        return Ok(Cow::Owned(decoded));
    }

    fn reset(&mut self) {
        self.decoder.reset();
    }
}
