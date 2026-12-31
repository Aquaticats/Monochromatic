// Monochromatic: compile encoder-only math for the upstream pinned-bits test only.
//! Maths functions that give the same bits on every platform.
//!
//! `f64::powf`,
//! `cos` and the rest call the platform's maths library,
//! and those
//! disagree in the last bit.
//! An encoder turns such a difference into different
//! decisions,
//! and so into a different file.
//! These are plain Rust instead:
//! only
//! IEEE 754 operations that every target rounds the same way.
//!
//! The functions are copied from the Rust project's `libm` crate,
//! version 0.2.16
//! (<https://github.com/rust-lang/compiler-builtins>),
//! which ported them from
//! musl and FreeBSD's msun.
//! They live here so that the crate has no runtime
//! dependency and no `libm` update can change its output.
//! `LICENSE-libm.txt` is
//! their licence;
//! each file keeps its own notice.
//!
//! Changed from the original:
//! the tests and the x87 paths are gone,
//! table
//! lookups are always bounds checked,
//! and `sin` and `cos` do not reduce
//! arguments beyond about 1.6 million (f64) or 4.2e8 (f32).

/// Floating-point flags are not used here;
/// this only keeps the evaluation.
macro_rules! force_eval {
    ($e:expr) => {
        std::hint::black_box($e)
    };
}

macro_rules! i {
    ($array:expr, $index:expr) => {
        $array[$index]
    };
}

#[cfg(test)]
mod asinh;
#[cfg(test)]
mod atanf;
mod cos;
#[cfg(test)]
mod cosf;
#[cfg(test)]
mod exp;
#[cfg(test)]
mod expf;
#[cfg(test)]
mod expm1;
mod k_cos;
#[cfg(test)]
mod k_cosf;
mod k_sin;
#[cfg(test)]
mod k_sinf;
#[cfg(test)]
mod log;
#[cfg(test)]
mod log1p;
#[cfg(test)]
mod log2f;
mod pow;
#[cfg(test)]
mod powf;
mod rem_pio2;
#[cfg(test)]
mod rem_pio2f;
mod sin;
#[cfg(test)]
mod sinf;
#[cfg(test)]
mod sinh;

use self::{
    cos::cos,
    k_cos::k_cos,
    k_sin::k_sin,
    pow::pow,
    rem_pio2::rem_pio2,
    sin::sin,
};
// The upstream pinned-bits test exercises the complete original math library.
#[cfg(test)]
use self::{
    asinh::asinh,
    atanf::atanf,
    cosf::cosf,
    exp::exp,
    expf::expf,
    expm1::expm1,
    k_cosf::k_cosf,
    k_sinf::k_sinf,
    log::log,
    log1p::log1p,
    log2f::log2f,
    powf::powf,
    rem_pio2f::rem_pio2f,
    sinf::sinf,
    sinh::sinh,
};

/// The functions wanted in both widths,
/// as methods.
pub(crate) trait Det {
    fn dpowf(
        self,
        y: Self,
    ) -> Self;
    #[cfg(test)]
    fn dexp(self) -> Self;
    fn dcos(self) -> Self;
    fn dsin(self) -> Self;
}

macro_rules! det {
    ($t:ty, $pow:ident, $exp:ident, $cos:ident, $sin:ident) => {
        impl Det for $t {
            fn dpowf(
                self,
                y: $t,
            ) -> $t {
                return $pow(self, y);
            }
            #[cfg(test)]
            fn dexp(self) -> $t {
                return $exp(self);
            }
            fn dcos(self) -> $t {
                return $cos(self);
            }
            fn dsin(self) -> $t {
                return $sin(self);
            }
        }
    };
}

det!(f64, pow, exp, cos, sin);
#[cfg(test)]
det!(f32, powf, expf, cosf, sinf);

/// `sin` or `cos` of an argument too large to reduce here.
/// The codec only takes
/// them of table angles,
/// none above a few thousand.
fn out_of_range() -> (i32, f64, f64) {
    debug_assert!(false, "sin/cos argument out of range");
    return (0, f64::NAN, f64::NAN);
}

