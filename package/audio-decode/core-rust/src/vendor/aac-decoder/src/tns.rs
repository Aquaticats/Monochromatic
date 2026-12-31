// Copyright (c) 2026 StayBlue
// SPDX-License-Identifier: MIT

//! The decoding of temporal noise shaping (clause 14.3):
//! all-pole filters
//! over ranges of the spectral coefficients of each window of a channel.

use std::f64::consts::FRAC_PI_2;

use crate::raw_data_block::ics::{COEFFICIENTS, ChannelStream, MAX_TNS_ORDER, TnsFilter};
use crate::sampling_frequency::SamplingFrequency;

/// `TNS_MAX_ORDER` of the Low Complexity profile (clause 7.1.6):
/// 12 for
/// long windows and 7 for short ones.
fn max_order(short: bool) -> usize {
    if short { 7 } else { 12 }
}

/// `TNS_MAX_BANDS` of the Low Complexity profile at `frequency` (Table 33).
// Spec reading: the table is by sampling rate; a stream of another rate
// takes the row of the rate whose scalefactor bands it uses (ISO/IEC
// 14496-3, Table 4.87), as its band numbers are of those bands.
fn max_bands(frequency: SamplingFrequency, short: bool) -> usize {
    use SamplingFrequency::*;
    let (long, short_windows) = match frequency {
        Hz96000 | Hz88200 => (31, 9),
        Hz64000 => (34, 10),
        Hz48000 => (40, 14),
        Hz44100 => (42, 14),
        Hz32000 => (51, 14),
        Hz24000 | Hz22050 => (46, 14),
        Hz16000 | Hz12000 | Hz11025 => (42, 14),
        Hz8000 => (39, 14),
    };
    if short { short_windows } else { long }
}

/// `tns_decode_frame()` (clause 14.3):
/// filters the coefficients `spec` of
/// `stream`,
/// in window order,
/// by its `tns_data()`,
/// if it has one,
/// at the
/// scalefactor bands of `frequency`.
pub fn decode(
    stream: &ChannelStream,
    frequency: SamplingFrequency,
    spec: &mut [f64; COEFFICIENTS],
) {
    let Some(tns) = &stream.tns else {
        return;
    };
    let info = &stream.info;
    let short = info.is_short();
    let swb_offset = info.swb_offsets(frequency);
    let num_swb = swb_offset.len() - 1;
    let limit = max_bands(frequency, short).min(info.max_sfb);
    let window_coefficients = info.window_coefficients();
    let windows = tns.windows.iter().take(info.num_windows());
    for (window, spec) in windows.zip(spec.chunks_exact_mut(window_coefficients)) {
        let mut bottom = num_swb;
        for filter in &window.filters[..window.n_filt] {
            let top = bottom;
            bottom = top.saturating_sub(usize::from(filter.length));
            let order = filter.order.min(max_order(short));
            if order == 0 {
                continue;
            }
            let lpc = coefficients(filter, order, window.coef_res);
            let start = usize::from(swb_offset[bottom.min(limit)]);
            let end = usize::from(swb_offset[top.min(limit)]);
            if end <= start {
                continue;
            }
            let lines = &mut spec[start..end];
            match filter.direction {
                false => filter_lines(lines.iter_mut(), &lpc[..=order]),
                true => filter_lines(lines.iter_mut().rev(), &lpc[..=order]),
            }
        }
    }
}

/// `tns_decode_coef()` (clause 14.3):
/// the `order + 1` coefficients `a[]` of
/// the all-pole filter of `filter`'s first `order` coefficients,
/// sent at
/// `coef_res`,
/// `a[0] = 1`.
fn coefficients(filter: &TnsFilter, order: usize, coef_res: u8) -> [f64; MAX_TNS_ORDER + 1] {
    let coef_res_bits = 3 + u32::from(coef_res);
    // The bits each coefficient is sent in, coef_res2, of which the top is
    // its sign.
    let bits = coef_res_bits - u32::from(filter.coef_compress);
    let half = f64::from(1u32 << (coef_res_bits - 1));
    let iqfac = (half - 0.5) / FRAC_PI_2;
    let iqfac_m = (half + 0.5) / FRAC_PI_2;
    let mut a = [0.0; MAX_TNS_ORDER + 1];
    a[0] = 1.0;
    for (m, &coef) in (1..=order).zip(&filter.coef) {
        // Conversion to a signed integer: the sign bit set fills the bits
        // above it, as sgn_mask and neg_mask do.
        let coef = i32::from(coef);
        let tmp = match coef & (1 << (bits - 1)) != 0 {
            true => coef - (1 << bits),
            false => coef,
        };
        let tmp2 = (f64::from(tmp) / if tmp >= 0 { iqfac } else { iqfac_m }).sin();
        // The conversion to LPC coefficients: b[i] = a[i] + tmp2 a[m - i],
        // from the a[] of the order before.
        let previous = a;
        for i in 1..m {
            a[i] = previous[i] + tmp2 * previous[m - i];
        }
        a[m] = tmp2;
    }
    a
}

