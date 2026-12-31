//! What:
//!     The entry point that dispatches a sound file by its signature,
//!     keeps external tags in file order even across zero padding,
//!     and returns one `AudioFileFacts` record.
//!     No format registry,
//!     audio decoder or external command is needed for this query.
//! Why:
//!     File details must work without launching ffprobe or decoding sound.
//!     Every supported container already has a shared header reader,
//!     and this module chooses the right one and then adds tags that sit outside the container.
//!     Keeping the dispatch here lets both apps call one function with a readable handle.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function readFacts(input: ReadSeek, extension?: string): AudioFileFacts | undefined { /* ... */ }
//! ```

/// What:
///     The `header_input` module provides `HeaderInput`,
///     a buffered reader that keeps short header reads inside one window.
/// Why:
///     This file owns the one file handle for a query,
///     and the wrapper lets every format reader seek over the same buffered window
///     without asking the drive for its cursor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { HeaderInput } from './header_input.rs';
/// ```
#[path = "header_input.rs"]
mod header_input;

/// What:
///     `crate` names this package's own library.
///     From it this file imports `finalize_facts`,
///     which builds the finished D188 rows,
///     and `AudioFileFacts`,
///     the record that holds everything read from one file.
/// Why:
///     This dispatcher collects the raw facts and tags,
///     then asks the ordering step to prepare the rows in one place.
///     The public record type is what both music player apps receive.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { finalizeFacts } from './ordering.rs';
/// import type { AudioFileFacts } from './public_types.rs';
/// ```
use crate::{
    ordering::finalize_facts,
    public_types::AudioFileFacts,
};
/// What:
///     `std::io` is Rust's standard input and output module.
///     `Read` is the trait for reading bytes,
///     `Seek` is the trait for moving a cursor,
///     and `SeekFrom` names an absolute start,
///     a current-relative delta or an end-relative delta.
///     Their siblings are `BufRead` for line reading and `Write` for output;
///     this file needs only reading and seeking on the caller's handle.
/// Why:
///     `read_facts` accepts any readable and seekable source,
///     such as a file or an in-memory cursor,
///     and seeks back to byte zero and to tag boundaries while probing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a readable handle and a seek request.
/// ```
use std::io::{
    Read,
    Seek,
    SeekFrom,
};

/// What:
///     `VISUAL_BYTES_LIMIT: usize` is the largest encoded picture this reader accepts,
///     16 MiB.
///     `usize` is the machine's unsigned memory-sized integer.
///     Its siblings `u32` and `u64` are fixed-width,
///     and `usize` matches the slice and buffer lengths compared against it.
/// Why:
///     The previous File details reader set the same 16 MiB cap for its picture byte counting,
///     and larger pictures were skipped.
///     Keeping the cap bounds memory on a hostile file and lets the ID3 and FLAC readers share one limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const VISUAL_BYTES_LIMIT = 16 * 1024 * 1024;
/// ```
pub(crate) const VISUAL_BYTES_LIMIT: usize = 16 * 1024 * 1024;

/// What:
///     `read_facts` reads a sound file's header,
///     tags,
///     picture facts and chapters and returns the finished facts record.
///     `input: impl Read + Seek` is any readable and seekable handle borrowed by this call.
///     `extension: Option<&str>` is the file ending when the caller knows it,
///     used only to tell WebM from Matroska.
///     `Option<T>` is Rust's `T | undefined`,
///     with `Some` holding a value and `None` holding nothing.
///     Its sibling `Result<T, E>` carries an error instead of absence,
///     while a missing extension is not an error.
///     It returns `Option<AudioFileFacts>`:
///     `Some` carries the facts when the file is recognized,
///     and `None` means the input could not be read or matched no supported container.
///     It never decodes sound.
/// Why:
///     Both music player apps call this one entry point with the file handle they already have.
///     A missing or broken file returns `None` so the app can keep showing what it already knows.
///     External APEv2 and ID3v1 trailers are read after the container,
///     and a missing tail must not erase an otherwise readable header.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readFacts(input: ReadSeek, extension?: string): AudioFileFacts | undefined {
///   const source = HeaderInput.open(input);
///   const leading = emptyFacts();
///   const magic = signature(source, leading);
///   const facts = readContainer(source, extension, magic, leading);
///   try { rearTags.read(source, facts); } catch (e) {
///     if (e.kind !== 'UnexpectedEof' && e.kind !== 'Unsupported') return undefined;
///   }
///   finalizeFacts(facts);
///   return facts;
/// }
/// ```
pub fn read_facts(
    input: impl Read + Seek,
    extension: Option<&str>,
) -> Option<AudioFileFacts> {
    // Wrap the caller's handle in the buffered header reader and rewind it to byte zero.
    let mut source = header_input::HeaderInput::open(input).ok()?;
    // Start with an empty facts record for anything found before the container, such as leading tags.
    let mut leading = AudioFileFacts::default();
    // Read leading tags and padding until a container signature appears.
    let magic = signature(&mut source, &mut leading)?;
    // Dispatch to the container reader that matches the signature.
    let mut facts = read_container(&mut source, extension, &magic, leading)?;
    // Every supported container can carry an external APEv2 or ID3v1 trailer.
    // A missing tail must not erase an otherwise readable header.
    if let Err(error) = crate::rear_tags::read(&mut source, &mut facts)
        && !matches!(
            error.kind(),
            std::io::ErrorKind::UnexpectedEof | std::io::ErrorKind::Unsupported
        )
    {
        // Any other tail read failure makes the whole read fail.
        return None;
    }
    // Build the finished D188 rows from the gathered facts and tags.
    finalize_facts(&mut facts);
    // Both apps receive the record only after the rows and tail tags are ready,
    // so every earlier failure has already returned None.
    return Some(facts);
}

