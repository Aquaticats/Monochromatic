//! OKLCH color math:
//! sRGB conversion,
//! gamut mapping,
//! WCAG contrast and mixing.
//!
//! What:
//! every color the theme derives (D108) is moved in OKLCH (lightness,
//! chroma,
//! hue) and converted back to 8-bit sRGB here,
//! so no role is ever computed by mixing sRGB channels,
//! HSV or HSL.
//! Why:
//! the theme module (`src/lib.rs`) needs one pure,
//! unit-testable home for the color space,
//! so each app only ever receives finished sRGB values.
//! Gamut handling:
//! a requested lightness,
//! chroma and hue that sRGB cannot show keeps its lightness and hue,
//! and the chroma is reduced by binary search until it fits (`gamut_map`).
//! Per-channel clipping is never used,
//! because it shifts the hue.

/// What:
///      `const GAMUT_TOLERANCE: f64 = 1e-6;`.
/// `f64` is the 64-bit float,
/// TypeScript's `number`;
/// the siblings are `f32`
///  (32-bit,
/// too coarse for the 30-step chroma search) and the integer types.
/// Why:
///       Linear channel values a hair outside `0..=1` from float rounding still count as inside the gamut,
/// so achromatic colors do not fail the test by a rounding error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GAMUT_TOLERANCE = 1e-6;
/// ```
pub const GAMUT_TOLERANCE: f64 = 1e-6;

/// What:
///      `const CHROMA_SEARCH_STEPS: u32 = 32;`.
/// `u32` is an unsigned 32-bit integer;
/// siblings are `usize`,
/// `u8`,
/// `i32`.
/// Why:
///       Each step halves the chroma interval,
/// so 32 steps pin the in-gamut chroma far below one 8-bit step;
///           `u32` because the count is small and only a `for` range bound uses it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CHROMA_SEARCH_STEPS = 32;
/// ```
pub const CHROMA_SEARCH_STEPS: u32 = 32;

/// What:
///      `pub struct Srgb8 { red, green, blue }`:
/// one opaque display color as three `u8` channels.
/// `u8` is an unsigned 8-bit integer (0 to 255);
/// siblings are `u16`,
/// `f32`.
/// Why:
///       Each app and every contrast check use exactly these quantized values,
/// so a ratio that holds here holds on screen;
/// `Copy` lets the value be passed by value like a TypeScript number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Srgb8 = { red: number; green: number; blue: number };
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
pub struct Srgb8 {
    /// Red channel,
    /// 0 to 255.
    pub red: u8,
    /// Green channel,
    /// 0 to 255.
    pub green: u8,
    /// Blue channel,
    /// 0 to 255.
    pub blue: u8,
}

/// What:
///      `pub struct SrgbUnit { red, green, blue }`:
/// one opaque sRGB color with each encoded channel in `0..=1` and no quantization.
/// `f64` is the 64-bit float;
/// siblings are a quantized `Srgb8` and `f32`,
/// too coarse for the color math.
/// Why:
///       A Compose color keeps float channels,
/// so an adapter can convert it to OKLCH and back without an 8-bit round trip;
/// `Copy` lets the value be passed by value like a TypeScript number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SrgbUnit = { red: number; green: number; blue: number };
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SrgbUnit {
    /// Encoded red channel,
    /// 0 to 1.
    pub red: f64,
    /// Encoded green channel,
    /// 0 to 1.
    pub green: f64,
    /// Encoded blue channel,
    /// 0 to 1.
    pub blue: f64,
}

/// What:
///      `pub struct Oklch { lightness, chroma, hue }`:
/// a color in cylindrical OKLab.
/// `lightness` is 0 (black) to 1
///  (white),
/// `chroma` is the distance from gray (0 to about 0.4),
/// and `hue` is the angle in degrees,
/// 0 up to 360.
/// Why:
///       Moving one of the three leaves the other two alone,
/// which is what D108 asks every derivation to do.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Oklch = { lightness: number; chroma: number; hue: number };
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Oklch {
    /// Perceptual lightness,
    /// 0 to 1.
    pub lightness: f64,
    /// Distance from the gray axis,
    /// never negative.
    pub chroma: f64,
    /// Hue angle in degrees,
    /// 0 up to 360.
    pub hue: f64,
}

