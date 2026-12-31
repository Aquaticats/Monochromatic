// Copyright (c) 2026 StayBlue
// SPDX-License-Identifier: MIT

//! The frequency band tables of SBR (ISO/IEC 14496-3,
//! 4.6.18.3.2):
//! the
//! master table and the tables derived from it for envelopes of high and
//! low frequency resolution,
//! for noise floors and for the limiter,
//! from the
//! fields of the `sbr_header()`;
//! the patches of the HF generator
//! (4.6.18.6.3,
//! Figure 4.48);
//! and the requirements of 4.6.18.3.6 that the
//! tables meet.
//!
//! Frequencies are counted in QMF subbands of the 64-band bank,
//! each
//! `FsSBR / 128` wide.

/// The fields of the `sbr_header()` that the tables are made from (Table
/// 4.68).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BandParameters {
    pub start_freq: u8,
    pub stop_freq: u8,
    pub freq_scale: u8,
    pub alter_scale: bool,
    pub xover_band: u8,
    pub noise_bands: u8,
}

impl BandParameters {
    /// The defaults of the fields of `bs_header_extra_1` (Tables 4.111 to
    /// 4.113),
    /// which a header without it gives.
    pub const DEFAULT_FREQ_SCALE: u8 = 2;
    pub const DEFAULT_ALTER_SCALE: bool = true;
    pub const DEFAULT_NOISE_BANDS: u8 = 2;
}

/// The frequency band tables of a header,
/// in QMF subbands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BandTables {
    /// The first subband of the master table.
    pub k0: usize,
    /// The subband above the master table.
    pub k2: usize,
    /// `fMaster`,
    /// of `NMaster + 1` borders.
    pub master: Vec<usize>,
    /// `fTableHigh`,
    /// of `NHigh + 1` borders.
    pub high: Vec<usize>,
    /// `fTableLow`,
    /// of `NLow + 1` borders.
    pub low: Vec<usize>,
    /// `fTableNoise`,
    /// of `NQ + 1` borders.
    pub noise: Vec<usize>,
    /// The patches of the HF generator.
    pub patches: Vec<Patch>,
}

/// A patch of the HF generator (4.6.18.6.3):
/// `len` subbands,
/// `patchNumSubbands`,
/// copied from `source`,
/// `patchStartSubband`,
/// up to the
/// next subbands of the SBR range.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Patch {
    pub source: usize,
    pub len: usize,
}

/// Why the fields of a header give no tables,
/// or tables that break the
/// requirements of 4.6.18.3.6.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BandError {
    /// The master table is only defined for `k2 > k0`.
    Empty,
    /// The SBR range spans more subbands than `k2 - k0` may.
    TooWide,
    /// A band of the master table is empty (`numBands`,
    /// `numBands0`,
    /// `vDk0` or `vDk1` not above 0).
    EmptyBand,
    /// `bs_xover_band` is not below `NMaster`.
    Crossover,
    /// `kx` is above 32,
    /// or `kx + M` above 64.
    OutOfRange,
    /// More than 5 noise floor bands.
    NoiseBands,
    /// More than 5 patches.
    Patches,
}

/// `NINT()`:
/// the nearest integer,
/// half-integers away from zero (clause
/// 1.4.2 of ISO/IEC 14496-3,
/// "Arithmetic operators").
fn nint(x: f64) -> i64 {
    x.round() as i64
}

/// `INT()`:
/// the integer part.
fn int(x: f64) -> i64 {
    x.trunc() as i64
}

/// `offset` of 4.6.18.3.2.1,
/// by `FsSBR`:
/// none between the rows of the
/// table,
/// where no `FsSBR` falls,
/// as it is twice a sampling frequency of
/// Table 4.87,
/// from 16000 to 192000 Hz.
fn offsets(fs_sbr: u32) -> Option<[i64; 16]> {
    Some(match fs_sbr {
        16_000 => [-8, -7, -6, -5, -4, -3, -2, -1, 0, 1, 2, 3, 4, 5, 6, 7],
        22_050 => [-5, -4, -3, -2, -1, 0, 1, 2, 3, 4, 5, 6, 7, 9, 11, 13],
        24_000 => [-5, -3, -2, -1, 0, 1, 2, 3, 4, 5, 6, 7, 9, 11, 13, 16],
        32_000 => [-6, -4, -2, -1, 0, 1, 2, 3, 4, 5, 6, 7, 9, 11, 13, 16],
        44_100..=64_000 => [-4, -2, -1, 0, 1, 2, 3, 4, 5, 6, 7, 9, 11, 13, 16, 20],
        64_001.. => [-2, -1, 0, 1, 2, 3, 4, 5, 6, 7, 9, 11, 13, 16, 20, 24],
        _ => return None,
    })
}

