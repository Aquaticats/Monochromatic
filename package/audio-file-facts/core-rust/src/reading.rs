//! Dispatch by file signature,
//! keeping external tags in file order,
//! even across padding.
//! No format registry,
//! audio decoder or external command is needed for this query.

#[path = "header_input.rs"]
mod header_input;

use crate::{
    ordering::finalize_facts,
    public_types::AudioFileFacts,
};
use std::io::{
    Read,
    Seek,
    SeekFrom,
};

/// The existing File details limit applies to the encoded size of each picture.
pub(crate) const VISUAL_BYTES_LIMIT: usize = 16 * 1024 * 1024;

/// Reads the header,
/// the tags,
/// what is told about pictures,
/// and the chapters.
/// Never decodes sound.
pub fn read_facts(
    input: impl Read + Seek,
    extension: Option<&str>,
) -> Option<AudioFileFacts> {
    let mut source = header_input::HeaderInput::open(input).ok()?;
    let mut leading = AudioFileFacts::default();
    let magic = signature(&mut source, &mut leading)?;
    let mut facts = read_container(&mut source, extension, &magic, leading)?;
    // Every supported container can carry an external APEv2 or ID3v1
    // trailer. A missing tail must not erase an otherwise readable header.
    if let Err(error) = crate::rear_tags::read(&mut source, &mut facts)
        && !matches!(
            error.kind(),
            std::io::ErrorKind::UnexpectedEof | std::io::ErrorKind::Unsupported
        )
    {
        return None;
    }
    finalize_facts(&mut facts);
    return Some(facts);
}

/// What:
/// Walk leading tags and zero padding in their original order.
/// Why:
/// A scanner that skips all tags also skips the names File details should show.
/// In TypeScript,
/// `while (hasTag()) collectFields(); return peekHeader()`.
fn signature(
    input: &mut (impl Read + Seek),
    facts: &mut AudioFileFacts,
) -> Option<[u8; 12]> {
    let mut padding = monochromatic_audio_decode::prefix::Padding::default();
    let mut offset = 0;
    let mut magic = [0; 12];
    loop {
        input.read_exact(&mut magic).ok()?;
        input.seek(SeekFrom::Start(offset)).ok()?;
        if magic.starts_with(b"ID3") {
            crate::id3v2::read(input, facts).ok()?;
            offset = input.stream_position().ok()?;
        } else if magic.starts_with(b"APETAGEX") {
            offset = crate::rear_tags::leading(input, offset, facts).ok()??;
        } else if magic[0] == 0 && &magic[4..8] != b"ftyp" {
            let (start, _) = padding.next_record(input, offset).ok()??;
            if start <= offset {
                return None;
            }
            offset = start;
        } else {
            return Some(magic);
        }
    }
}

/// Merge records from containers that build their own technical facts.
/// The earlier tags get first choice of display label,
/// as with ID3 on MPEG.
fn combine(
    mut leading: AudioFileFacts,
    mut container: AudioFileFacts,
) -> AudioFileFacts {
    if !leading.tag_records.is_empty() {
        leading.tag_records.append(&mut container.tag_records);
        container.tag_records = leading.tag_records;
    }
    if !leading.pictures.is_empty() {
        leading.pictures.append(&mut container.pictures);
        container.pictures = leading.pictures;
    }
    container.chapters.append(&mut leading.chapters);
    return container;
}

fn read_container(
    source: &mut (impl Read + Seek),
    extension: Option<&str>,
    magic: &[u8; 12],
    mut facts: AudioFileFacts,
) -> Option<AudioFileFacts> {
    if magic.starts_with(b"caff") {
        let layout = monochromatic_audio_decode::caf::details(source).ok()??;
        facts.format_name = crate::words::format_display_name("caf", Some(layout.codec));
        facts.sample_rate = Some(layout.rate);
        facts.channels = Some(usize::from(layout.channels));
        facts.duration_secs = (layout.duration_secs > 0.0).then_some(layout.duration_secs);
        facts.bits_per_sample = layout.bits_per_sample;
        facts.float_bits = layout.is_float;
        if layout.codec == "PCM"
            && let Some(depth) = layout.bits_per_sample
        {
            facts.sound_bit_rate_bps =
                Some(u64::from(depth) * u64::from(layout.channels) * u64::from(layout.rate));
        }
        return Some(facts);
    }
    if magic.starts_with(&[0x1a, 0x45, 0xdf, 0xa3]) {
        let container = crate::matroska::read(source, extension).ok()?;
        return Some(combine(facts, container));
    }
    if magic.starts_with(b"fLaC") {
        crate::flac_info::read(source, &mut facts).ok()?;
        return Some(facts);
    }
    if magic.starts_with(b"FORM") {
        crate::aiff_info::read(source, magic, &mut facts).ok()?;
        return Some(facts);
    }
    if &magic[4..8] == b"ftyp" {
        let movie = crate::mp4::read(source, extension).ok()?;
        return Some(combine(facts, movie));
    }
    if magic.starts_with(b"RIFF") && &magic[8..] == b"WAVE" {
        return crate::wave_info::read(source, facts);
    }
    if magic[0] == 0xff && magic[1] & 0xe0 == 0xe0 {
        return mpeg(source, facts, magic[1] & 6 == 2);
    }
    if magic.starts_with(b"OggS") {
        let stream = crate::ogg::read(source).ok()?;
        return Some(combine(facts, stream));
    }
    return None;
}

/// What:
/// Read the MPEG layout without opening a playback decoder.
/// Why:
/// The initial packet carries the gapless length.
/// The shared reader handles external tags.
/// In TypeScript,
/// `return describe(firstPacket(input))`.
fn mpeg(
    input: &mut (impl Read + Seek),
    mut facts: AudioFileFacts,
    layer_three: bool,
) -> Option<AudioFileFacts> {
    use monochromatic_audio_decode::{
        elementary,
        mp3,
    };
    let (name, rate, width, duration) = if layer_three {
        let info = mp3::details(input).ok()??;
        ("MP3", info.rate, info.channels, info.duration_secs)
    } else {
        let info = elementary::details(input).ok()??;
        let codec = match info.codec {
            elementary::Codec::Adts => "AAC",
            elementary::Codec::Layer1 => "MP1",
            elementary::Codec::Layer2 => "MP2",
        };
        (codec, info.rate, info.channels, info.duration_secs)
    };
    facts.format_name = name.to_owned();
    facts.sample_rate = Some(rate);
    facts.channels = Some(usize::from(width));
    facts.duration_secs = (duration > 0.0).then_some(duration);
    return Some(facts);
}
