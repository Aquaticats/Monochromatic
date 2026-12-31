// Copyright (c) 2026 StayBlue
// SPDX-License-Identifier: MIT

//! Parametric stereo (PS,
//! ISO/IEC 14496-3,
//! Subpart 8,
//! 8.6.5) combined
//! with SBR (Annex 8.A):
//! two channels from one channel's QMF subband
//! samples and the stereo parameters of its `ps_data()`.

pub mod bitstream;
pub mod decorrelator;
pub mod hybrid;
pub mod mixing;
pub mod tables;

use crate::Error;
use crate::bitstream::BitReader;
use crate::sbr::qmf::{Complex, SYNTHESIS_BANDS, Synthesis};

use bitstream::{Frame, MAX_BANDS, Reader, SLOTS};
use decorrelator::Decorrelator;
use hybrid::{DELAY, MAX_SUBBANDS, Resolution, SPLIT};
use mixing::Coefficients;
use tables::{BANDS_20, BANDS_34, Band};

/// The QMF subsamples of a frame of one channel,
/// with those of the split
/// subbands after it that the hybrid filters look ahead to.
pub struct Subsamples<'a> {
    /// `X(k, l)` of the frame's [`SLOTS`] subsamples.
    pub x: &'a [[Complex; SYNTHESIS_BANDS]; SLOTS],
    /// `XLow(k, l + tHFAdj)` of the 6 subsamples after them,
    /// of the lower
    /// subbands (Annex 8.A.3).
    pub ahead: [[Complex; SPLIT]; DELAY],
    /// `kx + M`,
    /// the subband above the highest that SBR generated.
    pub sbr_end: usize,
}

/// The parametric stereo decoder of a single channel element,
/// which gives
/// its two channels:
/// the first through the channel's own QMF synthesis
/// bank,
/// the second through its own.
#[derive(Clone, Debug)]
pub struct Stereo {
    reader: Reader,
    right: Synthesis,
    /// The split subbands' last [`DELAY`] subsamples of the frame before.
    before: [[Complex; SPLIT]; DELAY],
    decorrelator: Decorrelator,
    /// Whether the frame before was decoded with parameters,
    /// rather than
    /// as the mono signal.
    active: bool,
    /// The coefficients of each stereo band at the end of the frame
    /// before,
    /// `h(b)`,
    /// and of each sub subband,
    /// `H(k, n_-1)`.
    h: [Coefficients; MAX_BANDS],
    h_subbands: Box<[Coefficients; MAX_SUBBANDS]>,
    /// The IPD and OPD indices of the two envelopes before,
    /// in the stereo
    /// bands,
    /// the earlier first.
    phases: [([i8; MAX_BANDS], [i8; MAX_BANDS]); 2],
}

impl Stereo {
    /// The decoder of a channel whose QMF synthesis bank is of `bands`.
    pub fn new(bands: usize) -> Self {
        Self {
            reader: Reader::default(),
            right: Synthesis::new(bands),
            before: [[Complex::ZERO; SPLIT]; DELAY],
            decorrelator: Decorrelator::new(Resolution::Twenty),
            active: false,
            // "For the first stereo frame Hxx(k, n_-1) is initialized to
            // zero" (8.6.5.6.4).
            h: [[Complex::ZERO; 4]; MAX_BANDS],
            h_subbands: Box::new([[Complex::ZERO; 4]; MAX_SUBBANDS]),
            phases: [([0; MAX_BANDS], [0; MAX_BANDS]); 2],
        }
    }

    /// Reads a `ps_data()`;
    /// see [`Reader::read`].
    pub fn read(&mut self, r: &mut BitReader<'_>) -> Result<Option<Frame>, Error> {
        self.reader.read(r)
    }

    /// Whether the last frame was decoded with parameters,
    /// rather than as
    /// the mono signal.
    pub fn active(&self) -> bool {
        self.active
    }

    /// Whether what it keeps for the next frame is within `limit` of zero.
    pub fn within(&self, limit: f64) -> bool {
        let complex = |x: &Complex| x.re.abs() <= limit && x.im.abs() <= limit;
        self.right.within(limit)
            && self.before.iter().flatten().all(complex)
            && self.decorrelator.within(limit)
    }

