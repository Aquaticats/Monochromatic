//! What:
//! Unit tests of the `du` size text:
//! block counts round up to the next block,
//! binary human sizes use the suffix and decimal GNU `du` prints,
//! and decimal human sizes use the decimal suffixes.
//! Why:
//! The values in the table were captured from `du (GNU coreutils) 9.12` in the
//! `search-shadow-test` container on 2026-12-16 and kept in
//! `doc/du-total-from-the-filesystem.md`;
//! a changed rounding rule would make this crate's line differ from the tool it replaces.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // size-text.unit.test.ts
//! describe('formatSize', () => { ... });
//! ```

/// Imports the enum and the formatter under test.
use super::{
    OutputMode,
    format_size,
};

/// What:
/// `const CAPTURED_BINARY_HUMAN: &[(u64, &str)]` is byte counts and the `du -h` text captured for each.
/// Why:
/// Each row is a boundary of GNU `du`'s rounding:
/// below a unit,
/// one decimal,
/// ten and up,
/// and promotion at the
/// rounded boundary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CAPTURED_BINARY_HUMAN: [number, string][] = [[0, '0'], [1024, '1.0K'], ...];
/// ```
const CAPTURED_BINARY_HUMAN: &[(u64, &str)] = &[
    (0, "0"),
    (1, "1"),
    (999, "999"),
    (1023, "1023"),
    (1024, "1.0K"),
    (1025, "1.1K"),
    (1536, "1.5K"),
    (10240, "10K"),
    (102400, "100K"),
    (1048575, "1.0M"),
    (1048576, "1.0M"),
    (1048577, "1.1M"),
    (1572864, "1.5M"),
    (10485760, "10M"),
    (1073741823, "1.0G"),
    (1073741824, "1.0G"),
    (1099511627776, "1.0T"),
];

/// What:
/// `const CAPTURED_DECIMAL_HUMAN: &[(u64, &str)]` is byte counts and the `du --si` text captured for each.
/// Why:
/// `--si` uses base 1000 and a lower-case `k`,
/// as the same capture shows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CAPTURED_DECIMAL_HUMAN: [number, string][] = [[1000, '1.0k'], ...];
/// ```
const CAPTURED_DECIMAL_HUMAN: &[(u64, &str)] = &[
    (1000, "1.0k"),
    (1024, "1.1k"),
    (1536, "1.6k"),
    (9999, "10k"),
    (10000, "10k"),
    (99999, "100k"),
    (100000, "100k"),
    (1500000, "1.5M"),
];

/// The binary human sizes match the captured GNU `du -h` lines.
#[test]
fn binary_human_sizes_match_the_capture() {
    let mode: OutputMode = OutputMode::Human {
        base: 1024,
    };
    for (bytes, expected) in CAPTURED_BINARY_HUMAN {
        let actual: String = format_size(*bytes, &mode);
        assert_eq!(actual, *expected, "{bytes} bytes");
    }
}

/// The decimal human sizes match the captured GNU `du --si` lines.
#[test]
fn decimal_human_sizes_match_the_capture() {
    let mode: OutputMode = OutputMode::Human {
        base: 1000,
    };
    for (bytes, expected) in CAPTURED_DECIMAL_HUMAN {
        let actual: String = format_size(*bytes, &mode);
        assert_eq!(actual, *expected, "{bytes} bytes");
    }
}

/// Block output rounds one byte past a boundary up to the next block.
#[test]
fn block_output_rounds_up() {
    let thousand_twenty_four: OutputMode = OutputMode::Blocks {
        bytes_per_block: 1024,
    };
    assert_eq!(format_size(0, &thousand_twenty_four), "0");
    assert_eq!(format_size(1, &thousand_twenty_four), "1");
    assert_eq!(format_size(1024, &thousand_twenty_four), "1");
    assert_eq!(format_size(1025, &thousand_twenty_four), "2");

    let single_bytes: OutputMode = OutputMode::Blocks {
        bytes_per_block: 1,
    };
    assert_eq!(format_size(1025, &single_bytes), "1025");
}
