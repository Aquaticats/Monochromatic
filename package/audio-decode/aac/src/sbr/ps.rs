//! **Parametric Stereo** (HE-AAC v2,
//! ISO/IEC 14496-3 §8.6.4):
//! a mono SBR
//! signal plus per-band intensity (IID),
//! coherence (ICC) and optionally phase
//! (IPD/OPD) parameters is turned into stereo in the QMF domain — hybrid
//! analysis of the low QMF bands,
//! an all-pass decorrelator with transient
//! ducking,
//! per-band 2x2 mixing interpolated across envelopes,
//! and hybrid
//! synthesis.
//! Full (non-baseline) PS:
//! 10/20/34 stereo bands and IPD/OPD.

use self::hybrid_filterbank::hybrid_synthesis;

mod cached_codebooks;
mod decorrelation;
mod derived_tables;
mod extension_bitstream;
mod hybrid_filterbank;
mod parameter_codebooks;
mod parameter_mapping;
mod ps_data_bitstream;
mod state;
mod stereo_processing;

/// A syntax-bounded count or position (envelope borders <= 38,
/// band and
/// envelope counts <= 64,
/// bit budgets within one frame) as `i64`.
#[allow(
    clippy::cast_possible_wrap,
    reason = "syntax-bounded values are far below 2^63"
)]
const fn sx64(v: usize) -> i64 {
    return v as i64;
}

/// A syntax-bounded count or position as `i32` (see [`sx64`]).
#[allow(
    clippy::cast_possible_wrap,
    clippy::cast_possible_truncation,
    reason = "syntax-bounded values are far below 2^31"
)]
const fn sx32(v: usize) -> i32 {
    return v as i32;
}

/// A value the caller has made non-negative,
/// as `usize`.
#[allow(
    clippy::cast_sign_loss,
    clippy::cast_possible_truncation,
    reason = "callers clamp or check `v >= 0`; magnitudes are syntax-bounded"
)]
const fn ux(v: i64) -> usize {
    return v as usize;
}

type Cpx = [f32; 2];

const MAX_ENV: usize = 5;
const MAX_PAR: usize = 34;
const MAX_SSB: usize = 91;
const AP_LINKS: usize = 3;
const MAX_DELAY: usize = 14;
const MAX_AP_DELAY: usize = 5;
/// The most QMF slots in a frame (1024-sample frames;
/// 960 gives 30).
const QMF_SLOTS: usize = 32;

const NUM_ENV_TAB: [[usize; 4]; 2] = [[0, 1, 2, 4], [1, 2, 3, 4]];
const NR_IIDICC_PAR: [usize; 6] = [10, 20, 34, 10, 20, 34];
const NR_IPDOPD_PAR: [usize; 6] = [5, 11, 17, 5, 11, 17];

const NR_PAR_BANDS: [usize; 2] = [20, 34];
const NR_IPDOPD_BANDS: [usize; 2] = [11, 17];
const NR_BANDS: [usize; 2] = [71, 91];
const DECAY_CUTOFF: [i32; 2] = [10, 32];
const NR_ALLPASS_BANDS: [usize; 2] = [30, 50];
const SHORT_DELAY_BAND: [usize; 2] = [42, 62];

/// Hybrid sub-subband to stereo parameter band (Tables 8.48/8.49).
const K_TO_I_20: [u8; 71] = [
    1, 0, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 14, 15, 15, 15, 16, 16, 16, 16, 17, 17,
    17, 17, 17, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 19, 19, 19, 19, 19, 19, 19, 19, 19,
    19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19,
];
const K_TO_I_34: [u8; 91] = [
    0, 1, 2, 3, 4, 5, 6, 6, 7, 2, 1, 0, 10, 10, 4, 5, 6, 7, 8, 9, 10, 11, 12, 9, 14, 11, 12, 13,
    14, 15, 16, 13, 16, 17, 18, 19, 20, 21, 22, 22, 23, 23, 24, 24, 25, 25, 26, 26, 27, 27, 27, 28,
    28, 28, 29, 29, 29, 30, 30, 30, 31, 31, 31, 31, 32, 32, 32, 32, 33, 33, 33, 33, 33, 33, 33, 33,
    33, 33, 33, 33, 33, 33, 33, 33, 33, 33, 33, 33, 33, 33, 33,
];

