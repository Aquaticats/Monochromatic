//! What:
//!     Sidecar tests for `powers.rs`:
//!     check the precomputed power tables against
//!     the deterministic `dpowf` reference on every exponent and every level.
//! Why:
//!     They live beside the source so the shipped file keeps only the tables and lookups,
//!     and a change to a table entry fails here on every machine.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { exp2_16, low, power, four_thirds } from './powers.ts';
//! ```

use super::*;

/// What:
///     Checks `exp2_16(n)` bit for bit against `2.dpowf(n / 16)` for exponents around the
///     range the decoder uses,
///     so the table of sixteenths matches the reference on every target.
/// Why:
///     A last-bit mismatch in a band gain would make the decoded song differ between machines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const n of range(-4096, 4097)) {
///   expect(bits(exp2_16(n))).toBe(bits(dpowf(2, n / 16)));
/// }
/// ```
#[test]
fn exp2_16_is_dpowf() {
    for n in -4096..=4096 {
        let want = 2f64.dpowf(f64::from(n) / 16.0);
        assert_eq!(exp2_16(n).to_bits(), want.to_bits(), "2^({n}/16)");
    }
}

/// What:
///     Walks every level (and two past the last valid one) through `power` and compares
///     to the reference `level^(4/3)` computation.
/// Why:
///     Huffman codes can ask for any level up to 8206,
///     including the lazy high tables,
///     and a wrong entry changes a coeffient and the sound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (let level = 0; level <= LEVELS + 1; level++) {
///   expect(bits(power(low(), level))).toBe(bits(four_thirds(level)));
/// }
/// ```
#[test]
fn both_level_tables_are_the_power_law() {
    for level in 0..LEVELS + 2 {
        let want = four_thirds(level).to_bits();
        assert_eq!(power(low(), level as u32).to_bits(), want, "level {level}");
    }
}
