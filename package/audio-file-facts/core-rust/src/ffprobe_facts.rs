//! Turns ffprobe's JSON answer into the same facts the rest of the package builds.

/// Import the finalizer that builds the ordered rows from the facts.
use crate::ordering::finalize_facts;
/// Import the public facts type.
use crate::public_types::AudioFileFacts;
/// Import the raw tag name meanings.
use crate::raw_tag_meanings::raw_key_standards;
/// Import the tag record and its size caps.
use crate::tags::{
    MAX_TAG_RECORDS,
    MAX_TAG_TEXT_BYTES,
    TagRecord,
};
/// Import the shared words and number formats.
use crate::words::{
    clean_text,
    format_display_name,
};
/// Import the FFmpeg word helpers.
use crate::ffprobe_facts_words::{
    bit_rate_text,
    bits_for_codec,
    codec_display_name_for_ffmpeg,
    ffmpeg_container_name,
    sample_format_is_float,
};
/// Import the JSON value type.
use serde_json::Value;

/// What FFmpeg said about one sound file,
/// as the package's facts and the sound track's own bit rate.
#[derive(Clone, Debug)]
pub struct FfmpegFacts {
    /// The header,
    /// tags and rows FFmpeg states for the file.
    pub facts: AudioFileFacts,
    /// The sound track's bit rate in kbps,
    /// when FFmpeg states one.
    pub sound_bit_rate: Option<String>,
}

/// The facts one FFmpeg answer gives before the rows are finalized.
pub(crate) struct Parsed {
    /// Container format name as FFmpeg spells it.
    pub(crate) container: String,
    /// Codec name as FFmpeg spells it.
    pub(crate) codec: Option<String>,
    /// Sample format as FFmpeg spells it.
    pub(crate) sample_format: Option<String>,
    /// Sample rate in hertz.
    pub(crate) sample_rate: Option<u32>,
    /// Channel count.
    pub(crate) channels: Option<usize>,
    /// Bit depth when the codec has one.
    pub(crate) bits_per_sample: Option<u32>,
    /// Whether the sound samples are floating point.
    pub(crate) float_bits: bool,
    /// Duration in seconds.
    pub(crate) duration_secs: Option<f64>,
    /// Sound track bit rate in bits per second.
    pub(crate) sound_bit_rate_bps: Option<u64>,
    /// Tags from the container and the sound track.
    pub(crate) tags: Vec<TagRecord>,
}

/// Building the finished facts of one parsed answer.
impl Parsed {
    /// An answer with nothing known yet.
    pub(crate) fn empty() -> Self {
        return Self {
            container: String::new(),
            codec: None,
            sample_format: None,
            sample_rate: None,
            channels: None,
            bits_per_sample: None,
            float_bits: false,
            duration_secs: None,
            sound_bit_rate_bps: None,
            tags: Vec::new(),
        };
    }

    /// Finalizes the parsed answer into the package's facts,
    /// or `None` when no container was named.
    pub(crate) fn finish(
        self,
        _extension: Option<&str>,
    ) -> Option<FfmpegFacts> {
        if self.container.is_empty() {
            return None;
        }
        let codec_name = match self.codec.as_deref() {
            Some(codec) => {
                let name = codec_display_name_for_ffmpeg(codec);
                if name.is_empty() { None } else { Some(name) }
            }
            None => None,
        };
        let format_name = format_display_name(&self.container, codec_name.as_deref());
        if format_name.is_empty() {
            return None;
        }
        let mut facts = AudioFileFacts {
            format_name,
            bits_per_sample: self.bits_per_sample,
            float_bits: self.float_bits,
            sample_rate: self.sample_rate,
            channels: self.channels,
            duration_secs: self.duration_secs,
            tag_records: self.tags,
            pictures: Vec::new(),
            chapters: Vec::new(),
            ..Default::default()
        };
        finalize_facts(&mut facts);
        let sound_bit_rate = self.sound_bit_rate_bps.and_then(bit_rate_text);
        return Some(FfmpegFacts {
            facts,
            sound_bit_rate,
        });
    }
}