/// What:
///      `pub fn wrap_hue(degrees: f64) -> f64`:
/// folds an angle into the half-open range `0..360`.
/// Why:
///       Hue is circular,
/// and a negative or larger angle must land in the same turn before it reaches a derived color.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const remainder = degrees % 360; return remainder < 0 ? remainder + 360 : remainder;
/// ```
pub fn wrap_hue(degrees: f64) -> f64 {
    // The remainder keeps the dividend's sign in Rust, so a negative angle gets one full turn back.
    let remainder: f64 = degrees % 360.0;
    if remainder < 0.0 {
        return remainder + 360.0;
    }
    return remainder;
}

/// What:
///      `fn srgb_decode_unit(encoded: f64) -> f64`:
/// the sRGB transfer curve from an encoded channel in `0..=1` to linear light.
/// Why:
///       OKLab is defined on linear light,
/// so every conversion from a stored or unquantized color starts here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return encoded <= 0.04045 ? encoded / 12.92 : ((encoded + 0.055) / 1.055) ** 2.4;
/// ```
fn srgb_decode_unit(encoded: f64) -> f64 {
    if encoded <= 0.04045 {
        return encoded / 12.92;
    }
    return ((encoded + 0.055) / 1.055).powf(2.4);
}

/// What:
///      `fn srgb_decode(channel: u8) -> f64`:
/// the sRGB transfer curve from an encoded 8-bit channel to linear light.
/// Why:
///       OKLab is defined on linear light,
/// so every conversion from a stored color starts here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const c = channel / 255;
/// return c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;
/// ```
fn srgb_decode(channel: u8) -> f64 {
    // The 8-bit channel is scaled into the unit interval by the unquantized transfer curve.
    return srgb_decode_unit(f64::from(channel) / 255.0);
}

/// What:
///      `fn srgb_encode_unit(linear: f64) -> f64`:
/// the inverse transfer curve,
/// clamped to `0..=1` and left unquantized.
/// Why:
///       An app that keeps float color channels encodes without an 8-bit rounding step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const c = Math.min(1, Math.max(0, linear));
/// return c <= 0.0031308 ? c * 12.92 : 1.055 * c ** (1 / 2.4) - 0.055;
/// ```
fn srgb_encode_unit(linear: f64) -> f64 {
    // Clamping keeps every linear channel within the transfer curve's valid range.
    let clamped: f64 = linear.clamp(0.0, 1.0);
    if clamped <= 0.003_130_8 {
        return clamped * 12.92;
    }
    return 1.055 * clamped.powf(1.0 / 2.4) - 0.055;
}

/// What:
///      `fn quantize_srgb_unit(level: f64) -> u8`:
/// turns one encoded channel in `0..=1` into the nearest 8-bit step.
/// Why:
///       The players' roles are 8-bit colors,
/// and rounding (not truncating) keeps the error within half a step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return Math.round(level * 255);
/// ```
fn quantize_srgb_unit(level: f64) -> u8 {
    // `as u8` truncates, and the value is already within 0.0 to 255.0 after the rounding.
    return (level * 255.0).round() as u8;
}