/// `startMin` of 4.6.18.3.2.1.
fn start_min(fs_sbr: u32) -> i64 {
    let hz = match fs_sbr {
        ..32_000 => 3000.0,
        32_000..64_000 => 4000.0,
        64_000.. => 5000.0,
    };
    nint(hz * 128.0 / f64::from(fs_sbr))
}

/// `stopMin` of 4.6.18.3.2.1.
fn stop_min(fs_sbr: u32) -> i64 {
    let hz = match fs_sbr {
        ..32_000 => 6000.0,
        32_000..64_000 => 8000.0,
        64_000.. => 10_000.0,
    };
    nint(hz * 128.0 / f64::from(fs_sbr))
}

/// `k0` of 4.6.18.3.2.1,
/// from `bs_start_freq`;
/// none for a field beyond
/// its 4 bits,
/// or an `FsSBR` without offsets.
pub fn k0(fs_sbr: u32, start_freq: u8) -> Option<usize> {
    let offset = *offsets(fs_sbr)?.get(usize::from(start_freq))?;
    usize::try_from(start_min(fs_sbr) + offset).ok()
}

/// `k2` of 4.6.18.3.2.1,
/// from `bs_stop_freq` and `k0`;
/// none for a field
/// beyond its 4 bits.
pub fn k2(fs_sbr: u32, stop_freq: u8, k0: usize) -> Option<usize> {
    let k0 = k0 as i64;
    let k2 = match stop_freq {
        14 => 2 * k0,
        15 => 3 * k0,
        16.. => return None,
        _ => {
            let stop_min = stop_min(fs_sbr);
            let min = stop_min as f64;
            let at = |p: i64| nint(min * (64.0 / min).powf(p as f64 / 13.0));
            let mut stop_dk: Vec<i64> = (0..=12).map(|p| at(p + 1) - at(p)).collect();
            stop_dk.sort_unstable();
            stop_min + stop_dk[..usize::from(stop_freq)].iter().sum::<i64>()
        }
    };
    Some(k2.min(64) as usize)
}

/// `fMaster` for `bs_freq_scale` 0 (Figure 4.39).
fn master_linear(k0: usize, k2: usize, alter_scale: bool) -> Result<Vec<usize>, BandError> {
    let (dk, num_bands) = if alter_scale {
        (2, 2 * nint((k2 - k0) as f64 / 4.0))
    } else {
        (1, 2 * int((k2 - k0) as f64 / 2.0))
    };
    if num_bands <= 0 {
        return Err(BandError::EmptyBand);
    }
    let num_bands = num_bands as usize;
    let k2_achieved = (k0 + num_bands * dk) as i64;
    let mut k2_diff = k2 as i64 - k2_achieved;
    let mut v_dk = vec![dk as i64; num_bands];
    if k2_diff != 0 {
        let (incr, mut k): (i64, i64) = if k2_diff < 0 {
            (1, 0)
        } else {
            (-1, num_bands as i64 - 1)
        };
        while k2_diff != 0 {
            v_dk[k as usize] -= incr;
            k += incr;
            k2_diff += incr;
        }
    }
    let mut master = vec![k0];
    for d in v_dk {
        if d <= 0 {
            return Err(BandError::EmptyBand);
        }
        master.push(master.last().copied().unwrap_or(k0) + d as usize);
    }
    Ok(master)
}

