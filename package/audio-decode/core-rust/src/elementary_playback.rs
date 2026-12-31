// SPDX-License-Identifier: LGPL-3.0-or-later
//! What:
//!     Follow variable-length AAC and MPEG packets by their wire lengths.
//!     Compressed byte offsets and presentation sample positions advance independently.
//! Why:
//!     Raw ADTS and MPEG audio files have no container index,
//!     so playback reads one packet header at a time and a seek walks actual packet lengths.
//!     Bitrate changes and slot padding therefore never shift the requested audio position.
//!     This file owns the public `Playback<R>` controls and the sparse seek cursor.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! class Playback<R> {
//!   codec(): Codec {}
//!   rate(): number {}
//!   channels(): number {}
//!   durationSecs(): number {}
//!   largestPacketBytes(): bigint {}
//!   nextChunk(): Float32Array {}
//!   seekSeconds(seconds: number): void {}
//! }
//! ```

/// What:
///     `super` is the parent `elementary` module,
///     which defines `Codec`,
///     `Decoder`,
///     `Header`,
///     `Playback` and its `packet` child module.
///     This file adds the playback methods to `Playback<R>` and uses the header parser through `Header::read`.
/// Why:
///     The playback implementation needs the private fields and decoder state declared in `elementary.rs`,
///     while keeping the seek and packet methods in a side file next to it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Codec, Decoder, Header, Playback, packet } from "./elementary.ts";
/// ```
use super::{
    Codec,
    Decoder,
    Header,
    Playback,
    packet,
};

/// What:
///     `std::io` is Rust’s standard input and output module.
///     `io` is the module itself,
///     used as `io::Result` and `io::Error`;
///     `ErrorKind` classifies invalid and unexpected-end errors;
///     `Read` and `Seek` are the source traits playback requires;
///     `SeekFrom` names an absolute seek position.
/// Why:
///     Reading a packet can hit end of file or a storage error,
///     and seeking repositions the buffered source through standard seek calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: FileHandle supplies read, seek and position.
/// // A thrown Error carries a `kind` such as "UnexpectedEof".
/// ```
use std::io::{
    self,
    ErrorKind,
    Read,
    Seek,
    SeekFrom,
};

/// What:
///     The `impl<R: Read + Seek> Playback<R>` block exposes the public format facts and implements packet reading and seeking.
/// Why:
///     Both players call these methods through the shared `Track` interface,
///     independent of whether the source is a complete file or a held handle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Methods grouped on the Playback type.
/// ```
impl<R: Read + Seek> Playback<R> {
    /// What:
    ///     `codec` returns the audio coding syntax chosen at open.
    /// Why:
    ///     Callers and tests identify whether the file is ADTS,
    ///     Layer I or Layer II.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// codec(): Codec { return this.details.codec; }
    /// ```
    pub fn codec(&self) -> Codec {
        return self.details.codec;
    }

    /// What:
    ///     `rate` returns sample frames per second.
    /// Why:
    ///     Playback device setup and seek time conversion use the stream rate.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// rate(): number { return this.details.rate; }
    /// ```
    pub fn rate(&self) -> u32 {
        return self.details.rate;
    }

    /// What:
    ///     `channels` returns samples per interleaved frame.
    /// Why:
    ///     Mixer setup and interleaved sample offsets use this width.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// channels(): number { return this.details.channels; }
    /// ```
    pub fn channels(&self) -> u16 {
        return self.details.channels;
    }

    /// What:
    ///     `duration_secs` returns the opening duration estimate,
    ///     which becomes exact after physical EOF.
    /// Why:
    ///     The app displays the metadata estimate until playback reaches the end and refines the count.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// durationSecs(): number { return this.details.durationSecs; }
    /// ```
    pub fn duration_secs(&self) -> f64 {
        return self.details.duration_secs;
    }

    /// What:
    ///     `largest_packet_bytes` returns the largest packet permitted by the checked header fields,
    ///     which is `packet::MAX_BYTES` as a `u64`.
    ///     `u64` matches the shared playback API’s read-ahead size;
    ///     its siblings `u32`,
    ///     `usize` and `i32` would need conversion at that API.
    /// Why:
    ///     Read-ahead buffers size their margin from this bound without parsing future headers.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// largestPacketBytes(): bigint { return BigInt(MAX_BYTES); }
    /// ```
    pub fn largest_packet_bytes(&self) -> u64 {
        return packet::MAX_BYTES as u64;
    }

