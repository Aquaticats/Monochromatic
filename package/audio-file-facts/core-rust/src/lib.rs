//! Reads everything a sound file says about itself from its header and gives it as one ordered
//! list of rows,
//! in the order of D188.

use std::collections::HashSet;

use symphonia::core::codecs::CodecParameters;
use symphonia::core::common::Limit;
use symphonia::core::formats::probe::Hint;
use symphonia::core::formats::{
    FormatOptions,
    TrackType,
};
use symphonia::core::io::{
    MediaSource,
    MediaSourceStream,
};
use symphonia::core::meta::{
    MetadataOptions,
    RawValue,
    StandardTag,
    Tag,
    Visual,
};

/// The largest tag string kept in memory.
const TAG_BYTES_LIMIT: usize = 1024 * 1024;
/// The largest picture kept in memory while its size is read.
/// It is never decoded or kept after.
const VISUAL_BYTES_LIMIT: usize = 16 * 1024 * 1024;
/// Bytes in a kibibyte,
/// the step of the size words the apps use.
const KIB: f64 = 1024.0;

/// One line:
/// a label and what it says.
/// Long texts (comments,
/// lyrics) stand below their label over the whole width.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FactRow {
    pub label: String,
    pub value: String,
    pub stands_below_its_label: bool,
}

/// Rows that belong together;
/// `heading` is empty for the recording's own rows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FactGroup {
    pub heading: String,
    pub rows: Vec<FactRow>,
}

/// What only the app knows.
/// `None` in the first three says "Unknown";
/// the levels are finished words ("Not measured yet").
#[derive(Clone, Debug, PartialEq)]
pub struct KnownByTheApp {
    pub size_bytes: Option<u64>,
    pub modified: Option<String>,
    pub created: Option<String>,
    pub duration_secs: Option<f64>,
    pub true_peak: String,
    pub playback_level: String,
}

/// Everything read from the file,
/// once.
/// Cheap to hold while the dialog is open.
#[derive(Clone, Debug, Default)]
pub struct AudioFileFacts {
    format_name: String,
    bits_per_sample: Option<u32>,
    sample_rate: Option<u32>,
    channels: Option<usize>,
    duration_secs: Option<f64>,
    tag_records: Vec<TagRecord>,
    pictures: Vec<PictureFacts>,
    chapters: Vec<ChapterFacts>,
}

#[derive(Clone, Debug)]
struct TagRecord {
    raw_key: String,
    value: String,
    standard: Option<StandardTag>,
}

#[derive(Clone, Debug)]
struct PictureFacts {
    kind: String,
    format: String,
    width: Option<u32>,
    height: Option<u32>,
    bytes: usize,
}

#[derive(Clone, Debug)]
struct ChapterFacts {
    start_secs: f64,
    title: Option<String>,
}

