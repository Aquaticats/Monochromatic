// SPDX-License-Identifier: LGPL-3.0-or-later
//! Read Ogg File details from identification,
//! comments and the final granule position.
//! RFC 7845 sections 4 and 5 define the Opus fields.
//! Vorbis I sections 4.2 and 5
//! and appendix A.2 define the Vorbis identification and comment packet layout.

use super::{
    header::header_ends,
    page::{
        MAX_PAGE,
        PACKET_LIMIT,
        Page,
        Pages,
        invalid,
    },
};
use crate::opus::RATE;
use oxideav_opus::{
    OPUS_TAGS_MAGIC,
    OpusHead,
};
use std::io::{
    self,
    BufReader,
    Error,
    ErrorKind,
    Read,
    Seek,
    SeekFrom,
};

/// Identify the first packet and the comment packet without a synthesis decoder.
const VORBIS_ID: &[u8] = b"\x01vorbis";
const VORBIS_COMMENT: &[u8] = b"\x03vorbis";

/// What:
///     File details of one Ogg Opus,
///     Vorbis or FLAC stream.
/// Why:
///     An Opus stream with no audible samples can still have a title and a duration.
///     The playback reader handles pre-skip,
///     cropping and end trimming separately.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Description = { codec: string, rate: number, channels: number, frames?: bigint };
/// ```
pub struct Description {
    /// Codec name for the shared File details formatter.
    pub codec: &'static str,
    /// Decoded sample frames per second.
    pub rate: u32,
    /// Channels in a decoded frame.
    pub channels: u8,
    /// Original signed PCM precision for lossless recordings.
    pub bits_per_sample: Option<u8>,
    /// Final granule position on the original timeline,
    /// absent on an unfinished file.
    pub frames: Option<u64>,
    /// One complete comment packet,
    /// including the signature.
    packet: Vec<u8>,
    /// The comment length words begin immediately after the codec-specific marker.
    signature: usize,
}

impl Description {
    /// Read the identification and comment packets,
    /// then inspect the bounded tail.
    /// For a chained file,
    /// also check the first stream's ending in a bounded prefix.
    /// The caller supplies the source at the first page.
    pub fn read<R: Read + Seek>(input: &mut R) -> io::Result<Self> {
        let mut pages = Pages::new(BufReader::new(input));
        let id = pages.next()?;
        if id.body.starts_with(crate::ogg_flac::MARKER) {
            let (info, packet) = crate::ogg_flac::headers(&mut pages, &id)?;
            let frames =
                duration(&mut pages, id.serial)?.or((info.total != 0).then_some(info.total));
            return Ok(Self {
                codec: "FLAC",
                rate: info.sample_rate,
                channels: info.channels as u8,
                bits_per_sample: Some(info.bits_per_sample),
                frames,
                packet,
                // FLAC comments follow the metadata type byte and its three-byte size.
                signature: 4,
            });
        }
        let opus = id.body.starts_with(b"OpusHead");
        let (codec, rate, channels, marker) = if opus {
            if !header_ends(&id)? {
                return Err(invalid("incomplete Ogg Opus identification"));
            }
            // Metadata is meaningful even for channel layouts outside stereo playback.
            let head = match OpusHead::parse(&id.body) {
                Ok(head) => head,
                Err(_) => return Err(invalid("invalid OpusHead")),
            };
            ("Opus", RATE, head.channel_count, OPUS_TAGS_MAGIC.as_slice())
        } else if id.body.starts_with(VORBIS_ID) {
            let (hz, count) = vorbis(&id)?;
            ("Vorbis", hz, count, VORBIS_COMMENT)
        } else {
            return Err(Error::new(ErrorKind::Unsupported, "unsupported Ogg stream"));
        };
        let packet = comment(&mut pages, opus)?;
        if !packet.starts_with(marker) {
            return Err(invalid("missing Ogg comment signature"));
        }
        let frames = duration(&mut pages, id.serial)?;
        return Ok(Self {
            codec,
            rate,
            channels,
            bits_per_sample: None,
            frames,
            packet,
            signature: marker.len(),
        });
    }

    /// Original Vorbis comment fields,
    /// excluding the signature and any Vorbis setup packet.
    /// Count and length fields delimit the comments before optional trailing padding.
    pub fn comments(&self) -> &[u8] {
        return &self.packet[self.signature..];
    }
}