/// What:
///     `signature` walks leading tags and zero padding in their original order,
///     collecting tag fields as it goes,
///     and returns the first twelve bytes that begin a container.
///     `input` is the buffered source,
///     and `facts` is the growing record that receives leading tag fields.
///     It returns `Option<[u8; 12]>`:
///     `Some` carries the twelve-byte signature and `None` means the stream ended or a tag was malformed.
/// Why:
///     A scanner that skipped all leading tags would also skip the names File details should show.
///     Tags can appear in any order and zero padding can stand between them and the audio,
///     so this loop reads one tag or padding run at a time and keeps the original order.
///     The twelve bytes cover the four-byte box length plus an eight-byte signature.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function signature(input: ReadSeek, facts: AudioFileFacts): Uint8Array | undefined {
///   let padding = new Padding();
///   let offset = 0n;
///   for (;;) {
///     const magic = readExactly(input, 12);
///     input.seek(Start(offset));
///     if (startsWith(magic, 'ID3')) { readId3v2(input, facts); offset = input.position(); }
///     else if (startsWith(magic, 'APETAGEX')) { offset = readLeadingApe(input, offset, facts); }
///     else if (magic[0] === 0 && bytesAt(magic, 4, 8) !== 'ftyp') { offset = padding.nextRecord(input, offset); }
///     else return magic;
///   }
/// }
/// ```
fn signature(
    input: &mut (impl Read + Seek),
    facts: &mut AudioFileFacts,
) -> Option<[u8; 12]> {
    // `Padding` counts skipped zero bytes across the whole file so an intervening tag cannot reset the search.
    let mut padding = monochromatic_audio_decode::prefix::Padding::default();
    // `offset` is the absolute start of the next record to read.
    let mut offset = 0;
    // `magic` is the twelve-byte buffer filled at each record start.
    let mut magic = [0; 12];
    // Loop until a real container signature appears.
    loop {
        // Read twelve bytes at the current position; a short file ends the probe.
        input.read_exact(&mut magic).ok()?;
        // `read_exact` advanced the cursor, so rewind to the record start before dispatching.
        input.seek(SeekFrom::Start(offset)).ok()?;
        // A leading ID3v2 tag is collected in file order.
        if magic.starts_with(b"ID3") {
            // `id3v2::read` leaves the cursor at the next record after all complete tags it read.
            crate::id3v2::read(input, facts).ok()?;
            // Continue from the position the tag reader reached.
            offset = input.stream_position().ok()?;
        } else if magic.starts_with(b"APETAGEX") {
            // A leading APEv2 tag's validation leaves the cursor at the next record; `??` returns None if it is not valid.
            offset = crate::rear_tags::leading(input, offset, facts).ok()??;
        } else if magic[0] == 0 && &magic[4..8] != b"ftyp" {
            // Zero bytes are padding unless the four bytes before `ftyp` are an MP4 box length.
            let (start, _) = padding.next_record(input, offset).ok()??;
            // A padding step that does not move forward would loop forever.
            if start <= offset {
                return None;
            }
            // Continue at the first non-padding byte.
            offset = start;
        } else {
            // Anything else starts the container, so hand the signature to the dispatcher.
            return Some(magic);
        }
    }
}