/// What:
///      `pub fn srgb_unit_to_oklch(color: SrgbUnit) -> Oklch`:
/// reads an unquantized sRGB color as OKLCH.
/// Why:
///       A platform adapter that holds float color channels needs the same OKLCH conversion without first quantizing to 8 bits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const r = srgbDecode(color.red), g = srgbDecode(color.green), b = srgbDecode(color.blue);
/// const l = Math.cbrt(0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b); // and m, s likewise
/// // then L, a, b from l, m, s, and chroma = hypot(a, b), hue = wrapHue(atan2(b, a) in degrees)
/// ```
pub fn srgb_unit_to_oklch(color: SrgbUnit) -> Oklch {
    // The encoded channels are linearized before the OKLab cone responses are taken.
    let red: f64 = srgb_decode_unit(color.red);
    let green: f64 = srgb_decode_unit(color.green);
    let blue: f64 = srgb_decode_unit(color.blue);
    let cone_l: f64 =
        (0.412_221_470_8 * red + 0.536_332_536_3 * green + 0.051_445_992_9 * blue).cbrt();
    let cone_m: f64 =
        (0.211_903_498_2 * red + 0.680_699_545_1 * green + 0.107_396_956_6 * blue).cbrt();
    let cone_s: f64 =
        (0.088_302_461_9 * red + 0.281_718_837_6 * green + 0.629_978_700_5 * blue).cbrt();
    let lightness: f64 =
        0.210_454_255_3 * cone_l + 0.793_617_785_0 * cone_m - 0.004_072_046_8 * cone_s;
    let axis_a: f64 =
        1.977_998_495_1 * cone_l - 2.428_592_205_0 * cone_m + 0.450_593_709_9 * cone_s;
    let axis_b: f64 =
        0.025_904_037_1 * cone_l + 0.782_771_766_2 * cone_m - 0.808_675_766_0 * cone_s;
    return Oklch {
        lightness,
        chroma: axis_a.hypot(axis_b),
        hue: wrap_hue(axis_b.atan2(axis_a).to_degrees()),
    };
}

/// What:
///      `pub fn srgb_to_oklch(color: Srgb8) -> Oklch`:
/// reads a stored color as OKLCH.
/// A color whose three channels are equal has chroma exactly 0 (and hue 0,
/// which carries no meaning without chroma).
/// Why:
///       The system accent arrives as sRGB and every derivation starts from its lightness,
/// chroma and hue.
/// The matrix constants are rounded to ten digits,
/// so an equal-channel color would otherwise read a chroma of about 4e-8 with an arbitrary hue;
/// D118 treats "all channels equal" as "no chroma at all",
/// and a derived color built from such a read must stay exactly gray.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lch = srgbUnitToOklch({ red: color.red / 255, green: color.green / 255, blue: color.blue / 255 });
/// return color.red === color.green && color.green === color.blue ? { ...lch, chroma: 0, hue: 0 } : lch;
/// ```
pub fn srgb_to_oklch(color: Srgb8) -> Oklch {
    // The 8-bit channels are scaled to the unit interval before the shared OKLCH conversion.
    let converted: Oklch = srgb_unit_to_oklch(SrgbUnit {
        red: f64::from(color.red) / 255.0,
        green: f64::from(color.green) / 255.0,
        blue: f64::from(color.blue) / 255.0,
    });
    if color.red == color.green && color.green == color.blue {
        return Oklch {
            lightness: converted.lightness,
            chroma: 0.0,
            hue: 0.0,
        };
    }
    return converted;
}

/// What:
///      `pub fn oklch_to_linear(color: Oklch) -> [f64; 3]`:
/// converts to linear-light red,
/// green and blue WITHOUT clamping;
/// a channel below 0 or above 1 means the color is outside sRGB.
/// `[f64; 3]` is a fixed-length array.
/// Why:
///       The gamut test and the chroma search read the unclamped channels.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const a = chroma * Math.cos(hueRadians), b = chroma * Math.sin(hueRadians);
/// const l = (L + 0.3963377774 * a + 0.2158037573 * b) ** 3; // and m, s likewise
/// return [4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s, /* green, blue */];
/// ```
pub fn oklch_to_linear(color: Oklch) -> [f64; 3] {
    let hue_radians: f64 = color.hue.to_radians();
    let axis_a: f64 = color.chroma * hue_radians.cos();
    let axis_b: f64 = color.chroma * hue_radians.sin();
    let cone_l: f64 =
        (color.lightness + 0.396_337_777_4 * axis_a + 0.215_803_757_3 * axis_b).powi(3);
    let cone_m: f64 =
        (color.lightness - 0.105_561_345_8 * axis_a - 0.063_854_172_8 * axis_b).powi(3);
    let cone_s: f64 =
        (color.lightness - 0.089_484_177_5 * axis_a - 1.291_485_548_0 * axis_b).powi(3);
    return [
        4.076_741_662_1 * cone_l - 3.307_711_591_3 * cone_m + 0.230_969_929_2 * cone_s,
        -1.268_438_004_6 * cone_l + 2.609_757_401_1 * cone_m - 0.341_319_396_5 * cone_s,
        -0.004_196_086_3 * cone_l - 0.703_418_614_7 * cone_m + 1.707_614_701_0 * cone_s,
    ];
}

