//! Display text shared by the native metadata readers and both apps.

/// A tag value before display formatting.
/// Store only the length for binary data.
pub(crate) enum RawValue {
    Binary(usize),
    Boolean(bool),
    Flag,
    Float(f64),
    SignedInt(i64),
    UnsignedInt(u64),
    String(String),
    StringList(Vec<String>),
}
impl From<&[u8]> for RawValue {
    fn from(value: &[u8]) -> Self {
        return Self::Binary(value.len());
    }
}
impl From<&str> for RawValue {
    fn from(value: &str) -> Self {
        return Self::String(value.to_owned());
    }
}
impl From<Vec<String>> for RawValue {
    fn from(value: Vec<String>) -> Self {
        return Self::StringList(value);
    }
}
impl From<f64> for RawValue {
    fn from(value: f64) -> Self {
        return Self::Float(value);
    }
}
impl From<i64> for RawValue {
    fn from(value: i64) -> Self {
        return Self::SignedInt(value);
    }
}
impl From<u64> for RawValue {
    fn from(value: u64) -> Self {
        return Self::UnsignedInt(value);
    }
}
impl From<Option<bool>> for RawValue {
    fn from(value: Option<bool>) -> Self {
        return value.map_or(Self::Flag, Self::Boolean);
    }
}

/// Bytes in a kibibyte,
/// the step of the app's size words.
const KIB: f64 = 1024.0;
/// Bits in a kilobit,
/// the divisor that writes a bit rate in kbps.
const BITS_PER_KILOBIT: f64 = 1000.0;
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
    let rate = (bits / seconds / BITS_PER_KILOBIT).round();
    if !rate.is_finite() || rate < 0.0 {
        return None;
    }
    return Some(number_with_unit(rate as u64, " kbps"));
}

/// Writes a bit rate in kbps from bits per second.
pub(crate) fn bit_rate_bits_text(bits_per_second: u64) -> Option<String> {
    let rate = (bits_per_second as f64 / BITS_PER_KILOBIT).round();
    if !rate.is_finite() || rate < 0.0 {
        return None;
    }
    return Some(number_with_unit(rate as u64, " kbps"));
}

/// Writes a whole number with commas every three digits.
fn number_with_unit(
    value: u64,
    unit: &str,
) -> String {
    let digits = value.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3 + unit.len());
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
    out.push_str(unit);
    return out;
}

/// Writes a sample rate with commas and Hz.
pub(crate) fn frequency_text(rate: u32) -> String {
    return number_with_unit(u64::from(rate), " Hz");
}

/// Writes a bit depth phrase for codecs that have one.
pub(crate) fn bit_depth_text(
    name: &str,
    bits: u32,
    is_float: bool,
) -> String {
    if is_float {
        return format!("{name}, {bits}-bit float");
    }
    return format!("{name}, {bits}-bit");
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
    if text.chars().any(char::is_control) {
        return clean_text(text).replace('\n', " ");
    }
    return text.to_owned();
}

/// Keeps line breaks and drops every other control character from text shown in a dialog.
pub(crate) fn clean_text(text: &str) -> String {
    if !text.chars().any(char::is_control) {
        return text.to_owned();
    }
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
        RawValue::Binary(length) => format!("{length} bytes"),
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
