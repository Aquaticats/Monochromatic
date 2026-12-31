//! What:
//!     The unit tests for `src/tables.rs`,
//!     in their own sidecar file.
//! Why:
//!     The linter asks tests to live in a sidecar so the source file stays the decoder code alone.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { describe, expect, it } from 'vitest';
//! describe('tables', () => { /* tests */ });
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
///     Checks every spectral book and the scalefactor book against the entry count the standard fixes for it,
///     prefix freedom and a Kraft sum of exactly one.
/// Why:
///     A mistyped codeword can still decode without panicking,
///     so only a structural check catches a corrupted table before it changes the sound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('codebooks are structurally valid', () => { /* checks */ });
/// ```
#[test]
fn codebooks_are_structurally_valid() {
    // What:     `expected` lists the fixed entry count of spectral codebooks 1 through 11; `i + 1` shifts past the empty ZERO book.
    // Why:      A table with a missing row would still be prefix-free, so the count check catches a dropped codeword.
    // In TS you'd write (pseudocode):
    // ```ts
    // const expected = [81, 81, 81, 81, 81, 81, 64, 64, 169, 169, 289];
    // ```
    let expected = [81, 81, 81, 81, 81, 81, 64, 64, 169, 169, 289];
    for (i, &count) in expected.iter().enumerate() {
        // What:     `&` borrows the static book at `i + 1` without copying it; the index skips codebook 0.
        // Why:      Every check below only reads the book.
        // In TS you'd write (pseudocode):
        // ```ts
        // const book = SPECTRAL_BOOKS[i + 1];
        // ```
        let book = &SPECTRAL_BOOKS[i + 1];
        assert_eq!(book.count(), count, "cb{} count", i + 1);
        assert!(book.is_prefix_free(), "cb{} prefix-free", i + 1);
        // The 11 spectral books are complete codes.
        assert!(
            (book.kraft_sum() - 1.0).abs() < 1e-9,
            "cb{} kraft = {}",
            i + 1,
            book.kraft_sum()
        );
    }
    // What:     The scalefactor book is fixed at 121 entries and must satisfy the same prefix and Kraft checks.
    // Why:      Its differences drive every band's scale, so a broken table fails silently in the same way as a spectral one.
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(SCALEFACTOR_BOOK.size).toBe(121);
    // ```
    assert_eq!(SCALEFACTOR_BOOK.count(), 121);
    assert!(SCALEFACTOR_BOOK.is_prefix_free());
    assert!((SCALEFACTOR_BOOK.kraft_sum() - 1.0).abs() < 1e-9);
}