/// What:
///      `pub fn is_in_gamut(color: Oklch) -> bool`:
/// true when sRGB can show the color without clamping.
/// Why:
///       The chroma search stops at the largest chroma for which this holds,
/// and tests use it to prove the result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return oklchToLinear(color).every(c => c >= -TOL && c <= 1 + TOL);
/// ```
pub fn is_in_gamut(color: Oklch) -> bool {
    let channels: [f64; 3] = oklch_to_linear(color);
    for channel in channels {
        if !(-GAMUT_TOLERANCE..=1.0 + GAMUT_TOLERANCE).contains(&channel) {
            return false;
        }
    }
    return true;
}

/// What:
///      `pub fn gamut_map(color: Oklch) -> Oklch`:
/// returns the same lightness and hue with the largest chroma,
/// up to the requested one,
/// that sRGB can show.
/// Why:
///       Chroma reduction at constant lightness and hue keeps the role's brightness and tint direction;
/// clipping each channel would shift the hue.
/// Lightness at or past the ends is pure white or black (chroma 0).
/// Gotcha:
///       Binary search assumes the in-gamut chroma set is an interval from 0,
/// which holds for sRGB at a fixed lightness and hue because the gamut is convex.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (L >= 1) return { L: 1, C: 0, H }; if (L <= 0) return { L: 0, C: 0, H };
/// if (isInGamut(color)) return color;
/// let lo = 0, hi = chroma;
/// for (let i = 0; i < 32; i++) { const mid = (lo + hi) / 2; isInGamut({ ...color, chroma: mid }) ? (lo = mid) : (hi = mid); }
/// return { ...color, chroma: lo };
/// ```
pub fn gamut_map(color: Oklch) -> Oklch {
    if color.lightness >= 1.0 {
        return Oklch {
            lightness: 1.0,
            chroma: 0.0,
            hue: color.hue,
        };
    }
    if color.lightness <= 0.0 {
        return Oklch {
            lightness: 0.0,
            chroma: 0.0,
            hue: color.hue,
        };
    }
    let wanted: Oklch = Oklch {
        chroma: color.chroma.max(0.0),
        ..color
    };
    if is_in_gamut(wanted) {
        return wanted;
    }
    let mut low: f64 = 0.0;
    let mut high: f64 = wanted.chroma;
    for _step in 0..CHROMA_SEARCH_STEPS {
        let middle: f64 = (low + high) / 2.0;
        if is_in_gamut(Oklch {
            chroma: middle,
            ..wanted
        }) {
            low = middle;
        } else {
            high = middle;
        }
    }
    tracing::trace!(
        lightness = wanted.lightness,
        hue = wanted.hue,
        requested_chroma = wanted.chroma,
        mapped_chroma = low,
        "reduced chroma to fit the sRGB gamut"
    );
    return Oklch {
        chroma: low,
        ..wanted
    };
}

/// What:
///      `pub fn oklch_to_srgb_unit(color: Oklch) -> SrgbUnit`:
/// gamut-maps then encodes to unquantized sRGB in `0..=1`.
/// A color with chroma exactly 0 gets one value on all three channels.
/// Why:
///       An app that keeps float color channels exits OKLCH without an 8-bit rounding step.
/// The conversion matrix rows sum to 1 only to ten digits,
/// so three channels of one gray can sit about 1e-10 apart;
/// for a completely neutral root (D118) every gray must have equal channels,
/// so zero chroma encodes once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const m = gamutMap(color);
/// if (m.chroma === 0) { const v = srgbEncodeUnit(m.lightness ** 3); return { red: v, green: v, blue: v }; }
/// const [r, g, b] = oklchToLinear(m).map(srgbEncodeUnit);
/// return { red: r, green: g, blue: b };
/// ```
pub fn oklch_to_srgb_unit(color: Oklch) -> SrgbUnit {
    // The color is first reduced to what sRGB can show at its lightness and hue.
    let mapped: Oklch = gamut_map(color);
    if mapped.chroma == 0.0 {
        // Every achromatic color shares one encoded value so all channels stay equal.
        let level: f64 = srgb_encode_unit(mapped.lightness.powi(3));
        return SrgbUnit {
            red: level,
            green: level,
            blue: level,
        };
    }
    let channels: [f64; 3] = oklch_to_linear(mapped);
    return SrgbUnit {
        red: srgb_encode_unit(channels[0]),
        green: srgb_encode_unit(channels[1]),
        blue: srgb_encode_unit(channels[2]),
    };
}