/// The identification and comments remain useful if a tail is incomplete,
/// structurally invalid or unavailable on a source without end seeks.
/// Propagate device errors and cancellation.
fn duration<R: Read + Seek>(
    pages: &mut Pages<R>,
    serial: u32,
) -> io::Result<Option<u64>> {
    return match first_link_end(pages, serial) {
        Err(error)
            if matches!(
                error.kind(),
                ErrorKind::Unsupported | ErrorKind::InvalidData | ErrorKind::UnexpectedEof
            ) =>
        {
            Ok(None)
        }
        answer => answer,
    };
}

/// What:
///     Preserve the first logical stream's granule clock in a chained Ogg file.
/// Why:
///     File details can show the first stream's duration if its verified end is nearby,
///     even if subsequent audio is incomplete.
///     RFC 3533 section 4 defines chaining as concatenating complete logical streams.
///     Reuse the tail probe's one-page byte bound so a chain never triggers
///     a linear search through the entire recording.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const frames = verifiedTail() ?? firstEndingWithin(prefix);
/// ```
fn first_link_end<R: Read + Seek>(
    pages: &mut Pages<R>,
    serial: u32,
) -> io::Result<Option<u64>> {
    let start = pages.input.stream_position()?;
    let end = pages.input.seek(SeekFrom::End(0))?;
    match pages.tail_granule(serial, start, end) {
        Ok(Some(last)) => return Ok(Some(last.granule)),
        Ok(None) => return Ok(None),
        Err(error)
            if matches!(
                error.kind(),
                ErrorKind::Unsupported | ErrorKind::InvalidData
            ) => {}
        Err(error) => return Err(error),
    }
    pages.input.seek(SeekFrom::Start(start))?;
    let mut prefix = Pages::new((&mut pages.input).take(MAX_PAGE as u64));
    prefix.expected = pages.expected;
    while prefix.input.limit() > 0 {
        let page = prefix.next()?;
        if page.last {
            let Some(&last_lace) = page.laces.last() else {
                return Ok(None);
            };
            if last_lace == u8::MAX {
                return Ok(None);
            }
            return Ok(u64::try_from(page.granule).ok());
        }
    }
    return Ok(None);
}

/// Vorbis I section 4.2.2 fixes the header at 30 bytes and the version at zero.
/// The checked page length is the sum of the laces.
fn vorbis(id: &Page) -> io::Result<(u32, u8)> {
    if id.laces != [30] || id.granule != 0 || id.last {
        return Err(invalid("invalid Vorbis identification page"));
    }
    let bytes = &id.body;
    let channels = bytes[11];
    let rate = u32::from_le_bytes([bytes[12], bytes[13], bytes[14], bytes[15]]);
    if bytes[7..11] != [0; 4] || channels == 0 || rate == 0 || bytes[29] & 1 == 0 {
        return Err(invalid(
            "invalid Vorbis version, channel count, rate or framing bit",
        ));
    }
    return Ok((rate, channels));
}

/// What:
///     Stop at the first completed packet,
///     even if the Vorbis setup shares the page.
/// Why:
///     A picture can split a comment across pages.
///     Only complete laces from this
///     stream belong to the packet.
///     The stored packet limit applies across all fragments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// while (!complete) append(page.body.subarray(0, firstPacketEnd));
/// ```
fn comment<R: Read>(
    pages: &mut Pages<R>,
    opus: bool,
) -> io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    loop {
        let mut page = pages.next()?;
        if page.laces.is_empty() || page.last || page.continued == bytes.is_empty() {
            return Err(invalid("inconsistent Ogg comment continuation"));
        }
        let mut size = 0;
        let mut complete = false;
        for &length in &page.laces {
            size += usize::from(length);
            if length != u8::MAX {
                complete = true;
                break;
            }
        }
        if opus {
            header_ends(&page)?;
        } else if page.granule != 0 && (complete || page.granule != -1) {
            return Err(invalid("invalid Vorbis comment position"));
        }
        if bytes.len() + size > PACKET_LIMIT {
            return Err(invalid("Ogg comment exceeds the metadata packet limit"));
        }
        if bytes.is_empty() {
            page.body.truncate(size);
            bytes = page.body;
        } else {
            bytes.extend_from_slice(&page.body[..size]);
        }
        if complete {
            return Ok(bytes);
        }
    }
}