/// Reads the JSON answer of `ffprobe -print_format json -show_format -show_streams`.
pub fn facts_from_ffprobe_json(
    text: &str,
    extension: Option<&str>,
) -> Option<FfmpegFacts> {
    let root: Value = serde_json::from_str(text).ok()?;
    let format = root.get("format")?;
    let streams = root.get("streams")?.as_array()?;
    let mut audio_stream = None;
    for candidate in streams {
        if candidate.get("codec_type").and_then(Value::as_str) == Some("audio") {
            audio_stream = Some(candidate);
            break;
        }
    }
    let stream = audio_stream?;
    let container_raw = format.get("format_name").and_then(Value::as_str)?;
    let mut parsed = Parsed::empty();
    parsed.container = ffmpeg_container_name(container_raw, extension);
    parsed.codec = stream
        .get("codec_name")
        .and_then(Value::as_str)
        .map(str::to_string);
    parsed.sample_format = stream
        .get("sample_fmt")
        .and_then(Value::as_str)
        .map(str::to_string);
    parsed.sample_rate = json_u32(stream.get("sample_rate"));
    parsed.channels = json_usize(stream.get("channels"));
    let primary_bits = positive_bits(json_u32(stream.get("bits_per_sample")));
    let raw_bits = positive_bits(json_u32(stream.get("bits_per_raw_sample")));
    let codec = parsed.codec.as_deref().unwrap_or("");
    parsed.bits_per_sample = bits_for_codec(codec, primary_bits, raw_bits, &parsed.sample_format);
    parsed.float_bits = parsed.bits_per_sample.is_some()
        && sample_format_is_float(parsed.sample_format.as_deref().unwrap_or(""));
    parsed.duration_secs = match json_f64(format.get("duration")) {
        Some(duration) => Some(duration),
        None => json_f64(stream.get("duration")),
    };
    parsed.sound_bit_rate_bps = json_u64(stream.get("bit_rate"));
    collect_json_tags(format.get("tags"), &mut parsed.tags);
    collect_json_tags(stream.get("tags"), &mut parsed.tags);
    return parsed.finish(extension);
}

/// Collects the tags of one JSON object.
fn collect_json_tags(
    tags: Option<&Value>,
    records: &mut Vec<TagRecord>,
) {
    let Some(object) = tags.and_then(Value::as_object) else {
        return;
    };
    for (key, value) in object {
        match value {
            Value::Array(items) => {
                for item in items {
                    if let Some(text) = json_tag_text(item) {
                        push_tag(records, key, &text);
                    }
                }
            }
            _ => {
                if let Some(text) = json_tag_text(value) {
                    push_tag(records, key, &text);
                }
            }
        }
    }
}

/// Turns one JSON tag value into its display text.
fn json_tag_text(value: &Value) -> Option<String> {
    return match value {
        Value::String(text) => Some(text.clone()),
        Value::Number(number) => Some(number.to_string()),
        Value::Bool(flag) => Some(if *flag {
            "Yes".to_string()
        } else {
            "No".to_string()
        }),
        _ => None,
    };
}

/// Appends one tag record with its standard meaning when its name has one.
pub(crate) fn push_tag(
    records: &mut Vec<TagRecord>,
    key: &str,
    value: &str,
) {
    if records.len() >= MAX_TAG_RECORDS {
        return;
    }
    let raw_key = clean_text(key);
    let raw_text = clean_text(value);
    if raw_key.is_empty() || raw_text.is_empty() || raw_text.len() > MAX_TAG_TEXT_BYTES {
        return;
    }
    let meanings = raw_key_standards(&raw_key, &raw_text);
    if meanings.is_empty() {
        records.push(TagRecord {
            raw_key,
            raw_text,
            standard: None,
            from_id3v1: false,
        });
        return;
    }
    for meaning in meanings {
        if records.len() >= MAX_TAG_RECORDS {
            return;
        }
        records.push(TagRecord {
            raw_key: raw_key.clone(),
            raw_text: raw_text.clone(),
            standard: Some(meaning),
            from_id3v1: false,
        });
    }
}

/// Reads an unsigned integer from a JSON string or number.
fn json_u64(value: Option<&Value>) -> Option<u64> {
    return match value? {
        Value::Number(number) => number.as_u64(),
        Value::String(text) => text.trim().parse().ok(),
        _ => None,
    };
}

/// Reads a 32-bit unsigned integer from a JSON string or number.
fn json_u32(value: Option<&Value>) -> Option<u32> {
    return u32::try_from(json_u64(value)?).ok();
}

/// Reads a list length from a JSON string or number.
fn json_usize(value: Option<&Value>) -> Option<usize> {
    return usize::try_from(json_u64(value)?).ok();
}

/// Keeps a bit depth only when it is above zero.
fn positive_bits(bits: Option<u32>) -> Option<u32> {
    return match bits {
        Some(value) if value > 0 => Some(value),
        _ => None,
    };
}

/// Reads a decimal number from a JSON string or number.
fn json_f64(value: Option<&Value>) -> Option<f64> {
    let parsed = match value? {
        Value::Number(number) => number.as_f64()?,
        Value::String(text) => text.trim().parse().ok()?,
        _ => return None,
    };
    if !parsed.is_finite() || parsed < 0.0 {
        return None;
    }
    return Some(parsed);
}
