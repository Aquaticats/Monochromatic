#![allow(clippy::cast_possible_truncation)] // test fixtures: small known values
use super::*;
use crate::bitio::BitWriter;
use crate::frame::{
    BlockType,
    ChannelMode,
    GranuleSideInfo,
};

fn hdr() -> FrameHeader {
    return FrameHeader {
        version: MpegVersion::V1,
        crc_protected: false,
        bitrate_kbps: 128,
        sample_rate: 44100,
        padding: false,
        channel_mode: ChannelMode::Mono,
        copyright: false,
        original: true,
        emphasis: 0,
    };
}

#[test]
fn short_block_scalefactors_are_band_major() {
    // Short scalefactors are stored band-major; with slen1 ≠ slen2 a
    // window-major read scrambles them (the bug that broke window-switching).
    // scalefac_compress 12 → (slen1, slen2) = (3, 2).
    let mut w = BitWriter::new();
    let mut expect = [[0u8; crate::frame::SFB_SHORT]; 3];
    for sfb in 0..12 {
        let slen = if sfb < 6 { 3 } else { 2 };
        for (window, values) in expect.iter_mut().enumerate() {
            let v = ((sfb * 3 + window) as u32) & ((1 << slen) - 1);
            w.write(v, slen);
            values[sfb] = v as u8;
        }
    }
    let data = w.finish();

    let mut si = SideInfo::default();
    si.granules[0][0] = GranuleSideInfo {
        scalefac_compress: 12,
        window_switching: true,
        block_type: BlockType::Short,
        ..Default::default()
    };
    let mut pos = 0;
    let sf = decode(&data, &mut pos, &hdr(), &si, 0, 0, None);
    assert_eq!(sf.short, expect);
    assert_eq!(pos, 3 * (6 * 3 + 6 * 2), "band-major bit accounting");
}

#[test]
fn long_block_scalefactors_and_bit_accounting() {
    // scalefac_compress 15 → (slen1, slen2) = (4, 3): bands 0..11 use 4 bits,
    // bands 11..21 use 3 bits. 11*4 + 10*3 = 74 bits total.
    let mut w = BitWriter::new();
    let mut expect = [0u8; 22];
    for (b, expected) in expect.iter_mut().enumerate().take(21) {
        let slen = if b < 11 { 4 } else { 3 };
        let v = (b as u32 + 1) & ((1 << slen) - 1);
        w.write(v, slen);
        *expected = v as u8;
    }
    let data = w.finish();

    let mut si = SideInfo::default();
    si.granules[0][0] = GranuleSideInfo {
        scalefac_compress: 15,
        ..Default::default()
    };
    let mut pos = 0;
    let sf = decode(&data, &mut pos, &hdr(), &si, 0, 0, None);

    assert_eq!(sf.long[..21], expect[..21]);
    assert_eq!(pos, 74, "must consume exactly the scalefactor bits");
}

#[test]
fn scfsi_reuses_granule0_in_granule1() {
    // Granule 1 with scfsi group 0 set reuses granule 0's bands 0..6.
    let mut prev = ScaleFactors::default();
    for (band, value) in prev.long.iter_mut().enumerate().take(6) {
        *value = (band as u8) + 1;
    }
    let mut si = SideInfo::default();
    si.scfsi[0][0] = true; // reuse group 0 (bands 0..6)
    si.granules[1][0] = GranuleSideInfo {
        scalefac_compress: 0,
        ..Default::default()
    };

    // scalefac_compress 0 → (0,0): no bits read for the non-reused bands.
    let mut pos = 0;
    let sf = decode(&[0u8; 4], &mut pos, &hdr(), &si, 1, 0, Some(&prev));
    assert_eq!(&sf.long[0..6], &[1, 2, 3, 4, 5, 6]);
    assert_eq!(pos, 0, "reused + zero-length bands read no bits");
}
