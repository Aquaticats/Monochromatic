// SPDX-License-Identifier: LGPL-3.0-or-later
//! Play a sequence of self-describing audio packets without a separate container.
//! The first packet establishes the clock.
//! A seek walks actual packet lengths,
//! so bitrate changes and slot padding never affect the requested audio position.
//! The packet reader follows FFmpeg n9.1 libavformat/aacdec.c and mp3dec.c,
//! copyright 2003 Fabrice Bellard,
//! 2008 Michael Niedermayer and 2009 Robert Swain.

/// Shared validation of fixed fields,
/// frame boundaries and output layout.
#[path = "elementary_packet.rs"]
mod packet;
/// What:
/// raw AAC and MPEG audio decoders retain their own overlap and synthesis state.
/// Why:
/// metadata needs neither a decoder nor a second handle to the same source.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Decoder } from "./aac";
/// import { Layer12Decode } from "rusty_mp3/layer12";
/// ```
use crate::aac;
use packet::{
    Encoding,
    Header,
};
use rusty_mp3::layer12::Layer12Decode;
use std::io::{
    self,
    BufReader,
    ErrorKind,
    Read,
    Seek,
    SeekFrom,
};

/// A raw AAC transport packet or one of the two MPEG subband coding layers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Codec {
    /// Audio Data Transport Stream carrying AAC-LC.
    Adts,
    /// MPEG audio layer I.
    Layer1,
    /// MPEG audio layer II.
    Layer2,
}

/// Output layout and timing from the first buffered headers.
#[derive(Clone, Copy, Debug)]
pub struct Details {
    /// The audio coding syntax,
    /// independent of the filename.
    pub codec: Codec,
    /// Output frames per second.
    pub rate: u32,
    /// Interleaved samples per frame.
    pub channels: u16,
    /// Estimated from the buffered packets for variable-rate streams.
    pub duration_secs: f64,
}

/// A nonclaim restores the exact starting position,
/// including any ID3 tags.
pub enum Probe<R> {
    /// The first packet decoded successfully.
    Ready(Box<Playback<R>>),
    /// The next reader owns every input byte.
    Other(R),
}

/// One active decoder per file.
enum Decoder {
    /// The same overlap history and raw access unit handling as AAC in MP4.
    Aac(Box<aac::Decoder>),
    /// Both MPEG layers share a subband synthesis filter bank.
    Layer(Box<Layer12Decode>),
}

/// What:
/// state for the open recording and its next physical packet.
/// Why:
/// a failed read can leave the byte cursor inside a header or payload.
/// Only a complete packet advances the offset and sample count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Playback = { source: Input, decoder: Decoder, next: bigint, offset: bigint };
/// ```
pub struct Playback<R> {
    /// Complete files buffer input,
    /// held files read only the requested packet.
    input: BufReader<R>,
    /// First successfully decoded header fixes coding and layout.
    header: Header,
    /// Shared with File details.
    details: Details,
    /// Channel overlap state,
    /// reset on seek.
    decoder: Decoder,
    /// Input storage reused for all subsequent packets.
    data: Vec<u8>,
    /// First decoded output waiting for the caller.
    first: Option<Vec<f32>>,
    /// Every offset seen during the duration estimate,
    /// then one per second.
    index: Vec<u64>,
    /// Number of the last packet in the initial contiguous section.
    dense: u64,
    /// Number of packets between index entries.
    stride: u64,
    /// Absolute byte offset of the next unread header.
    offset: u64,
    /// Packet number at that offset.
    next: u64,
    /// Earliest packet that contributes to the synthesis history after a seek.
    history: u64,
    /// Earliest requested frame in the output clock.
    target: u64,
    /// Interrupted reads restore the last committed offset before retrying.
    retry: bool,
    /// Remember physical EOF independently of the duration estimate.
    ended: bool,
}

/// Header failures leave the input for another reader.
/// Storage errors remain visible.
fn declined(error: &io::Error) -> bool {
    return matches!(
        error.kind(),
        ErrorKind::InvalidData | ErrorKind::Unsupported | ErrorKind::UnexpectedEof
    );
}

/// Read the leading header and count packets in the initial buffer,
/// which may be larger for File details than for playback.
fn inspect<R: Read + Seek>(
    input: &mut BufReader<R>,
    origin: u64,
    complete: bool,
    mut remember: impl FnMut(u64),
) -> io::Result<Option<(u64, Header, Details)>> {
    let end = if complete {
        let size = input.seek(SeekFrom::End(0))?;
        input.seek(SeekFrom::Start(origin))?;
        Some(size)
    } else {
        None
    };
    let Some((start, header)) = Header::read(input, origin)? else {
        return Ok(None);
    };
    let length = end.map(|size| return size.saturating_sub(start));
    if length.is_some_and(|bytes| return bytes < header.bytes as u64) {
        return Ok(None);
    }
    remember(start);
    let details = header.details(input, length, |advance| {
        if let Some(at) = start.checked_add(advance) {
            remember(at);
        }
    });
    return Ok(Some((start, header, details)));
}