/// `fMaster` for `bs_freq_scale` above 0 (Figure 4.40).
fn master_warped(
    k0: usize,
    k2: usize,
    freq_scale: u8,
    alter_scale: bool,
) -> Result<Vec<usize>, BandError> {
    let bands = [12.0, 10.0, 8.0][usize::from(freq_scale) - 1];
    let warp = if alter_scale { 1.3 } else { 1.0 };
    let (k0f, k2f) = (k0 as f64, k2 as f64);
    let two_regions = k2f / k0f > 2.2449;
    let k1 = if two_regions { 2 * k0 } else { k2 };
    let k1f = k1 as f64;
    let num_bands0 = 2 * nint(bands * (k1f / k0f).ln() / (2.0 * 2f64.ln()));
    if num_bands0 <= 0 {
        return Err(BandError::EmptyBand);
    }
    let region = |from: f64, to: f64, n: i64| -> Vec<i64> {
        let at = |k: i64| nint(from * (to / from).powf(k as f64 / n as f64));
        (0..n).map(|k| at(k + 1) - at(k)).collect()
    };
    let mut v_dk0 = region(k0f, k1f, num_bands0);
    v_dk0.sort_unstable();
    if v_dk0.iter().any(|&d| d <= 0) {
        return Err(BandError::EmptyBand);
    }
    let mut master = vec![k0];
    for &d in &v_dk0 {
        master.push(master.last().copied().unwrap_or(k0) + d as usize);
    }
    if !two_regions {
        return Ok(master);
    }
    let num_bands1 = 2 * nint(bands * (k2f / k1f).ln() / (2.0 * 2f64.ln() * warp));
    if num_bands1 <= 0 {
        return Err(BandError::EmptyBand);
    }
    let mut v_dk1 = region(k1f, k2f, num_bands1);
    let max_dk0 = *v_dk0.iter().max().expect("numBands0 > 0");
    if v_dk1.iter().min().is_some_and(|&min| min < max_dk0) {
        v_dk1.sort_unstable();
        let last = v_dk1.len() - 1;
        let mut change = max_dk0 - v_dk1[0];
        let half = int((v_dk1[last] - v_dk1[0]) as f64 / 2.0);
        if change > half {
            change = half;
        }
        v_dk1[0] += change;
        v_dk1[last] -= change;
    }
    v_dk1.sort_unstable();
    if v_dk1.iter().any(|&d| d <= 0) {
        return Err(BandError::EmptyBand);
    }
    for &d in &v_dk1 {
        master.push(master.last().copied().unwrap_or(k1) + d as usize);
    }
    Ok(master)
}

/// The most subbands `k2 - k0` may span at `fs_sbr` (4.6.18.3.6):
/// 48 at
/// an `FsSBR` of up to 32 kHz,
/// 35 at 44.1 kHz and 32 from 48 kHz,
/// where
/// every `FsSBR` falls,
/// as it is twice a sampling frequency of Table 4.87.
fn max_span(fs_sbr: u32) -> usize {
    match fs_sbr {
        ..=32_000 => 48,
        32_001..48_000 => 35,
        _ => 32,
    }
}

impl BandTables {
    /// The tables of a header's fields at `fs_sbr`,
    /// the SBR tool's sampling
    /// frequency,
    /// twice the core's:
    /// from `k0` and `k2` the master table
    /// (4.6.18.3.2.1),
    /// the tables derived from it (4.6.18.3.2.2),
    /// and the
    /// patches (Figure 4.48);
    /// or why the fields give none,
    /// or tables that
    /// break the requirements of 4.6.18.3.6.
    pub fn new(fs_sbr: u32, params: BandParameters) -> Result<Self, BandError> {
        let k0 = k0(fs_sbr, params.start_freq).ok_or(BandError::Empty)?;
        let k2 = k2(fs_sbr, params.stop_freq, k0).ok_or(BandError::Empty)?;
        if k2 <= k0 {
            return Err(BandError::Empty);
        }
        if k2 - k0 > max_span(fs_sbr) {
            return Err(BandError::TooWide);
        }
        let master = match params.freq_scale {
            0 => master_linear(k0, k2, params.alter_scale)?,
            _ => master_warped(k0, k2, params.freq_scale, params.alter_scale)?,
        };
        let n_master = master.len() - 1;
        let xover = usize::from(params.xover_band);
        if xover >= n_master {
            return Err(BandError::Crossover);
        }
        let high = master[xover..].to_vec();
        let n_high = high.len() - 1;
        let n_low = n_high / 2 + (n_high - 2 * (n_high / 2));
        let low: Vec<usize> = (0..=n_low)
            .map(|k| {
                let i = if k == 0 { 0 } else { 2 * k - n_high % 2 };
                high[i]
            })
            .collect();
        let kx = high[0];
        let m = high[n_high] - kx;
        if kx > 32 || kx + m > 64 {
            return Err(BandError::OutOfRange);
        }
        let octaves = (k2 as f64 / kx as f64).ln() / 2f64.ln();
        let n_q = nint(f64::from(params.noise_bands) * octaves).max(1) as usize;
        if n_q > 5 {
            return Err(BandError::NoiseBands);
        }
        let mut noise = vec![low[0]];
        let mut i = 0usize;
        for k in 1..=n_q {
            i += int((n_low - i) as f64 / (n_q + 1 - k) as f64) as usize;
            noise.push(low[i]);
        }
        let patches = patches(fs_sbr, k0, kx, m, &master).ok_or(BandError::Patches)?;
        if patches.len() > 5 {
            return Err(BandError::Patches);
        }
        Ok(Self {
            k0,
            k2,
            master,
            high,
            low,
            noise,
            patches,
        })
    }

