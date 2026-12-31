//! Reads a sound file's header:
//! format,
//! tags,
//! pictures and chapters,
//! never its sound.

/// Import the chapter collector.
use crate::chapter_facts::collect_chapters;
/// Import the ordering finalizer.
use crate::ordering::finalize_facts;
/// Import the picture facts and collector.
use crate::picture_facts::{
    PictureFacts,
    collect_pictures,
    media_type_name,
};
/// Import the public facts type built by this module.
use crate::public_types::AudioFileFacts;
/// Import the tag record type and collector.
use crate::tags::{
    TagRecord,
    collect_tags,
};
/// Import the WAV chunk walker.
use crate::wave_info::TAG_BYTES_LIMIT;
/// Import the WAV chunk walker.
use crate::wave_info::collect_wave_tags;
/// Import the format and codec name helpers.
use crate::words::{
    codec_bit_depth_kind,
    codec_display_name,
    format_name_for,
    pcm_bit_rate_bps,
};
/// Import the channels type for counting.
use symphonia::core::audio::Channels;
/// Import the codec parameters enum.
use symphonia::core::codecs::CodecParameters;
/// HE-AAC v2 signals parametric stereo on a mono core.
/// The output has two channels.
use symphonia::core::codecs::audio::well_known::{
    CODEC_ID_AAC,
    profiles::CODEC_PROFILE_AAC_HE_V2,
};
/// Import the limit type for metadata caps.
use symphonia::core::common::Limit;
/// Import the attachment type for image attachments.
use symphonia::core::formats::Attachment;
/// Import the format options type.
use symphonia::core::formats::FormatOptions;
/// Import the audio track type.
use symphonia::core::formats::Track;
/// Import the audio track type check.
use symphonia::core::formats::TrackType;
/// Import the format probe hint.
use symphonia::core::formats::probe::Hint;
/// Import the media source trait.
use symphonia::core::io::MediaSource;
/// Import the buffered media source stream.
use symphonia::core::io::MediaSourceStream;
/// Import the metadata options type carrying the memory caps.
use symphonia::core::meta::MetadataOptions;
/// Import the duration type for header lengths.
use symphonia::core::units::Duration;
/// Import the time base type for header lengths.
use symphonia::core::units::TimeBase;

/// Largest picture the reader accepts while counting its bytes:
/// 16 MiB;
/// larger pictures are skipped by symphonia.
const VISUAL_BYTES_LIMIT: usize = 16 * 1024 * 1024;

/// Reads the header,
/// the tags,
/// what is told about pictures,
/// and the chapters.
/// Never decodes sound.
pub fn read_facts(
    mut source: Box<dyn MediaSource>,
    extension: Option<&str>,
) -> Option<AudioFileFacts> {
    let mut wave_records = Vec::new();
    if collect_wave_tags(source.as_mut(), &mut wave_records) {
        // Preserve the full metadata reader, including pictures and chapters, on every
        // WAVE file it accepts. Rewind for the native header only on a failed probe.
        let borrowed = crate::wave_info::Borrowed(source.as_mut());
        if let Some(facts) = probe(Box::new(borrowed), extension, &mut wave_records) {
            return Some(facts);
        }
        return crate::wave_info::fallback(source, wave_records);
    }
    return probe(source, extension, &mut wave_records);
}