    /// What:
    ///     `packet` reads and validates one packet header from the buffered source at `self.offset`,
    ///     then finishes reading its body into `self.data`.
    ///     It retries from the last committed offset after an interrupted read,
    ///     rejects incompatible stream layouts,
    ///     and pushes sparse index entries for observed packet boundaries.
    ///     The returned `io::Result<Option<Header>>` is `Header | undefined` on success,
    ///     or an error for a storage failure or incompatible packet.
    /// Why:
    ///     A failed read can leave the byte cursor inside a header or payload,
    ///     and only a complete packet may advance the committed offset and sample count.
    ///     `self.retry` restores `self.offset` before retrying,
    ///     while `ErrorKind::UnexpectedEof` means a clean physical end.
    ///
    /// # Errors
    ///
    /// Returns storage errors and `InvalidData` for a changed stream layout or an overflowing packet end.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// packet(): Header | undefined {
    ///   if (this.retry) this.input.seek(this.offset);
    ///   this.retry = true;
    ///   const found = Header.read(this.input, this.offset);
    ///   if (!found) return undefined;
    ///   const [start, header] = found;
    ///   if (!this.header.compatible(header)) throw invalid("sample rate or channel layout changed inside a stream");
    ///   const end = start + BigInt(header.bytes);
    ///   header.finish(this.input, this.data);
    ///   if (this.next === this.dense + (this.index.length - this.dense) * this.stride) this.index.push(start);
    ///   this.offset = end;
    ///   this.retry = false;
    ///   return header;
    /// }
    /// ```
    fn packet(&mut self) -> io::Result<Option<Header>> {
        // What:
        //     When `self.retry` is true, `self.input.seek(SeekFrom::Start(self.offset))?` rewinds the buffered source
        //     to the last committed packet start and propagates a seek failure.
        // Why:
        //     A previous attempt may have consumed part of a header or body before an interruption,
        //     so retrying must begin again at the committed offset.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.retry) this.input.seek(this.offset);
        // ```
        if self.retry {
            self.input.seek(SeekFrom::Start(self.offset))?;
        }
        // What:
        //     `self.retry = true` marks that a failure from here on must rewind to `self.offset`.
        // Why:
        //     Any read or seek error before the packet is fully committed leaves `offset` unchanged
        //     and arms the same restoration on the next call.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.retry = true;
        // ```
        self.retry = true;
        // What:
        //     `Header::read(&mut self.input, self.offset)` reads the fixed header and returns `Ok(Some((start, header)))`,
        //     `Ok(None)` for unrecognized bytes or `Err(error)`.
        //     The `match` returns `Ok(None)` immediately on end of file (`UnexpectedEof`),
        //     and propagates every other error.
        // Why:
        //     The committed offset is still the packet start,
        //     so returning `None` signals physical end while other errors reach the caller.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const found = Header.read(this.input, this.offset);
        // if (!found) return undefined;
        // const [start, header] = found;
        // ```
        let (start, header) = match Header::read(&mut self.input, self.offset) {
            // `Ok(Some(packet))` gives the tag-skipped start offset and parsed header.
            Ok(Some(packet)) => packet,
            // `Ok(None)` means the bytes at this position are not a header, which is the end of this elementary stream.
            Ok(None) => return Ok(None),
            // `Err(error) if error.kind() == ErrorKind::UnexpectedEof` treats a short final header as physical EOF.
            Err(error) if error.kind() == ErrorKind::UnexpectedEof => return Ok(None),
            // Every other error propagates with its kind unchanged.
            Err(error) => return Err(error),
        };
        // What:
        //     `self.header.compatible(&header)` compares this packet’s coding,
        //     rate and channel layout with the first header.
        //     When false, `Err(io::Error::new(ErrorKind::InvalidData, ...))` is returned.
        // Why:
        //     A stream may change bitrate or padding but not output layout,
        //     so a changed layout is invalid data rather than a new stream.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!this.header.compatible(header)) throw invalid("sample rate or channel layout changed inside a stream");
        // ```
        if !self.header.compatible(&header) {
            return Err(io::Error::new(
                ErrorKind::InvalidData,
                "sample rate or channel layout changed inside a stream",
            ));
        }
        // What:
        //     `end` is the absolute byte offset after this packet:
        //     `start` plus `header.bytes as u64`.
        //     `checked_add` returns `None` on overflow, and the let-else returns the fixed overflow error.
        // Why:
        //     The next packet header begins at `end`,
        //     and an overflowing offset must not wrap back into the file.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const end = start + BigInt(header.bytes);
        // if (end > 0xFFFFFFFFFFFFFFFFn) throw invalid("audio packet offset overflow");
        // ```
        let Some(end) = start.checked_add(header.bytes as u64) else {
            // `Err(...)` returns the fixed invalid-data error for an overflowing packet end.
            return Err(io::Error::new(
                ErrorKind::InvalidData,
                "audio packet offset overflow",
            ));
        };
        // What:
        //     `header.finish(&mut self.input, &mut self.data)?` reads the remaining packet body into the reused buffer,
        //     borrowing both the source and the data vector mutably and returning early on a read error.
        // Why:
        //     Only a complete packet may advance the committed offset and sample count.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // header.finish(this.input, this.data);
        // ```
        header.finish(&mut self.input, &mut self.data)?;
        // What:
        //     `sparse_count` is how many sparse index entries exist beyond the initial dense section:
        //     `self.index.len() as u64 - self.dense`.
        //     The condition checks whether `self.next` equals `self.dense + sparse_count * self.stride`,
        //     the next packet number that should receive a sparse entry.
        // Why:
        //     Keeping one contiguous sparse index through backward seeks means only the next expected checkpoint packet is pushed,
        //     preserving earlier addresses and stride ordering.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const sparseCount = BigInt(this.index.length) - this.dense;
        // if (this.next === this.dense + sparseCount * this.stride) this.index.push(start);
        // ```
        let sparse_count = self.index.len() as u64 - self.dense;
        if self.next == self.dense + sparse_count * self.stride {
            // `self.index.push(start)` appends this packet’s absolute byte address to the owned index list.
            self.index.push(start);
        }
        // What:
        //     `self.offset = end` commits the next packet’s byte offset,
        //     and `self.retry = false` records that the read completed.
        // Why:
        //     Now a later failure must restore this new offset rather than the previous packet’s position.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.offset = end;
        // this.retry = false;
        // ```
        self.offset = end;
        self.retry = false;
        // `Ok(Some(header))` commits the packet only after its body filled `data` and its offset was stored.
        return Ok(Some(header));
    }