/// `tns_ar_filter()` (clause 14.3):
/// `y(n) = x(n) - lpc[1] y(n-1) - ... -
/// lpc[order] y(n-order)` over `lines`,
/// in place,
/// in their order,
/// its
/// state zero at the first.
fn filter_lines<'a>(lines: impl Iterator<Item = &'a mut f64>, lpc: &[f64]) {
    let order = lpc.len() - 1;
    // y(n-1) to y(n-order), the latest first.
    let mut state = [0.0; MAX_TNS_ORDER];
    for x in lines {
        let mut y = *x;
        for (&a, &s) in lpc[1..].iter().zip(&state[..order]) {
            y -= a * s;
        }
        state.copy_within(..order - 1, 1);
        state[0] = y;
        *x = y;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::raw_data_block::ics::{Tns, TnsWindow};

    /// The filter of `order` coefficients `coef`,
    /// sent at `coef_res`,
    /// with
    /// `coef_compress`.
    fn filter(coef: &[u8], coef_compress: bool) -> TnsFilter {
        let mut filter = TnsFilter {
            length: 0,
            order: coef.len(),
            direction: false,
            coef_compress,
            coef: [0; MAX_TNS_ORDER],
        };
        filter.coef[..coef.len()].copy_from_slice(coef);
        filter
    }

    #[test]
    fn coefficients_are_signed_inverse_quantized_and_stepped_up() {
        // coef_res 1, 4 bits: 0b0011 is 3, 0b1101 is -3, 0b1000 is -8.
        let a = coefficients(&filter(&[0b0011, 0b1101, 0b1000], false), 3, 1);
        let iqfac = 7.5 / FRAC_PI_2;
        let iqfac_m = 8.5 / FRAC_PI_2;
        let k = [
            (3.0 / iqfac).sin(),
            (-3.0 / iqfac_m).sin(),
            (-8.0 / iqfac_m).sin(),
        ];
        // The step-up recursion, written out for three reflection
        // coefficients.
        let a2 = [1.0, k[0] + k[1] * k[0], k[1]];
        let expected = [1.0, a2[1] + k[2] * a2[2], a2[2] + k[2] * a2[1], k[2]];
        for (i, (&a, &e)) in a.iter().zip(&expected).enumerate() {
            assert!((a - e).abs() < 1e-15, "a[{i}]: {a} against {e}");
        }
        assert!(a[4..].iter().all(|&a| a == 0.0));
        // coef_res 0 compressed: 2 bits, 0b10 is -2 at 3 bits' iqfac_m.
        let a = coefficients(&filter(&[0b10], true), 1, 0);
        assert!((a[1] - (-2.0 / (4.5 / FRAC_PI_2)).sin()).abs() < 1e-15);
    }

    #[test]
    fn the_filter_is_all_pole_upward_or_downward() {
        let lpc = [1.0, -0.5, 0.25];
        let mut lines = [1.0, 0.0, 0.0, 2.0];
        filter_lines(lines.iter_mut(), &lpc);
        // y0 = 1, y1 = 0.5, y2 = 0.25 - 0.25 = 0, y3 = 2 + 0 - 0.125.
        assert_eq!(lines, [1.0, 0.5, 0.0, 1.875]);
        let mut lines = [2.0, 0.0, 0.0, 1.0];
        filter_lines(lines.iter_mut().rev(), &lpc);
        assert_eq!(lines, [1.875, 0.0, 0.5, 1.0]);
    }

    /// A long window at 48 kHz of `max_sfb` bands,
    /// with one filter per
    /// `filters`.
    fn stream(max_sfb: usize, filters: &[TnsFilter]) -> ChannelStream {
        let mut stream = ChannelStream::default();
        stream.info.max_sfb = max_sfb;
        let mut window = TnsWindow {
            n_filt: filters.len(),
            coef_res: 1,
            ..Default::default()
        };
        window.filters[..filters.len()].copy_from_slice(filters);
        let mut tns = Tns::default();
        tns.windows[0] = window;
        stream.tns = Some(tns);
        stream
    }

    #[test]
    fn filters_count_down_from_the_top_band_below_tns_max_bands() {
        const FS: SamplingFrequency = SamplingFrequency::Hz48000;
        let swb_offset = crate::scalefactor_bands::swb_offsets(FS, false);
        // An impulse at the bottom of each band.
        let mut impulses = [0.0; COEFFICIENTS];
        for &offset in &swb_offset[..49] {
            impulses[usize::from(offset)] = 1.0;
        }
        // The first filter covers bands 44 to 48, above TNS_MAX_BANDS, 40,
        // and does nothing; the second, upward, bands 39 to 43, so only
        // band 39; the third, downward, bands 29 to 38.
        let mut first = filter(&[0b0100], false);
        first.length = 5;
        let mut second = first;
        second.length = 5;
        let mut third = first;
        third.length = 10;
        third.direction = true;
        let stream = stream(49, &[first, second, third]);
        let mut spec = impulses;
        decode(&stream, FS, &mut spec);
        let k = (4.0 / (7.5 / FRAC_PI_2)).sin();
        let mut expected = impulses;
        // y(n) = x(n) - k y(n-1): band 39's impulse rings upward through
        // it.
        let band = usize::from(swb_offset[39])..usize::from(swb_offset[40]);
        for n in band.start + 1..band.end {
            expected[n] = -k * expected[n - 1];
        }
        // Downward through bands 38 to 29, each band's impulse ringing down
        // into the band below.
        let (low, high) = (usize::from(swb_offset[29]), usize::from(swb_offset[39]));
        let mut y = 0.0;
        for n in (low..high).rev() {
            y = impulses[n] - k * y;
            expected[n] = y;
        }
        for (n, (&x, &e)) in spec.iter().zip(&expected).enumerate() {
            assert!((x - e).abs() < 1e-12, "{n}: {x} against {e}");
        }
        // max_sfb below a filter's range leaves it out.
        let stream_below = super::tests::stream(29, &[first, second, third]);
        let mut spec = impulses;
        decode(&stream_below, FS, &mut spec);
        assert_eq!(spec, impulses);
    }
}