/// Probe the container and preserve every metadata revision on the first audio track.
fn probe(
    source: Box<dyn MediaSource + '_>,
    extension: Option<&str>,
    wave_records: &mut Vec<TagRecord>,
) -> Option<AudioFileFacts> {
    let mut hint: Hint = Hint::new();
    if let Some(ext) = extension {
        hint.with_extension(ext);
    }
    let metadata_options: MetadataOptions = MetadataOptions::default()
        .limit_tag_bytes(Limit::Maximum(TAG_BYTES_LIMIT))
        .limit_visual_bytes(Limit::Maximum(VISUAL_BYTES_LIMIT));
    let stream = MediaSourceStream::new(source, Default::default());
    let mut format = symphonia::default::get_probe()
        .probe(&hint, stream, FormatOptions::default(), metadata_options)
        .ok()?;

    let format_info = *format.format_info();
    let media_info = *format.media_info();
    let tracks = format.tracks().to_vec();
    let chapters = format.chapters().cloned();
    let mut pictures: Vec<PictureFacts> = Vec::new();
    collect_image_attachments(format.attachments(), &mut pictures);

    let mut audio_track = None;
    for track in tracks.iter() {
        if track.track_type() == Some(TrackType::Audio) {
            audio_track = Some(track);
            break;
        }
    }
    let audio_params = match audio_track {
        Some(track) => match &track.codec_params {
            Some(CodecParameters::Audio(params)) => Some(params),
            _ => None,
        },
        None => None,
    };
    let codec_name = match audio_params {
        Some(params) => {
            let name = codec_display_name(params.codec);
            if name.is_empty() { None } else { Some(name) }
        }
        None => None,
    };
    let bit_kind = match audio_params {
        Some(params) => codec_bit_depth_kind(params.codec),
        None => None,
    };
    let bits_per_sample = match (audio_params, bit_kind) {
        (Some(params), Some(_)) => params.bits_per_sample.or(params.bits_per_coded_sample),
        _ => None,
    };
    let float_bits = bit_kind.unwrap_or(false);
    let sample_rate = match audio_params {
        Some(params) => params.sample_rate,
        None => None,
    };
    let channels = match audio_params {
        Some(params)
            if params.codec == CODEC_ID_AAC && params.profile == Some(CODEC_PROFILE_AAC_HE_V2) =>
        {
            Some(2)
        }
        Some(params) => params.channels.as_ref().map(count_channels),
        None => None,
    };
    let mut duration_secs = duration_of(media_info.time_base, media_info.duration);
    if duration_secs.is_none()
        && let Some(track) = audio_track
    {
        duration_secs = duration_of(track.time_base, track.duration);
        if duration_secs.is_none() {
            duration_secs = match (track.num_frames, sample_rate) {
                (Some(frames), Some(rate)) if rate != 0 => Some(frames as f64 / f64::from(rate)),
                _ => None,
            };
        }
    }

    let mut has_moving_picture = false;
    for track in tracks.iter() {
        if track.track_type() == Some(TrackType::Video) {
            has_moving_picture = true;
            break;
        }
    }
    let sound_bit_rate_bps = match audio_params {
        Some(params) => pcm_bit_rate_bps(
            params.codec,
            params.sample_rate,
            channels,
            params.bits_per_sample.or(params.bits_per_coded_sample),
        ),
        None => None,
    };
    let format_name = format_name_for(format_info.short_name, codec_name.as_deref(), extension);
    let mut tag_records: Vec<TagRecord> = Vec::new();
    let audio_id = audio_track.map(track_id_of);
    let mut metadata = format.metadata();
    loop {
        if let Some(revision) = metadata.current() {
            let from_id3v1 = revision.info.short_name == "id3v1";
            collect_tags(&revision.media.tags, from_id3v1, &mut tag_records);
            collect_pictures(&revision.media.visuals, &mut pictures);
            for per_track in revision.per_track.iter() {
                if Some(per_track.track_id) == audio_id {
                    collect_tags(&per_track.metadata.tags, from_id3v1, &mut tag_records);
                    collect_pictures(&per_track.metadata.visuals, &mut pictures);
                }
            }
        }
        if metadata.is_latest() {
            break;
        }
        metadata.pop();
    }
    tag_records.append(wave_records);

    let mut chapter_facts = Vec::new();
    if let Some(group) = chapters.as_ref() {
        collect_chapters(group, duration_secs, &mut chapter_facts);
    }
    chapter_facts.sort_by(compare_chapters);

    let mut facts = AudioFileFacts {
        format_name,
        bits_per_sample,
        float_bits,
        has_moving_picture,
        sound_bit_rate_bps,
        sample_rate,
        channels,
        duration_secs,
        tag_records,
        pictures,
        chapters: chapter_facts,
        prepared: Default::default(),
    };
    finalize_facts(&mut facts);
    return Some(facts);
}

/// Counts the channels in one channel set.
fn count_channels(channel_set: &Channels) -> usize {
    return channel_set.count();
}

/// Reads one audio track's identifier as a number.
fn track_id_of(track: &Track) -> u64 {
    return u64::from(track.id);
}

/// Orders chapters by their start time.
fn compare_chapters(
    left: &crate::chapter_facts::ChapterFacts,
    right: &crate::chapter_facts::ChapterFacts,
) -> std::cmp::Ordering {
    return left.start_secs.total_cmp(&right.start_secs);
}

/// Adds image attachments as pictures,
/// without keeping their data.
fn collect_image_attachments(
    attachments: &[Attachment],
    pictures: &mut Vec<PictureFacts>,
) {
    for attachment in attachments {
        let Attachment::File(file) = attachment else {
            continue;
        };
        let media_type = file.media_type.as_deref().unwrap_or("");
        let lowered = media_type.to_ascii_lowercase();
        let named = file.name.to_ascii_lowercase();
        let is_image = lowered.starts_with("image/")
            || named.ends_with(".jpg")
            || named.ends_with(".jpeg")
            || named.ends_with(".png")
            || named.ends_with(".gif")
            || named.ends_with(".webp");
        if !is_image {
            continue;
        }
        let format = if media_type.is_empty() {
            format_from_name(&named)
        } else {
            media_type_name(media_type)
        };
        pictures.push(PictureFacts {
            kind: "Picture".to_string(),
            format,
            width: None,
            height: None,
            bytes: file.data.len(),
        });
    }
}

/// Guesses a picture format from a file name when the attachment states no media type.
fn format_from_name(name: &str) -> String {
    if name.ends_with(".png") {
        return "PNG".to_string();
    }
    if name.ends_with(".gif") {
        return "GIF".to_string();
    }
    if name.ends_with(".webp") {
        return "WebP".to_string();
    }
    return "JPEG".to_string();
}

/// Converts a container time base and duration into seconds when both are present.
fn duration_of(
    time_base: Option<TimeBase>,
    duration: Option<Duration>,
) -> Option<f64> {
    let base = time_base?;
    let length = duration?;
    let time = base.calc_duration(length)?;
    let seconds = time.as_secs_f64();
    if seconds.is_finite() && seconds >= 0.0 {
        return Some(seconds);
    }
    return None;
}