/// Read a complete file's initial headers without decoding or changing its final cursor.
/// File details can sample more AAC headers than playback.
/// A three-second 48 kHz
/// variable-rate control had 142 packets,
/// of which the first 8 KiB predicted 137
/// and the first 64 KiB predicted 142.
/// Longer files still have an estimate.
/// The limit matches the previous player's MediaSourceStreamOptions buffer.
///
/// # Errors
///
/// Returns failures reading or restoring the source.
pub fn details(input: &mut (impl Read + Seek)) -> io::Result<Option<Details>> {
    let origin = input.stream_position()?;
    const AAC_WINDOW: usize = 64 * 1024;
    let mut signature = [0; 2];
    // A complete inspection always seeks to the file end and then the supplied
    // origin. Leave the smaller default read buffer for MPEG layers I and II.
    let result = input.read_exact(&mut signature).and_then(|()| {
        let mut source = if rusty_aac_decoder::is_adts(&signature) {
            BufReader::with_capacity(AAC_WINDOW, &mut *input)
        } else {
            BufReader::new(&mut *input)
        };
        return inspect(&mut source, origin, true, |_| {});
    });
    input.seek(SeekFrom::Start(origin))?;
    return match result {
        Ok(found) => Ok(found.map(|(_, _, metadata)| return metadata)),
        Err(error) if declined(&error) => Ok(None),
        Err(error) => Err(error),
    };
}

/// Establish a decoder before committing to this transport.
impl<R: Read + Seek> Probe<R> {
    /// A held recording has no reliable file end.
    /// Never probe the tail in that case.
    ///
    /// # Errors
    ///
    /// A storage error or failed rewind propagates to the caller.
    pub fn open(
        mut input: R,
        complete: bool,
    ) -> io::Result<Self> {
        let origin = input.stream_position()?;
        let mut source = if complete {
            BufReader::new(input)
        } else {
            BufReader::with_capacity(0, input)
        };
        let mut index = Vec::new();
        let prepared = prepare(&mut source, origin, complete, &mut index);
        match prepared {
            Ok(Some((start, header, details, decoder, data, first))) => {
                let stride = u64::from(details.rate).div_ceil(header.samples());
                let offset = start.checked_add(data.len() as u64).ok_or_else(|| {
                    return io::Error::new(ErrorKind::InvalidData, "first packet end overflow");
                })?;
                return Ok(Self::Ready(Box::new(Playback {
                    input: source,
                    header,
                    details,
                    decoder,
                    offset,
                    data,
                    first: Some(first),
                    dense: index.len() as u64 - 1,
                    index,
                    stride,
                    next: 1,
                    history: 0,
                    target: 0,
                    retry: false,
                    ended: false,
                })));
            }
            Err(error) if !declined(&error) => return Err(error),
            _ => {
                let mut original = source.into_inner();
                original.seek(SeekFrom::Start(origin))?;
                return Ok(Self::Other(original));
            }
        }
    }
}

/// Decode only one packet during probing.
/// Its samples are delivered exactly once.
fn prepare<R: Read + Seek>(
    input: &mut BufReader<R>,
    origin: u64,
    complete: bool,
    index: &mut Vec<u64>,
) -> io::Result<Option<(u64, Header, Details, Decoder, Vec<u8>, Vec<f32>)>> {
    let Some((start, header, metadata)) = inspect(input, origin, complete, |at| index.push(at))?
    else {
        return Ok(None);
    };
    let mut data = Vec::new();
    header.finish(input, &mut data)?;
    let mut decoder = match &header.encoding {
        Encoding::Adts {
            asc,
            ..
        } => Decoder::Aac(Box::new(aac::Decoder::open(asc)?)),
        Encoding::Layer(_) => Decoder::Layer(Box::new(Layer12Decode::new())),
    };
    let first = decoder.decode(&header, &data, 0)?;
    if first.is_empty() {
        return Ok(None);
    }
    return Ok(Some((start, header, metadata, decoder, data, first)));
}

/// Decode transport payloads with their original framing conventions.
impl Decoder {
    fn decode(
        &mut self,
        header: &Header,
        bytes: &[u8],
        trim: u64,
    ) -> io::Result<Vec<f32>> {
        return match (self, &header.encoding) {
            (
                Self::Aac(decoder),
                Encoding::Adts {
                    skip,
                    ..
                },
            ) => decoder.decode(&bytes[*skip..], trim, 0),
            (Self::Layer(decoder), Encoding::Layer(mpeg)) => {
                let mut samples = decoder
                    .try_decode_frame(mpeg, bytes)
                    .map_err(|error| return io::Error::new(ErrorKind::InvalidData, error))?;
                if trim >= header.samples() {
                    samples.clear();
                } else if trim != 0 {
                    samples.drain(..trim as usize * mpeg.channels());
                }
                Ok(samples)
            }
            _ => Err(io::Error::new(
                ErrorKind::InvalidData,
                "audio coding changed inside a stream",
            )),
        };
    }
}

/// Packet consumption and sample-accurate repositioning.
#[path = "elementary_playback.rs"]
mod playback;

/// File,
/// interrupted input,
/// decoder and seek controls.
#[cfg(test)]
#[path = "elementary_tests.rs"]
mod tests;
