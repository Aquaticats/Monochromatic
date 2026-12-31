//! What:
//!     Tests for the Layer I and II frame header parser:
//!     known 4-byte headers for MPEG-1 Layer I,
//!     MPEG-1 Layer II,
//!     MPEG-2 Layer II and free format,
//!     checking fields,
//!     frame size and samples-per-frame,
//!     plus the reserved-field rejections.
//! Why:
//!     A header parse error shifts every later bit or computes the wrong frame size;
//!     these fixtures pin the bit-field extraction and the size formulas.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // describe('frame_header', () => { it('parses headers and sizes frames', ...); });
//! ```

/// What:
///     `Layer`,
///     `Layer12Header` and `Layer12Mode` are the types under test from the parent module:
///     the layer enum,
///     the parsed header and the channel mode enum.
/// Why:
///     The test constructs headers through `Layer12Header::parse` and compares their fields
///     with these variants.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { Layer, Layer12Header, Layer12Mode } from './frame_header.ts';
/// ```
use super::{
    Layer,
    Layer12Header,
    Layer12Mode,
};

/// What:
///     `MpegVersion` is the shared version enum from the crate's header module (`V1`,
///     `V2`,
///     `V2_5`).
/// Why:
///     The test checks that a parsed MPEG-1 header reports `V1` and an MPEG-2 header reports `V2`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { MpegVersion } from '../header.ts';
/// ```
use crate::header::MpegVersion;