    /// `kx`:
    /// the first subband of the SBR range.
    pub fn kx(&self) -> usize {
        self.high[0]
    }

    /// `M`:
    /// the subbands of the SBR range.
    pub fn m(&self) -> usize {
        self.high[self.high.len() - 1] - self.kx()
    }

    /// `NHigh`,
    /// `NLow` and `NQ`:
    /// the bands of each table.
    pub fn n_high(&self) -> usize {
        self.high.len() - 1
    }

    pub fn n_low(&self) -> usize {
        self.low.len() - 1
    }

    pub fn n_q(&self) -> usize {
        self.noise.len() - 1
    }

    /// The table of envelopes of frequency resolution `high` (`r(l)`).
    pub fn envelope(&self, high: bool) -> &[usize] {
        if high { &self.high } else { &self.low }
    }

    /// `fTableLim` of `bs_limiter_bands` (4.6.18.3.2.3,
    /// Figure 4.41).
    pub fn limiter(&self, limiter_bands: u8) -> Vec<usize> {
        let low = &self.low;
        let n_low = self.n_low();
        if limiter_bands == 0 {
            return vec![low[0], low[n_low]];
        }
        let lim_bands = [1.2, 2.0, 3.0][usize::from(limiter_bands.min(3)) - 1];
        let mut patch_borders = vec![self.kx()];
        for patch in &self.patches {
            patch_borders.push(patch_borders[patch_borders.len() - 1] + patch.len);
        }
        let num_patches = self.patches.len();
        let mut lim_table: Vec<usize> = low.clone();
        lim_table.extend_from_slice(&patch_borders[1..num_patches.max(1)]);
        lim_table.sort_unstable();
        // Spec gap: where Figure 4.48 drops a last patch of fewer than 3
        // subbands, the patches end below kx + M, which Figure 4.41 then may
        // remove from the table, leaving the subbands above its last border
        // in no limiter band. kx + M is kept as the patches' last border
        // keeps it where they reach it.
        let end = low[n_low];
        let fixed = |border: usize| border == end || patch_borders.contains(&border);
        let mut k = 1;
        while k < lim_table.len() {
            let n_octaves = (lim_table[k] as f64 / lim_table[k - 1] as f64).log2();
            if n_octaves * lim_bands >= 0.49 {
                k += 1;
                continue;
            }
            if lim_table[k] == lim_table[k - 1] || !fixed(lim_table[k]) {
                lim_table.remove(k);
            } else if !fixed(lim_table[k - 1]) {
                lim_table.remove(k - 1);
            } else {
                k += 1;
            }
        }
        lim_table
    }
}