    /// What:
    ///     `next_chunk` decodes and returns one audible block of interleaved floating-point PCM,
    ///     or an empty vector at the end of the recording.
    ///     It first delivers the saved probed block,
    ///     then reads packets through `self.history` and `self.target` trims until an audible block exists.
    ///     It refines `details.duration_secs` from the actual packet count when physical EOF arrives.
    /// Why:
    ///     Players treat an empty vector as EOF and call this until it is empty.
    ///     A seek sets `history` and `target`,
    ///     so packets before the synthesis history boundary are skipped without decoding,
    ///     and the target packet is trimmed to the exact requested frame.
    ///     A read failure,
    ///     truncated packet or invalid compressed audio returns an `io::Error`.
    ///
    /// # Errors
    ///
    /// Returns read failures,
    /// truncated packets or invalid compressed audio.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// nextChunk(): Float32Array {
    ///   if (this.first) { const saved = this.first; this.first = undefined; return saved; }
    ///   while (!this.ended) {
    ///     const header = this.packet();
    ///     if (!header) { this.ended = true; this.details.durationSecs = this.next * header.samples / this.rate(); break; }
    ///     const number = this.next;
    ///     this.next += 1;
    ///     if (number < this.history) continue;
    ///     const from = number * samples;
    ///     const trim = Math.max(0, this.target - from);
    ///     const samples = this.decoder.decode(header, this.data, trim);
    ///     if (trim >= header.samples()) continue;
    ///     return samples;
    ///   }
    ///   return new Float32Array();
    /// }
    /// ```
    pub fn next_chunk(&mut self) -> io::Result<Vec<f32>> {
        // What:
        //     `self.first.take()` moves the optional saved first block out and leaves `None`.
        //     `if let Some(samples) = ...` returns it when present.
        // Why:
        //     Probing decoded the first packet already, so playback delivers those samples once without re-decoding.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.first) { const saved = this.first; this.first = undefined; return saved; }
        // ```
        if let Some(samples) = self.first.take() {
            // `Ok(samples)` delivers the probed block once; the next call will read a fresh packet.
            return Ok(samples);
        }
        // What:
        //     This loop reads packets until an audible block is produced or the ended flag stops it.
        // Why:
        //     Skipped history packets and fully trimmed packets must advance state without being returned to the caller.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // while (!this.ended) {
        // ```
        while !self.ended {
            // What:
            //     `self.packet()?` reads the next packet header and body,
            //     returning `None` at physical EOF or an error early.
            //     `let Some(header) = ... else` ends playback when `None` arrives:
            //     it sets `ended = true`,
            //     updates `details.duration_secs` from `next * header.samples / rate`,
            //     and breaks the loop.
            // Why:
            //     Reaching EOF gives the exact packet count for duration,
            //     and the updated value becomes the exact gapless duration reported by `duration_secs`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const header = this.packet();
            // if (!header) {
            //   this.ended = true;
            //   this.details.durationSecs = this.next * this.header.samples() / this.rate();
            //   break;
            // }
            // ```
            let Some(header) = self.packet()? else {
                self.ended = true;
                self.details.duration_secs =
                    self.next as f64 * self.header.samples() as f64 / f64::from(self.rate());
                break;
            };
            // What:
            //     `number` is this packet’s zero-based index before increment,
            //     and `self.next += 1` advances the count for the next read and index check.
            // Why:
            //     The packet’s output sample position and history comparisons use its number.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const number = this.next;
            // this.next += 1;
            // ```
            let number = self.next;
            self.next += 1;
            // What:
            //     This guard skips packets numbered below `self.history`,
            //     the earliest packet contributing synthesis history after the last seek.
            //     They advance the reader and index but are not decoded.
            // Why:
            //     The reader may anchor earlier than the synthesis window to reuse sparse checkpoints;
            //     packets before `history` only needed boundary traversal.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (number < this.history) continue;
            // ```
            if number < self.history {
                continue;
            }
            // What:
            //     `from` is this packet’s first output sample position: `number * header.samples()` with saturation.
            //     `trim` is how many front samples to drop to reach `self.target`, computed with `saturating_sub`.
            // Why:
            //     A seek target can fall inside this packet, so the decoder must drop samples before the requested frame.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const from = number * header.samples();
            // const trim = Math.max(0, this.target - from);
            // ```
            let from = number.saturating_mul(header.samples());
            let trim = self.target.saturating_sub(from);
            // What:
            //     `samples` is the decoded block from `self.decoder.decode(&header, &self.data, trim)?`,
            //     passing the borrowed header and packet data along with the front-frame trim.
            // Why:
            //     Each decoder advances its own history before returning trimmed samples,
            //     and the `?` propagates a decode error.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const samples = this.decoder.decode(header, this.data, trim);
            // ```
            let samples = self.decoder.decode(&header, &self.data, trim)?;
            // What:
            //     This guard skips returning a packet whose `trim` covers all of its samples.
            // Why:
            //     A fully trimmed history packet still advanced the decoder above,
            //     but playback has no samples to deliver from it yet.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (trim >= header.samples()) continue;
            // ```
            if trim >= header.samples() {
                continue;
            }
            // `Ok(samples)` returns this packet only when its trim leaves audible samples after the target frame.
            return Ok(samples);
        }
        // What:
        //     `Ok(Vec::new())` returns an empty owned vector when playback ended or the loop broke at EOF.
        // Why:
        //     The public contract uses an empty chunk as the end marker.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return new Float32Array();
        // ```
        return Ok(Vec::new());
    }