/// What:
///     `header_parses_layer2_and_sizes_frames` feeds five fixture headers to `Layer12Header::parse`:
///     MPEG-1 Layer II 192 kbps 44.1 kHz stereo (frame size 626,
///     1,152 samples),
///     MPEG-1 Layer I 384 kbps 44.1 kHz padded (size 420,
///     384 samples),
///     MPEG-2 Layer II 24 kHz 96 kbps mono (size 576),
///     a free-format header (no table size),
///     and four headers that must be rejected.
///     Each `.expect` panics with the fixture name if parsing fails.
/// Why:
///     The test locks the header bit layout,
///     both frame-size formulas,
///     the version sample-rate
///     division and the rejection of Layer III and reserved fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('header parses layer2 and sizes frames', () => {
///   expect(parse([0xff, 0xfd, 0xa0, 0x04]).frameSize()).toBe(626);
///   // ... Layer I, MPEG-2 and rejections
/// });
/// ```
#[test]
fn header_parses_layer2_and_sizes_frames() {
    // What: `Layer12Header::parse([0xFF, 0xFD, 0xA0, 0x04])` parses the five fixture headers below;
    // in this block the four bytes are an MPEG-1 Layer II 192 kbps 44.1 kHz stereo header without CRC.
    // `.expect(...)` unwraps the `Result` and panics with the message if parsing fails.
    // Why: The assertions check that every field and the computed frame size 626 match the format.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const h = parse([0xff, 0xfd, 0xa0, 0x04]);
    // ```
    // MPEG-1 Layer II, 192 kbps, 44.1 kHz, stereo, no CRC (sox's default).
    let h = Layer12Header::parse([0xFF, 0xFD, 0xA0, 0x04]).expect("fixture MPEG-1 Layer II header");
    // What: These assertions compare the parsed layer, version, bitrate, sample rate, mode and CRC flag
    // with the header's encoded values, and the frame size with `144 * 192000 / 44100 = 626`
    // and the samples-per-frame with 1,152.
    // Why: A wrong bit shift or size formula would fail one of these values.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(h.layer).toBe(Layer.II); expect(h.frameSize()).toBe(626);
    // ```
    assert_eq!(h.layer, Layer::II);
    assert_eq!(h.version, MpegVersion::V1);
    assert_eq!(h.bitrate_kbps, 192);
    assert_eq!(h.sample_rate, 44100);
    assert_eq!(h.mode, Layer12Mode::Stereo);
    assert!(!h.crc_protected);
    assert_eq!(h.frame_size(), Some(626)); // 144 * 192000 / 44100
    assert_eq!(h.samples_per_frame(), 1152);
    // What: `Layer12Header::parse([0xFF, 0xFF, 0xC2, 0x00])` is an MPEG-1 Layer I 384 kbps 44.1 kHz
    // padded header; its size is `(12 * 384000 / 44100 + 1) * 4 = (104 + 1) * 4 = 420`.
    // Why: This checks the Layer I formula and that the padding bit adds one 4-byte slot.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const layer1 = parse([0xff, 0xff, 0xc2, 0x00]);
    // ```
    // MPEG-1 Layer I, 384 kbps, 44.1 kHz, padded: (12*384000/44100 + 1) * 4.
    let layer1 =
        Layer12Header::parse([0xFF, 0xFF, 0xC2, 0x00]).expect("fixture MPEG-1 Layer I header");
    // What: These assertions check the layer is `Layer::I`, frame size `(104 + 1) * 4` and
    // samples per frame 384.
    // Why: Layer I has 12 slots of synthesis rather than Layer II's 36.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(layer1.layer).toBe(Layer.I); expect(layer1.frameSize()).toBe(420);
    // ```
    assert_eq!(layer1.layer, Layer::I);
    assert_eq!(layer1.frame_size(), Some((104 + 1) * 4));
    assert_eq!(layer1.samples_per_frame(), 384);
    // What: `Layer12Header::parse([0xFF, 0xF5, 0xA4, 0xC0])` is an MPEG-2 Layer II 24 kHz 96 kbps mono
    // header; its frame size is `144 * 96000 / 24000 = 576` and `channels()` is 1.
    // Why: This checks the MPEG-2 half-rate sample-rate division and mono channel mapping.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const layer2 = parse([0xff, 0xf5, 0xa4, 0xc0]);
    // ```
    // MPEG-2 Layer II, 24 kHz, 96 kbps: 144 * 96000 / 24000 = 576.
    let layer2 =
        Layer12Header::parse([0xFF, 0xF5, 0xA4, 0xC0]).expect("fixture MPEG-2 Layer II header");
    // What: This compares the parsed `(version, sample_rate)` tuple with `(MpegVersion::V2, 24000)`,
    // checks frame size 576 and mono channel count 1.
    // Why: A wrong version-to-rate divisor would give 48 kHz instead of 24 kHz.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect([layer2.version, layer2.sampleRate]).toEqual([MpegVersion.V2, 24000]);
    // ```
    assert_eq!(
        (layer2.version, layer2.sample_rate),
        (MpegVersion::V2, 24000)
    );
    assert_eq!(layer2.frame_size(), Some(576));
    assert_eq!(layer2.channels(), 1);
    // What: These four `Layer12Header::parse(...).is_err()` assertions pass headers for Layer III
    // (0xFB), the reserved layer (0xF9), reserved bitrate index 15 (0xF0) and reserved sample-rate
    // index 3 (0x0C); each must fail.
    // Why: Accepting any of them would let a non-Layer-I/II frame or a zero-rate header reach the readers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const bad of [[0xff, 0xfb, 0x90, 0], [0xff, 0xf9, 0x90, 0], [0xff, 0xfd, 0xf0, 0], [0xff, 0xfd, 0x0c, 0]])
    //   expect(() => parse(bad)).toThrow();
    // ```
    // Layer III and the reserved layer are not ours; reserved fields fail.
    assert!(Layer12Header::parse([0xFF, 0xFB, 0x90, 0x00]).is_err());
    assert!(Layer12Header::parse([0xFF, 0xF9, 0x90, 0x00]).is_err());
    assert!(Layer12Header::parse([0xFF, 0xFD, 0xF0, 0x00]).is_err());
    assert!(Layer12Header::parse([0xFF, 0xFD, 0x0C, 0x00]).is_err());
    // What: `Layer12Header::parse([0xFF, 0xFD, 0x00, 0x00])` is a free-format header (bitrate index 0);
    // the assertion checks `is_free_format()` is true and `frame_size()` is `None`.
    // Why: Free format has no table frame size;
    // `package/audio-decode/core-rust/src/elementary_packet.rs` needs `Some` and leaves free-format
    // frames unclaimed instead.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const freeFormat = parse([0xff, 0xfd, 0x00, 0x00]);
    // expect(freeFormat.isFreeFormat() && freeFormat.frameSize() === null).toBe(true);
    // ```
    // Free format: no table size.
    let free_format =
        Layer12Header::parse([0xFF, 0xFD, 0x00, 0x00]).expect("fixture free-format header");
    assert!(free_format.is_free_format() && free_format.frame_size().is_none());
}
