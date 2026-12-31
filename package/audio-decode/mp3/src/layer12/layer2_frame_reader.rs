use crate::bitio::BitReader;
use crate::frame::{
    SUBBAND_LINES,
    SUBBANDS,
};
use crate::header::MpegVersion;

use super::frame_header::Layer12Header;
use super::layer2_allocation_tables::{
    ALLOC_TABLES,
    select_table,
};
use super::sample_buffers::Halves;
use super::subband_sample_requantization::{
    Field,
    read_twelfth,
};

/// Layer II side information and samples (ISO/IEC 11172-3 2.4.1.6 / 2.4.3.3).
pub(super) fn read_layer2(
    br: &mut BitReader<'_>,
    header: &Layer12Header,
    kbps: u32,
    time: &mut Halves,
) {
    let channels = header.channels();
    let lsf = header.version != MpegVersion::V1;
    let table = &ALLOC_TABLES[select_table(kbps, channels, header.sample_rate, lsf)];
    let sblimit = table.sblimit;
    let bound = header.bound().min(sblimit);

    // Bit allocation.
    let mut alloc = [[0u8; SUBBANDS]; 2];
    for i in 0..sblimit {
        let nbal = table.rows[i].nbal;
        if i < bound {
            for a in alloc.iter_mut().take(channels) {
                a[i] = br.read_u8(nbal);
            }
        } else {
            let v = br.read_u8(nbal);
            alloc[0][i] = v;
            alloc[1][i] = v;
        }
    }
    // Scalefactor selection information.
    let mut scfsi = [[0u8; SUBBANDS]; 2];
    for i in 0..sblimit {
        for ch in 0..channels {
            if alloc[ch][i] != 0 {
                scfsi[ch][i] = br.read_u8(2);
            }
        }
    }
    // Scalefactors: three per subband (one per 12-sample part), some shared.
    let mut scale = [[[0u8; 3]; SUBBANDS]; 2];
    for i in 0..sblimit {
        for ch in 0..channels {
            if alloc[ch][i] == 0 {
                continue;
            }
            let s = &mut scale[ch][i];
            match scfsi[ch][i] {
                0 => {
                    s[0] = br.read_u8(6);
                    s[1] = br.read_u8(6);
                    s[2] = br.read_u8(6);
                }
                1 => {
                    s[0] = br.read_u8(6);
                    s[1] = s[0];
                    s[2] = br.read_u8(6);
                }
                2 => {
                    s[0] = br.read_u8(6);
                    s[1] = s[0];
                    s[2] = s[0];
                }
                _ => {
                    s[0] = br.read_u8(6);
                    s[2] = br.read_u8(6);
                    s[1] = s[2];
                }
            }
        }
    }
    // Samples: 3 parts x 4 granules x 3 samples; subbands above sblimit stay 0.
    let mut fields = [Field::default(); 2 * SUBBANDS];
    for part in 0..3 {
        let mut n = 0;
        for i in 0..sblimit {
            let shared = i >= bound;
            let channel_count = if shared { 1 } else { channels };
            for (ch, allocation) in alloc.iter().enumerate().take(channel_count) {
                let b = usize::from(allocation[i]);
                let classes = table.rows[i].classes;
                let Some(index) = b.checked_sub(1) else {
                    continue;
                };
                let Some(&q) = classes.get(index) else {
                    continue;
                };
                let scales = [scale[0][i][part], scale[1][i][part]];
                fields[n] = Field::new(usize::from(q), scales, i * SUBBAND_LINES, ch, shared);
                n += 1;
            }
        }
        for gr in 0..4 {
            let block = part * 12 + gr * 3;
            let half = &mut time[block / SUBBAND_LINES];
            read_twelfth(br, &fields[..n], half, block % SUBBAND_LINES);
        }
    }
}
