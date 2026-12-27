//! Turns ffmpeg's input report into the same facts the rest of the package builds.

/// Import the parsed facts builder.
use crate::ffprobe_facts::{
    FfmpegFacts,
    Parsed,
    push_tag,
};
/// Import the FFmpeg word helpers.
use crate::ffprobe_facts_words::{
    bits_for_codec,
    bits_from_sample_format,
    ffmpeg_container_name,
    parse_reported_duration,
    sample_format_is_float,
};

/// Reads the input report `ffmpeg -hide_banner -i FILE` prints to standard error.
pub fn facts_from_ffmpeg_report(
    text: &str,
    extension: Option<&str>,
) -> Option<FfmpegFacts> {
    let mut parsed = Parsed::empty();
    let mut in_input = false;
    let mut in_format_metadata = false;
    let mut in_audio_stream = false;
    let mut in_stream_metadata = false;
    let mut audio_seen = false;
    for line in text.lines() {
        if line.starts_with("Output #0,") || line == "Stream mapping:" {
            break;
        }
        if let Some(rest) = line.strip_prefix("Input #0, ") {
            if let Some((names, _)) = rest.rsplit_once(", from ") {
                parsed.container = ffmpeg_container_name(names, extension);
                in_input = true;
            }
            continue;
        }
        if !in_input {
            continue;
        }
        if line == "  Metadata:" {
            in_format_metadata = true;
            in_stream_metadata = false;
            continue;
        }
        if line == "    Metadata:" && in_audio_stream {
            in_stream_metadata = true;
            in_format_metadata = false;
            continue;
        }
        if let Some(after) = line.strip_prefix("  Duration:") {
            in_format_metadata = false;
            in_stream_metadata = false;
            parsed.duration_secs = parse_reported_duration(after);
            continue;
        }
        if line == "  Chapters:" {
            in_format_metadata = false;
            in_stream_metadata = false;
            in_audio_stream = false;
            continue;
        }
        if let Some(rest) = line.strip_prefix("  Stream #") {
            in_format_metadata = false;
            in_stream_metadata = false;
            in_audio_stream = false;
            if !audio_seen
                && let Some((_, after)) = rest.split_once(": Audio: ")
            {
                parse_stream_line(after, &mut parsed);
                in_audio_stream = true;
                audio_seen = true;
            }
            continue;
        }
        if in_format_metadata
            && let Some((key, value)) = tag_line(line, 4)
        {
            push_tag(&mut parsed.tags, key, value);
            continue;
        }
        if in_stream_metadata
            && let Some((key, value)) = tag_line(line, 6)
        {
            push_tag(&mut parsed.tags, key, value);
        }
    }
    if !audio_seen {
        return None;
    }
    return parsed.finish(extension);
}

/// Parses one audio stream line of FFmpeg's input report.
fn parse_stream_line(
    after: &str,
    parsed: &mut Parsed,
) {
    let mut parts = after.split(", ");
    if let Some(head) = parts.next() {
        let codec = head.split_whitespace().next().unwrap_or("");
        if !codec.is_empty() {
            parsed.codec = Some(codec.to_string());
        }
    }
    for part in parts {
        let part = part.trim();
        if let Some(text) = part.strip_suffix(" Hz")
            && let Ok(rate) = text.trim().parse::<u32>()
        {
            parsed.sample_rate = Some(rate);
            continue;
        }
        if part == "mono" {
            parsed.channels = Some(1);
            continue;
        }
        if part == "stereo" {
            parsed.channels = Some(2);
            continue;
        }
        if let Some(text) = part.strip_suffix(" channels") {
            parsed.channels = text.trim().parse::<usize>().ok();
            continue;
        }
        if let Some(text) = part.strip_suffix(" kb/s") {
            parsed.sound_bit_rate_bps = text
                .trim()
                .parse::<u64>()
                .ok()
                .map(|rate| return rate.saturating_mul(1000));
            continue;
        }
        if bits_from_sample_format(part).is_some() {
            parsed.sample_format = Some(part.to_string());
        }
    }
    let codec = parsed.codec.as_deref().unwrap_or("");
    parsed.bits_per_sample = bits_for_codec(codec, None, None, &parsed.sample_format);
    parsed.float_bits = parsed.bits_per_sample.is_some()
        && sample_format_is_float(parsed.sample_format.as_deref().unwrap_or(""));
}

/// Reads one indented `key : value` tag line of FFmpeg's input report.
fn tag_line(
    line: &str,
    indent: usize,
) -> Option<(&str, &str)> {
    let spaces = line.len() - line.trim_start_matches(' ').len();
    if spaces != indent {
        return None;
    }
    let rest = line[indent..].trim_end();
    let (key, value) = rest.split_once(" : ")?;
    let key = key.trim();
    let value = value.trim();
    if key.is_empty() {
        return None;
    }
    return Some((key, value));
}
