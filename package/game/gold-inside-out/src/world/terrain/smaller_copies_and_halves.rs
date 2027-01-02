//! The mip counts and averaging helpers that build the smaller texture copies.
//!
//! What:
//!     `HEIGHT_MIPS` and `MAP_MIPS`,
//!     the `Halve` function type,
//!     the `smaller` packer,
//!     the `half_plain` and `half_colour` averagers,
//!     and `half_float` for 16-bit heights.
//! Why:
//!     Each map texture has a chain of smaller copies,
//!     and these functions build that chain by averaging four neighbouring samples at a time.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // export HEIGHT_MIPS, MAP_MIPS, smaller, halfPlain, halfColour, halfFloat
//! ```

/// What:
///     `super::land_types_and_measures::*` brings the shared land names used here into scope:
///     `Patch`,
///     the packed texture patch record,
///     and `Tex`,
///     the enum of map textures.
/// Why:
///     `smaller` builds one `Patch` per mip level for the texture named by `Tex`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Patch, Tex } from './land_types_and_measures';
/// ```
use super::land_types_and_measures::*;
/// What:
///     `Same` is the trait that gives `f32` the deterministic `power` of this game.
/// Why:
///     `half_colour` converts colour channels to and from linear light with `power`,
///     and the conversion must give the same bytes on every computer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Deterministic Math.pow wrappers from '../maths'.
/// ```
use crate::maths::Same;

/// Mip levels of the height texture that the ray march uses.
pub const HEIGHT_MIPS: usize = 7;

/// Sizes of the normal,
/// colour and shade pictures:
/// each is half the one before,
/// averaged,
/// so land far away does not sparkle.
pub const MAP_MIPS: usize = 5;

/// Four neighbours as one.
type Halve = fn([[u8; 4]; 4]) -> [u8; 4];

/// Pack a picture and its smaller copies.
#[allow(clippy::too_many_arguments)]
pub(super) fn smaller(tex: Tex, x: usize, y: usize, mut w: usize, mut h: usize, mut data: Vec<u8>, halve: Halve, out: &mut Vec<Patch>) {
    for mip in 0..MAP_MIPS {
        let next = if mip + 1 < MAP_MIPS {
            let at = |sample_col: usize, sample_row: usize| -> [u8; 4] { return data[(sample_row * w + sample_col) * 4..][..4].try_into().expect("four bytes are one colour sample") };
            let mut next = Vec::with_capacity(data.len() / 4);
            for half_row in 0..h / 2 {
                for half_col in 0..w / 2 {
                    let (col, row) = (half_col * 2, half_row * 2);
                    next.extend_from_slice(&halve([at(col, row), at(col + 1, row), at(col, row + 1), at(col + 1, row + 1)]));
                }
            }
            next
        } else {
            Vec::new()
        };
        out.push(Patch { tex, mip: mip as u32, x: (x >> mip) as u32, y: (y >> mip) as u32, w: w as u32, h: h as u32, data });
        (w, h, data) = (w / 2, h / 2, next);
    }
}

/// What:
///     `half_plain` averages the four RGBA bytes `p` of a 2 by 2 texel block by
///     adding each channel and dividing by four with rounding.
/// Why:
///     Normal and height patches have no special colour space,
///     so their smaller copies use a plain average.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function halfPlain(p: number[][]): number[] { return [0, 1, 2, 3].map(c => ((p[0][c] + p[1][c] + p[2][c] + p[3][c] + 2) / 4) | 0); }
/// ```
pub(super) fn half_plain(p: [[u8; 4]; 4]) -> [u8; 4] {
    return std::array::from_fn(|c| return ((p[0][c] as u16 + p[1][c] as u16 + p[2][c] as u16 + p[3][c] as u16 + 2) / 4) as u8)
}

/// Colours average as light does.
/// The fourth number says how much a spot glows in its own colour,
/// so it is averaged by the light it gives.
pub(super) fn half_colour(p: [[u8; 4]; 4]) -> [u8; 4] {
    if p[0] == p[1] && p[0] == p[2] && p[0] == p[3] {
        return p[0];
    }
    /// What:
    ///     `TABLES` is a lazily built pair of lookup tables:
    ///     screen bytes to linear light in 256 entries,
    ///     and linear light back to screen bytes in 4096 entries.
    /// Why:
    ///     Colour averaging uses these conversions for every colour sample,
    ///     and building the tables once avoids repeating the `power` calls.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const TABLES = lazy(() => [toLinearTable, toScreenTable]);
    /// ```
    static TABLES: std::sync::LazyLock<([f32; 256], [u8; 4096])> = std::sync::LazyLock::new(|| {
        let light = |v: f32| if v <= 0.04045 { return v / 12.92 } else { return ((v + 0.055) / 1.055).power(2.4) };
        let code = |v: f32| if v <= 0.0031308 { return v * 12.92 } else { return 1.055 * v.power(1.0 / 2.4) - 0.055 };
        return (std::array::from_fn(|i| return light(i as f32 / 255.0)), std::array::from_fn(|i| return (code(i as f32 / 4095.0) * 255.0 + 0.5) as u8))
    });
    let (light, code) = &*TABLES;
    let mut sum = [0.0f32; 3];
    let (mut glow, mut all) = (0.0, 0.0);
    for q in p {
        let mut l = 0.0;
        for c in 0..3 {
            let v = light[q[c] as usize];
            sum[c] += v;
            l += v;
        }
        all += l;
        glow += l * q[3] as f32;
    }
    let c = |v: f32| return code[(v * 0.25 * 4095.0 + 0.5) as usize];
    return [c(sum[0]), c(sum[1]), c(sum[2]), if all > 0.0 { (glow / all + 0.5) as u8 } else { 0 }]
}

/// 16-bit float for a plain,
/// non-negative number.
pub fn half_float(v: f32) -> u16 {
    if v < 6.2e-5 {
        return 0;
    }
    let b = v.to_bits();
    let e = ((b >> 23) & 255) as i32 - 127 + 15;
    return ((e as u32) << 10 | ((b >> 13) & 1023)) as u16
}
