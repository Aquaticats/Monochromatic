// SPDX-License-Identifier: LGPL-3.0-or-later
//! Follow variable-length AAC and MPEG packets by their wire lengths.
//! Compressed offsets and presentation sample positions advance independently.

/// What:
/// the cursor and packet parser live in the parent transport module.
/// Why:
/// keep metadata and seeking on the same clock even when packet lengths change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Codec, Playback } from "./elementary";
/// ```
use super::{
    Codec,
    Decoder,
    Header,
    Playback,
    packet,
};
use std::io::{
    self,
    ErrorKind,
    Read,
    Seek,
    SeekFrom,
};

impl<R: Read + Seek> Playback<R> {
    /// Audio coding syntax chosen at open.
    pub fn codec(&self) -> Codec {
        return self.details.codec;
    }
    /// Sample frames per second.
    pub fn rate(&self) -> u32 {
        return self.details.rate;
    }
    /// Samples per interleaved frame.
    pub fn channels(&self) -> u16 {
        return self.details.channels;
    }
    /// The opening estimate becomes exact after physical EOF.
    pub fn duration_secs(&self) -> f64 {
        return self.details.duration_secs;
    }
    /// Largest packet permitted by the checked header fields.
    pub fn largest_packet_bytes(&self) -> u64 {
        return packet::MAX_BYTES as u64;
    }

    /// Read one packet without losing partially available input when a held read fails.
    fn packet(&mut self) -> io::Result<Option<Header>> {
        if self.retry {
            self.input.seek(SeekFrom::Start(self.offset))?;
        }
        self.retry = true;
        let (start, header) = match Header::read(&mut self.input, self.offset) {
            Ok(Some(packet)) => packet,
            Ok(None) => return Ok(None),
            Err(error) if error.kind() == ErrorKind::UnexpectedEof => return Ok(None),
            Err(error) => return Err(error),
        };
        if !self.header.compatible(&header) {
            return Err(io::Error::new(
                ErrorKind::InvalidData,
                "sample rate or channel layout changed inside a stream",
            ));
        }
        let end = start.checked_add(header.bytes as u64).ok_or_else(|| {
            return io::Error::new(ErrorKind::InvalidData, "audio packet offset overflow");
        })?;
        header.finish(&mut self.input, &mut self.data)?;
        // Keep one contiguous sparse index, including after repeated backward seeks.
        let sparse_count = self.index.len() as u64 - self.dense;
        if self.next == self.dense + sparse_count * self.stride {
            self.index.push(start);
        }
        self.offset = end;
        self.retry = false;
        return Ok(Some(header));
    }

    /// Decode one audible block,
    /// returning an empty vector only at the end.
    ///
    /// # Errors
    ///
    /// Returns read failures,
    /// truncated packets or invalid compressed audio.
    pub fn next_chunk(&mut self) -> io::Result<Vec<f32>> {
        if let Some(samples) = self.first.take() {
            return Ok(samples);
        }
        while !self.ended {
            let Some(header) = self.packet()? else {
                self.ended = true;
                self.details.duration_secs =
                    self.next as f64 * self.header.samples() as f64 / f64::from(self.rate());
                break;
            };
            let number = self.next;
            self.next += 1;
            if number < self.history {
                continue;
            }
            let mut samples = self.decoder.decode(&header, &self.data)?;
            let from = number.saturating_mul(header.samples());
            let trim = self.target.saturating_sub(from);
            if trim >= header.samples() {
                continue;
            }
            if trim != 0 {
                samples.drain(..trim as usize * usize::from(self.channels()));
            }
            return Ok(samples);
        }
        return Ok(Vec::new());
    }

    /// Seek to a whole output frame and reconstruct the predictor state before it.
    /// The sparse index remembers actual byte positions.
    /// Only unvisited intervals
    /// need packet walking,
    /// and only synthesis history needs decoding.
    ///
    /// # Errors
    ///
    /// Returns non-finite time or an underlying positioning error.
    pub fn seek_seconds(
        &mut self,
        seconds: f64,
    ) -> io::Result<()> {
        if !seconds.is_finite() {
            return Err(io::Error::new(
                ErrorKind::InvalidInput,
                "non-finite seek time",
            ));
        }
        let target = (seconds * f64::from(self.rate())).round() as u64;
        let samples = self.header.samples();
        // MPEG synthesis stores sixteen subband time slots. Layer I contributes
        // twelve per packet, Layer II thirty-six. AAC-LC reconstructs the overlap
        // from one preceding access unit. The packet length is fixed at 1024.
        let history = match self.codec() {
            Codec::Layer1 | Codec::Layer2 => {
                (target / samples).saturating_sub((16_u64 * 32).div_ceil(samples))
            }
            Codec::Adts => (target / samples).saturating_sub(1),
        };
        let dense = history.min(self.dense);
        let sparse = ((history - dense) / self.stride).min(self.index.len() as u64 - 1 - dense);
        let packet = dense + sparse * self.stride;
        // Reuse buffered packets during forward seeks and avoid a forced rewind
        // when the target immediately follows opening the source.
        if self.ended || self.retry || self.next > history || self.next < packet {
            let offset = self.index[(dense + sparse) as usize];
            let delta = offset.saturating_sub(self.offset);
            // Consume only bytes already buffered when the next anchor lies
            // in a known packet. This also avoids throwing away later lookahead.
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
            self.next = packet;
            self.offset = offset;
            self.retry = false;
        }
        self.first = None;
        self.target = target;
        self.history = history;
        self.ended = false;
        match &mut self.decoder {
            Decoder::Layer(layer) => layer.reset(),
            Decoder::Aac(aac) => aac.reset(),
        }
        return Ok(());
    }
}
