// Copyright (c) 2026 StayBlue
// SPDX-License-Identifier: MIT

//! The HF generator (ISO/IEC 14496-3,
//! 4.6.18.6),
//! which patches the low
//! band's subbands up into the SBR range,
//! inverse filtered;
//! and the HF
//! adjuster (4.6.18.7),
//! which scales them to the envelopes sent and adds
//! noise and sinusoids.

use super::bitstream::{ChannelData, Grid, Header, MAX_ENVELOPES, MAX_NOISE_BANDS};
use super::envelope::Dequantized;
use super::frequency::BandTables;
use super::qmf::{ANALYSIS_BANDS, Complex, SYNTHESIS_BANDS};
use super::tables::NOISE;

/// `RATE`,
/// the QMF subsamples of a time slot (4.6.18.2.5).
pub const RATE: usize = 2;

/// `tHFGen`:
/// the QMF subsamples of the frame before that `XLow` begins
/// with (4.6.18.5).
pub const T_HF_GEN: usize = 8;

/// `tHFAdj`:
/// the QMF subsamples by which the HF adjuster's output is
/// offset (4.6.18.5).
pub const T_HF_ADJ: usize = 2;

/// `lf`,
/// the QMF subsamples of a frame,
/// `numTimeSlots RATE`.
pub const FRAME_SUBSAMPLES: usize = 32;

/// The QMF subsamples of `XLow`,
/// `lf + tHFGen`.
pub const LOW_SUBSAMPLES: usize = FRAME_SUBSAMPLES + T_HF_GEN;

/// The QMF subsamples of `XHigh` and `Y`:
/// those of a frame whose last
/// envelope ends 3 time slots past it,
/// `RATE (numTimeSlots + 3)`,
/// offset
/// by `tHFAdj`.
pub const HIGH_SUBSAMPLES: usize = RATE * 19 + T_HF_ADJ;

/// The subband samples of the low band,
/// `XLow(k, l)`,
/// by `l`.
pub type Low = [[Complex; ANALYSIS_BANDS]; LOW_SUBSAMPLES];

/// The subband samples of the SBR range,
/// `XHigh(k, l)` or `Y(k, l)`,
/// by
/// `l`.
pub type High = [[Complex; SYNTHESIS_BANDS]; HIGH_SUBSAMPLES];

/// `epsilon`,
/// which keeps a division from zero (4.6.18.2.5).
const EPSILON: f64 = 1.0;

/// `epsilon_Inv`,
/// the relaxation of the inverse filter's prediction
/// (4.6.18.6.2).
const EPSILON_INV: f64 = 1e-6;

/// `epsilon_0` of the limiter (4.6.18.7.5).
const EPSILON_0: f64 = 1e-12;

/// `limGain` of `bs_limiter_gains` (4.6.18.7.5).
const LIM_GAIN: [f64; 4] = [0.70795, 1.0, 1.41254, 1e10];

/// The largest gain of the limiter,
/// `GMax` (4.6.18.7.5).
const MAX_GAIN: f64 = 1e5;

/// The largest boost of a limiter band,
/// `GBoost` (4.6.18.7.5).
const MAX_BOOST: f64 = 1.584893192;

/// `hSmooth` (4.6.18.7.6).
const H_SMOOTH: [f64; 5] = [
    0.33333333333333,
    0.30150283239582,
    0.21816949906249,
    0.11516383427084,
    0.03183050093751,
];

/// `newBw` of `bs_invf_mode(i)'` and `bs_invf_mode(i)` (Table 4.194).
const NEW_BW: [[f64; 4]; 4] = [
    [0.0, 0.6, 0.9, 0.98],
    [0.6, 0.75, 0.9, 0.98],
    [0.0, 0.75, 0.9, 0.98],
    [0.0, 0.75, 0.9, 0.98],
];