/// What:
///      `pub fn oklch_to_srgb8(color: Oklch) -> Srgb8`:
/// gamut-maps then encodes to 8-bit sRGB.
/// A color with chroma exactly 0 gets one value on all three channels.
/// Why:
///       The single exit from OKLCH to a displayable color for every derived role.
/// The conversion matrix rows sum to 1 only to ten digits,
/// so three channels of one gray can sit about 1e-10 apart;
/// a contrast fit lands within 1e-12 of an 8-bit rounding boundary,
/// where that gap splits a gray into channels one step apart.
///           For a completely neutral root (D118) every gray must have equal channels,
/// so zero chroma encodes once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const u = oklchToSrgbUnit(color);
/// return { red: Math.round(u.red * 255), green: Math.round(u.green * 255), blue: Math.round(u.blue * 255) };
/// ```
pub fn oklch_to_srgb8(color: Oklch) -> Srgb8 {
    // The unquantized exit is rounded to the nearest 8-bit step for each channel.
    let unit: SrgbUnit = oklch_to_srgb_unit(color);
    return Srgb8 {
        red: quantize_srgb_unit(unit.red),
        green: quantize_srgb_unit(unit.green),
        blue: quantize_srgb_unit(unit.blue),
    };
}

/// What:
///      `pub fn relative_luminance(color: Srgb8) -> f64`:
/// the WCAG 2 relative luminance (0 black to 1 white).
/// Why:
///       Contrast ratios are defined on it,
/// and the guarantee in `src/lib.rs` is checked with these exact values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return 0.2126 * lin(red) + 0.7152 * lin(green) + 0.0722 * lin(blue);
/// ```
pub fn relative_luminance(color: Srgb8) -> f64 {
    return 0.2126 * srgb_decode(color.red)
        + 0.7152 * srgb_decode(color.green)
        + 0.0722 * srgb_decode(color.blue);
}

/// What:
///      `pub fn contrast_ratio(first: Srgb8, second: Srgb8) -> f64`:
/// the WCAG 2 ratio,
/// 1 to 21,
/// order-independent.
/// Why:
///       AA asks 4.5 for text and 3 for UI parts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [hi, lo] = [lum(a), lum(b)].sort((x, y) => y - x);
/// return (hi + 0.05) / (lo + 0.05);
/// ```
pub fn contrast_ratio(
    first: Srgb8,
    second: Srgb8,
) -> f64 {
    let first_luminance: f64 = relative_luminance(first);
    let second_luminance: f64 = relative_luminance(second);
    let lighter: f64 = first_luminance.max(second_luminance);
    let darker: f64 = first_luminance.min(second_luminance);
    return (lighter + 0.05) / (darker + 0.05);
}

/// What:
/// `blend_channel` mixes one 8-bit channel of a layer over the same channel of a surface at an opacity.
/// Why:
/// the three channels of `composite_over` blend the same way,
/// rounded to the nearest whole value and held to the 8-bit range.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const blendChannel = (layer: number, surface: number, alpha: number): number => Math.min(255, Math.max(0, Math.round(layer * alpha + surface * (1 - alpha))));
/// ```
fn blend_channel(
    layer_channel: u8,
    surface_channel: u8,
    alpha: f64,
) -> u8 {
    let value: f64 = f64::from(layer_channel) * alpha + f64::from(surface_channel) * (1.0 - alpha);
    return value.round().clamp(0.0, 255.0) as u8;
}