/// Reads the header,
/// the tags,
/// what is told about pictures,
/// and the chapters.
/// Never decodes sound.
pub fn read_facts(source: Box<dyn MediaSource>, extension: Option<&str>) -> Option<AudioFileFacts> {
    let mut hint: Hint = Hint::new();
    if let Some(ext) = extension {
        hint.with_extension(ext);
    }
    // Cap tag and picture memory so a hostile or broken file cannot ask for unbounded memory.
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
    let revision = {
        let mut metadata = format.metadata();
        metadata.skip_to_latest().cloned()
    };

    let audio_track = tracks
        .iter()
        .find(|track| track.track_type() == Some(TrackType::Audio))
        .or_else(|| format.default_track(TrackType::Audio));
    let audio_params = audio_track.and_then(|track| match &track.codec_params {
        Some(CodecParameters::Audio(params)) => Some(params),
        _ => None,
    });
    let codec_name = audio_params.map(|params| codec_display_name(params.codec));
    let bits_per_sample = audio_params.and_then(|params| {
        params
            .bits_per_sample
            .or(params.bits_per_coded_sample)
    });
    let sample_rate = audio_params.and_then(|params| params.sample_rate);
    let channels = audio_params.and_then(|params| params.channels.as_ref().map(|c| c.count()));
    let mut duration_secs = duration_of(media_info.time_base, media_info.duration);
    if duration_secs.is_none() {
        if let Some(track) = audio_track {
            duration_secs = duration_of(track.time_base, track.duration);
            if duration_secs.is_none() {
                duration_secs = match (track.num_frames, sample_rate) {
                    (Some(frames), Some(rate)) if rate != 0 => {
                        Some(frames as f64 / f64::from(rate))
                    }
                    _ => None,
                };
            }
        }
    }

    let format_name = format_display_name(format_info.short_name, codec_name.as_deref());

    let mut tag_records: Vec<TagRecord> = Vec::new();
    let mut pictures: Vec<PictureFacts> = Vec::new();
    if let Some(revision) = revision.as_ref() {
        collect_tags(&revision.media.tags, &mut tag_records);
        collect_pictures(&revision.media.visuals, &mut pictures);
        if let Some(audio) = audio_track {
            for per_track in &revision.per_track {
                if per_track.track_id == u64::from(audio.id) {
                    collect_tags(&per_track.metadata.tags, &mut tag_records);
                    collect_pictures(&per_track.metadata.visuals, &mut pictures);
                }
            }
        }
    }

    let mut chapter_facts: Vec<ChapterFacts> = Vec::new();
    if let Some(group) = chapters.as_ref() {
        collect_chapters(group, &mut chapter_facts);
    }
    chapter_facts.sort_by(|left, right| left.start_secs.total_cmp(&right.start_secs));

    let facts = AudioFileFacts {
        format_name,
        bits_per_sample,
        sample_rate,
        channels,
        duration_secs,
        tag_records,
        pictures,
        chapters: chapter_facts,
    };
    return Some(facts);
}

fn duration_of(
    time_base: Option<symphonia::core::units::TimeBase>,
    duration: Option<symphonia::core::units::Duration>,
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

fn collect_tags(tags: &[Tag], records: &mut Vec<TagRecord>) {
    for tag in tags {
        let raw_key = clean_text(&tag.raw.key);
        let value = raw_value_text(&tag.raw.value);
        if value.is_empty() && tag.std.is_none() {
            continue;
        }
        records.push(TagRecord {
            raw_key,
            value,
            standard: tag.std.clone(),
        });
        if let Some(sub_fields) = tag.raw.sub_fields.as_deref() {
            for field in sub_fields {
                let sub_value = raw_value_text(&field.value);
                if sub_value.is_empty() {
                    continue;
                }
                records.push(TagRecord {
                    raw_key: format!("{}.{}", raw_key, clean_text(&field.field)),
                    value: sub_value,
                    standard: None,
                });
            }
        }
    }
}

fn collect_pictures(visuals: &[Visual], pictures: &mut Vec<PictureFacts>) {
    for visual in visuals {
        let kind = visual
            .usage
            .map(visual_usage_name)
            .unwrap_or("Picture")
            .to_string();
        let format = visual
            .media_type
            .as_deref()
            .map(media_type_name)
            .unwrap_or_else(|| "Unknown format".to_string());
        let (width, height) = match visual.dimensions {
            Some(size) => (Some(size.width), Some(size.height)),
            None => (None, None),
        };
        pictures.push(PictureFacts {
            kind,
            format,
            width,
            height,
            bytes: visual.data.len(),
        });
    }
}

fn collect_chapters(group: &symphonia::core::meta::ChapterGroup, chapters: &mut Vec<ChapterFacts>) {
    for item in &group.items {
        match item {
            symphonia::core::meta::ChapterGroupItem::Chapter(chapter) => {
                let title = chapter_title(&chapter.tags);
                chapters.push(ChapterFacts {
                    start_secs: chapter.start_time.as_secs_f64(),
                    title,
                });
            }
            symphonia::core::meta::ChapterGroupItem::Group(nested) => {
                collect_chapters(nested, chapters);
            }
        }
    }
}

fn chapter_title(tags: &[Tag]) -> Option<String> {
    for tag in tags {
        if let Some(StandardTag::ChapterTitle(title)) = &tag.std {
            let text = clean_text(title);
            if !text.is_empty() {
                return Some(text);
            }
        }
    }
    for tag in tags {
        if tag.raw.key.eq_ignore_ascii_case("title") {
            let text = raw_value_text(&tag.raw.value);
            if !text.is_empty() {
                return Some(text);
            }
        }
    }
    return None;
}

fn raw_value_text(value: &RawValue) -> String {
    match value {
        RawValue::Binary(data) => return format!("{} bytes", data.len()),
        RawValue::Boolean(flag) => return yes_no(*flag),
        RawValue::Flag => return "Yes".to_string(),
        RawValue::Float(number) => return clean_text(&format!("{number}")),
        RawValue::SignedInt(number) => return number.to_string(),
        RawValue::UnsignedInt(number) => return number.to_string(),
        RawValue::String(text) => return clean_text(text),
        RawValue::StringList(list) => {
            let parts: Vec<String> = list
                .iter()
                .map(|item| clean_text(item))
                .filter(|item| !item.is_empty())
                .collect();
            return parts.join("; ");
        }
        _ => return clean_text(&value.to_string()),
    }
}

fn yes_no(value: bool) -> String {
    if value {
        return "Yes".to_string();
    }
    return "No".to_string();
}

fn clean_text(text: &str) -> String {
    let mut cleaned = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '\r' {
            if chars.peek() == Some(&'\n') {
                chars.next();
            }
            cleaned.push('\n');
            continue;
        }
        if ch == '\n' || !ch.is_control() {
            cleaned.push(ch);
        }
    }
    return cleaned;
}