/// What:
///     `combine` merges facts found outside a container with facts the container reader built itself.
///     `leading` holds tags and chapters found before the container,
///     and `container` holds the container's own technical facts and tags.
///     It returns the merged record.
/// Why:
///     Tags read before the sound get first choice of display label,
///     as with ID3 before MPEG,
///     so leading tag records are put ahead of the container's records.
///     Leading pictures are put ahead of container artwork for the same reason.
///     Chapters are appended and later sorted by start time in the ordering step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function combine(leading: AudioFileFacts, container: AudioFileFacts): AudioFileFacts {
///   container.tagRecords = [...leading.tagRecords, ...container.tagRecords];
///   container.pictures = [...leading.pictures, ...container.pictures];
///   container.chapters = [...container.chapters, ...leading.chapters];
///   return container;
/// }
/// ```
fn combine(
    mut leading: AudioFileFacts,
    mut container: AudioFileFacts,
) -> AudioFileFacts {
    // Only move leading tag records when there are any, so the common path avoids an allocation.
    if !leading.tag_records.is_empty() {
        // `append` moves the container's records to the end of the leading list.
        leading.tag_records.append(&mut container.tag_records);
        // Put the merged list back into the returned container record.
        container.tag_records = leading.tag_records;
    }
    // The same ordering applies to picture facts.
    if !leading.pictures.is_empty() {
        leading.pictures.append(&mut container.pictures);
        container.pictures = leading.pictures;
    }
    // Chapters are appended and the ordering step later sorts them by start time.
    container.chapters.append(&mut leading.chapters);
    // Return the container record with leading values placed ahead of its own.
    return container;
}

/// What:
///     `read_container` picks the format reader for one signature and returns its facts.
///     `source` is the buffered source at the container start,
///     `extension` is the optional file ending,
///     `magic` is the twelve-byte signature that chose the branch,
///     and `facts` holds any leading tags already collected.
///     It returns `Option<AudioFileFacts>`:
///     `Some` is the completed container read and `None` means no reader matched or the file was malformed.
/// Why:
///     Every container reader already exists in the shared decoder or this package,
///     and this function is the one place that maps a signature to the right one.
///     Matroska shares one EBML header signature,
///     MP4 is recognized by `ftyp` at offset four,
///     and MPEG audio by its eleven-bit frame sync.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readContainer(source: ReadSeek, extension: string | undefined, magic: Uint8Array, facts: AudioFileFacts): AudioFileFacts | undefined {
///   if (startsWith(magic, 'caff')) return readCaf(source, facts);
///   if (startsWith(magic, [0x1a, 0x45, 0xdf, 0xa3])) return combine(facts, readMatroska(source, extension));
///   // ... FLAC, AIFF, MP4, WAVE, MPEG, Ogg
///   return undefined;
/// }
/// ```
fn read_container(
    source: &mut (impl Read + Seek),
    extension: Option<&str>,
    magic: &[u8; 12],
    mut facts: AudioFileFacts,
) -> Option<AudioFileFacts> {
    // CAF has its own header reader in the shared decoder and does not use container tags from this package.
    if magic.starts_with(b"caff") {
        // `details` reads the CAF layout and returns None for a malformed header.
        let layout = monochromatic_audio_decode::caf::details(source).ok()??;
        // Name the codec inside CAF, such as "ALAC in CAF".
        facts.format_name = crate::words::format_display_name("caf", Some(layout.codec));
        // Record the sample rate and widen the channel byte count to usize for the facts field.
        facts.sample_rate = Some(layout.rate);
        facts.channels = Some(usize::from(layout.channels));
        // A zero duration means the header declares no playable sound.
        facts.duration_secs = (layout.duration_secs > 0.0).then_some(layout.duration_secs);
        // Record the bit depth and whether it is floating point PCM.
        facts.bits_per_sample = layout.bits_per_sample;
        facts.float_bits = layout.is_float;
        // PCM in CAF has a computed constant bit rate from depth, channels and rate.
        if layout.codec == "PCM"
            && let Some(depth) = layout.bits_per_sample
        {
            // `u64::from` widens each 32-bit field before multiplying so the product does not overflow.
            facts.sound_bit_rate_bps =
                Some(u64::from(depth) * u64::from(layout.channels) * u64::from(layout.rate));
        }
        // Return the CAF facts without reading external tags first; the trailer reader runs later.
        return Some(facts);
    }
    // The EBML header signature identifies Matroska and WebM.
    if magic.starts_with(&[0x1a, 0x45, 0xdf, 0xa3]) {
        // The Matroska reader builds its own facts; merge any leading tags ahead of them.
        let container = crate::matroska::read(source, extension).ok()?;
        return Some(combine(facts, container));
    }
    // The FLAC stream marker is the four letters "fLaC".
    if magic.starts_with(b"fLaC") {
        // FLAC reads into the facts record already holding leading tags.
        crate::flac_info::read(source, &mut facts).ok()?;
        return Some(facts);
    }
    // A FORM chunk starts an AIFF file and carries its own technical type.
    if magic.starts_with(b"FORM") {
        // AIFF reads into the same record and checks its own form type.
        crate::aiff_info::read(source, magic, &mut facts).ok()?;
        return Some(facts);
    }
    // An ISO base media box has its four-letter type at offset four after the box length.
    if &magic[4..8] == b"ftyp" {
        // The MP4 reader selects the first sound track and builds its own facts.
        let movie = crate::mp4::read(source, extension).ok()?;
        return Some(combine(facts, movie));
    }
    // RIFF files are WAVE only when the form type at bytes eight to twelve is WAVE.
    if magic.starts_with(b"RIFF") && &magic[8..] == b"WAVE" {
        // The WAVE reader walks chunks and returns facts or None for an unsupported chunk.
        return crate::wave_info::read(source, facts);
    }
    // An MPEG audio frame begins with eleven one bits.
    if magic[0] == 0xff && magic[1] & 0xe0 == 0xe0 {
        // The layer bits in the second byte are binary 01 for Layer III, the MP3 layer.
        return mpeg(source, facts, magic[1] & 6 == 2);
    }
    // The Ogg capture pattern starts every Ogg page.
    if magic.starts_with(b"OggS") {
        // The Ogg reader returns its facts for merging with leading tags.
        let stream = crate::ogg::read(source).ok()?;
        return Some(combine(facts, stream));
    }
    // No signature matched a supported container.
    return None;
}

