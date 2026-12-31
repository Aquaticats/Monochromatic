//! What:
//!     Sidecar test for `dmath/mod.rs`:
//!     hash every deterministic maths function over a grid
//!     and compare against the hash recorded from the original `libm` 0.2.16 results.
//! Why:
//!     The hash is the machine-independent proof that every function gives the same last bit on every target;
//!     keeping the test beside the module lets it reach private functions.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import * as math from './mod.ts';
//! ```

use super::*;

/// What:
///     Hashes `dcos`,
///     `dsin`,
///     `dexp`,
///     `sinh`,
///     `asinh`,
///     `dpowf`,
///     `atanf` and `log2f` over a grid of positive and negative inputs and checks the combined 64-bit hash.
/// Why:
///     One changed constant or rounding step in any copied function changes some bit on the grid and turns this red,
///     which is how a platform difference or an edit is caught.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let hash = 0xcbf29ce484222325n;
/// for (let i = -4000; i < 4000; i++) { hash = mix(hash, bits(eval(i * 0.037))); }
/// expect(hash).toBe(0x2286e7ab8a04c774n);
/// ```
#[test]
fn every_function_gives_the_pinned_bits() {
    // What:     `hash` starts at the FNV-1a 64-bit offset basis and `add` mixes each
    //           resulting bit pattern into it with the FNV prime (XOR then multiply).
    //           The closure captures `hash` mutably; this test-only line is not linted,
    //           and the mutation is what the loop needs.
    // Why:      A single 64-bit hash over thousands of outputs catches any one-bit drift
    //           without storing a huge expected table.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let hash = 0xcbf29ce484222325n;
    // const add = (bits: bigint) => hash = (hash ^ bits) * 0x0100000001b3n;
    // ```
    let mut hash = 0xcbf2_9ce4_8422_2325_u64;
    let mut add = |bits: u64| hash = (hash ^ bits).wrapping_mul(0x0100_0000_01b3);
    // What:     The loop walks integer `i` from -4000 to 3999, forms a double
    //           `x = i * 0.037` and its single-precision neighbor `y = x as f32`,
    //           then hashes every function's bits in both widths.
    // Why:      The grid covers small, medium and negative angles and magnitudes so every
    //           branch of argument reduction and special-case handling contributes bits.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let i = -4000; i < 4000; i++) { ... }
    // ```
    for i in -4000..4000_i32 {
        // What:     `f64::from(i)` turns the loop counter into a double, `* 0.037` scales it;
        //           `as f32` narrows a copy for the single-precision functions.
        // Why:      The grid spacing and range are those recorded in the upstream pinned test.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const x = i * 0.037;
        // const y = Math.fround(x);
        // ```
        let x = f64::from(i) * 0.037;
        let y = x as f32;
        // What:     Each array lists one function result from `dmath` in order; `.to_bits()`
        //           gives the raw `u64` or `u32` bits that `add` mixes in.
        // Why:      Hashing bits rather than rounded decimals detects the last-bit differences
        //           this module exists to prevent.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const v of [dcos(x), dsin(x), dexp(x), sinh(x), asinh(x)]) add(bits64(v));
        // ```
        for v in [x.dcos(), x.dsin(), x.dexp(), sinh(x), asinh(x)] {
            add(v.to_bits());
        }
        // What:     The second group hashes `|x|^0.75`, `|x|^(4/3)` and `2^x` in f64.
        // Why:      Those are the power shapes the encoder and tables use, at positive bases.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const v of [dpowf(abs(x), 0.75), dpowf(abs(x), 4/3), dpowf(2, x)]) add(bits64(v));
        // ```
        for v in [x.abs().dpowf(0.75), x.abs().dpowf(4.0 / 3.0), 2.0.dpowf(x)] {
            add(v.to_bits());
        }
        // What:     The third group hashes the f32 functions `dcos`, `dsin`, `dexp`, `atanf`
        //           and `log2f(|y|)`, widening each 32-bit result to `u64` before mixing.
        // Why:      The `f32` code paths are part of the original library and the pinned test.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const v of [dcos(y), dsin(y), dexp(y), atanf(y), log2f(abs(y))]) add(BigInt(bits32(v)));
        // ```
        for v in [y.dcos(), y.dsin(), y.dexp(), atanf(y), log2f(y.abs())] {
            add(u64::from(v.to_bits()));
        }
        // What:     The last group hashes `|y|^-0.8` and `10^(y/10)` as single-precision powers.
        // Why:      These cover the f32 power algorithm's negative exponent and non-unit base paths.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const v of [dpowf(abs(y), -0.8), dpowf(10, y / 10)]) add(BigInt(bits32(v)));
        // ```
        for v in [y.abs().dpowf(-0.8), 10f32.dpowf(y / 10.0)] {
            add(u64::from(v.to_bits()));
        }
    }
    // What:     `assert_eq!` compares the final hash with the recorded constant and prints
    //           the actual value in hex if they differ.
    // Why:      This is the whole verdict of the pinned-bits test: equal means every function
    //           still rounds like libm 0.2.16 on this target.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(hash).toBe(0x2286e7ab8a04c774n);
    // ```
    assert_eq!(hash, 0x2286_e7ab_8a04_c774, "{hash:#018x}");
}