    /// What:
    ///     `seek_seconds` seeks to a whole output frame and reconstructs the decoder state before it.
    ///     It rejects non-finite times,
    ///     computes a warm-up packet history appropriate to the codec,
    ///     chooses a sparse index anchor at or before that history,
    ///     reuses buffered packets for forward seeks or seeks the source,
    ///     and resets the decoder and pending state.
    ///     The sparse index remembers actual byte positions.
    ///     Only unvisited intervals need packet walking,
    ///     and only synthesis history needs decoding.
    /// Why:
    ///     Packet lengths can vary and the synthesis filter needs preceding samples after a discontinuity.
    ///     Starting from the sparse anchor and discarding packets before `history` gives sample-accurate seeks
    ///     without decoding the whole prefix.
    ///     `seconds` is seconds from the first audible sample;
    ///     negative values floor at zero.
    ///
    /// # Errors
    ///
    /// Returns non-finite time or an underlying positioning error.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// seekSeconds(seconds: number): void {
    ///   if (!Number.isFinite(seconds)) throw invalidInput("non-finite seek time");
    ///   const target = BigInt(Math.round(seconds * this.rate()));
    ///   // choose history by codec, pick dense/sparse anchor, seek or consume, reset decoder
    /// }
    /// ```
    pub fn seek_seconds(
        &mut self,
        seconds: f64,
    ) -> io::Result<()> {
        // What:
        //     `!seconds.is_finite()` rejects `NaN` and both infinities before converting to a frame number.
        //     When true, `Err(io::Error::new(ErrorKind::InvalidInput, "non-finite seek time"))` is returned.
        // Why:
        //     A float-to-integer cast would silently turn a non-finite value into a bogus frame target,
        //     so the API reports invalid input.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!Number.isFinite(seconds)) throw Object.assign(new Error("non-finite seek time"), { kind: "InvalidInput" });
        // ```
        if !seconds.is_finite() {
            return Err(io::Error::new(
                ErrorKind::InvalidInput,
                "non-finite seek time",
            ));
        }
        // What:
        //     `target` is the requested output frame:
        //     `seconds * rate` rounded to the nearest integer and converted to `u64` with `as u64`.
        //     `as u64` saturates negative values to zero and truncates the already-rounded float.
        // Why:
        //     Seeks address whole output frames from the first audible sample.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const target = Math.max(0, Math.round(seconds * this.rate()));
        // ```
        let target = (seconds * f64::from(self.rate())).round() as u64;
        // What:
        //     `samples` is the fixed output sample count of one packet for this header.
        // Why:
        //     The history and target packet calculations divide and multiply sample positions by this count.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const samples = this.header.samples();
        // ```
        let samples = self.header.samples();
        // What:
        //     `history` is the earliest packet number to decode before the target:
        //     for Layer I and II it subtracts `ceil(512 / samples)` packets from the target packet;
        //     for ADTS it subtracts one packet.
        //     The comment records that MPEG synthesis stores sixteen subband time slots:
        //     Layer I contributes twelve per packet (so two packets cover 512 samples),
        //     Layer II contributes thirty-six (one packet covers it),
        //     and AAC-LC reconstructs the overlap from one preceding access unit with fixed length 1024.
        // Why:
        //     The decoder needs preceding filter history before producing the requested sample,
        //     and the amount depends on the codec.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const history = this.codec() === "Adts"
        //   ? Math.max(0, target / samples - 1)
        //   : Math.max(0, target / samples - Math.ceil(512 / samples));
        // ```
        let history = match self.codec() {
            // Layer I and II need enough packets to cover 16 subband time slots * 32 lines = 512 samples.
            Codec::Layer1 | Codec::Layer2 => {
                (target / samples).saturating_sub((16_u64 * 32).div_ceil(samples))
            }
            // ADTS AAC-LC needs one preceding access unit for its overlap transform.
            Codec::Adts => (target / samples).saturating_sub(1),
        };
        // What:
        //     `dense` is the anchor packet number within the initial contiguous index section:
        //     `history.min(self.dense)`, because dense entries exist only up to `self.dense`.
        // Why:
        //     The index position and packet number formulas below combine this dense anchor with sparse checkpoints.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const dense = Math.min(history, this.dense);
        // ```
        let dense = history.min(self.dense);
        // What:
        //     `sparse` is how many stride intervals past `dense` the anchor lies,
        //     computed as `(history - dense) / stride`,
        //     capped by `self.index.len() - 1 - dense` so the index lookup stays in bounds.
        // Why:
        //     Each sparse entry stands for one stride of packets,
        //     and the cap falls back to the last known sparse entry when the target lies further ahead.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const sparse = Math.min(Math.floor((history - dense) / this.stride), this.index.length - 1 - dense);
        // ```
        let sparse = ((history - dense) / self.stride).min(self.index.len() as u64 - 1 - dense);
        // What:
        //     `packet` is the anchor packet number: `dense + sparse * stride`.
        // Why:
        //     The anchor may lie earlier than `history`;
        //     playback walks packets from `packet` to `history` and decodes only from `history` onward.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const packet = dense + sparse * this.stride;
        // ```
        let packet = dense + sparse * self.stride;
        // What:
        //     This condition decides whether to reposition the source:
        //     it runs when playback ended,
        //     a retry is pending,
        //     the next packet is past `history`,
        //     or the next packet is before the chosen `packet` anchor.
        //     Inside, `offset` is `self.index[(dense + sparse) as usize]`,
        //     the stored absolute byte address for this anchor;
        //     `delta` is `offset.saturating_sub(self.offset)`,
        //     the forward byte distance if any.
        // Why:
        //     A forward seek within already buffered packets can consume bytes without a system seek,
        //     while a backward seek or pending retry must reposition the source.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.ended || this.retry || this.next > history || this.next < packet) {
        //   const offset = this.index[dense + sparse];
        //   const delta = Math.max(0, offset - this.offset);
        // ```
        if self.ended || self.retry || self.next > history || self.next < packet {
            let offset = self.index[(dense + sparse) as usize];
            let delta = offset.saturating_sub(self.offset);
            // What:
            //     When not retrying, not ended, the anchor is at or after the current offset,
            //     and `delta <= self.input.buffer().len() as u64`,
            //     `std::io::BufRead::consume(&mut self.input, delta as usize)` consumes exactly those buffered bytes.
            //     Otherwise `self.retry = true` and `self.input.seek(SeekFrom::Start(offset))?` repositions the source.
            // Why:
            //     Consuming only bytes already in the lookahead keeps later buffered packets available
            //     and avoids throwing away read-ahead during a forward seek.
            //     The fully qualified `BufRead::consume` names the trait method directly.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            //   if (!this.retry && !this.ended && offset >= this.offset && delta <= this.input.buffer.length) {
            //     this.input.consume(Number(delta));
            //   } else {
            //     this.retry = true;
            //     this.input.seek(offset);
            //   }
            // ```
            if !self.retry
                && !self.ended
                && offset >= self.offset
                && delta <= self.input.buffer().len() as u64
            {
                std::io::BufRead::consume(&mut self.input, delta as usize);
            } else {
                self.retry = true;
                self.input.seek(SeekFrom::Start(offset))?;
            }
            // What:
            //     `self.next = packet` sets the reader’s packet number to the anchor,
            //     `self.offset = offset` sets its committed byte address,
            //     and `self.retry = false` clears the pending retry flag.
            // Why:
            //     The next `packet` call starts reading exactly at the anchor.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            //   this.next = packet;
            //   this.offset = offset;
            //   this.retry = false;
            // }
            // ```
            self.next = packet;
            self.offset = offset;
            self.retry = false;
        }
        // What:
        //     `self.first = None` drops any unread primed block,
        //     `self.target = target` records the requested frame,
        //     `self.history = history` records the warm-up start,
        //     and `self.ended = false` reopens playback after EOF.
        // Why:
        //     The sequencer below will decode from the anchor and trim to the new target.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.first = undefined;
        // this.target = target;
        // this.history = history;
        // this.ended = false;
        // ```
        self.first = None;
        self.target = target;
        self.history = history;
        self.ended = false;
        // What:
        //     `match &mut self.decoder` borrows the active decoder mutably and calls its reset:
        //     `layer.reset()` for the subband decoder or `aac.reset()` for the AAC wrapper.
        // Why:
        //     A discontinuity must clear overlap and synthesis history before the warm-up packets rebuild it,
        //     and AAC resets its noise and stereo state too.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.decoder.kind === "Layer") this.decoder.layer.reset();
        // else this.decoder.aac.reset();
        // ```
        match &mut self.decoder {
            // Reset the subband filter state for Layer I or II.
            Decoder::Layer(layer) => layer.reset(),
            // Reset the AAC transform, noise and stereo wrapper state.
            Decoder::Aac(aac) => aac.reset(),
        }
        // `Ok(())` reports that the seek state was installed successfully.
        return Ok(());
    }
}
