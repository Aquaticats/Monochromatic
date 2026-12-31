use super::{
    Layer,
    Layer12Header,
    Layer12Mode,
};
use crate::header::MpegVersion;

#[test]
fn header_parses_layer2_and_sizes_frames() {
    // MPEG-1 Layer II, 192 kbps, 44.1 kHz, stereo, no CRC (sox's default).
    let h = Layer12Header::parse([0xFF, 0xFD, 0xA0, 0x04]).expect("fixture MPEG-1 Layer II header");
    assert_eq!(h.layer, Layer::II);
    assert_eq!(h.version, MpegVersion::V1);
    assert_eq!(h.bitrate_kbps, 192);
    assert_eq!(h.sample_rate, 44100);
    assert_eq!(h.mode, Layer12Mode::Stereo);
    assert!(!h.crc_protected);
    assert_eq!(h.frame_size(), Some(626)); // 144 * 192000 / 44100
    assert_eq!(h.samples_per_frame(), 1152);
    // MPEG-1 Layer I, 384 kbps, 44.1 kHz, padded: (12*384000/44100 + 1) * 4.
    let layer1 =
        Layer12Header::parse([0xFF, 0xFF, 0xC2, 0x00]).expect("fixture MPEG-1 Layer I header");
    assert_eq!(layer1.layer, Layer::I);
    assert_eq!(layer1.frame_size(), Some((104 + 1) * 4));
    assert_eq!(layer1.samples_per_frame(), 384);
    // MPEG-2 Layer II, 24 kHz, 96 kbps: 144 * 96000 / 24000 = 576.
    let layer2 =
        Layer12Header::parse([0xFF, 0xF5, 0xA4, 0xC0]).expect("fixture MPEG-2 Layer II header");
    assert_eq!(
        (layer2.version, layer2.sample_rate),
        (MpegVersion::V2, 24000)
    );
    assert_eq!(layer2.frame_size(), Some(576));
    assert_eq!(layer2.channels(), 1);
    // Layer III and the reserved layer are not ours; reserved fields fail.
    assert!(Layer12Header::parse([0xFF, 0xFB, 0x90, 0x00]).is_err());
    assert!(Layer12Header::parse([0xFF, 0xF9, 0x90, 0x00]).is_err());
    assert!(Layer12Header::parse([0xFF, 0xFD, 0xF0, 0x00]).is_err());
    assert!(Layer12Header::parse([0xFF, 0xFD, 0x0C, 0x00]).is_err());
    // Free format: no table size.
    let free_format =
        Layer12Header::parse([0xFF, 0xFD, 0x00, 0x00]).expect("fixture free-format header");
    assert!(free_format.is_free_format() && free_format.frame_size().is_none());
}