fn visual_usage_name(usage: symphonia::core::meta::StandardVisualKey) -> &'static str {
    use symphonia::core::meta::StandardVisualKey;
    match usage {
        StandardVisualKey::FileIcon => "File icon",
        StandardVisualKey::OtherIcon => "Other icon",
        StandardVisualKey::FrontCover => "Front cover",
        StandardVisualKey::BackCover => "Back cover",
        StandardVisualKey::Leaflet => "Leaflet",
        StandardVisualKey::Media => "Media",
        StandardVisualKey::LeadArtistPerformerSoloist => "Lead artist",
        StandardVisualKey::ArtistPerformer => "Artist",
        StandardVisualKey::Conductor => "Conductor",
        StandardVisualKey::BandOrchestra => "Band or orchestra",
        StandardVisualKey::Composer => "Composer",
        StandardVisualKey::Lyricist => "Lyricist",
        StandardVisualKey::RecordingLocation => "Recording location",
        StandardVisualKey::RecordingSession => "Recording session",
        StandardVisualKey::Performance => "Performance",
        StandardVisualKey::ScreenCapture => "Screen capture",
        StandardVisualKey::Illustration => "Illustration",
        StandardVisualKey::BandArtistLogo => "Band or artist logo",
        StandardVisualKey::PublisherStudioLogo => "Publisher or studio logo",
        StandardVisualKey::Other => "Other",
        _ => "Picture",
    }
}

fn media_type_name(media_type: &str) -> String {
    let lowered = media_type.to_ascii_lowercase();
    if lowered.contains("jpeg") || lowered.contains("jpg") {
        return "JPEG".to_string();
    }
    if lowered.contains("png") {
        return "PNG".to_string();
    }
    if lowered.contains("gif") {
        return "GIF".to_string();
    }
    if lowered.contains("webp") {
        return "WebP".to_string();
    }
    if lowered.contains("bmp") {
        return "BMP".to_string();
    }
    if lowered.contains("tiff") {
        return "TIFF".to_string();
    }
    return media_type.to_string();
}

fn format_display_name(container_short: &str, codec_name: Option<&str>) -> String {
    let container = match container_short {
        "flac" => "FLAC",
        "mp1" => "MP1",
        "mp2" => "MP2",
        "mp3" => "MP3",
        "aac" => "AAC",
        "ogg" => "Ogg",
        "matroska" | "mkv" => "Matroska",
        "isomp4" => "MP4",
        "wave" | "wav" => "WAV",
        "aiff" => "AIFF",
        "caf" => "CAF",
        "ape" => "APE",
        other => return other.to_string(),
    };
    return match codec_name {
        Some(codec) if !codec.is_empty() => format!("{codec} in {container}"),
        _ => container.to_string(),
    };
}