    /// Decodes a frame of `subsamples` into `left` and `right`,
    /// through
    /// `synthesis`,
    /// the left channel's QMF synthesis bank,
    /// and its own:
    /// by `frame`'s parameters,
    /// or as the mono signal in both where there
    /// are none.
    pub fn decode(
        &mut self,
        subsamples: &Subsamples<'_>,
        frame: Option<&Frame>,
        synthesis: &mut Synthesis,
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let bands = synthesis.bands();
        let x = subsamples.x;
        // The split subbands from 6 subsamples before the frame to 6 after.
        let mut split = [[Complex::ZERO; SPLIT]; SLOTS + 2 * DELAY];
        split[..DELAY].copy_from_slice(&self.before);
        for (split, x) in split[DELAY..].iter_mut().zip(x) {
            split.copy_from_slice(&x[..SPLIT]);
        }
        split[DELAY + SLOTS..].copy_from_slice(&subsamples.ahead);
        self.before.copy_from_slice(&split[SLOTS..SLOTS + DELAY]);
        let Some(frame) = frame else {
            // Spec reading: a frame without a ps_data(), or before the one
            // that starts the decoding, is "the normal monaural signal ...
            // mapped to a stereo output signal in which the left and right
            // channel both contain the same monaural signal" (Annex
            // 8.A.1), as the decoder "shall output the mono signal in the
            // two output channels" before the first (8.6.6.2); the next
            // frame with one resets the decorrelator, as one after "no
            // ps_data()" (Annex 8.A.3).
            // Spec gap: the standard resets nothing else there. The
            // coefficients and the phases of the last frame with one are
            // kept, to interpolate the next from.
            for ((x, left), right) in x
                .iter()
                .zip(left.chunks_exact_mut(bands))
                .zip(right.chunks_exact_mut(bands))
            {
                synthesis.synthesize(&x[..bands], left);
                self.right.synthesize(&x[..bands], right);
            }
            self.active = false;
            return;
        };
        let resolution = self.resolution(frame);
        if resolution != self.decorrelator.resolution() {
            // Table 8.47: the coefficients at the end of the frame before
            // mapped to the new stereo bands, the phases' smoothing and
            // the decorrelator reset.
            self.h = mixing::map_coefficients(&self.h, self.decorrelator.resolution().bands());
            *self.h_subbands = subband_coefficients(&self.h, resolution);
            self.phases = [([0; MAX_BANDS], [0; MAX_BANDS]); 2];
            self.decorrelator = Decorrelator::new(resolution);
        } else if !self.active {
            self.decorrelator.reset(0);
        } else {
            // "A partial reset of the decorrelator state variables is
            // performed for each stereo frame for all QMF subbands above the
            // highest QMF subband generated by the SBR tool" (Annex 8.A.3).
            let first = resolution.subband(subsamples.sbr_end);
            self.decorrelator
                .reset(first.max(resolution.subband(resolution.split())));
        }
        self.active = true;
        let map = match resolution {
            Resolution::Twenty => &BANDS_20[..],
            Resolution::ThirtyFour => &BANDS_34[..],
        };
        // H(k, n_e) of each envelope.
        let envelopes: Vec<Box<[Coefficients; MAX_SUBBANDS]>> = (frame.envelopes.iter())
            .map(|indices| {
                self.h = self.envelope(frame, indices, resolution);
                Box::new(subband_coefficients(&self.h, resolution))
            })
            .collect();
        let header = &frame.header;
        let all = header.iid_mode.is_some() && header.icc_mode.is_some() && frame.ipdopd;
        if envelopes.is_empty() && !all {
            // Spec gap: with no envelopes, the standard holds the
            // coefficients where every kind of parameter is enabled, and
            // sets the parameters of a kind not enabled to the default
            // (Tables 8.50 to 8.52), at "the positions defined by n_e", of
            // which there are none. Where IPD and OPD are not enabled, it
            // sets H to h(b(k)) of the frame before (8.6.4.6.5), without
            // its phases, which is what the held parameters give where IID
            // and ICC are. Where either is not, the coefficients of the
            // held and default parameters, without phases, are taken for
            // the whole frame.
            let mut h = [[Complex::ZERO; 4]; MAX_BANDS];
            let to = resolution.bands();
            let iid = mixing::map(&frame.held.iid, header.iid_bands(), to);
            let icc = mixing::map(&frame.held.icc, header.icc_bands(), to);
            for (b, h) in h.iter_mut().enumerate().take(to) {
                let real = mixing::coefficients(iid[b], header.fine(), icc[b], header.rb());
                *h = real.map(|h| Complex::new(h, 0.0));
            }
            self.h = h;
            *self.h_subbands = subband_coefficients(&self.h, resolution);
        }
        let subbands = resolution.subbands();
        let mut s = [Complex::ZERO; MAX_SUBBANDS];
        let mut d = [Complex::ZERO; MAX_SUBBANDS];
        let rows = left
            .chunks_exact_mut(bands)
            .zip(right.chunks_exact_mut(bands));
        for (n, (out_left, out_right)) in rows.enumerate() {
            let window = split[n..n + 2 * DELAY + 1]
                .try_into()
                .expect("13 subsamples");
            hybrid::analyze(resolution, window, &x[n], &mut s);
            self.decorrelator
                .decorrelate(&s[..subbands], map, &mut d[..subbands]);
            let mut l = [Complex::ZERO; MAX_SUBBANDS];
            let mut r = [Complex::ZERO; MAX_SUBBANDS];
            for k in 0..subbands {
                let [h11, h12, h21, h22] =
                    interpolate(&self.h_subbands[k], &frame.borders, &envelopes, k, n);
                // l_k(n) = H11 s_k(n) + H21 d_k(n), r_k(n) = H12 s_k(n)
                // + H22 d_k(n) (8.6.5.6.2).
                l[k] = h11 * s[k] + h21 * d[k];
                r[k] = h12 * s[k] + h22 * d[k];
            }
            synthesis.synthesize(&hybrid::synthesize(resolution, &l)[..bands], out_left);
            self.right
                .synthesize(&hybrid::synthesize(resolution, &r)[..bands], out_right);
        }
        if let Some(last) = envelopes.last() {
            *self.h_subbands = **last;
        }
    }

