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
/// Import the shared words.
use crate::words::{
    clean_text,
    format_display_name,
};
/// Import the JSON value type.
use serde_json::Value;

/// Reads the JSON answer of `ffprobe -print_format json -show_format -show_streams`.
pub fn facts_from_ffprobe_json(
    text: &str,
    extension: Option<&str>,
) -> Option<AudioFileFacts> {
    let root: Value = serde_json::from_str(text).ok()?;
    let format = root.get("format")?;
    let streams = root.get("streams")?.as_array()?;
    let mut audio_stream = None;
    let mut has_moving_picture = false;
    for candidate in streams {
        match candidate.get("codec_type").and_then(Value::as_str) {
            Some("audio") if audio_stream.is_none() => audio_stream = Some(candidate),
            Some("video") => {
                let mut attached = 0;
                if let Some(disposition) = candidate.get("disposition")
                    && let Some(pic) = disposition.get("attached_pic")
                {
                    attached = pic.as_u64().unwrap_or(0);
                }
                if attached == 0 {
                    has_moving_picture = true;
                }
            }
            _ => {}
        }
    }
    let stream = audio_stream?;
    let container = container_name(
        format.get("format_name").and_then(Value::as_str)?,
        extension,
    );
    let codec = stream
        .get("codec_name")
        .and_then(Value::as_str)
        .map(codec_name);
    let format_name = format_display_name(&container, codec.as_deref());
    if format_name.is_empty() {
        return None;
    }
    let raw_bits = positive_bits(json_u32(stream.get("bits_per_raw_sample")));
    let primary_bits = positive_bits(json_u32(stream.get("bits_per_sample")));
    let codec_text = codec.unwrap_or_default();
    let float_bits = codec_text.to_ascii_lowercase().starts_with("pcm_f");
    let duration_secs = match json_f64(format.get("duration")) {
        Some(duration) => Some(duration),
        None => json_f64(stream.get("duration")),
    };
    let mut facts = AudioFileFacts {
        format_name,
        bits_per_sample: raw_bits.or(primary_bits),
        float_bits,
        has_moving_picture,
        sound_bit_rate_bps: json_u64(stream.get("bit_rate")),
        sample_rate: json_u32(stream.get("sample_rate")),
        channels: json_usize(stream.get("channels")),
        duration_secs,
        tag_records: Vec::new(),
        ..Default::default()
    };
    collect_json_tags(format.get("tags"), &mut facts.tag_records);
    collect_json_tags(stream.get("tags"), &mut facts.tag_records);
    finalize_facts(&mut facts);
    return Some(facts);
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
fn push_tag(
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

/// Names an FFmpeg container format in the package's short names.
fn container_name(
    names: &str,
    extension: Option<&str>,
) -> String {
    let first = names
        .split(',')
        .next()
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase();
    return match first.as_str() {
        "matroska" | "webm" => {
            let is_webm = first == "webm"
                || match extension {
                    Some(ending) => ending.eq_ignore_ascii_case("webm"),
                    None => false,
                };
            if is_webm {
                "webm".to_string()
            } else {
                "matroska".to_string()
            }
        }
        "mov" | "mp4" | "m4a" | "3gp" | "3g2" | "mj2" => "mp4".to_string(),
        "wav" | "wave" => "wav".to_string(),
        "aif" | "aiff" => "aiff".to_string(),
        other => other.to_string(),
    };
}

/// Names an FFmpeg codec in the package's words.
fn codec_name(codec: &str) -> String {
    let lower = codec.to_ascii_lowercase();
    return match lower.as_str() {
        "flac" => "FLAC".to_string(),
        "opus" => "Opus".to_string(),
        "vorbis" => "Vorbis".to_string(),
        "aac" => "AAC".to_string(),
        "mp1" => "MP1".to_string(),
        "mp2" => "MP2".to_string(),
        "mp3" => "MP3".to_string(),
        "alac" => "ALAC".to_string(),
        "ac3" => "AC-3".to_string(),
        "eac3" => "E-AC-3".to_string(),
        "wmav1" | "wmav2" | "wmapro" | "wmalossless" => "WMA".to_string(),
        name if name.starts_with("pcm_") => "PCM".to_string(),
        name if name.starts_with("adpcm_") => "ADPCM".to_string(),
        _ => lower.to_ascii_uppercase(),
    };
}
