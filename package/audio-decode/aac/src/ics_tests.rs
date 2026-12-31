//! What:
//!     The unit tests for `src/ics.rs`,
//!     in their own sidecar file.
//! Why:
//!     The linter asks tests to live in a sidecar so the source file stays the decoder code alone.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { describe, expect, it } from 'vitest';
//! describe('ics', () => { /* tests */ });
//! ```
/// What:
///     `use super::*` imports every public name of the file into the test module.
/// Why:
///      The tests call the items exactly as the decoder does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as module from './module.ts';
/// ```
use super::*;

/// What:
///     Parses a long-only `ics_info` with 49 bands at 44.1 kHz and checks every derived field.
/// Why:
///     It pins the field order and the long-window band count before the parser is trusted by any stream.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('parses only long', () => { /* 0x0C 0x40 */ });
/// ```
#[test]
fn parses_only_long() {
    // ics_reserved(0) ws(00=OnlyLong) shape(0) max_sfb(49=110001) pred(0)
    // bits: 0 00 0 110001 0 → 0000 1100 010. = 0x0C 0x40
    let mut r = BitReader::new(&[0x0C, 0x40]);
    let info = parse_ics_info(&mut r, 4).expect("fixture ICS parses");
    assert_eq!(info.window_sequence, WindowSequence::OnlyLong);
    assert!(!info.window_shape_kbd);
    assert_eq!(info.max_sfb, 49);
    assert_eq!(info.num_windows, 1);
    assert_eq!(info.num_window_groups, 1);
    assert_eq!(info.window_group_length, vec![1]);
    assert_eq!(info.num_swb, 49); // 44.1 kHz long
}

/// What:
///     Parses eight short windows with all seven grouping bits set,
///     which must produce one group of length 8.
/// Why:
///     The all-grouped case is the simplest short layout and checks the
///     bit order and the 48 kHz short band count of 14.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('parses eight short all grouped', () => { /* 0x5D 0xFE */ });
/// ```
#[test]
fn parses_eight_short_all_grouped() {
    // ics_reserved(0) ws(10=EightShort) shape(1=KBD) max_sfb(13=1101)
    // sfg(1111111 → one group of 8)
    // bits: 0 10 1 1101 1111111 → 0101 1101 1111 111. = 0x5D 0xFE
    let mut r = BitReader::new(&[0x5D, 0xFE]);
    let info = parse_ics_info(&mut r, 3).expect("fixture ICS parses");
    assert_eq!(info.window_sequence, WindowSequence::EightShort);
    assert!(info.window_shape_kbd);
    assert_eq!(info.max_sfb, 13);
    assert_eq!(info.num_windows, 8);
    assert_eq!(info.num_window_groups, 1);
    assert_eq!(info.window_group_length, vec![8]);
    assert_eq!(info.num_swb, 14); // 48 kHz short
}

/// What:
///     Parses a grouping pattern of alternating bits and checks that the
///     group lengths sum to eight and match the group count.
/// Why:
///     Mixed grouping is where a wrong bit order or a dropped restart shows up.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('parses eight short split groups', () => { /* 0x40 0x54 */ });
/// ```
#[test]
fn parses_eight_short_split_groups() {
    // sfg = 0b0101010 → bits decide grouping: produces several groups.
    // ics_reserved(0) ws(10) shape(0) max_sfb(0000) sfg(0101010)
    // bits: 0 10 0 0000 0101010 → 0100 0000  0101 0100 = 0x40 0x54
    let mut r = BitReader::new(&[0x40, 0x54]);
    let info = parse_ics_info(&mut r, 3).expect("fixture ICS parses");
    assert_eq!(info.num_windows, 8);
    // 0,1,0,1,0,1,0 grouping bits → groups: [1,2,2,2,1] (sum 8).
    assert_eq!(
        info.window_group_length
            .iter()
            .map(|&x| return x as usize)
            .sum::<usize>(),
        8
    );
    assert_eq!(info.num_window_groups, info.window_group_length.len());
}

/// What:
///     Parses a long `ics_info` whose predictor bit is set and expects the typed unsupported error.
/// Why:
///     A non-LC stream must fail with a clear error rather than reading the prediction payload as scalefactor bits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('rejects prediction', () => { /* 0x00 0x20 */ });
/// ```
#[test]
fn rejects_prediction() {
    // OnlyLong with predictor_data_present=1 → unsupported (non-LC).
    // 0 00 0 000000 1 → 0000 0000  0010 0000 = 0x00 0x20
    let mut r = BitReader::new(&[0x00, 0x20]);
    assert!(parse_ics_info(&mut r, 4).is_err());
}
