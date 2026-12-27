//! The words and number formats that turn FFmpeg's names and numbers into the package's facts.

/// Import the shared number formatter.
use crate::words::group_thousands;

/// One bit rate in bits per second as a kilobit-per-second unit.
const BITS_PER_KILOBIT: f64 = 1000.0;
/// Seconds in one hour.
const SECONDS_PER_HOUR: f64 = 3600.0;
/// Seconds in one minute.
const SECONDS_PER_MINUTE: f64 = 60.0;
/// The sample formats whose last letter `p` says planar.
const SAMPLE_FORMAT_SUFFIX: char = 'p';
/// Bit depth of an unsigned 8-bit sample format.
const U8_BITS: u32 = 8;
/// Bit depth of a signed 16-bit sample format.
const S16_BITS: u32 = 16;
/// Bit depth of a 32-bit sample format.
const S32_BITS: u32 = 32;
/// Bit depth of a 64-bit sample format.
const S64_BITS: u32 = 64;

/// Picks the bit depth FFmpeg states for one codec.
pub(crate) fn bits_for_codec(
    codec: &str,
    primary_bits: Option<u32>,
    raw_bits: Option<u32>,
    sample_format: &Option<String>,
) -> Option<u32> {
    let lower = codec.to_ascii_lowercase();
    let sample_bits = sample_format.as_deref().and_then(bits_from_sample_format);
    if lower == "flac" || lower == "alac" {
        return raw_bits.or(primary_bits).or(sample_bits);
    }
    if lower.starts_with("pcm_") {
        return primary_bits.or(raw_bits).or(sample_bits);
    }
    return primary_bits.or(raw_bits);
}

/// Whether FFmpeg's sample format names floating point samples.
pub(crate) fn sample_format_is_float(sample_format: &str) -> bool {
    return sample_format == "flt"
        || sample_format == "fltp"
        || sample_format == "dbl"
        || sample_format == "dblp";
}

/// Reads a bit depth from FFmpeg's sample format token.
pub(crate) fn bits_from_sample_format(sample_format: &str) -> Option<u32> {
    let base = sample_format.strip_suffix(SAMPLE_FORMAT_SUFFIX).unwrap_or(sample_format);
    return match base {
        "u8" => Some(U8_BITS),
        "s16" => Some(S16_BITS),
        "s32" | "flt" => Some(S32_BITS),
        "s64" | "dbl" => Some(S64_BITS),
        _ => None,
    };
}

/// Whether the file ending names WebM.
fn extension_names_webm(extension: Option<&str>) -> bool {
    return match extension {
        Some(ending) => ending.eq_ignore_ascii_case("webm"),
        None => false,
    };
}

/// Names an FFmpeg container format in the package's short names.
pub(crate) fn ffmpeg_container_name(
    names: &str,
    extension: Option<&str>,
) -> String {
    let first = names.split(',').next().unwrap_or("").trim().to_ascii_lowercase();
    return match first.as_str() {
        "matroska" | "webm" => {
            let is_webm = first == "webm" || extension_names_webm(extension);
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
pub(crate) fn codec_display_name_for_ffmpeg(codec: &str) -> String {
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

/// Writes the sound track's bit rate in kbps.
pub(crate) fn bit_rate_text(bits_per_second: u64) -> Option<String> {
    let rate = (bits_per_second as f64 / BITS_PER_KILOBIT).round();
    if !rate.is_finite() || rate < 0.0 {
        return None;
    }
    return Some(format!("{} kbps", group_thousands(rate as u64)));
}

/// Reads the `HH:MM:SS.xx` value after FFmpeg's `Duration:` label.
pub(crate) fn parse_reported_duration(text: &str) -> Option<f64> {
    let value = text.split(',').next()?.trim();
    let mut fields = value.split(':');
    let hours: f64 = fields.next()?.trim().parse().ok()?;
    let minutes: f64 = fields.next()?.trim().parse().ok()?;
    let seconds: f64 = fields.next()?.trim().parse().ok()?;
    if fields.next().is_some() {
        return None;
    }
    let total = hours * SECONDS_PER_HOUR + minutes * SECONDS_PER_MINUTE + seconds;
    if !total.is_finite() || total < 0.0 {
        return None;
    }
    return Some(total);
}
