//! The pre-port playback costs the shared reader must beat.
//! Include probing,
//! track selection,
//! synthesis and interleaving.
//! Exclude device and filesystem latency.

// What: Import the exact reader fork, C bindings and player trimming code used by the control.
// Why: Reading only compressed bytes would miss the work needed to hear a track.
// In TypeScript, `import { framesFromTicks, opusAudibleSamples } from "truepeak-core"`.
use std::io::Cursor;
use symphonia::core::{
    codecs::audio::{
        AudioDecoderOptions,
        well_known::{
            CODEC_ID_OPUS,
            profiles::{
                CODEC_PROFILE_AAC_HE,
                CODEC_PROFILE_AAC_HE_V2,
            },
        },
    },
    formats::{
        TrackType,
        probe::Hint,
    },
    io::MediaSourceStream,
};
use truepeak_core::{
    held_container::frames_from_ticks,
    pcm_conversion::opus_audible_samples,
};

/// What:
/// Produce a packet or the whole recording,
/// as requested by the timed turn.
/// Why:
/// Both the first audible frame and sustained throughput matter to a listener.
/// In TypeScript,
/// `while (more) append(decoder.decode(reader.next()))`.
pub(super) fn decode(
    bytes: &[u8],
    first: bool,
) -> Vec<f32> {
    let media = MediaSourceStream::new(Box::new(Cursor::new(bytes)), Default::default());
    let mut reader = symphonia::default::get_probe()
        .probe(&Hint::new(), media, Default::default(), Default::default())
        .expect("reference container");
    let track = reader
        .first_track_known_codec(TrackType::Audio)
        .expect("reference audio");
    let id = track.id;
    let params = track
        .codec_params
        .as_ref()
        .and_then(|params| return params.audio())
        .expect("reference codec");
    let mut output = Vec::new();
    if matches!(
        params.profile,
        Some(CODEC_PROFILE_AAC_HE | CODEC_PROFILE_AAC_HE_V2)
    ) {
        let settings = aac_decoder::AudioSpecificConfig::parse(
            params.extra_data.as_deref().expect("HE-AAC configuration"),
        )
        .expect("HE-AAC configuration");
        let mut decoder = aac_decoder::Decoder::new(&settings);
        while let Some(packet) = reader.next_packet().expect("reference packet") {
            if packet.track_id != id {
                continue;
            }
            let raw = decoder.decode(&packet.data).expect("HE-AAC reference");
            let data = raw.interleaved();
            let channels = raw.channels();
            let start = (packet.trim_start.get() as usize * channels).min(data.len());
            let end = data
                .len()
                .saturating_sub(packet.trim_end.get() as usize * channels)
                .max(start);
            let samples = data[start..end].to_vec();
            if first && !samples.is_empty() {
                return samples;
            }
            output.extend(samples);
        }
    } else if params.codec == CODEC_ID_OPUS {
        let width = params.channels.as_ref().expect("channel layout").count();
        let layout = match width {
            1 => opus::Channels::Mono,
            2 => opus::Channels::Stereo,
            _ => panic!("unsupported Opus layout in test data"),
        };
        let clock = track.time_base;
        let mut skip = track.delay.unwrap_or(0) as usize;
        let rate = monochromatic_audio_decode::opus::RATE;
        let mut decoder = opus::Decoder::new(rate, layout).expect("C Opus");
        // RFC 6716 section 3.2.5 limits a packet to 120 ms.
        let mut scratch = vec![0.0; rate as usize * 120 / 1000 * width];
        while let Some(packet) = reader.next_packet().expect("reference packet") {
            if packet.track_id != id {
                continue;
            }
            let frames = decoder
                .decode_float(&packet.data, &mut scratch, false)
                .expect("reference PCM");
            let trim = |ticks: u64| return frames_from_ticks(clock, rate, ticks as i64) as usize;
            let (samples, _) = opus_audible_samples(
                &scratch,
                frames,
                width,
                &mut skip,
                trim(packet.trim_start.get()),
                trim(packet.trim_end.get()),
            );
            if !samples.is_empty() {
                if first {
                    return samples.to_vec();
                }
                output.extend(samples.to_vec());
            }
        }
    } else {
        let mut decoder = symphonia::default::get_codecs()
            .make_audio_decoder(params, &AudioDecoderOptions::default())
            .expect("reference decoder");
        while let Some(packet) = reader.next_packet().expect("reference packet") {
            if packet.track_id != id {
                continue;
            }
            let mut chunk: Vec<f32> = Vec::new();
            decoder
                .decode(&packet)
                .expect("reference PCM")
                .copy_to_vec_interleaved(&mut chunk);
            if first && !chunk.is_empty() {
                return chunk;
            }
            output.extend(chunk);
        }
    }
    return output;
}
