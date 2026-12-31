//! Keep the noise generator at a repeated spectral band replication (SBR)
//! header aligned with continuous playback after a seek.
//! Each MP4 decoder owns its observations,
//! keyed by the absolute packet index.

use super::Decoder;
use rusty_aac_decoder::decode::SbrPhase;
use std::io;

/// ticks.he-aac-v2.m4a contains six observed headers,
/// one every ten packets.
/// Retain that many recent positions regardless of track or playback duration.
const HEADERS: usize = 6;

/// What:
/// A fixed ring of phases captured on uninterrupted playback.
/// Why:
/// A seek must never overwrite reliable measurements with estimates.
/// In TypeScript,
/// `seen: Array<[number, SbrPhase] | undefined>`.
#[derive(Default)]
pub(super) struct History {
    seen: [Option<(u32, SbrPhase)>; HEADERS],
    cursor: usize,
    next: Option<u32>,
    longest: u32,
}

impl History {
    pub(super) fn reset(&mut self) {
        self.next = None;
    }

    /// A reset outside the beginning can reconstruct the filters from nearby
    /// packets.
    /// Only continuous decoding from packet zero gives an exact
    /// phase,
    /// as the spectrum and envelope lengths may change between headers.
    fn before(
        &mut self,
        number: u32,
    ) -> Option<SbrPhase> {
        if number == 0 {
            self.next = Some(0);
        }
        if self.next == Some(number) {
            return None;
        }
        self.next = None;
        return self.seen.iter().flatten().find_map(|(at, phase)| {
            return (*at == number).then_some(*phase);
        });
    }

    fn after(
        &mut self,
        number: u32,
        phase: Option<SbrPhase>,
    ) {
        if self.next != Some(number) {
            return;
        }
        self.next = number.checked_add(1);
        if number < self.longest {
            return;
        }
        self.longest = number.saturating_add(1);
        if let Some(value) = phase {
            self.seen[self.cursor] = Some((number, value));
            self.cursor = (self.cursor + 1) % self.seen.len();
        }
    }
}

impl Decoder {
    /// MP4 supplies stable packet indices across seeks,
    /// including any priming
    /// packets and fragments.
    /// Keep other transports on the unnumbered path.
    pub(crate) fn decode_numbered(
        &mut self,
        number: u32,
        packet: &[u8],
        trim_start: u64,
    ) -> io::Result<Vec<f32>> {
        if !self.high_efficiency() {
            return self.decode(packet, trim_start, 0);
        }
        let history = self.history.get_or_insert_with(Box::default);
        if let Some(phase) = history.before(number) {
            self.raw()?.restore_sbr_phase(phase);
        }
        let samples = self.decode(packet, trim_start, 0)?;
        if let (Some(observations), Some(raw)) = (&mut self.history, &self.raw) {
            observations.after(number, raw.observed_sbr_phase());
        }
        return Ok(samples);
    }
}

/// Reuse one real header to fill the ring.
/// The length cap and phase ownership apply even on streams with a header
/// in every packet or a seek that immediately resumes at the expected number.
#[test]
fn a_discontinuous_pass_cannot_replace_phases_or_grow_the_ring() {
    let mut decoder = Decoder::open(super::tests::HE).expect("HE-AAC");
    let first = super::tests::header_packet();
    for number in 0..HEADERS as u32 + 2 {
        decoder
            .decode_numbered(number, first, u64::MAX)
            .expect("header");
    }
    let next = HEADERS as u32 + 2;
    decoder.reset();
    decoder
        .decode_numbered(next, first, u64::MAX)
        .expect("resumed packet");
    let mut history = decoder.history.expect("retained");
    assert!(history.before(1).is_none());
    for retained in 2..next {
        assert!(history.before(retained).is_some());
    }
    assert!(history.before(next).is_none());
}
