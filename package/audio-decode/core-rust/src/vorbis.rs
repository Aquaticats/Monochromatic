//! Shared Vorbis I packet decoding for Ogg and Matroska.
//!
//! Vorbis I sections 4.3.8 and 4.3.9 define the window overlap and speaker order.
//! The Apache-2.0 rusty_vorbis decoder produces the waveform in Vorbis order
//! and can release some samples from a long block early.
//! The player needs the
//! same channel order and packet boundaries as the previous reader.
//! See NOTICE.md for upstream credits.

use rusty_vorbis::decode::Decoder as Synthesis;
use std::io;

/// Keep an unsupported format distinguishable from a corrupt packet.
fn packet_error(error: rusty_vorbis::Error) -> io::Error {
    let kind = match error {
        rusty_vorbis::Error::Unsupported(_) | rusty_vorbis::Error::Unimplemented(_) => {
            io::ErrorKind::Unsupported
        }
        _ => io::ErrorKind::InvalidData,
    };
    return io::Error::new(kind, error);
}

/// What:
/// Keep the overlapping transform and any samples owed to the next packet.
/// Why:
/// For a long block followed by a short one,
/// Vorbis can complete the
/// intervening flat portion of the window before the short packet arrives.
/// Returning it then would shift the player's packet timestamps and trims.
///
/// In TypeScript,
/// `class Decoder { synthesis; previousBlock; early; firstLong }`.
pub struct Decoder {
    synthesis: Synthesis,
    previous_block: Option<usize>,
    early: Vec<f32>,
    first_long: Option<Vec<u8>>,
}

impl Decoder {
    /// What:
    /// Initialize from the three complete packet headers,
    /// without Ogg framing.
    /// Why:
    /// The same headers appear in Matroska's private track data.
    ///
    /// # Errors
    /// An invalid header or a layout without a defined speaker order fails before decoding.
    ///
    /// In TypeScript,
    /// `new Decoder(identification, comment, setup)`.
    pub fn new(
        identification: &[u8],
        comment: &[u8],
        setup: &[u8],
    ) -> io::Result<Self> {
        let synthesis = Synthesis::new(identification, comment, setup).map_err(packet_error)?;
        // Vorbis I section 4.3.9 specifies speaker assignments up to 7.1.
        if synthesis.channels() > 8 {
            return Err(io::Error::new(
                io::ErrorKind::Unsupported,
                "Vorbis channel layout has no standard speaker order",
            ));
        }
        return Ok(Self {
            synthesis,
            previous_block: None,
            early: Vec::new(),
            first_long: None,
        });
    }

    /// Frames per second as declared in the identification header.
    pub fn rate(&self) -> u32 {
        return self.synthesis.sample_rate();
    }

    /// Samples per interleaved frame.
    pub fn channels(&self) -> usize {
        return self.synthesis.channels();
    }

    /// Return the mode's block size without changing overlap history.
    ///
    /// # Errors
    /// Reports missing or invalid audio mode bits.
    pub fn block_size(&self, packet: &[u8]) -> io::Result<u32> {
        // The identification header permits only powers of two up to 8192.
        let size = self.synthesis.packet_blocksize(packet).map_err(packet_error)?;
        return Ok(size as u32);
    }

    /// Forget overlap history after a seek.
    /// The next packet primes synthesis.
    pub fn reset(&mut self) {
        self.synthesis.reset();
        self.previous_block = None;
        self.first_long = None;
        self.early.clear();
    }

    /// What:
    /// Decode a complete packet into unclipped interleaved samples.
    /// The first packet returns an empty vector.
    /// Each subsequent packet returns
    /// a quarter of the previous block plus a quarter of the current one per channel.
    /// Why:
    /// Readers can assign timestamps without decoding earlier packets twice.
    ///
    /// # Errors
    /// Invalid header bits,
    /// inconsistent windows and undecodable audio are rejected.
    ///
    /// In TypeScript,
    /// `const frames = decoder.decode(packet)`.
    pub fn decode(&mut self, packet: &[u8]) -> io::Result<Vec<f32>> {
        let block = self.block_size(packet)? as usize;
        let Some(previous) = self.previous_block else {
            self.synthesis.decode(packet).map_err(packet_error)?;
            self.previous_block = Some(block);
            // Only a long primer immediately followed by a short block can
            // leave complete samples hidden in a primer's unreturned right edge.
            if block > 1 << self.synthesis.ident().blocksize_0 {
                self.first_long = Some(packet.to_vec());
            }
            return Ok(Vec::new());
        };
        if let Some(primer) = self.first_long.take()
            && block < previous
        {
            self.recover_flat_tail(&primer, (previous - block) / 4)?;
        }
        let width = self.channels();
        let needed = (previous + block) / 4 * width;
        let incoming = self.synthesis.packet_frames(packet).map_err(packet_error)?;
        let retained = self.early.len();
        let total = retained + incoming * width;
        let short = 1 << self.synthesis.ident().blocksize_0;
        let longest = needed + (block - short) / 4 * width;
        // A malformed sequence of long windows claiming a short successor
        // must not accumulate a growing queue of unclaimed samples.
        if (retained != 0 && block >= previous) || (total != needed && total != longest) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Vorbis packet windows do not cover the declared block interval",
            ));
        }
        let mut output = std::mem::take(&mut self.early);
        output.resize(total, 0.0);
        self.synthesis
            .decode_interleaved(packet, &mut output[retained..])
            .map_err(packet_error)?;
        self.previous_block = Some(block);
        if output.len() > needed {
            self.early = output.split_off(needed);
        }
        reorder(&mut output, width);
        return Ok(output);
    }

    /// A seek may start on the long block preceding a short one.
    /// Replay that primer once to expose its right shoulder.
    /// Only this flat
    /// shoulder is retained,
    /// so the synthetic left overlap is discarded.
    fn recover_flat_tail(
        &mut self,
        primer: &[u8],
        frames: usize,
    ) -> io::Result<()> {
        let total = self.synthesis.decode(primer).map_err(packet_error)?;
        let Some(start) = total.checked_sub(frames) else {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Vorbis priming window is shorter than its non-overlapping tail",
            ));
        };
        let width = self.channels();
        self.early.resize(frames * width, 0.0);
        for channel in 0..width {
            let plane = &self.synthesis.channel(channel)[start..];
            for (row, sample) in self.early.chunks_exact_mut(width).zip(plane) {
                row[channel] = *sample;
            }
        }
        return Ok(());
    }
}

/// What:
/// Map the Vorbis speaker sequence to the player's interleaved layout.
/// Why:
/// The front pair must precede center,
/// followed by LFE,
/// rear and side pairs.
/// Vorbis I section 4.3.9 places center between the front channels and LFE last.
/// In TypeScript,
/// `for (const frame of frames) moveSpeakers(frame)`.
fn reorder(
    samples: &mut [f32],
    channels: usize,
) {
    // Mono, stereo and quad already have the desired ordering.
    if matches!(channels, 1 | 2 | 4) {
        return;
    }
    for row in samples.chunks_exact_mut(channels) {
        // Move center after both front channels.
        row.swap(1, 2);
        if channels >= 6 {
            // LFE belongs immediately after center.
            row[3..].rotate_right(1);
        }
        if channels >= 7 {
            // Rear center or the rear pair goes before the side pair.
            row[4..].rotate_left(2);
        }
    }
}