/// `bwArray(i)` of each noise floor band (4.6.18.6.2),
/// from the inverse
/// filtering of the band now and in the frame before,
/// and the chirp
/// factors of the frame before.
pub fn chirp_factors(
    invf_mode: &[u8],
    previous_mode: &[u8],
    previous: &[f64],
) -> [f64; MAX_NOISE_BANDS] {
    let mut bw = [0.0; MAX_NOISE_BANDS];
    for (i, bw) in bw.iter_mut().enumerate().take(invf_mode.len()) {
        let new_bw = NEW_BW[usize::from(previous_mode[i] & 3)][usize::from(invf_mode[i] & 3)];
        let temp = if new_bw < previous[i] {
            0.75 * new_bw + 0.25 * previous[i]
        } else {
            0.90625 * new_bw + 0.09375 * previous[i]
        };
        *bw = if temp < 0.015625 { 0.0 } else { temp };
    }
    bw
}

/// The coefficients `alpha0(k)` and `alpha1(k)` of the inverse filter of
/// subband `k` of `x_low` (4.6.18.6.2),
/// from its covariance.
fn prediction(x_low: &Low, k: usize) -> (Complex, Complex) {
    // phi_k(i, j), the sum over n from 0 to numTimeSlots RATE + 6 - 1 of
    // XLow(k, n - i + tHFAdj) XLow*(k, n - j + tHFAdj).
    let phi = |i: usize, j: usize| {
        let mut sum = Complex::ZERO;
        for n in 0..FRAME_SUBSAMPLES + 6 {
            let a = x_low[n + T_HF_ADJ - i][k];
            let b = x_low[n + T_HF_ADJ - j][k];
            sum += a * b.conj();
        }
        sum
    };
    let (p01, p02, p11, p12, p22) = (phi(0, 1), phi(0, 2), phi(1, 1), phi(1, 2), phi(2, 2));
    let d = p22.re * p11.re - p12.norm_sqr() / (1.0 + EPSILON_INV);
    let alpha1 = if d != 0.0 {
        (p01 * p12 - p02.scale(p11.re)).scale(1.0 / d)
    } else {
        Complex::ZERO
    };
    let alpha0 = if p11.re != 0.0 {
        (p01 + alpha1 * p12.conj()).scale(-1.0 / p11.re)
    } else {
        Complex::ZERO
    };
    if alpha0.norm_sqr() >= 16.0 || alpha1.norm_sqr() >= 16.0 {
        return (Complex::ZERO, Complex::ZERO);
    }
    (alpha0, alpha1)
}

/// The HF generator (4.6.18.6.3):
/// `XHigh` of the envelopes of `grid`,
/// patched from `x_low` by the patches of `tables`,
/// each inverse filtered
/// by the chirp factor `bw` of its noise floor band.
pub fn generate(x_low: &Low, tables: &BandTables, grid: &Grid, bw: &[f64], x_high: &mut High) {
    for row in x_high.iter_mut() {
        *row = [Complex::ZERO; SYNTHESIS_BANDS];
    }
    let mut alphas = [(Complex::ZERO, Complex::ZERO); ANALYSIS_BANDS];
    let mut computed = [false; ANALYSIS_BANDS];
    let (start, end) = (RATE * grid.t_e[0], RATE * grid.t_e[grid.envelopes]);
    let mut k = tables.kx();
    for patch in &tables.patches {
        for x in 0..patch.len {
            let p = patch.source + x;
            if p >= ANALYSIS_BANDS || k >= SYNTHESIS_BANDS {
                return;
            }
            if !computed[p] {
                alphas[p] = prediction(x_low, p);
                computed[p] = true;
            }
            let (alpha0, alpha1) = alphas[p];
            // g(k), the noise floor band of k.
            let g = tables.noise.iter().rposition(|&f| f <= k).unwrap_or(0);
            let bw = bw.get(g).copied().unwrap_or(0.0);
            let a0 = alpha0.scale(bw);
            let a1 = alpha1.scale(bw * bw);
            for l in start..end {
                let l = l + T_HF_ADJ;
                x_high[l][k] = x_low[l][p] + a0 * x_low[l - 1][p] + a1 * x_low[l - 2][p];
            }
            k += 1;
        }
    }
}