/// What:
///      `pub fn composite_over(layer: Srgb8, alpha: f64, surface: Srgb8) -> Srgb8`:
/// the color a layer of `alpha` coverage shows over an opaque surface,
/// the same blend the renderer performs for a translucent fill.
/// Why:
///       Hover and pressed state layers are alpha-only (D108 allows that);
/// contrast checks need the resulting background.
/// This models rendering and creates no theme color.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const mix = (l, s) => Math.round(l * alpha + s * (1 - alpha));
/// ```
pub fn composite_over(
    layer: Srgb8,
    alpha: f64,
    surface: Srgb8,
) -> Srgb8 {
    return Srgb8 {
        red: blend_channel(layer.red, surface.red, alpha),
        green: blend_channel(layer.green, surface.green, alpha),
        blue: blend_channel(layer.blue, surface.blue, alpha),
    };
}

/// What:
///      `pub fn mix_oklch(from: Oklch, to: Oklch, fraction: f64) -> Oklch`:
/// interpolates lightness,
/// chroma and hue
///  (the short way round the hue circle).
/// A color with no chroma has no hue,
/// so it takes the other color's hue.
/// Why:
///       D108 replaces sRGB mixes with this:
/// hover and pressed container fills move a role toward its content color in OKLCH.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const hueFrom = from.chroma < 1e-4 ? to.hue : from.hue;
/// const hueTo = to.chroma < 1e-4 ? from.hue : to.hue;
/// const diff = ((hueTo - hueFrom + 540) % 360) - 180;
/// return { lightness: lerp(from.L, to.L, t), chroma: lerp(from.C, to.C, t), hue: (hueFrom + diff * t + 360) % 360 };
/// ```
pub fn mix_oklch(
    from: Oklch,
    to: Oklch,
    fraction: f64,
) -> Oklch {
    let lightness: f64 = from.lightness + (to.lightness - from.lightness) * fraction;
    let chroma: f64 = from.chroma + (to.chroma - from.chroma) * fraction;
    let hue_from: f64 = if from.chroma < 1e-4 { to.hue } else { from.hue };
    let hue_to: f64 = if to.chroma < 1e-4 { from.hue } else { to.hue };
    let difference: f64 = (hue_to - hue_from + 540.0).rem_euclid(360.0) - 180.0;
    let hue: f64 = (hue_from + difference * fraction).rem_euclid(360.0);
    return Oklch {
        lightness,
        chroma,
        hue,
    };
}

/// What:
///      `pub fn delta_e_ok(first: Srgb8, second: Srgb8) -> f64`:
/// the distance between two colors in OKLab,
/// times 100
///  (so about 1 is a just-noticeable difference).
/// Why:
///       Reports how far a derived role moved from the captured fixed value,
/// and bounds the baseline drift in tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return 100 * Math.hypot(a.L - b.L, a.a - b.a, a.b - b.b);
/// ```
pub fn delta_e_ok(
    first: Srgb8,
    second: Srgb8,
) -> f64 {
    let first_lch: Oklch = srgb_to_oklch(first);
    let second_lch: Oklch = srgb_to_oklch(second);
    let first_a: f64 = first_lch.chroma * first_lch.hue.to_radians().cos();
    let first_b: f64 = first_lch.chroma * first_lch.hue.to_radians().sin();
    let second_a: f64 = second_lch.chroma * second_lch.hue.to_radians().cos();
    let second_b: f64 = second_lch.chroma * second_lch.hue.to_radians().sin();
    let delta_l: f64 = first_lch.lightness - second_lch.lightness;
    return 100.0
        * (delta_l * delta_l + (first_a - second_a).powi(2) + (first_b - second_b).powi(2)).sqrt();
}

/// Unit tests of `oklch`,
/// in the sidecar file `oklch_tests.rs`.
/// Role of the module:
/// oKLCH color math:
/// sRGB conversion,
/// gamut mapping,
/// WCAG contrast and mixing.
#[cfg(test)]
#[path = "oklch_tests.rs"]
mod tests;