/// The patches of the HF generator (Figure 4.48),
/// or none where the
/// flowchart finds no source band for one.
//
// Spec gap: `goalSb = NINT(2.048E6 / Fs)` does not say which `Fs`. It is
// taken as `FsSBR`, which puts `goalSb` at 16 kHz.
fn patches(fs_sbr: u32, k0: usize, kx: usize, m: usize, master: &[usize]) -> Option<Vec<Patch>> {
    let n_master = master.len() - 1;
    let mut msb = k0;
    let mut usb = kx;
    let mut patches: Vec<Patch> = Vec::new();
    let goal_sb = nint(2.048e6 / f64::from(fs_sbr)) as usize;
    let mut k = if goal_sb < kx + m {
        master
            .iter()
            .position(|&f| f >= goal_sb)
            .unwrap_or(n_master)
    } else {
        n_master
    };
    // The flowchart reaches kx + M within as many rounds as the master
    // table has bands, each patch ending on a border above the last; the
    // bound only keeps tables that break the requirements from looping.
    for _ in 0..=2 * n_master {
        let mut j = k;
        let (sb, odd) = loop {
            let sb = master[j];
            // (sb - 2 + k0) % 2, of the same parity.
            let odd = (sb + k0) % 2;
            if sb + 1 + odd <= k0 + msb {
                break (sb, odd);
            }
            // The search ends by master[0] at the latest: there sb is k0,
            // odd is 0, and sb <= k0 - 1 + msb holds where msb >= 1.
            j = j.checked_sub(1)?;
        };
        let len = sb.saturating_sub(usb);
        if len > 0 {
            patches.push(Patch {
                source: (k0 - odd).checked_sub(len)?,
                len,
            });
            usb = sb;
            msb = sb;
        } else {
            msb = kx;
        }
        if master[k] < sb + 3 {
            k = n_master;
        }
        if sb == kx + m {
            if patches.len() > 1 && patches.last().is_some_and(|p| p.len < 3) {
                patches.pop();
            }
            return Some(patches);
        }
    }
    // Never reached by tables of the requirements.
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn params(start_freq: u8, stop_freq: u8) -> BandParameters {
        BandParameters {
            start_freq,
            stop_freq,
            freq_scale: BandParameters::DEFAULT_FREQ_SCALE,
            alter_scale: BandParameters::DEFAULT_ALTER_SCALE,
            xover_band: 0,
            noise_bands: BandParameters::DEFAULT_NOISE_BANDS,
        }
    }

    /// The tables nest:
    /// each derived table's borders are borders of the
    /// one it is taken from,
    /// and every table spans the SBR range.
    #[test]
    fn the_tables_nest_and_span_the_range() {
        for fs in [32_000, 44_100, 48_000] {
            for start in 0..16 {
                for stop in 0..16 {
                    let Ok(t) = BandTables::new(fs, params(start, stop)) else {
                        continue;
                    };
                    let (kx, end) = (t.kx(), t.kx() + t.m());
                    for table in [&t.master[..], &t.high, &t.low, &t.noise] {
                        assert!(table.windows(2).all(|w| w[0] < w[1]), "{table:?}");
                        assert_eq!(*table.last().unwrap(), end);
                    }
                    assert!(t.low.iter().all(|b| t.high.contains(b)));
                    assert!(t.noise.iter().all(|b| t.low.contains(b)));
                    assert_eq!((t.low[0], t.noise[0]), (kx, kx));
                    // The patches fill the range from kx up, from below kx.
                    let mut next = kx;
                    for p in &t.patches {
                        assert!(p.source + p.len <= kx, "{p:?}");
                        next += p.len;
                    }
                    assert!(next <= end);
                }
            }
        }
    }

    /// The values of the formulas worked by hand at 44.1 kHz.
    #[test]
    fn the_borders_at_44100_hz() {
        // startMin = NINT(4000 * 128 / 44100) = NINT(11.61) = 12, and the
        // offset of bs_start_freq 5 is 2.
        assert_eq!(k0(44_100, 5), Some(14));
        // stopMin = NINT(8000 * 128 / 44100) = NINT(23.22) = 23.
        assert_eq!(k2(44_100, 0, 14), Some(23));
        assert_eq!(k2(44_100, 14, 14), Some(28));
        assert_eq!(k2(44_100, 15, 30), Some(64));
    }

    /// Fields beyond their bits give no borders,
    /// and the crossover is
    /// checked against the master table.
    #[test]
    fn fields_beyond_their_bits_give_no_borders() {
        assert_eq!(k0(44_100, 16), None);
        assert_eq!(k2(44_100, 16, 14), None);
        let n_master = BandTables::new(44_100, params(5, 9)).unwrap().master.len() - 1;
        assert!(n_master > 7);
        let crossover = |xover_band| BandParameters {
            xover_band,
            ..params(5, 9)
        };
        assert!(BandTables::new(44_100, crossover(7)).is_ok());
        // 8 bands an octave from k0 14 to k2 23: 6 bands.
        let narrow = BandParameters {
            freq_scale: 3,
            ..params(5, 0)
        };
        let n_master = BandTables::new(44_100, narrow).unwrap().master.len() - 1;
        assert_eq!(n_master, 6);
        let beyond = BandParameters {
            xover_band: n_master as u8,
            ..narrow
        };
        assert_eq!(BandTables::new(44_100, beyond), Err(BandError::Crossover));
    }

    /// The borders of the patches,
    /// from kx.
    fn borders(t: &BandTables) -> Vec<usize> {
        let mut borders = vec![t.kx()];
        for p in &t.patches {
            borders.push(borders[borders.len() - 1] + p.len);
        }
        borders
    }

    /// The limiter table spans the SBR range from kx,
    /// of borders of the
    /// low table and of the patches;
    /// with no limiter bands,
    /// in one band.
    #[test]
    fn the_limiter_table_spans_the_range() {
        for fs in [32_000, 44_100, 48_000, 96_000] {
            for start in 0..16 {
                for stop in 0..16 {
                    let Ok(t) = BandTables::new(fs, params(start, stop)) else {
                        continue;
                    };
                    let end = t.kx() + t.m();
                    assert_eq!(t.limiter(0), [t.kx(), end]);
                    for limiter_bands in 1..4 {
                        let lim = t.limiter(limiter_bands);
                        assert_eq!((lim[0], lim[lim.len() - 1]), (t.kx(), end));
                        assert!(lim.windows(2).all(|w| w[0] < w[1]), "{lim:?}");
                        assert!(
                            lim.iter()
                                .all(|b| t.low.contains(b) || borders(&t).contains(b))
                        );
                    }
                }
            }
        }
    }
}
