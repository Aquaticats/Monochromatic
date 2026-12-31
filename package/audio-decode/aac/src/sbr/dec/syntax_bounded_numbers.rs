//! What:
//!     Three small conversions between Rust's unsigned index type `usize`
//!     and the signed types `i64` and `i32` that SBR's bitstream arithmetic uses.
//!     SBR reads counts and positions from a bitstream whose syntax keeps them small:
//!     envelope time borders stay at or below 38 slots,
//!     band and envelope counts stay at or below 64,
//!     and a frame's bit budget stays within one AAC frame.
//!     Rust refuses a plain cast between signed and unsigned integer types only inside
//!     `clippy` lints (`cast_possible_wrap`,
//!     `cast_possible_truncation`,
//!     `cast_sign_loss`);
//!     each function below turns that lint off locally with a written reason.
//! Why:
//!     The standard writes time positions and band counts as signed integers
//!     (because differences between them can be negative),
//!     while Rust arrays are indexed with `usize`;
//!     keeping the three casts in named functions puts the bound argument in one place
//!     instead of repeating lint suppressions at every call site.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const sx64 = (v: number): number => v; // counts stay far below 2^53
//! const sx32 = (v: number): number => v;
//! const ux = (v: number): number => v;
//! ```

/// What:
///     `sx64` converts a syntax-bounded count or position from `usize` to `i64`,
///     a signed 64-bit integer (siblings `i32`,
///     `u32` and `usize`).
///     `usize` is the unsigned machine-width integer Rust uses for array lengths and indices;
///     `i64` is chosen because the grid arithmetic subtracts borders and checks for negative results,
///     which an unsigned type cannot represent.
///     `const fn` marks a function the compiler can also run at compile time;
///     here the body is a single cast.
/// Why:
///     `read_grid` builds new time borders by subtracting from a trailing border
///     and rejects any border that goes negative;
///     the signed type makes that sign check meaningful.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sx64(v: number): number {
///   return v;
/// }
/// ```
#[allow(
    clippy::cast_possible_wrap,
    reason = "syntax-bounded values are far below 2^63"
)]
pub(super) const fn sx64(v: usize) -> i64 {
    // What:     `v as i64` is an explicit cast: it reinterprets the unsigned machine-width
    //           value as a signed 64-bit integer. `return` hands the result back.
    // Why:      The grid arithmetic needs a signed value to represent negative borders.
    // Gotcha:   In Rust `as` between integer types can silently wrap or truncate a value that
    //           does not fit; the values here are bounded by the bitstream syntax below 2^63.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return v;
    // ```
    return v as i64;
}

/// What:
///     `sx32` converts a syntax-bounded count or position from `usize` to `i32`,
///     a signed 32-bit integer.
///     `i32` is used where the stored field in `SbrChannel` is `i32`
///     (envelope index `e_a`,
///     for example),
///     so no field type changes;
///     the siblings `i64` and `u32` were not chosen because those fields are already `i32`.
/// Why:
///     A few fields on the channel state hold small signed numbers,
///     and this function is the one place their cast is allowed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sx32(v: number): number {
///   return v;
/// }
/// ```
#[allow(
    clippy::cast_possible_wrap,
    clippy::cast_possible_truncation,
    reason = "syntax-bounded values are far below 2^31"
)]
pub(super) const fn sx32(v: usize) -> i32 {
    // What:     `v as i32` casts the unsigned index to a 32-bit signed integer and returns it.
    // Why:      The channel fields this fills are declared `i32`.
    // Gotcha:   `as` truncates to 32 bits; the lint below acknowledges the bound is safe.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return v;
    // ```
    return v as i32;
}

/// What:
///     `ux` converts a signed 64-bit integer to the unsigned index type `usize`,
///     for a value the caller has already made non-negative (by `max(0)` or a sign check).
///     `usize` is the type every Rust slice index uses;
///     the siblings `u32` and `i64` would need another cast at the array.
/// Why:
///     Time borders live in signed `i64` while `read_grid` loops need array indices;
///     this function concentrates the sign-loss cast at one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ux(v: number): number {
///   return v;
/// }
/// ```
#[allow(
    clippy::cast_sign_loss,
    clippy::cast_possible_truncation,
    reason = "callers clamp or check `v >= 0`; magnitudes are syntax-bounded"
)]
pub(super) const fn ux(v: i64) -> usize {
    // What:     `v as usize` casts the signed value to the unsigned index and returns it.
    // Why:      Array indexing below needs `usize`.
    // Gotcha:   `as` maps a negative `i64` to a huge `usize` instead of failing;
    //           every caller in this module clamps or checks `v >= 0` first.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return v;
    // ```
    return v as usize;
}
