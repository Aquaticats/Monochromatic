//! The words and number formats the apps already use,
//! written once for this package.

/// Import the audio codec id type used to name codecs.
use symphonia::core::codecs::audio::AudioCodecId;
/// Import the audio codec ids the players already know.
use symphonia::core::codecs::audio::well_known::{
    CODEC_ID_AAC,
    CODEC_ID_AC3,
    CODEC_ID_ALAC,
    CODEC_ID_EAC3,
    CODEC_ID_FLAC,
    CODEC_ID_MP1,
    CODEC_ID_MP2,
    CODEC_ID_MP3,
    CODEC_ID_OPUS,
    CODEC_ID_VORBIS,
    CODEC_ID_WMA,
};
/// Import the raw tag value type this module turns into display text.
use symphonia::core::meta::RawValue;

/// Bytes in a kibibyte,
/// the step of the app's size words.
const KIB: f64 = 1024.0;
/// Milliseconds in a second,
/// for the average bit rate.
const MILLIS_PER_SECOND: f64 = 1000.0;
/// Bits in a byte.
const BITS_PER_BYTE: f64 = 8.0;

/// Writes a byte count with one decimal in KB,
/// MB or GB,
/// as both apps do today.
pub(crate) fn human_size(bytes: u64) -> String {
    let value = bytes as f64;
    if value >= KIB * KIB * KIB {
        return format!("{:.1} GB", value / (KIB * KIB * KIB));
    }
    if value >= KIB * KIB {
        return format!("{:.1} MB", value / (KIB * KIB));
    }
    return format!("{:.1} KB", value / KIB);
}

/// Writes seconds as m:ss,
/// as the desktop app's format_time does today.
pub(crate) fn format_time(secs: f64) -> String {
    let whole = if secs > 0.0 { secs as u64 } else { 0 };
    return format!("{}:{:02}", whole / 60, whole % 60);
}

/// Writes the average bit rate in kbps from bytes and seconds.
pub(crate) fn average_bit_rate(
    bytes: u64,
    seconds: f64,
) -> Option<String> {
    if !seconds.is_finite() || seconds <= 0.0 {
        return None;
    }
    let bits = bytes as f64 * BITS_PER_BYTE;
    let rate = (bits / seconds / MILLIS_PER_SECOND).round();
    if !rate.is_finite() || rate < 0.0 {
        return None;
    }
    return Some(format!("{} kbps", group_thousands(rate as u64)));
}

/// Writes a bit rate in kbps from bits per second.
pub(crate) fn bit_rate_bits_text(bits_per_second: u64) -> Option<String> {
    let rate = (bits_per_second as f64 / MILLIS_PER_SECOND).round();
    if !rate.is_finite() || rate < 0.0 {
        return None;
    }
    return Some(format!("{} kbps", group_thousands(rate as u64)));
}

/// Writes the sound track's own bit rate when its header fixes it without reading the track through.
/// PCM's rate follows from its sample rate,
/// channel count and bit depth;
/// compressed track rates are absent from
/// the headers this reader sees.
pub(crate) fn pcm_bit_rate_bps(
    codec: AudioCodecId,
    sample_rate: Option<u32>,
    channels: Option<usize>,
    bits_per_sample: Option<u32>,
) -> Option<u64> {
    let rate = u64::from(sample_rate?);
    let channel_count = channels? as u64;
    let bits = u64::from(bits_per_sample?);
    if rate == 0 || channel_count == 0 || bits == 0 {
        return None;
    }
    let registered = symphonia::default::get_codecs().get_audio_decoder(codec)?;
    let short = registered.codec.info.short_name;
    if !short.starts_with("pcm") || short == "pcm_alaw" || short == "pcm_mulaw" {
        return None;
    }
    return Some(rate * channel_count * bits);
}

/// Writes a whole number with commas every three digits.
pub(crate) fn group_thousands(value: u64) -> String {
    let digits = value.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    let first = digits.len() % 3;
    if first > 0 {
        out.push_str(&digits[..first]);
    }
    let mut index = first;
    while index < digits.len() {
        if !out.is_empty() {
            out.push(',');
        }
        out.push_str(&digits[index..index + 3]);
        index += 3;
    }
    return out;
}

/// Writes a sample rate with commas and Hz.
pub(crate) fn frequency_text(rate: u32) -> String {
    return format!("{} Hz", group_thousands(u64::from(rate)));
}

/// Writes a bit depth phrase for codecs that have one.
pub(crate) fn bit_depth_text(
    bits: u32,
    is_float: bool,
) -> String {
    if is_float {
        return format!("{bits}-bit float");
    }
    return format!("{bits}-bit");
}

/// Says whether a codec carries a real bit depth,
/// and whether it is floating point PCM.
pub(crate) fn codec_bit_depth_kind(codec: AudioCodecId) -> Option<bool> {
    if codec == CODEC_ID_FLAC || codec == CODEC_ID_ALAC {
        return Some(false);
    }
    let registered = symphonia::default::get_codecs().get_audio_decoder(codec)?;
    let short = registered.codec.info.short_name;
    if !short.starts_with("pcm") {
        return None;
    }
    if short.contains("f32") || short.contains("f64") {
        return Some(true);
    }
    if short == "pcm_alaw" || short == "pcm_mulaw" {
        return None;
    }
    return Some(false);
}

