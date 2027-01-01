// What:     Unit tests for `playback_math.rs`, pulled in by
//           `#[cfg(test)] #[path = "playback_math_tests.rs"] mod tests;` at
//           the bottom of `playback_math.rs`. Compiles only under
//           `cargo nextest run` / `cargo test`; reaches the module items
//           (including private ones) via `use super::*` because this file is
//           the `tests` CHILD of playback_math.
// Why:      Keep the tests beside the code without inflating
//           `playback_math.rs` or its max-lines budget (sibling
//           `*_tests.rs` files are exempt from the linter).

// What:     `use super::*;` imports everything from the parent module into the
//           test scope. `super` means "one level up".
// Why:      Tests need `process_sample` and `frames_to_secs`.
use super::*;

// What:     `fn approx_eq(a: f32, b: f32) -> bool` test helper: true when two
//           floats sit within a tiny tolerance of each other.
// Why:      Float math is not bit-exact, and a direct `==` on floats is both
//           fragile and flagged by clippy; compare distances instead.
fn approx_eq(
    a: f32,
    b: f32,
) -> bool {
    // What:     `const TOLERANCE: f32 = 1e-6;`. Largest allowed difference;
    //           `1e-6` is scientific notation for 0.000001.
    // Why:      Far below any audible difference, loose enough for f32 rounding.
    const TOLERANCE: f32 = 1e-6;
    // What:     `(a - b).abs() < TOLERANCE`. Subtract, take the magnitude with
    //           `.abs()`, then compare with `<`. Tail expression -> return.
    // Why:      Distance-based equality avoids the float `==` trap.
    return (a - b).abs() < TOLERANCE;
}

// What:     `#[test]` marks the next function as a test case.
// Why:      `cargo test` discovers and runs it.
#[test]
fn process_sample_applies_gain_then_clamps() {
    // What:     `assert!(approx_eq(process_sample(0.0, 1.0), 0.0));`. `assert!(cond)`
    //           panics (failing the test) when `cond` is false.
    // Why:      Silence in must stay silence out, whatever the gain.
    assert!(approx_eq(process_sample(0.0, 1.0), 0.0));

    // What:     unity gain passes a below-range sample through unchanged.
    // Why:      No clamp when within range.
    assert!(approx_eq(process_sample(0.5, 1.0), 0.5));

    // What:     the gain multiplies the sample (0.8 * 0.5 = 0.4).
    // Why:      Prove the combined gain is applied.
    assert!(approx_eq(process_sample(0.8, 0.5), 0.4));

    // What:     a result above 1.0 (1.5 * 1.0) is clamped to exactly 1.0.
    // Why:      The clamp backstops anything that would exceed full scale.
    assert!(approx_eq(process_sample(1.5, 1.0), 1.0));
    // What:     a result below -1.0 (-2.0 * 1.0) is clamped to exactly -1.0.
    // Why:      Clamp is symmetric.
    assert!(approx_eq(process_sample(-2.0, 1.0), -1.0));
}

// What:     `#[test]` marks the next function as a test case.
// Why:      `cargo test` discovers and runs it.
#[test]
fn frames_to_secs_divides_by_rate_and_guards_an_unknown_rate() {
    // What:     `assert_eq!(frames_to_secs(96_000, 48_000), 2.0);`. Two seconds of frames at 48 kHz.
    // Why:      A known rate converts frames to seconds by division.
    assert_eq!(frames_to_secs(96_000, 48_000), 2.0);
    // What:     `assert_eq!(frames_to_secs(48_000, 0), 0.0);`. A zero rate returns zero seconds.
    // Why:      An unknown rate must not divide by zero.
    assert_eq!(frames_to_secs(48_000, 0), 0.0);
}