// ---------------------------------------------------------------------------
// State.
// ---------------------------------------------------------------------------

#[derive(Clone)]
pub struct PsState {
    start: bool,
    enable_iid: bool,
    iid_quant: usize,
    nr_iid_par: usize,
    nr_ipdopd_par: usize,
    enable_icc: bool,
    icc_mode: usize,
    nr_icc_par: usize,
    enable_ext: bool,
    num_env_old: usize,
    num_env: usize,
    enable_ipdopd: bool,
    border_position: [i32; MAX_ENV + 1],
    iid_par: [[i8; MAX_PAR]; MAX_ENV],
    icc_par: [[i8; MAX_PAR]; MAX_ENV],
    ipd_par: [[i8; MAX_PAR]; MAX_ENV],
    opd_par: [[i8; MAX_PAR]; MAX_ENV],
    is34bands: bool,
    is34bands_old: bool,
    /// QMF slots per frame:
    /// 32,
    /// or 30 for 960-sample frames.
    slots: usize,
    // processing state
    in_buf: Vec<[Cpx; 44]>,
    delay: Vec<[Cpx; QMF_SLOTS + MAX_DELAY]>,
    ap_delay: Vec<[[Cpx; QMF_SLOTS + MAX_AP_DELAY]; AP_LINKS]>,
    /// The hybrid-domain left/right matrices,
    /// kept across frames (see `apply`).
    lbuf: Vec<[Cpx; 32]>,
    rbuf: Vec<[Cpx; 32]>,
    /// Decorrelation's per-parameter-band transient gains (see `decorrelation`).
    gain: Vec<[f32; 32]>,
    peak_decay_nrg: [f32; 34],
    power_smooth: [f32; 34],
    peak_decay_diff_smooth: [f32; 34],
    /// H11,
    /// H12,
    /// H21,
    /// H22 as [h][re/im][env][band].
    h: [[[[f32; MAX_PAR]; MAX_ENV + 1]; 2]; 4],
    opd_hist: [i8; MAX_PAR],
    ipd_hist: [i8; MAX_PAR],
}

impl PsState {
    /// Turn the mono QMF matrix `l` (38 slots x 64 bands) into stereo `l`/`r`.
    /// `top` is the highest QMF band carrying signal.
    pub(crate) fn apply(
        &mut self,
        l: &mut [[Cpx; 64]],
        r: &mut [[Cpx; 64]],
        top: usize,
    ) {
        let is34 = self.is34bands;
        let i34 = usize::from(is34);
        let top_band = (top + NR_BANDS[i34]).saturating_sub(64);
        for d in self.delay.iter_mut().take(NR_BANDS[i34]).skip(top_band) {
            *d = [[0.0; 2]; QMF_SLOTS + MAX_DELAY];
        }
        for d in self
            .ap_delay
            .iter_mut()
            .take(NR_ALLPASS_BANDS[i34])
            .skip(top_band)
        {
            *d = [[[0.0; 2]; QMF_SLOTS + MAX_AP_DELAY]; AP_LINKS];
        }
        // The matrices persist instead of two zeroed 23 KB `vec!`s per frame:
        // hybrid analysis writes every row < NR_BANDS and slot < `slots` of
        // `lbuf`, decorrelation the same of `rbuf`, and every later read is of
        // those cells. Stereo processing addresses slots by envelope border,
        // so the slots no producer writes are re-zeroed - exactly what a fresh
        // buffer held.
        let (mut lbuf, mut rbuf) = (
            std::mem::take(&mut self.lbuf),
            std::mem::take(&mut self.rbuf),
        );
        if self.slots < 32 {
            for row in lbuf.iter_mut().chain(rbuf.iter_mut()) {
                row[self.slots..].fill([0.0; 2]);
            }
        }
        self.hybrid_analysis(&mut lbuf, l, is34);
        self.decorrelation(&mut rbuf, &lbuf, is34);
        self.stereo_processing(&mut lbuf, &mut rbuf, is34);
        hybrid_synthesis(l, &lbuf, is34, self.slots);
        hybrid_synthesis(r, &rbuf, is34, self.slots);
        (self.lbuf, self.rbuf) = (lbuf, rbuf);
    }
}