/// What:
///     `mpeg` reads the MPEG layout without opening a playback decoder.
///     `input` is the buffered source at the first frame,
///     `facts` holds leading tags already collected,
///     and `layer_three: bool` says the frame header named Layer III,
///     which means MP3 rather than AAC ADTS or MPEG Layer I or II.
///     It returns `Option<AudioFileFacts>`:
///     `Some` carries the facts and `None` means no valid frame header was found.
/// Why:
///     The initial packet carries the gapless length and the frame header carries rate and channels.
///     The shared decoder's header readers already parse those fields,
///     and the shared reader handles external tags.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mpeg(input: ReadSeek, facts: AudioFileFacts, layerThree: boolean): AudioFileFacts | undefined {
///   const info = layerThree ? mp3Details(input) : elementaryDetails(input);
///   facts.formatName = info.name;
///   facts.sampleRate = info.rate;
///   facts.channels = info.channels;
///   facts.durationSecs = info.durationSecs > 0 ? info.durationSecs : undefined;
///   return facts;
/// }
/// ```
fn mpeg(
    input: &mut (impl Read + Seek),
    mut facts: AudioFileFacts,
    layer_three: bool,
) -> Option<AudioFileFacts> {
    /// What:
    ///     Import the two shared header-only readers from the decoder dependency.
    ///     `elementary` reads ADTS AAC and MPEG Layer I and II headers,
    ///     and `mp3` reads Layer III headers.
    /// Why:
    ///     MPEG audio frames share one sync word,
    ///     so one frame header chooses between these two readers before any playback decoder exists.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // Same project: package/audio-decode/core-rust/src/elementary.rs and mp3.rs
    /// import { elementary } from '../../../audio-decode/core-rust/src/elementary.rs';
    /// import { mp3 } from '../../../audio-decode/core-rust/src/mp3.rs';
    /// ```
    use monochromatic_audio_decode::{
        elementary,
        mp3,
    };
    // The four values every MPEG variant needs to put into the facts record.
    let (name, rate, width, duration) = if layer_three {
        // Layer III frames use the MP3 reader; `??` returns None when no valid first frame is found.
        let info = mp3::details(input).ok()??;
        // Name the format MP3 and take its rate, channel count and gapless duration.
        ("MP3", info.rate, info.channels, info.duration_secs)
    } else {
        // Other sync headers are ADTS AAC or MPEG Layer I or II and use the elementary reader.
        let info = elementary::details(input).ok()??;
        // Map the decoder's codec enum to the display word shown in File details.
        let codec = match info.codec {
            elementary::Codec::Adts => "AAC",
            elementary::Codec::Layer1 => "MP1",
            elementary::Codec::Layer2 => "MP2",
        };
        // Take the rate, channel count and duration with that codec word.
        (codec, info.rate, info.channels, info.duration_secs)
    };
    // The format name is owned text because the facts record outlives this call.
    facts.format_name = name.to_owned();
    // Copy the sample rate and widen the channel byte count for the facts field.
    facts.sample_rate = Some(rate);
    facts.channels = Some(usize::from(width));
    // A non-positive or NaN duration means the header gave no playable length.
    facts.duration_secs = (duration > 0.0).then_some(duration);
    // Return the facts record with the MPEG words and numbers filled in.
    return Some(facts);
}