// Square root, absolute value: exact on every IEEE 754 target.
fn sqrt(x: f64) -> f64 {
    return x.sqrt();
}
#[cfg(test)]
fn sqrtf(x: f32) -> f32 {
    return x.sqrt();
}
fn fabs(x: f64) -> f64 {
    return x.abs();
}
#[cfg(test)]
fn fabsf(x: f32) -> f32 {
    return x.abs();
}

/// `x * 2^n`,
/// rounded once.
fn scalbn(
    mut x: f64,
    mut n: i32,
) -> f64 {
    let top = f64::from_bits(0x7fe0_0000_0000_0000); // 2^1023
    let low = f64::from_bits(0x0360_0000_0000_0000); // 2^-1022 * 2^53
    for _ in 0..2 {
        if n > 1023 {
            x *= top;
            n -= 1023;
        } else if n < -1022 {
            x *= low;
            n += 1022 - 53;
        }
    }
    return x * f64::from_bits(((0x3ff + n.clamp(-1022, 1023)) as u64) << 52);
}

/// `x * 2^n`,
/// rounded once.
#[cfg(test)]
fn scalbnf(
    mut x: f32,
    mut n: i32,
) -> f32 {
    let top = f32::from_bits(0x7f00_0000); // 2^127
    let low = f32::from_bits(0x0c80_0000); // 2^-126 * 2^24
    for _ in 0..2 {
        if n > 127 {
            x *= top;
            n -= 127;
        } else if n < -126 {
            x *= low;
            n += 126 - 24;
        }
    }
    return x * f32::from_bits(((0x7f + n.clamp(-126, 127)) as u32) << 23);
}

/// `exp(x) / 2` for `x` at or above `log(f64::MAX)`.
#[cfg(test)]
fn expo2(x: f64) -> f64 {
    const K: i32 = 2043;
    let kln2 = f64::from_bits(0x4096_2066_151a_dd8b);
    let scale = f64::from_bits(((0x3ff + K / 2) as u64) << 52);
    return exp(x - kln2) * scale * scale;
}

fn get_high_word(x: f64) -> u32 {
    return (x.to_bits() >> 32) as u32;
}
fn with_set_high_word(
    f: f64,
    hi: u32,
) -> f64 {
    return f64::from_bits((f.to_bits() & 0xffff_ffff) | (u64::from(hi) << 32));
}
fn with_set_low_word(
    f: f64,
    lo: u32,
) -> f64 {
    return f64::from_bits((f.to_bits() & !0xffff_ffff) | u64::from(lo));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every function over a grid,
    /// down to the last bit:
    /// the hash is of the
    /// original `libm` 0.2.16's results,
    /// and has to hold on every target.
    #[test]
    fn every_function_gives_the_pinned_bits() {
        let mut hash = 0xcbf2_9ce4_8422_2325_u64;
        let mut add = |bits: u64| hash = (hash ^ bits).wrapping_mul(0x0100_0000_01b3);
        for i in -4000..4000_i32 {
            let x = f64::from(i) * 0.037;
            let y = x as f32;
            for v in [x.dcos(), x.dsin(), x.dexp(), sinh(x), asinh(x)] {
                add(v.to_bits());
            }
            for v in [x.abs().dpowf(0.75), x.abs().dpowf(4.0 / 3.0), 2.0.dpowf(x)] {
                add(v.to_bits());
            }
            for v in [y.dcos(), y.dsin(), y.dexp(), atanf(y), log2f(y.abs())] {
                add(u64::from(v.to_bits()));
            }
            for v in [y.abs().dpowf(-0.8), 10f32.dpowf(y / 10.0)] {
                add(u64::from(v.to_bits()));
            }
        }
        assert_eq!(hash, 0x2286_e7ab_8a04_c774, "{hash:#018x}");
    }
}
