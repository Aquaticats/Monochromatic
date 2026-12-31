//! Exercise the pinned Symphonia fork as the previous player's Matroska implementation.
//! The fork exposed the AAC priming packet as normal decoded data.
//! Its timestamp is negative on each AAC fixture.
//! The tests request the same audible frames from each arm.

use super::Case;
use std::io::Cursor;
use symphonia::core::{
    codecs::audio::{
        AudioDecoder,
        AudioDecoderOptions,
    },
    formats::{
        FormatReader,
        SeekMode,
        SeekTo,
        TrackType,
        probe::Hint,
    },
    io::MediaSourceStream,
    units::{
        TimeBase,
        Timestamp,
    },
};
use truepeak_core::TruePeakMeter;
use truepeak_core::held_container::ticks_from_frames;

/// What:
///     Open the real in-memory input with the same probe,
///     audio track preference and decoder.
/// Why:
///     Measuring a standalone codec would omit the cost of skipping video and secondary tracks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Previous { reader: FormatReader; decoder: AudioDecoder; track: number; }
/// ```
pub(super) struct Previous<'a> {
    /// The fork owns the packet and cluster cursor.
    source: Box<dyn FormatReader + 'a>,
    /// One decoder per selected track.
    decoder: Box<dyn AudioDecoder>,
    /// Ignore every non-selected packet,
    /// including another audio track.
    id: u32,
    /// Convert requested output frames to the container's tick units.
    time_base: Option<TimeBase>,
    /// Interleaving and measured encoder delay for this recording.
    case: &'a Case,
}

impl<'a> Previous<'a> {
    /// Start a new player with no cached handles or decoder state.
    pub(super) fn open(case: &'a Case) -> Self {
        let stream = MediaSourceStream::new(Box::new(Cursor::new(case.bytes)), Default::default());
        let source = symphonia::default::get_probe()
            .probe(&Hint::new(), stream, Default::default(), Default::default())
            .expect("reference Matroska stream");
        let track = source
            .first_track_known_codec(TrackType::Audio)
            .expect("reference audio");
        let params = track
            .codec_params
            .as_ref()
            .and_then(|found| return found.audio())
            .expect("codec");
        let decoder = symphonia::default::get_codecs()
            .make_audio_decoder(params, &AudioDecoderOptions::default())
            .expect("reference decoder");
        let id = track.id;
        let time_base = track.time_base;
        return Self {
            source,
            decoder,
            id,
            time_base,
            case,
        };
    }

    /// Return the original timestamp and untrimmed PCM,
    /// including a Vorbis primer of zero length.
    fn next(&mut self) -> Option<(i64, Vec<f32>)> {
        while let Some(packet) = self.source.next_packet().expect("reference packet") {
            if packet.track_id != self.id {
                continue;
            }
            let mut output: Vec<f32> = Vec::new();
            self.decoder
                .decode(&packet)
                .expect("reference PCM")
                .copy_to_vec_interleaved(&mut output);
            return Some((packet.pts.get(), output));
        }
        return None;
    }

    /// Decode through the first audible packet even if the first AAC packet is wholly encoder delay.
    pub(super) fn first(&mut self) -> Vec<f32> {
        let mut skip = self.case.leading * self.case.channels;
        while let Some((_, samples)) = self.next() {
            if samples.len() > skip {
                if skip == 0 {
                    return samples;
                }
                return samples[skip..].to_vec();
            }
            skip -= samples.len();
        }
        panic!("no reference sound");
    }

    /// Read the old decoder's whole track and retain the exact interval in the reference.
    pub(super) fn whole(&mut self) -> Vec<f32> {
        let mut audio = self.first();
        while let Some((_, samples)) = self.next() {
            audio.extend(samples);
        }
        let end = audio
            .len()
            .checked_sub(self.case.trailing * self.case.channels)
            .expect("tail trim");
        audio.truncate(end);
        return audio;
    }

    /// Feed the actual player meter the same audible span without storing a second track.
    pub(super) fn peak(&mut self) -> f32 {
        let mut meter = TruePeakMeter::new(self.case.channels);
        let mut remaining = self.case.frames * self.case.channels;
        let mut skip = self.case.leading * self.case.channels;
        while let Some((_, samples)) = self.next() {
            let start = skip.min(samples.len());
            skip -= start;
            let count = (samples.len() - start).min(remaining);
            meter.feed(&samples[start..start + count]);
            remaining -= count;
        }
        assert_eq!(
            remaining, 0,
            "reference ended before its last audible frame"
        );
        return meter.peak();
    }

    /// What:
    ///     Record exact packet boundaries once,
    ///     outside every timed run.
    /// Why:
    ///     Millisecond timestamps can differ from the frame clock by a tick.
    ///     Subtracting the exposed AAC delay moves packet zero before the audible origin.
    ///     Vorbis produces no frames from its initial packet,
    ///     so it needs no such correction.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// let at = -delay; for (const packet of packets) { starts[packet.pts] = at; at += frames(packet); }
    /// ```
    pub(super) fn timeline(&mut self) -> Vec<(i64, i64)> {
        let mut starts = Vec::new();
        let mut frame = -(self.case.leading as i64);
        while let Some((pts, samples)) = self.next() {
            starts.push((pts, frame));
            frame += (samples.len() / self.case.channels) as i64;
        }
        assert_eq!(frame, (self.case.frames + self.case.trailing) as i64);
        return starts;
    }

    /// Use the original 80 ms overlap history,
    /// then retain samples from the requested frame.
    pub(super) fn seek(
        &mut self,
        target: usize,
        starts: &[(i64, i64)],
    ) -> Vec<f32> {
        let rate = self.case.rate;
        let history = rate as usize * 80 / 1000;
        let ticks = ticks_from_frames(self.time_base, rate, target.saturating_sub(history) as i64);
        self.source
            .seek(
                SeekMode::Accurate,
                SeekTo::Timestamp {
                    ts: Timestamp::new(ticks),
                    track_id: self.id,
                },
            )
            .expect("reference seek");
        self.decoder.reset();
        while let Some((time, mut samples)) = self.next() {
            let index = starts
                .binary_search_by_key(&time, |entry| return entry.0)
                .expect("packet PTS");
            let before = (target as i64 - starts[index].1).max(0) as usize * self.case.channels;
            if before >= samples.len() {
                continue;
            }
            let count =
                (samples.len() - before).min((self.case.frames - target) * self.case.channels);
            samples.copy_within(before..before + count, 0);
            samples.truncate(count);
            return samples;
        }
        panic!(
            "reference seek produced no sound for {} at {target}",
            self.case.name
        );
    }
}
