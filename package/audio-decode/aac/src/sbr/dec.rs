//! **SBR reconstruction** (ISO/IEC 14496-3 §4.6.18):
//! QMF analysis of the core
//! output,
//! the frequency-band tables,
//! envelope/noise decoding,
//! HF generation by
//! patching with inverse filtering,
//! HF adjustment (envelope gains,
//! limiter,
//! smoothing,
//! noise floor,
//! sinusoids) and the 64-band synthesis — plus the hook
//! for Parametric Stereo.
//!
//! The QMF banks are evaluated directly from the standard's complex-exponential
//! definitions (in f64).
//! The buffer timing (`X_low` with its 8-slot history,
//! the
//! two-frame `Y` toggle,
//! the envelope-adjustment offset of 2) is the standard's,
//! so frame boundaries line up with other conforming decoders.

use self::inverse_filter::hf_inverse_filter;
use self::work_scratch::Work;
use super::qmf::{
    qmf_analysis,
    qmf_synthesis,
};
use crate::decode::layout::TYPE_CPE;
use crate::decode::{
    Decoder,
    Element,
};

mod dequantisation;
mod envelope_and_noise_levels;
mod envelope_time_grid;
mod frequency_band_tables;
mod hf_adjustment;
mod hf_assembly;
mod hf_generation;
mod huffman;
mod inverse_filter;
#[cfg(all(feature = "simd", target_arch = "x86_64"))]
mod inverse_filter_avx;
mod patches_and_limiter_bands;
mod sbr_payload_reading;
mod state;
mod syntax_bounded_numbers;
mod work_scratch;

pub(super) use self::huffman::SbrBook;
pub use self::state::{
    SbrChannelState,
    SbrPhase,
};

/// `t_HFAdj`:
/// the envelope adjuster runs two slots behind the HF generator.
const ENV_ADJ: usize = 2;

type Cpx = [f32; 2];

/// Apply SBR (and PS) to an element after the core synthesis.
/// `n` is the
/// core frame length;
/// the element's outputs are replaced with the SBR rate
/// output (2n samples,
/// or n when downsampled).
pub fn apply(
    dec: &Decoder,
    el: &mut Element,
    ty: u8,
    n: usize,
    saved: Option<SbrPhase>,
) -> Option<SbrPhase> {
    let nts = n / 64;
    let core_rate = dec.stream_config().sample_rate;
    let ext_rate = dec.sbr_ext_rate();
    let ps_on = dec.ps_on();
    let sbr = el
        .sbr
        .get_or_insert_with(|| return Box::new(SbrChannelState::new(ty)));
    let header = el.sbr_payload.take().is_some_and(|(payload, bits, crc)| {
        return sbr.decode_extension(&payload, bits, crc, ty, nts, ps_on, 2 * core_rate);
    });
    let downsampled = ext_rate < sbr.sample_rate;
    let nch = if ty == TYPE_CPE { 2 } else { 1 };
    if ty != sbr.id_aac {
        sbr.turnoff();
    }
    if sbr.start && !sbr.ready_for_dequant {
        sbr.turnoff();
    }
    if !sbr.kx_and_m_pushed {
        sbr.kx[0] = sbr.kx[1];
        sbr.m[0] = sbr.m[1];
    } else {
        sbr.kx_and_m_pushed = false;
    }
    // Monochromatic: only restore a validated header that rebuilt the
    // frequency tables. Keep upstream synthesis for every other packet.
    let observed = (sbr.start && header).then(|| {
        if let Some(phase) = saved.filter(|p| return sbr.reset && p.spectrum == sbr.spectrum) {
            for (channel, (noise, sine)) in sbr.data.iter_mut().zip(phase.positions) {
                channel.f_indexnoise = noise;
                channel.f_indexsine = sine;
            }
        }
        return SbrPhase {
            spectrum: sbr.spectrum,
            positions: sbr
                .data
                .each_ref()
                .map(|channel| return (channel.f_indexnoise, channel.f_indexsine)),
        };
    });
    if sbr.start {
        sbr.dequant(ty);
        sbr.ready_for_dequant = false;
    }
    let mut wk = sbr
        .wk
        .take()
        .unwrap_or_else(|| return Box::new(Work::new()));
    let mut xs = sbr
        .xs
        .take()
        .unwrap_or_else(|| return Box::new([vec![[[0f32; 2]; 64]; 38], vec![[[0f32; 2]; 64]; 38]]));
    for ch in 0..nch {
        let yp = sbr.data[ch].ypos;
        {
            let d = &mut sbr.data[ch];
            qmf_analysis(&el.ch[ch].output[..n], &mut d.ana_buf, &mut d.w[yp], nts);
        }
        sbr.lf_gen(&mut wk, ch, yp, nts);
        sbr.data[ch].ypos ^= 1;
        if sbr.start {
            hf_inverse_filter(&wk.x_low, sbr.k[0], &mut wk.alpha0, &mut wk.alpha1);
            sbr.chirp(ch);
            if sbr.data[ch].bs_num_env > 0 && sbr.hf_gen(&mut wk, ch) {
                if sbr.mapping(&mut wk, ch) {
                    sbr.env_estimate(&mut wk, ch);
                    sbr.gain_calc(&mut wk, ch);
                    sbr.hf_assemble(&wk, ch);
                } else {
                    sbr.turnoff();
                }
            }
        }
        sbr.x_gen(&wk, ch, nts, &mut xs[ch]);
    }
    sbr.wk = Some(wk);
    let mut out_ch = nch;
    if ps_on {
        // PS writes every band of every synthesized slot of the right channel
        // without reading it, so it needs the left channel copied only when PS
        // has not started.
        let top = sbr.kx[1] + sbr.m[1];
        let [x0, x1] = &mut *xs;
        match sbr.ps.as_mut().filter(|p| return p.started()) {
            Some(ps) => ps.apply(x0, x1, top),
            None => x1.copy_from_slice(x0),
        }
        out_ch = 2;
    }
    let outn = if downsampled { n } else { 2 * n };
    for (ch, x) in xs.iter().enumerate().take(out_ch) {
        qmf_synthesis(
            &mut el.ch[ch].output[..outn],
            x,
            &mut sbr.data[ch].syn_v,
            nts,
            downsampled,
        );
    }
    sbr.xs = Some(xs);
    return observed;
}

#[cfg(test)]
#[path = "dec_tests.rs"]
mod tests;