/// What the HF adjuster keeps of a channel's frame for the next.
#[derive(Clone, Debug)]
pub struct AdjusterState {
    /// The last `hSL` columns of `GTemp` and `QTemp`,
    /// the latest last,
    /// by
    /// subband of the SBR range.
    pub g_temp: [[f64; SYNTHESIS_BANDS]; 4],
    pub q_temp: [[f64; SYNTHESIS_BANDS]; 4],
    /// `indexNoise` and `indexSine`.
    pub index_noise: usize,
    pub index_sine: usize,
    /// `S'IndexMapped(m, L'E - 1)` by QMF subband,
    /// `m + kx`.
    pub sines: [bool; SYNTHESIS_BANDS],
    /// `l'A` and `L'E`.
    pub l_a: i32,
    pub envelopes: usize,
}

impl Default for AdjusterState {
    fn default() -> Self {
        Self {
            g_temp: [[0.0; SYNTHESIS_BANDS]; 4],
            q_temp: [[0.0; SYNTHESIS_BANDS]; 4],
            index_noise: 0,
            index_sine: 0,
            sines: [false; SYNTHESIS_BANDS],
            // Spec reading: the variables of the frame before "are assumed
            // to be zero for the first SBR frame" (4.6.18.2), which taken
            // literally gives l'A = L'E = 0, and so lAPrev = 0 and a
            // transient at the first frame's first envelope. The first frame
            // is taken to follow none instead, lAPrev -1: the reference
            // waveforms of ISO/IEC 14496-26's al_sbr sequences differ from
            // the literal reading by up to 7 LSB at 16 bits (al_sbr_e_32_1),
            // and match this one within 0.1; the test is
            // `sbr_sequences_decode_to_their_reference_waveforms`.
            l_a: -1,
            envelopes: 0,
        }
    }
}

/// A matrix by envelope and subband of the SBR range,
/// `m`.
type Envelopes = [[f64; SYNTHESIS_BANDS]; MAX_ENVELOPES];