    /// The stereo bands of a frame's parameters (Table 8.44):
    /// 34 where IID
    /// or ICC is of 34,
    /// 20 otherwise,
    /// and those of the frame before where
    /// neither is enabled.
    fn resolution(&self, frame: &Frame) -> Resolution {
        let header = &frame.header;
        if header.iid_mode.is_none() && header.icc_mode.is_none() {
            return self.decorrelator.resolution();
        }
        match header.iid_bands() == 34 || header.icc_bands() == 34 {
            true => Resolution::ThirtyFour,
            false => Resolution::Twenty,
        }
    }

    /// The coefficients of each stereo band of an envelope's `indices`,
    /// with the phases of it and the two envelopes before smoothed where
    /// IPD and OPD are enabled.
    fn envelope(
        &mut self,
        frame: &Frame,
        indices: &bitstream::Indices,
        resolution: Resolution,
    ) -> [Coefficients; MAX_BANDS] {
        let header = &frame.header;
        let to = resolution.bands();
        let iid = mixing::map(&indices.iid, header.iid_bands(), to);
        let icc = mixing::map(&indices.icc, header.icc_bands(), to);
        // "The same mapping as for IID is applied, but only for a lower
        // number of parameters" (8.6.5.6.1), those above none sent, 0.
        let phases = match frame.ipdopd {
            true => (
                mixing::map(&indices.ipd, header.iid_bands(), to),
                mixing::map(&indices.opd, header.iid_bands(), to),
            ),
            // Table 8.52: "set to default" where not enabled.
            false => ([0; MAX_BANDS], [0; MAX_BANDS]),
        };
        let mut h = [[Complex::ZERO; 4]; MAX_BANDS];
        for (b, h) in h.iter_mut().enumerate().take(to) {
            let real = mixing::coefficients(iid[b], header.fine(), icc[b], header.rb());
            *h = real.map(|h| Complex::new(h, 0.0));
            if frame.ipdopd {
                let [(ipd2, opd2), (ipd1, opd1)] = &self.phases;
                let opd = mixing::smoothed(opd2[b], opd1[b], phases.1[b]);
                let ipd = mixing::smoothed(ipd2[b], ipd1[b], phases.0[b]);
                // phi1 = phi_opd, phi2 = phi_opd - phi_ipd.
                let (phi1, phi2) = (Complex::cis(opd), Complex::cis(opd - ipd));
                *h = [h[0] * phi1, h[1] * phi2, h[2] * phi1, h[3] * phi2];
            }
        }
        self.phases = [self.phases[1], phases];
        h
    }
}

/// `H(k)` of each sub subband from `h(b)` of its stereo band,
/// or its
/// complex conjugate where Table 8.48 or 8.49 marks it so (8.6.5.6.3).
fn subband_coefficients(
    h: &[Coefficients; MAX_BANDS],
    resolution: Resolution,
) -> [Coefficients; MAX_SUBBANDS] {
    let map: &[Band] = match resolution {
        Resolution::Twenty => &BANDS_20,
        Resolution::ThirtyFour => &BANDS_34,
    };
    let mut out = [[Complex::ZERO; 4]; MAX_SUBBANDS];
    for (out, band) in out.iter_mut().zip(map) {
        let h = h[usize::from(band.band)];
        *out = match band.conjugate {
            true => h.map(Complex::conj),
            false => h,
        };
    }
    out
}

