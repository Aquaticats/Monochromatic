//! What:
//!     The unit tests for the terrain's half-float packing,
//!     in the sidecar file `terrain_tests.rs`.
//! Why:
//!     They check that `half_float` keeps the heights the terrain shading reads
//!     to within the tolerance the 16-bit format allows.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // A test file run only by the test runner.
//! ```

/// What:
///     The glob `*` brings in `half_float` from `terrain.rs`.
/// Why:
///     The test calls that encoder directly and compares its bits against the values it started with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as terrain from './terrain.ts';
/// ```
use super::*;

/// What:
///     `half_floats_round_trip` encodes several terrain heights to their 16-bit half-float form
///     and decodes the bits back to 32-bit floats.
/// Why:
///     The shadow map stores heights as half floats,
///     so the round trip must stay within its precision.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('half floats round trip', () => { });
/// ```
#[test]
fn half_floats_round_trip() {
    for v in [0.0, 0.5, 1.0, 4.0, 63.97, 90.25] {
        let b = half_float(v) as u32;
        let e = (b >> 10) as i32;
        let back = if b == 0 { 0.0 } else { (1.0 + (b & 1023) as f32 / 1024.0) * f32::from_bits(((e - 15 + 127) as u32) << 23) };
        assert!((back - v).abs() < 0.07, "{v} became {back}");
    }
}
