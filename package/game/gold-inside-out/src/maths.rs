//! Curves and angles that come out the same on every computer.
//!
//! What:
//!     The trait `Same` and its implementation for `f32`,
//!     with one method for every maths function the game needs.
//! Why:
//!     The rules must give the same numbers on every machine,
//!     so they call these wrappers instead of the processor's own functions.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Deterministic copies of Math.sin, Math.cos, Math.tan, Math.atan, Math.atan2,
//! // Math.exp and Math.pow that do not depend on the platform.
//! ```
//!
//! The system's own `sin`,
//! `exp` and so on may differ in the last digit from one machine to the next.
//! The rules of the game must not,
//! so they use these,
//! which are built into the program.
//! `tests/repeat.rs` checks that the rules use nothing else.
/// What:
///     `bevy::math::ops` is a module of Bevy's maths crate that re-exports floating-point functions:
///     `sin`,
///     `cos`,
///     `tan`,
///     `atan`,
///     `atan2`,
///     `exp` and `powf`.
///     With Bevy's `libm` feature enabled,
///     each one calls the `libm` library,
///     whose last bit is specified the same on every processor.
/// Why:
///     The game enables the `libm` feature in its `Cargo.toml`,
///     and these functions are the only way its rules reach a sine or a power.
///     Calling `f32::sin` directly would use the system maths library
///     and could differ between machines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { sin, cos, tan, atan, atan2, exp, powf } from 'libm';
/// ```
use bevy::math::ops;

/// What:
///     `trait Same` is a Rust trait,
///     which is Rust's version of a TypeScript `interface` for behaviour:
///     it lists methods that a type can promise to have.
///     `: Copy` after the name is a supertrait bound:
///     every type that implements `Same` must also be `Copy`,
///     meaning its values are duplicated bit for bit on assignment,
///     the way a TypeScript `number` is passed by value,
///     instead of being moved and left unusable.
///     The methods take `self` by value,
///     so each call consumes a copy of the number.
/// Why:
///     The rules call `sine`,
///     `expo` and the rest on plain `f32` values through this trait,
///     and a test scans the sources to confirm that they use these methods and no other maths functions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface Same {
///   sine(): number;
///   cosine(): number;
///   tangent(): number;
///   arctan(): number;
///   arctan2(x: number): number;
///   expo(): number;
///   power(n: number): number;
/// }
/// ```
pub trait Same: Copy {
    /// What:
    ///     `fn sine(self) -> f32` is a method that takes its receiver by value
    ///     (`self` is the number it is called on),
    ///     and returns the sine of that angle in radians.
    ///     `f32` is the 32-bit floating-point type,
    ///     a sibling of `f64` (which has more precision and twice the size),
    ///     and of the integer types `i32` and `u32`.
    /// Why:
    ///     The game's angles are `f32` values,
    ///     and every rule asks for their sine through this name so the deterministic implementation is used.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function sine(self: number): number; // sine of an angle in radians
    /// ```
    fn sine(self) -> f32;
    /// The cosine of the angle in radians.
    fn cosine(self) -> f32;
    /// The tangent of the angle in radians.
    fn tangent(self) -> f32;
    /// The arctangent of the number in radians.
    fn arctan(self) -> f32;
    /// Angle of the point (x,
    /// self).
    fn arctan2(self, x: f32) -> f32;
    /// e raised to this power,
    /// the exponential function.
    fn expo(self) -> f32;
    /// This number raised to the power `n`.
    fn power(self, n: f32) -> f32;
}
/// What:
///     `impl Same for f32` is a trait implementation:
///     it says that the type `f32` has every method listed by `Same`,
///     and gives the body of each one.
///     Each body forwards the call to the matching function of `bevy::math::ops`.
/// Why:
///     Code written against `Same` works on `f32`,
///     and the forwarding keeps every angle and power on the deterministic `libm` versions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class F32 implements Same {
///   sine() { return libm.sin(this); }
///   // ...the same forwarding for the other six methods...
/// }
/// ```
impl Same for f32 {
    /// What:
    ///     `ops::sin(self)` calls the function `sin` inside the module `ops`.
    ///     The `::` is Rust's path separator,
    ///     like `.` in a TypeScript namespace import.
    ///     `self` is the `f32` this method was called on;
    ///     it is copied into the call because `f32` is `Copy`.
    /// Why:
    ///     `ops::sin` reaches `libm`'s sine,
    ///     whose result is the same on every computer.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function sine(self: number): number { return libm.sin(self); }
    /// ```
    fn sine(self) -> f32 {
        return ops::sin(self)
    }
    /// The cosine through `ops::cos`.
    fn cosine(self) -> f32 {
        return ops::cos(self)
    }
    /// The tangent through `ops::tan`.
    fn tangent(self) -> f32 {
        return ops::tan(self)
    }
    /// The arctangent through `ops::atan`.
    fn arctan(self) -> f32 {
        return ops::atan(self)
    }
    /// The angle of the point `(x, self)` through `ops::atan2`.
    fn arctan2(self, x: f32) -> f32 {
        return ops::atan2(self, x)
    }
    /// e raised to this power through `ops::exp`.
    fn expo(self) -> f32 {
        return ops::exp(self)
    }
    /// This number raised to `n` through `ops::powf`.
    fn power(self, n: f32) -> f32 {
        return ops::powf(self, n)
    }
}
