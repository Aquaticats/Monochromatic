use crate::bitio::BitReader;
use crate::frame::SUBBANDS;

use super::frame_header::Layer12Header;
use super::requantization_tables::FRAC_SCALE;
use super::sample_buffers::SbSamples;
use super::subband_sample_requantization::l1_unscale;

/// Layer I side information and samples (ISO/IEC 11172-3 2.4.1.5 / 2.4.3.2).
/// `false`:
/// the frame carries the forbidden allocation 15 (nothing is decoded).
pub(super) fn read_layer1(
    br: &mut BitReader<'_>,
    header: &Layer12Header,
    sb: &mut SbSamples,
) -> bool {
    let channels = header.channels();
    let bound = header.bound().min(SUBBANDS);
    let mut alloc = [[0u8; SUBBANDS]; 2];
    let mut scale = [[0u8; SUBBANDS]; 2];
    for i in 0..SUBBANDS {
        if i < bound {
            for a in alloc.iter_mut().take(channels) {
                a[i] = br.read_u8(4);
            }
        } else {
            let v = br.read_u8(4);
            alloc[0][i] = v;
            alloc[1][i] = v;
        }
    }
    // "1111" is forbidden (2.4.2.5): no encoder writes it, damage does.
    if alloc[0].contains(&15) || alloc[1].contains(&15) {
        return false;
    }
    // Layer I sends no code at all for a silent subband. Collect the
    // occupied indices while reading scalefactors, then consult only those
    // twelve times. The caller cleared the entire destination before entry.
    let mut active = [0usize; SUBBANDS];
    let mut used = 0;
    for i in 0..SUBBANDS {
        if alloc[0][i] != 0 || alloc[1][i] != 0 {
            active[used] = i;
            used += 1;
        }
        for ch in 0..channels {
            if alloc[ch][i] != 0 {
                scale[ch][i] = br.read_u8(6);
            }
        }
    }
    for j in 0..12 {
        for &i in &active[..used] {
            if i < bound {
                for ch in 0..channels {
                    let n = u32::from(alloc[ch][i]);
                    sb[ch][j][i] = if n == 0 {
                        0.0
                    } else {
                        let mant = br.read(n + 1);
                        l1_unscale(n, mant, scale[ch][i]) as f32 * FRAC_SCALE
                    };
                }
            } else {
                // Intensity region: one sample, each channel's own scalefactor.
                let n = u32::from(alloc[0][i]);
                if n == 0 {
                    sb[0][j][i] = 0.0;
                    sb[1][j][i] = 0.0;
                } else {
                    let mant = br.read(n + 1);
                    sb[0][j][i] = l1_unscale(n, mant, scale[0][i]) as f32 * FRAC_SCALE;
                    sb[1][j][i] = l1_unscale(n, mant, scale[1][i]) as f32 * FRAC_SCALE;
                }
            }
        }
    }
    return true;
}