/// Writes the channel count with a word for one and for two.
pub(crate) fn channels_text(channels: usize) -> String {
    return match channels {
        1 => "1 (mono)".to_string(),
        2 => "2 (stereo)".to_string(),
        other => other.to_string(),
    };
}

/// Collapses line breaks into spaces for a row that does not stand below its label.
pub(crate) fn single_line(text: &str) -> String {
    return clean_text(text).replace('\n', " ");
}

/// Keeps line breaks and drops every other control character from text shown in a dialog.
pub(crate) fn clean_text(text: &str) -> String {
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

/// Turns a raw tag value into text;
/// data that is no text says only how much of it there is.
pub(crate) fn raw_value_text(value: &RawValue) -> String {
    return match value {
        RawValue::Binary(data) => format!("{} bytes", data.len()),
        RawValue::Boolean(flag) => yes_or_no(*flag),
        RawValue::Flag => "Yes".to_string(),
        RawValue::Float(number) => clean_text(&format!("{number}")),
        RawValue::SignedInt(number) => number.to_string(),
        RawValue::UnsignedInt(number) => number.to_string(),
        RawValue::String(text) => clean_text(text),
        RawValue::StringList(list) => {
            let mut parts: Vec<String> = Vec::new();
            for item in list.iter() {
                let text = clean_text(item);
                if !text.is_empty() {
                    parts.push(text);
                }
            }
            parts.join("; ")
        }
        _ => clean_text(&value.to_string()),
    };
}

/// Writes a flag value as Yes or No.
fn yes_or_no(value: bool) -> String {
    if value {
        return "Yes".to_string();
    }
    return "No".to_string();
}

/// Names a container,
/// codec and file ending as people know them.
pub(crate) fn format_name_for(
    container_short: &str,
    codec_name: Option<&str>,
    extension: Option<&str>,
) -> String {
    let is_webm = match extension {
        Some(ending) => ending.eq_ignore_ascii_case("webm"),
        None => false,
    };
    if is_webm && matches!(container_short, "matroska" | "mkv") {
        return format_display_name("webm", codec_name);
    }
    return format_display_name(container_short, codec_name);
}

/// Names a container and codec as people know them.
pub(crate) fn format_display_name(
    container_short: &str,
    codec_name: Option<&str>,
) -> String {
    let container = container_name(container_short);
    let codec = match codec_name {
        Some(name) if !name.is_empty() => Some(name),
        _ => None,
    };
    return match codec {
        Some(name) if name.eq_ignore_ascii_case(&container) => container,
        Some(_)
            if matches!(
                container_short,
                "wave" | "wav" | "aiff" | "flac" | "mp1" | "mp2" | "mp3"
            ) =>
        {
            container
        }
        Some(name) if container_short == "ogg" && matches!(name, "Opus" | "Vorbis") => {
            name.to_string()
        }
        Some(name) => format!("{name} in {container}"),
        None => container,
    };
}

/// Names a container alone.
fn container_name(container_short: &str) -> String {
    return match container_short {
        "ogg" => "Ogg".to_string(),
        "isomp4" | "mp4" => "MP4".to_string(),
        "matroska" | "mkv" => "Matroska".to_string(),
        "webm" => "WebM".to_string(),
        "wave" | "wav" => "WAV".to_string(),
        "aiff" => "AIFF".to_string(),
        "flac" => "FLAC".to_string(),
        "mp1" => "MP1".to_string(),
        "mp2" => "MP2".to_string(),
        "mp3" => "MP3".to_string(),
        "caf" => "CAF".to_string(),
        "aac" => "AAC".to_string(),
        "ape" => "APE".to_string(),
        other => other.to_ascii_uppercase(),
    };
}

/// Names an audio codec as people know it;
/// empty when nothing is known.
pub(crate) fn codec_display_name(codec: AudioCodecId) -> String {
    if codec == CODEC_ID_FLAC {
        return "FLAC".to_string();
    }
    if codec == CODEC_ID_MP1 {
        return "MP1".to_string();
    }
    if codec == CODEC_ID_MP2 {
        return "MP2".to_string();
    }
    if codec == CODEC_ID_MP3 {
        return "MP3".to_string();
    }
    if codec == CODEC_ID_AAC {
        return "AAC".to_string();
    }
    if codec == CODEC_ID_VORBIS {
        return "Vorbis".to_string();
    }
    if codec == CODEC_ID_OPUS {
        return "Opus".to_string();
    }
    if codec == CODEC_ID_ALAC {
        return "ALAC".to_string();
    }
    if codec == CODEC_ID_AC3 {
        return "AC-3".to_string();
    }
    if codec == CODEC_ID_EAC3 {
        return "E-AC-3".to_string();
    }
    if codec == CODEC_ID_WMA {
        return "WMA".to_string();
    }
    if let Some(registered) = symphonia::default::get_codecs().get_audio_decoder(codec) {
        let short = registered.codec.info.short_name;
        if short.starts_with("pcm") {
            return "PCM".to_string();
        }
        if short == "adpcm" {
            return "ADPCM".to_string();
        }
        return short.to_ascii_uppercase();
    }
    return String::new();
}
