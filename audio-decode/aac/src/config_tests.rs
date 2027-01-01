//! What:
//!     The unit tests for `src/config.rs`,
//!     in their own sidecar file.
//! Why:
//!     The linter asks tests to live in a sidecar so the source file stays the decoder code alone.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { describe, expect, it } from 'vitest';
//! describe('config', () => { /* tests */ });
//! ```
use super::*;

#[test]
fn plain_lc_stereo_44100() {
    let c = parse(&[0x12, 0x10]).expect("fixture config parses");
    assert_eq!(
        (c.object_type, c.sample_rate, c.channel_config),
        (2, 44100, 2)
    );
    assert_eq!(c.frame_length, 1024);
    assert!(!c.sbr && !c.ps);
}

/// The real HE-AAC v2 config from the FATE `CT_DecoderCheck` corpus
/// (`eb 8a 08 00`):
/// AOT 29,
/// CORE 22050 Hz,
/// mono,
/// extension 44100 Hz,
/// core AOT 2.
/// The previous parser read 44100 as the output and halved it to
/// 11025 for the core — and then parsed the `GASpecificConfig` 4 bits early.
#[test]
fn hierarchical_ps_core_rate_comes_first() {
    let c = parse(&[0xEB, 0x8A, 0x08, 0x00]).expect("fixture config parses");
    assert_eq!(c.object_type, aot::AAC_LC);
    assert_eq!(c.sample_rate, 22050);
    assert_eq!(c.ext_sample_rate, 44100);
    assert_eq!(c.channel_config, 1);
    assert!(c.sbr && c.ps);
    assert_eq!(c.frame_length, 1024);
}

/// The 960-sample-frame LC config from FATE `al04sf_48`.
#[test]
fn frame_length_flag_selects_960() {
    // AOT 2, sf 3 (48000), cc 1, frameLengthFlag 1, 0, 0 → 00010 0011 0001 100
    let c = parse(&[0b0001_0001, 0b1000_1100]).expect("fixture config parses");
    assert_eq!(c.sample_rate, 48000);
    assert_eq!(c.frame_length, 960);
}

/// A PCE inside the config (channelConfiguration 0) — FATE `al07_96`.
#[test]
fn pce_in_config_al07() {
    let c = parse(&[
        0x10, 0x00, 0x04, 0x08, 0x05, 0x02, 0x01, 0x08, 0x80, 0x00, 0x00,
    ])
    .expect("fixture config parses");
    assert_eq!(c.channel_config, 0);
    let p = c.pce.as_ref().expect("fixture config carries a PCE");
    assert_eq!(c.channels(), 6, "{p:?}");
    assert_eq!(c.sample_rate, 96000);
}

#[test]
fn non_standard_rate_maps_to_nearest_table() {
    assert_eq!(sf_index_for_any_rate(44100), 4);
    assert_eq!(sf_index_for_any_rate(50000), 3);
    assert_eq!(sf_index_for_any_rate(9000), 11);
}
