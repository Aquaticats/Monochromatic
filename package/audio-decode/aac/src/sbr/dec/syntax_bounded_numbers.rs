//! Conversions for counts and positions that the bitstream bounds.

/// A syntax-bounded count or position (envelope borders <= 38,
/// band and
/// envelope counts <= 64,
/// bit budgets within one frame) as `i64`.
#[allow(
    clippy::cast_possible_wrap,
    reason = "syntax-bounded values are far below 2^63"
)]
pub(super) const fn sx64(v: usize) -> i64 {
    return v as i64;
}

/// A syntax-bounded count or position as `i32` (see [`sx64`]).
#[allow(
    clippy::cast_possible_wrap,
    clippy::cast_possible_truncation,
    reason = "syntax-bounded values are far below 2^31"
)]
pub(super) const fn sx32(v: usize) -> i32 {
    return v as i32;
}

/// A value the caller has made non-negative,
/// as `usize`.
#[allow(
    clippy::cast_sign_loss,
    clippy::cast_possible_truncation,
    reason = "callers clamp or check `v >= 0`; magnitudes are syntax-bounded"
)]
pub(super) const fn ux(v: i64) -> usize {
    return v as usize;
}