fn codec_display_name(codec: symphonia::core::codecs::audio::AudioCodecId) -> String {
    use symphonia::core::codecs::audio::well_known::*;
    let name = if codec == CODEC_ID_FLAC {
        "FLAC"
    } else if codec == CODEC_ID_MP3 {
        "MP3"
    } else if codec == CODEC_ID_AAC {
        "AAC"
    } else if codec == CODEC_ID_VORBIS {
        "Vorbis"
    } else if codec == CODEC_ID_OPUS {
        "Opus"
    } else if codec == CODEC_ID_ALAC {
        "ALAC"
    } else if codec == CODEC_ID_MP4ALS {
        "MP4 ALS"
    } else {
        ""
    };
    return name.to_string();
}

/// The finished rows in the order of D188;
/// `None` for a file that could not be read.
pub fn ordered_groups(facts: Option<&AudioFileFacts>, app: &KnownByTheApp) -> Vec<FactGroup> {
    let mut groups: Vec<FactGroup> = Vec::new();
    let recording = recording_group(facts);
    if !recording.rows.is_empty() {
        groups.push(recording);
    }
    groups.push(sound_group(facts, app));
    groups.push(file_group(facts, app));
    if let Some(facts) = facts {
        let other = other_tags_group(&facts.tag_records);
        if !other.rows.is_empty() {
            groups.push(other);
        }
    }
    return groups;
}

fn recording_group(facts: Option<&AudioFileFacts>) -> FactGroup {
    let mut rows: Vec<FactRow> = Vec::new();
    let Some(facts) = facts else {
        return FactGroup {
            heading: String::new(),
            rows,
        };
    };
    let mut seen: HashSet<String> = HashSet::new();
    let mut title: Option<String> = None;
    let mut artist: Option<String> = None;
    let mut album: Option<String> = None;
    for record in &facts.tag_records {
        if let Some(StandardTag::TrackTitle(value)) = &record.standard {
            if title.is_none() {
                title = Some(value.to_string());
            }
        }
        if let Some(StandardTag::Artist(value)) = &record.standard {
            if artist.is_none() {
                artist = Some(value.to_string());
            }
        }
        if let Some(StandardTag::Album(value)) = &record.standard {
            if album.is_none() {
                album = Some(value.to_string());
            }
        }
    }
    for (label, value) in [
        ("Title", title),
        ("Artist", artist),
        ("Album", album),
    ] {
        if let Some(value) = value {
            if seen.insert(format!("{label}\u{0}{value}")) && !value.is_empty() {
                rows.push(FactRow {
                    label: label.to_string(),
                    value: clean_text(&value),
                    stands_below_its_label: false,
                });
            }
        }
    }
    return FactGroup {
        heading: String::new(),
        rows,
    };
}

fn sound_group(facts: Option<&AudioFileFacts>, app: &KnownByTheApp) -> FactGroup {
    let mut rows: Vec<FactRow> = Vec::new();
    if let Some(facts) = facts {
        let format_value = match facts.bits_per_sample {
            Some(bits) => format!("{}, {}-bit", facts.format_name, bits),
            None => facts.format_name.clone(),
        };
        if !format_value.is_empty() {
            rows.push(row("Format", &format_value));
        }
        let duration_secs = facts.duration_secs.or(app.duration_secs);
        if let Some(size_bytes) = app.size_bytes {
            if let Some(seconds) = duration_secs {
                if seconds > 0.0 {
                    let picture_bytes: usize = facts.pictures.iter().map(|p| p.bytes).sum();
                    let audio_bytes = size_bytes.saturating_sub(picture_bytes as u64);
                    let bit_rate = (audio_bytes as f64 * 8.0 / seconds / 1000.0).round();
                    if bit_rate.is_finite() && bit_rate > 0.0 {
                        rows.push(row("Bit rate", &format!("{bit_rate:.0} kbit/s")));
                    }
                }
            }
        }
        if let Some(rate) = facts.sample_rate {
            rows.push(row("Sample rate", &format!("{} Hz", group_digits(rate as u64))));
        }
        if let Some(channels) = facts.channels {
            let value = match channels {
                1 => "1 (mono)".to_string(),
                2 => "2 (stereo)".to_string(),
                other => other.to_string(),
            };
            rows.push(row("Channels", &value));
        }
        if let Some(seconds) = duration_secs {
            rows.push(row("Duration", &format_time(seconds)));
        }
    } else {
        rows.push(row("Format", "Unknown"));
        rows.push(row("Bit rate", "Unknown"));
        rows.push(row("Sample rate", "Unknown"));
        rows.push(row("Channels", "Unknown"));
        rows.push(row("Duration", "Unknown"));
    }
    ensure_sound_rows(&mut rows);
    rows.push(row("True peak", &app.true_peak));
    rows.push(row("Playback level", &app.playback_level));
    return FactGroup {
        heading: "Sound".to_string(),
        rows,
    };
}

