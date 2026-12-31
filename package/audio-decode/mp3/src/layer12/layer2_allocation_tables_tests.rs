//! What:
//!     Tests for the Layer II allocation-table choice and the shape of the five tables:
//!     a set of `(bitrate, channels, sample rate, lsf)` cases that must select a known table,
//!     and a check that every table's coded rows have the allocation class list length its
//!     field width implies.
//! Why:
//!     A wrong table selection or a short row shifts the entire frame's bit reading;
//!     these tests pin both the selection branches and the row invariants.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // describe('layer2_allocation_tables', () => { it('selects the ISO table', ...); });
//! ```

/// What:
///     `ALLOC_TABLES` is the static array of the five Layer II allocation tables and
///     `select_table` is the function under test that chooses its index.
/// Why:
///     The test calls `select_table` on the cases and inspects each table's `sblimit` and row lists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { ALLOC_TABLES, selectTable } from './layer2_allocation_tables.ts';
/// ```
use super::{
    ALLOC_TABLES,
    select_table,
};

/// What:
///     `table_selection_matches_iso` checks nine selector cases against ISO/IEC 11172-3:
///     192 kbps stereo 44.1 kHz picks table 1 (96 kbps/channel),
///     128 kbps stereo 44.1 kHz table 0 (64/ch),
///     64 kbps stereo 44.1 kHz table 2 (32/ch),
///     64 kbps stereo 32 kHz table 3,
///     48 kbps mono 32 kHz table 3,
///     256 kbps stereo 48 kHz table 0,
///     160 kbps mono 44.1 kHz table 1,
///     96 kbps mono 48 kHz table 0,
///     and any LSF case (here 32 kbps stereo 24 kHz) table 4.
///     It then checks each table's `sblimit` is `[27, 30, 8, 12, 30]`
///     and each coded row's `classes` length equals `2^nbal - 1`.
/// Why:
///     The test locks every selector branch and verifies that every allocation row matches its
///     field width,
///     so a class lookup can never read past its row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('table selection matches ISO', () => {
///   expect(selectTable(192, 2, 44100, false)).toBe(1);
///   // ... other cases, then row-length invariant
/// });
/// ```
#[test]
fn table_selection_matches_iso() {
    // What: These nine `assert_eq!` calls compare the selector result with the expected table index
    // for the noted bitrate, channel count, sample rate and LSF flag; the comments give kbps per channel.
    // Why: Each branch of the 56..=80, >= 96, <= 48 and 48/32 kHz rules is exercised once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(selectTable(192, 2, 44100, false)).toBe(1); // and the other eight cases
    // ```
    // (kbps, channels, rate) -> table
    assert_eq!(select_table(192, 2, 44100, false), 1); // 96/ch
    assert_eq!(select_table(128, 2, 44100, false), 0); // 64/ch
    assert_eq!(select_table(64, 2, 44100, false), 2); // 32/ch
    assert_eq!(select_table(64, 2, 32000, false), 3);
    assert_eq!(select_table(48, 1, 32000, false), 3);
    assert_eq!(select_table(256, 2, 48000, false), 0); // 128/ch at 48k
    assert_eq!(select_table(160, 1, 44100, false), 1);
    assert_eq!(select_table(96, 1, 48000, false), 0);
    assert_eq!(select_table(32, 2, 24000, true), 4);
    // What: `ALLOC_TABLES.iter().zip([27, 30, 8, 12, 30])` pairs each table with its expected sblimit;
    // the inner loop checks every coded row's `classes.len()` equals `(1 << nbal) - 1`.
    // `1 << r.nbal` builds 2^nbal for widths 2, 3 and 4, and subtracting 1 gives the count of
    // nonzero allocation values that fit (one per nonzero field pattern).
    // Why: A row short of that length would make a valid allocation value look like "no class"
    // or index out of bounds when a frame uses it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [t, want] of zip(ALLOC_TABLES, [27, 30, 8, 12, 30])) {
    //   expect(t.sblimit).toBe(want);
    //   for (const r of t.rows.slice(0, t.sblimit)) expect(r.classes.length).toBe((1 << r.nbal) - 1);
    // }
    // ```
    for (t, want) in ALLOC_TABLES.iter().zip([27, 30, 8, 12, 30]) {
        assert_eq!(t.sblimit, want);
        for r in &t.rows[..t.sblimit] {
            assert_eq!(r.classes.len(), (1 << r.nbal) - 1);
        }
    }
}
