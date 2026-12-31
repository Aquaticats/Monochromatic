//! Recover physical FLAC frames joined into one native packet after a reader seek.
//! The packet data stays compressed between calls and only one decoded block is live.
//! See `doc/troubleshooting/symphonia-flac-frames-joined-after-rewind.md`.

/// What:
/// use the validated layout,
/// frame dimensions and bounded decoder.
/// Why:
/// split at the bit reader's exact boundary with an independent checksum per frame.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type FrameHeader, type StreamInfo, bits, decodePrefix } from "./flac";
/// ```
use super::{
    FrameHeader,
    StreamInfo,
    bits,
    decode_prefix,
};
/// What:
/// standard I/O failures for malformed or missing physical frames.
/// Why:
/// a broken tail cannot be reported as a normal end of stream.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in. Throw an Error for an invalid frame.
/// ```
use std::io;

/// What:
/// a pending native FLAC packet and its verified position.
/// Why:
/// a packet can expand to many blocks.
/// Keep the original boxed bytes and an offset,
/// so advancing to the next block never copies or rechecks an earlier encoded prefix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Pending = { bytes: Uint8Array, offset: number, stream: StreamInfo, start: bigint, next: bigint };
/// ```
struct Pending {
    /// The caller gives up ownership only when more than one frame is present.
    bytes: Box<[u8]>,
    /// First byte after the last verified footer.
    offset: usize,
    /// Expected layout and promised number of samples per channel.
    stream: StreamInfo,
    /// Timestamp of the first frame in this packet.
    start: u64,
    /// Timestamp required of the next frame.
    next: u64,
}

/// Translate fixed frame numbers and variable sample numbers to the same time axis.
fn position(
    stream: StreamInfo,
    header: FrameHeader,
) -> u64 {
    // A fixed-block frame index is at most 31 bits. Its block size fits in 16.
    if stream.fixed_blocks && !header.variable_block_size {
        return header.number * u64::from(stream.max_block);
    }
    // Early variable-block streams use sample numbers even with the strategy bit clear.
    return header.number;
}

/// What:
/// `Default` creates an empty reader,
/// which is also the state immediately after a seek.
/// Why:
/// a seek must clear leftover compressed bytes and any prior end-of-stream evidence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class PacketReader { pending?: Pending; }
/// ```
#[derive(Default)]
pub struct PacketReader {
    /// Present only for native packets with multiple physical frames.
    pending: Option<Pending>,
}

/// Decode packets from one source,
/// including any additional frames owed after a rewind.
impl PacketReader {
    /// What:
    /// decode the first block and retain any verified continuation.
    /// Why:
    /// a normal container packet carries its own gapless trims.
    /// Only a native
    /// FLAC reader provides a sample timestamp and can require splitting.
    ///
    /// # Errors
    ///
    /// Rejects invalid input without taking the packet from the caller,
    /// so a fallback
    /// can inspect exactly the same bytes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function decode(stream: StreamInfo, bytes: Uint8Array, front: bigint,
    ///   back: bigint, nativeStart?: bigint): Float32Array;
    /// ```
    pub fn decode(
        &mut self,
        stream: StreamInfo,
        packet: &mut Box<[u8]>,
        trim_start: u64,
        trim_end: u64,
        native_start: Option<i64>,
    ) -> io::Result<Vec<f32>> {
        // A newly supplied packet supersedes a previous end-of-stream marker.
        self.pending = None;
        // Use the strict packet API unless the caller provided a native sample position.
        let Some(timestamp) = native_start else {
            return stream.decode_packet(packet, trim_start, trim_end);
        };
        // A container trim belongs to one complete packet, so never apply it to a prefix.
        if trim_start != 0 || trim_end != 0 {
            return stream.decode_packet(packet, trim_start, trim_end);
        }
        // A single bounded decode yields both the samples and the byte boundary.
        let header = stream.checked_header(packet)?;
        let (samples, offset) = decode_prefix(packet, header, 0, 0)?;
        if offset != packet.len() {
            // Never retain unrelated data after a valid packet.
            let start = position(stream, header);
            let next = start + u64::from(header.samples);
            let following = stream.checked_header(&packet[offset..])?;
            if i64::try_from(start) != Ok(timestamp) || position(stream, following) != next {
                return Err(bits::invalid("FLAC packet contains discontinuous frames"));
            }
            // `take` leaves an empty box with the caller and moves the original bytes here.
            self.pending = Some(Pending {
                bytes: std::mem::take(packet),
                offset,
                stream,
                start,
                next,
            });
        }
        // Exactly one block is returned even for a joined packet.
        return Ok(samples);
    }

    /// Read the next block of a joined packet before asking the demuxer for more bytes.
    ///
    /// # Errors
    ///
    /// A gap,
    /// malformed block,
    /// truncated footer or failed CRC invalidates the joined packet.
    pub fn next_frame(&mut self) -> io::Result<Option<(i64, Vec<f32>)>> {
        // An ordinary packet leaves no pending data.
        let Some(pending) = self.pending.as_mut() else {
            return Ok(None);
        };
        // Preserve the verified end marker until the reader reports EOF or sends new data.
        let bytes = &pending.bytes[pending.offset..];
        if bytes.is_empty() {
            return Ok(None);
        }
        // Reject a false sync or any missing samples before decoding another block.
        let header = pending.stream.checked_header(bytes)?;
        if position(pending.stream, header) != pending.next {
            return Err(bits::invalid("FLAC frame number skips or repeats samples"));
        }
        // The offset advances only after a successful CRC and layout check.
        let (samples, used) = decode_prefix(bytes, header, 0, 0)?;
        // A verified sample index is bounded by the FLAC numbering fields.
        let starts_at = pending.next as i64;
        pending.offset += used;
        pending.next += u64::from(header.samples);
        // The caller uses this block's own timestamp for its seek cache.
        return Ok(Some((starts_at, samples)));
    }

    /// Only the complete recording,
    /// verified from sample zero through the declared count,
    /// can explain a premature end reported by the native demuxer after a joined packet.
    pub fn verified_end(&self) -> bool {
        // Zero total means unknown. No proof is possible for an uncounted stream.
        let Some(pending) = &self.pending else {
            return false;
        };
        return pending.start == 0
            && pending.stream.total != 0
            && pending.next == pending.stream.total
            && pending.offset == pending.bytes.len();
    }
}