fn ensure_sound_rows(rows: &mut Vec<FactRow>) {
    for label in [
        "Format",
        "Bit rate",
        "Sample rate",
        "Channels",
        "Duration",
    ] {
        if !rows.iter().any(|row| row.label == label) {
            rows.push(row(label, "Unknown"));
        }
    }
    let order = [
        "Format",
        "Bit rate",
        "Sample rate",
        "Channels",
        "Duration",
    ];
    rows.sort_by_key(|row| {
        order
            .iter()
            .position(|label| *label == row.label)
            .unwrap_or(order.len())
    });
}

fn file_group(facts: Option<&AudioFileFacts>, app: &KnownByTheApp) -> FactGroup {
    let mut rows: Vec<FactRow> = Vec::new();
    let size_value = match app.size_bytes {
        Some(bytes) => human_size(bytes),
        None => "Unknown".to_string(),
    };
    rows.push(row("File size", &size_value));
    rows.push(row(
        "Modified",
        app.modified.as_deref().unwrap_or("Unknown"),
    ));
    rows.push(row("Created", app.created.as_deref().unwrap_or("Unknown")));
    if let Some(facts) = facts {
        for picture in &facts.pictures {
            let mut parts: Vec<String> = vec![picture.format.clone()];
            if let (Some(width), Some(height)) = (picture.width, picture.height) {
                parts.push(format!("{} × {}", width, height));
            }
            parts.push(human_size(picture.bytes as u64));
            rows.push(row(&picture.kind, &parts.join(", ")));
        }
        for record in &facts.tag_records {
            match &record.standard {
                Some(StandardTag::Encoder(value)) => {
                    rows.push(row("Encoder", value));
                }
                Some(StandardTag::EncoderSettings(value)) => {
                    rows.push(row("Encoder settings", value));
                }
                Some(StandardTag::EncodedBy(value)) => {
                    rows.push(row("Encoded by", value));
                }
                _ => {}
            }
        }
    }
    return FactGroup {
        heading: "File".to_string(),
        rows,
    };
}

fn other_tags_group(records: &[TagRecord]) -> FactGroup {
    let mut rows: Vec<FactRow> = Vec::new();
    for record in records {
        if record.standard.is_none() && !record.value.is_empty() {
            rows.push(row(&record.raw_key, &record.value));
        }
    }
    return FactGroup {
        heading: "Other tags".to_string(),
        rows,
    };
}

fn row(label: &str, value: &str) -> FactRow {
    return FactRow {
        label: label.to_string(),
        value: clean_text(value),
        stands_below_its_label: false,
    };
}

fn human_size(bytes: u64) -> String {
    let value = bytes as f64;
    if value >= KIB * KIB * KIB {
        return format!("{:.1} GB", value / (KIB * KIB * KIB));
    }
    if value >= KIB * KIB {
        return format!("{:.1} MB", value / (KIB * KIB));
    }
    return format!("{:.1} KB", value / KIB);
}

fn format_time(secs: f64) -> String {
    let whole = if secs > 0.0 { secs as u64 } else { 0 };
    return format!("{}:{:02}", whole / 60, whole % 60);
}

fn group_digits(value: u64) -> String {
    let digits = value.to_string();
    let mut grouped = String::new();
    let offset = digits.len() % 3;
    for (index, ch) in digits.chars().enumerate() {
        if index > 0 && (index + 3 - offset) % 3 == 0 {
            grouped.push(' ');
        }
        grouped.push(ch);
    }
    return grouped;
}
