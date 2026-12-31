use crate::bits::BitReader;
use crate::config::aot;
use crate::ics::{
    IcsInfo,
    WindowSequence,
};
use crate::{
    Error,
    Result,
};

use super::channel::Syntax;

/// Dequantised TNS reflection coefficients `sin(c / iqfac)` (ISO 14496-3
/// §4.6.9.3),
/// indexed by the raw two's-complement code,
/// for
/// [`coef_compress·2` + `coef_res`]:
/// 3-bit,
/// 4-bit,
/// compressed 3-bit,
/// compressed
/// 4-bit.
/// These are the 8-digit values the reference decoders tabulate (not
/// correctly-rounded sines):
/// matching them keeps the recursive TNS filter
/// sample-exact.
const TNS_PARCOR: [&[f32]; 4] = [
    &[
        0.0,
        0.43388373,
        0.781_831_5,
        0.974_927_9,
        -0.984_807_7,
        -0.866_025_4,
        -0.642_787_6,
        -0.34202015,
    ],
    &[
        0.0,
        0.207_911_7,
        0.40673664,
        0.58778524,
        0.743_144_8,
        0.866_025_4,
        0.95105654,
        0.994_521_9,
        -0.99573416,
        -0.961_825_6,
        -0.895_163_3,
        -0.798_017_2,
        -0.673_695_6,
        -0.52643216,
        -0.36124167,
        -0.18374951,
    ],
    &[0.0, 0.43388373, -0.642_787_6, -0.34202015],
    &[
        0.0,
        0.207_911_7,
        0.40673664,
        0.58778524,
        -0.673_695_6,
        -0.52643216,
        -0.36124167,
        -0.18374951,
    ],
];

/// One TNS filter:
/// band span,
/// order,
/// direction,
/// LPC (lpc[0] = 1).
#[derive(Clone, Default)]
pub struct TnsFilter {
    pub length: usize,
    pub order: usize,
    pub direction: bool,
    pub lpc: Vec<f32>,
}

#[derive(Clone, Default)]
pub struct Tns {
    pub present: bool,
    pub windows: Vec<Vec<TnsFilter>>,
}

fn parcor_to_lpc(parcor: &[f32]) -> Vec<f32> {
    let order = parcor.len();
    let mut lpc = vec![0f32; order + 1];
    lpc[0] = 1.0;
    for m in 1..=order {
        let mut tmp = lpc.clone();
        for i in 1..m {
            tmp[i] = lpc[i] + parcor[m - 1] * lpc[m - i];
        }
        lpc[..m].copy_from_slice(&tmp[..m]);
        lpc[m] = parcor[m - 1];
    }
    return lpc;
}

pub fn parse_tns(
    r: &mut BitReader,
    sx: &Syntax,
    info: &IcsInfo,
) -> Result<Tns> {
    let short = info.window_sequence == WindowSequence::EightShort;
    let max_order = if short {
        7
    } else if sx.aot == aot::AAC_MAIN {
        20
    } else {
        12
    };
    let (nf_bits, len_bits, ord_bits) = if short { (1, 4, 3) } else { (2, 6, 5) };
    let mut windows = Vec::with_capacity(info.num_windows);
    for _ in 0..info.num_windows {
        let mut filters = Vec::new();
        let n_filt = r.read_bits(nf_bits)?;
        let coef_res = if n_filt > 0 { r.read_bits(1)? } else { 0 };
        for _ in 0..n_filt {
            let length = r.read_bits(len_bits)? as usize;
            let order = r.read_bits(ord_bits)? as usize;
            if order > max_order {
                return Err(Error::invalid("aac: TNS filter order too large"));
            }
            let (mut direction, mut lpc) = (false, Vec::new());
            if order > 0 {
                direction = r.read_bool()?;
                let coef_compress = r.read_bits(1)?;
                let res_bits = 3 + coef_res;
                let coef_bits = res_bits - coef_compress;
                let table = TNS_PARCOR[2 * coef_compress as usize + coef_res as usize];
                let mut parcor = vec![0f32; order];
                for p in &mut parcor {
                    *p = table[r.read_bits(coef_bits)? as usize];
                }
                lpc = parcor_to_lpc(&parcor);
            }
            filters.push(TnsFilter {
                length,
                order,
                direction,
                lpc,
            });
        }
        windows.push(filters);
    }
    return Ok(Tns {
        present: true,
        windows,
    });
}
