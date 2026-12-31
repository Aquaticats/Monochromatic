//! Dispatch by file signature,
//! including an optional ID3v2 prefix.
//! No format registry,
//! audio decoder or external command is needed for this query.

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
    mut source: impl Read + Seek,
    extension: Option<&str>,
) -> Option<AudioFileFacts> {
    let mut magic = [0; 12];
    source.read_exact(&mut magic).ok()?;
    source.rewind().ok()?;
    let mut facts = AudioFileFacts::default();
    if magic.starts_with(b"ID3") {
        crate::id3v2::read(&mut source, &mut facts).ok()?;
        let offset = source.stream_position().ok()?;
        source.read_exact(&mut magic).ok()?;
        source.seek(SeekFrom::Start(offset)).ok()?;
    }
    if magic[0] == 0 && &magic[4..8] != b"ftyp" {
        // A few recorders pad the beginning with zeros. Use the common
        // bounded search and start the container at the verified offset.
        let (at, _) = monochromatic_audio_decode::prefix::locate(&mut source).ok()??;
        source.read_exact(&mut magic).ok()?;
        source.seek(SeekFrom::Start(at)).ok()?;
    }
    if magic.starts_with(b"caff") {
        let layout = monochromatic_audio_decode::caf::details(&mut source).ok()??;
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
        finalize_facts(&mut facts);
        return Some(facts);
    }
    if magic.starts_with(&[0x1a, 0x45, 0xdf, 0xa3]) {
        let mut container = crate::matroska::read(&mut source, extension).ok()?;
        container.tag_records.append(&mut facts.tag_records);
        finalize_facts(&mut container);
        return Some(container);
    }
    if magic.starts_with(b"fLaC") {
        crate::flac_info::read(&mut source, &mut facts).ok()?;
        finalize_facts(&mut facts);
        return Some(facts);
    }
    if magic.starts_with(b"FORM") {
        crate::aiff_info::read(&mut source, &magic, &mut facts).ok()?;
        finalize_facts(&mut facts);
        return Some(facts);
    }
    if &magic[4..8] == b"ftyp" {
        let mut movie = crate::mp4::read(&mut source, extension).ok()?;
        movie.tag_records.append(&mut facts.tag_records);
        finalize_facts(&mut movie);
        return Some(movie);
    }
    if magic.starts_with(b"RIFF") && &magic[8..] == b"WAVE" {
        return crate::wave_info::read(source, facts);
    }
    if magic[0] == 0xff && magic[1] & 0xe0 == 0xe0 {
        return mpeg(&mut source, facts, magic[1] & 6 == 2);
    }
    if magic.starts_with(b"OggS") {
        let mut stream = crate::ogg::read(&mut source).ok()?;
        stream.tag_records.append(&mut facts.tag_records);
        finalize_facts(&mut stream);
        return Some(stream);
    }
    return None;
}

/// What:
/// Read the MPEG layout without opening a playback decoder.
/// Why:
/// The initial packet carries the gapless length and the trailing tags have
/// to be read separately from the ID3v2 prefix.
/// In TypeScript,
/// `return merge(header, trailingTags(input))`.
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
    // An unavailable tail must not erase data already read from the header.
    if let Err(error) = crate::rear_tags::read(input, &mut facts)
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