/// `H(k, n)` of sub subband `k` at QMF subsample `n`,
/// from `before`,
/// its
/// coefficients at the end of the frame before,
/// and those of each
/// envelope at its border (8.6.5.6.4):
/// interpolated from one border to
/// the next,
/// and held after the last;
/// and held from the frame before
/// where no envelope is sent.
//
// Spec reading: the first region of a frame, before its first border n_0,
// is interpolated from n_-1 taken as the frame before's last subsample,
// -1: as the other regions, (n - n_-1) / (n_0 - n_-1) of the way. Special
// case a) of 8.6.5.6.4 is printed as n / n_0 of the way, from n_-1 at
// n = 0, which repeats the frame before's last coefficients at n = 0. The
// reference waveforms of ISO/IEC 14496-26's al_sbr_ps sequences agree
// with the first reading, to within 0.04 of a 16-bit sample, and differ
// from the second by up to 250 where the coefficients change at the start
// of a frame, as in al_sbr_ps_01_new; the test is
// `ps_sequences_decode_to_their_reference_waveforms`.
fn interpolate(
    before: &Coefficients,
    borders: &[usize],
    envelopes: &[Box<[Coefficients; MAX_SUBBANDS]>],
    k: usize,
    n: usize,
) -> Coefficients {
    let (mut from, mut start) = (before, None);
    for (&border, envelope) in borders.iter().zip(envelopes) {
        let to = &envelope[k];
        if n <= border {
            let (offset, length) = match start {
                Some(start) => (n - start, border - start),
                None => (n + 1, border + 1),
            };
            if offset == length {
                return *to;
            }
            let t = offset as f64 / length as f64;
            return std::array::from_fn(|i| from[i] + (to[i] - from[i]).scale(t));
        }
        (from, start) = (to, Some(border));
    }
    *from
}

#[cfg(test)]
mod tests {
    use super::*;
    use bitstream::{Header, Indices};

    /// A frame of no envelopes and IPD and OPD not enabled takes `h(b(k))`
    /// of the frame before,
    /// without the phases that rotated it there
    /// (8.6.4.6.5).
    #[test]
    fn a_frame_without_envelopes_or_phases_drops_the_phases_before() {
        let header = Header {
            iid_mode: Some(0),
            icc_mode: Some(0),
            ext: true,
        };
        let mut indices = Indices::default();
        (indices.iid, indices.icc) = ([3; MAX_BANDS], [2; MAX_BANDS]);
        (indices.ipd, indices.opd) = ([2; MAX_BANDS], [1; MAX_BANDS]);
        let phased = Frame {
            header,
            ipdopd: true,
            borders: vec![SLOTS - 1],
            envelopes: vec![indices],
            held: indices,
        };
        (indices.ipd, indices.opd) = ([0; MAX_BANDS], [0; MAX_BANDS]);
        let held = Frame {
            header,
            ipdopd: false,
            borders: Vec::new(),
            envelopes: Vec::new(),
            held: indices,
        };
        let x = [[Complex::ZERO; SYNTHESIS_BANDS]; SLOTS];
        let subsamples = Subsamples {
            x: &x,
            ahead: [[Complex::ZERO; SPLIT]; DELAY],
            sbr_end: 32,
        };
        let mut stereo = Stereo::new(SYNTHESIS_BANDS);
        let mut synthesis = Synthesis::new(SYNTHESIS_BANDS);
        let (mut left, mut right) = ([0.0; 2048], [0.0; 2048]);
        stereo.decode(
            &subsamples,
            Some(&phased),
            &mut synthesis,
            &mut left,
            &mut right,
        );
        assert!(stereo.h[..20].iter().flatten().any(|h| h.im.abs() > 1e-3));
        stereo.decode(
            &subsamples,
            Some(&held),
            &mut synthesis,
            &mut left,
            &mut right,
        );
        for h in &stereo.h[..20] {
            let real = mixing::coefficients(3, false, 2, false);
            for (h, real) in h.iter().zip(real) {
                assert!(
                    (h.re - real).abs() < 1e-12 && h.im == 0.0,
                    "{h:?} for {real}"
                );
            }
        }
    }
}