/// The HF adjuster (4.6.18.7):
/// `Y` of the envelopes of `data`,
/// from
/// `x_high` and the dequantized scalefactors `values`,
/// with the tables and
/// header in force,
/// `reset` where the header's tables changed.
#[allow(clippy::too_many_arguments)]
pub fn adjust(
    x_high: &High,
    data: &ChannelData,
    values: &Dequantized,
    tables: &BandTables,
    limiter: &[usize],
    header: &Header,
    reset: bool,
    state: &mut AdjusterState,
    y: &mut High,
) {
    let grid = &data.grid;
    let (kx, m_bands) = (tables.kx(), tables.m());
    let le = grid.envelopes;
    // lAPrev.
    let l_a_prev = if state.l_a == state.envelopes as i32 {
        0
    } else {
        -1
    };
    let is_transient = |l: usize| l as i32 == grid.l_a || l as i32 == l_a_prev;

    // Mapping (4.6.18.7.2).
    let mut e_orig = [[0.0; SYNTHESIS_BANDS]; MAX_ENVELOPES];
    let mut q_mapped = e_orig;
    let mut s_index = [[false; SYNTHESIS_BANDS]; MAX_ENVELOPES];
    let mut s_mapped = s_index;
    for l in 0..le {
        let table = tables.envelope(grid.high(l));
        for (i, band) in table.windows(2).enumerate() {
            e_orig[l][band[0] - kx..band[1] - kx].fill(values.env[l][i]);
        }
        // k(l): the noise floor that holds envelope l.
        let floor = if grid.noise_floors > 1 && grid.t_e[l] >= grid.t_q[1] {
            1
        } else {
            0
        };
        for (i, band) in tables.noise.windows(2).enumerate() {
            q_mapped[l][band[0] - kx..band[1] - kx].fill(values.noise[floor][i]);
        }
        // A sinusoid in the middle of each high resolution band that has
        // one, from lA on, or before it where the frame before had one in
        // its last envelope, in the same QMF subband.
        for (i, band) in tables.high.windows(2).enumerate() {
            if !data.add_harmonic[i] {
                continue;
            }
            let middle = (band[0] + band[1]) / 2;
            if l as i32 >= grid.l_a || state.sines[middle] {
                s_index[l][middle - kx] = true;
            }
        }
        for band in table.windows(2) {
            let range = band[0] - kx..band[1] - kx;
            let any = s_index[l][range.clone()].iter().any(|&s| s);
            s_mapped[l][range].fill(any);
        }
    }

    // Estimation of the current envelope (4.6.18.7.3).
    let mut e_curr = [[0.0; SYNTHESIS_BANDS]; MAX_ENVELOPES];
    for (l, e_curr) in e_curr.iter_mut().enumerate().take(le) {
        let slots = RATE * grid.t_e[l] + T_HF_ADJ..RATE * grid.t_e[l + 1] + T_HF_ADJ;
        let length = slots.len() as f64;
        if header.interpol_freq {
            for (m, e) in e_curr.iter_mut().enumerate().take(m_bands) {
                let sum: f64 = x_high[slots.clone()]
                    .iter()
                    .map(|x| x[m + kx].norm_sqr())
                    .sum();
                *e = sum / length;
            }
        } else {
            for band in tables.envelope(grid.high(l)).windows(2) {
                let sum: f64 = (x_high[slots.clone()].iter())
                    .map(|x| {
                        x[band[0]..band[1]]
                            .iter()
                            .map(|x| x.norm_sqr())
                            .sum::<f64>()
                    })
                    .sum();
                let mean = sum / (length * (band[1] - band[0]) as f64);
                e_curr[band[0] - kx..band[1] - kx].fill(mean);
            }
        }
    }

    // Levels of noise and sinusoids (4.6.18.7.4), and the gains
    // (4.6.18.7.5).
    let mut g_lim_boost: Envelopes = [[0.0; SYNTHESIS_BANDS]; MAX_ENVELOPES];
    let mut q_boost = g_lim_boost;
    let mut s_boost = g_lim_boost;
    let lim_gain = LIM_GAIN[usize::from(header.limiter_gains & 3)];
    for l in 0..le {
        let delta = if is_transient(l) { 0.0 } else { 1.0 };
        let mut q_m = [0.0; SYNTHESIS_BANDS];
        let mut s_m = [0.0; SYNTHESIS_BANDS];
        let mut g = [0.0; SYNTHESIS_BANDS];
        for m in 0..m_bands {
            let (e, q, curr) = (e_orig[l][m], q_mapped[l][m], e_curr[l][m]);
            q_m[m] = (e * q / (1.0 + q)).sqrt();
            s_m[m] = if s_index[l][m] {
                (e / (1.0 + q)).sqrt()
            } else {
                0.0
            };
            g[m] = if s_mapped[l][m] {
                (e / (EPSILON + curr) * q / (1.0 + q)).sqrt()
            } else {
                (e / ((EPSILON + curr) * (1.0 + delta * q))).sqrt()
            };
        }
        for band in limiter.windows(2) {
            let range = band[0] - kx..band[1] - kx;
            let orig: f64 = e_orig[l][range.clone()].iter().sum();
            let curr: f64 = e_curr[l][range.clone()].iter().sum();
            let g_max = ((EPSILON_0 + orig) / (EPSILON_0 + curr)).sqrt() * lim_gain;
            let g_max = g_max.min(MAX_GAIN);
            let mut q_m_lim = [0.0; SYNTHESIS_BANDS];
            let mut g_lim = [0.0; SYNTHESIS_BANDS];
            let mut total = EPSILON_0;
            for m in range.clone() {
                // Spec gap: QM GMax / G has no value where G is 0, which it
                // is only where the envelope's energy is 0, and with it QM:
                // the noise is taken as QM, 0.
                q_m_lim[m] = if g[m] > 0.0 {
                    q_m[m].min(q_m[m] * g_max / g[m])
                } else {
                    q_m[m]
                };
                g_lim[m] = g[m].min(g_max);
                let noise = if s_m[m] != 0.0 || is_transient(l) {
                    0.0
                } else {
                    1.0
                };
                total += e_curr[l][m] * g_lim[m] * g_lim[m]
                    + s_m[m] * s_m[m]
                    + noise * q_m_lim[m] * q_m_lim[m];
            }
            let boost = ((EPSILON_0 + orig) / total).sqrt().min(MAX_BOOST);
            for m in range {
                g_lim_boost[l][m] = g_lim[m] * boost;
                q_boost[l][m] = q_m_lim[m] * boost;
                s_boost[l][m] = s_m[m] * boost;
            }
        }
    }

    // Assembling the HF signals (4.6.18.7.6).
    let h_sl = if header.smoothing_mode { 0 } else { 4 };
    if reset {
        state.g_temp = [g_lim_boost[0]; 4];
        state.q_temp = [q_boost[0]; 4];
        state.index_noise = 0;
    }
    let start = RATE * grid.t_e[0];
    for l in 0..le {
        let smooth = h_sl != 0 && !is_transient(l);
        for i in RATE * grid.t_e[l]..RATE * grid.t_e[l + 1] {
            let f_sine = (state.index_sine + i - start) % 4;
            let (sin_re, sin_im) = [(1.0, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)][f_sine];
            let x = &x_high[i + T_HF_ADJ];
            let row = &mut y[i + T_HF_ADJ];
            for m in 0..m_bands {
                // GTemp(m, i + hSL - j) for j from 1 to 4 are the 4 columns
                // kept, the latest last.
                let filter = |temp: &[[f64; SYNTHESIS_BANDS]; 4], now: f64| {
                    let earlier: f64 = (1..5).map(|j| temp[4 - j][m] * H_SMOOTH[j]).sum();
                    now * H_SMOOTH[0] + earlier
                };
                let g = g_lim_boost[l][m];
                let g_filt = if smooth { filter(&state.g_temp, g) } else { g };
                let s = s_boost[l][m];
                let q = q_boost[l][m];
                let q_filt = if is_transient(l) || s != 0.0 {
                    0.0
                } else if smooth {
                    filter(&state.q_temp, q)
                } else {
                    q
                };
                let f_noise = (state.index_noise + (i - start) * m_bands + m + 1) % 512;
                let (re, im) = NOISE[f_noise];
                let mut out = x[m + kx].scale(g_filt) + Complex::new(re, im).scale(q_filt);
                if s != 0.0 {
                    let sign = if (m + kx) % 2 == 1 { -1.0 } else { 1.0 };
                    out += Complex::new(s * sin_re, s * sign * sin_im);
                }
                row[m + kx] = out;
            }
            state.g_temp.copy_within(1.., 0);
            state.g_temp[3] = g_lim_boost[l];
            state.q_temp.copy_within(1.., 0);
            state.q_temp[3] = q_boost[l];
        }
    }
    let subsamples = RATE * (grid.t_e[le] - grid.t_e[0]);
    state.index_noise = (state.index_noise + subsamples * m_bands) % 512;
    state.index_sine = (state.index_sine + subsamples) % 4;
    state.sines = [false; SYNTHESIS_BANDS];
    for (m, &s) in s_index[le - 1].iter().enumerate().take(m_bands) {
        state.sines[m + kx] = s;
    }
    // Spec reading: S'IndexMapped(m, L'E - 1) is taken literally, the
    // sinusoids of the last envelope, but for a frame whose lA is LE, whose
    // sinusoids that the frame before lacked start at no envelope of it.
    // Those are taken to start at the border of its last envelope, the
    // next frame's first, as lAPrev takes the frame's transient: the
    // reference waveform of ISO/IEC 14496-26's al_sbr_cm_48_5 has them from
    // there, and the literal reading starts them at the next frame's lA;
    // the test is `sbr_sequences_decode_to_their_reference_waveforms`.
    if grid.l_a == le as i32 {
        for (i, band) in tables.high.windows(2).enumerate() {
            if data.add_harmonic[i] {
                state.sines[(band[0] + band[1]) / 2] = true;
            }
        }
    }
    state.l_a = grid.l_a;
    state.envelopes = le;
}
