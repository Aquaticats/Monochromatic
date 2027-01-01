//! The system text scale table that every desktop text size goes through.
//!
//! What:
//! `table_for_factor` maps the base sizes of `ui/sp.slint` to the sizes the system's text scale makes of them,
//! using Android's non-linear font scale table (androidx `FontScaleConverterFactory.android.kt`,
//! Apache-2.0),
//! and `scaled_px` applies that table to one size with the same interpolation as `Sp.of`.
//! Why:
//! a large system text scale grows small text more than large text,
//! as Android does,
//! and the window and the Rust width measurement must both use the one table.
//! At 100 percent the table is the identity,
//! so no pixel changes.

/// What:
/// `SP_SIZES` is the common set of base logical pixel sizes the Android table maps,
/// in ascending order.
/// Why:
/// it is the `from` side of the `Sp` global and the row positions of every Android table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SP_SIZES = [8, 10, 12, 14, 18, 20, 24, 30, 100];
/// ```
pub const SP_SIZES: [f32; 9] = [8.0, 10.0, 12.0, 14.0, 18.0, 20.0, 24.0, 30.0, 100.0];

/// What:
/// `DEFAULT_FACTOR` is the system text scale at 100 percent,
/// the only factor the running app uses until it reads the system's setting.
/// Why:
/// the app fills the `Sp` table and measures folder names from this factor,
/// so at 100 percent every size stays its base pixel value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEFAULT_FACTOR = 1.0;
/// ```
pub const DEFAULT_FACTOR: f32 = 1.0;

/// What:
/// `TABLES` holds every row of Google's non-linear font scale table,
/// each paired with its scale key and the value of every `SP_SIZES` entry at that scale.
/// Why:
/// Android's `FontScaleConverterFactory` maps a scale through these rows and interpolates between neighbouring rows,
/// so copying the rows keeps desktop scaling equal to Android's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TABLES: [number, number[]][] = [
///   [1.05, [8.4, 10.5, 12.6, 14.8, 18.6, 20.6, 24.4, 30.0, 100.0]],
///   [1.1, [8.8, 11.0, 13.2, 15.6, 19.2, 21.2, 24.8, 30.0, 100.0]],
///   [1.15, [9.2, 11.5, 13.8, 16.4, 19.8, 21.8, 25.2, 30.0, 100.0]],
///   [1.2, [9.6, 12.0, 14.4, 17.2, 20.4, 22.4, 25.6, 30.0, 100.0]],
///   [1.3, [10.4, 13.0, 15.6, 18.8, 21.6, 23.6, 26.4, 30.0, 100.0]],
///   [1.5, [12.0, 15.0, 18.0, 22.0, 24.0, 26.0, 28.0, 30.0, 100.0]],
///   [1.8, [14.4, 18.0, 21.6, 24.4, 27.6, 30.8, 32.8, 34.8, 100.0]],
///   [2.0, [16.0, 20.0, 24.0, 26.0, 30.0, 34.0, 36.0, 38.0, 100.0]],
/// ];
/// ```
const TABLES: [(f32, [f32; 9]); 8] = [
    (1.05, [8.4, 10.5, 12.6, 14.8, 18.6, 20.6, 24.4, 30.0, 100.0]),
    (1.1, [8.8, 11.0, 13.2, 15.6, 19.2, 21.2, 24.8, 30.0, 100.0]),
    (1.15, [9.2, 11.5, 13.8, 16.4, 19.8, 21.8, 25.2, 30.0, 100.0]),
    (1.2, [9.6, 12.0, 14.4, 17.2, 20.4, 22.4, 25.6, 30.0, 100.0]),
    (1.3, [10.4, 13.0, 15.6, 18.8, 21.6, 23.6, 26.4, 30.0, 100.0]),
    (1.5, [12.0, 15.0, 18.0, 22.0, 24.0, 26.0, 28.0, 30.0, 100.0]),
    (1.8, [14.4, 18.0, 21.6, 24.4, 27.6, 30.8, 32.8, 34.8, 100.0]),
    (2.0, [16.0, 20.0, 24.0, 26.0, 30.0, 34.0, 36.0, 38.0, 100.0]),
];

/// What:
/// `FIRST_NONLINEAR_FACTOR` is the lowest scale at which Google applies the curves,
/// 103 percent.
/// Why:
/// Android's `isNonLinearFontScalingActive` returns false below this factor,
/// so those scales multiply every size linearly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FIRST_NONLINEAR_FACTOR = 1.03;
/// ```
const FIRST_NONLINEAR_FACTOR: f32 = 1.03;

/// What:
/// `key_of` gives the integer table key of a scale factor,
/// which is the factor times 100 truncated toward zero.
/// Why:
/// androidx's `FontScaleConverterFactory.getKey` keys its tables by this truncated value,
/// and matching it keeps desktop scaling equal to Android's at the scale boundaries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function keyOf(factor: number): number { return Math.trunc(factor * 100); }
/// ```
fn key_of(factor: f32) -> i32 {
    // What:     `(factor * 100.0) as i32` converts the float to an integer by truncating toward zero.
    // Why:      the table keys are whole percentages.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Math.trunc(factor * 100);
    // ```
    return (factor * 100.0) as i32;
}

/// What:
/// `scale_from_key` recovers the scale of an integer table key.
/// Why:
/// interpolation between two neighbouring tables needs the scales those tables stand for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function scaleFromKey(key: number): number { return key / 100; }
/// ```
fn scale_from_key(key: i32) -> f32 {
    return key as f32 / 100.0;
}

/// What:
/// `lerp` moves from `start` to `stop` by `amount`,
/// where 0 is `start` and 1 is `stop`.
/// Why:
/// Android interpolates between two tables this way,
/// and the same helper makes the table's interpolation readable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lerp(start: number, stop: number, amount: number): number {
///   return start + (stop - start) * amount;
/// }
/// ```
fn lerp(
    start: f32,
    stop: f32,
    amount: f32,
) -> f32 {
    return start + (stop - start) * amount;
}

/// What:
/// `lerp_inv` gives the share of the distance from `a` to `b` at which `value` lies,
/// or zero when `a` and `b` are equal.
/// Why:
/// Android's `MathUtils.lerpInv` maps a factor between two table scales to 0 or 1,
/// and a zero-width range would divide by zero without this guard.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lerpInv(a: number, b: number, value: number): number {
///   return a !== b ? (value - a) / (b - a) : 0;
/// }
/// ```
fn lerp_inv(
    a: f32,
    b: f32,
    value: f32,
) -> f32 {
    if a != b {
        return (value - a) / (b - a);
    }
    return 0.0;
}

/// What:
/// `constrained_map` maps `value` from the range `value_min` to `value_max`,
/// into the range `range_min` to `range_max`,
/// with the output held inside that range.
/// Why:
/// Android's `MathUtils.constrainedMap` computes the interpolation share between two table scales.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function constrainedMap(rangeMin: number, rangeMax: number, valueMin: number, valueMax: number, value: number): number {
///   const share = Math.min(1, Math.max(0, lerpInv(valueMin, valueMax, value)));
///   return lerp(rangeMin, rangeMax, share);
/// }
/// ```
fn constrained_map(
    range_min: f32,
    range_max: f32,
    value_min: f32,
    value_max: f32,
    value: f32,
) -> f32 {
    let share: f32 = lerp_inv(value_min, value_max, value).clamp(0.0, 1.0);
    return lerp(range_min, range_max, share);
}

/// What:
/// `sizes_times_factor` multiplies every common base size by `factor`.
/// Why:
/// the linear ends of the table scale every size by the same amount,
/// and a named helper keeps that multiplication out of a closure that captures `factor`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sizesTimesFactor(factor: number): number[] {
///   const result = [...SP_SIZES];
///   for (let index = 0; index < result.length; index++) result[index] = result[index] * factor;
///   return result;
/// }
/// ```
fn sizes_times_factor(factor: f32) -> [f32; 9] {
    // What:     `result` starts as a copy of the common base sizes.
    // Why:      each position is overwritten in place with its scaled size.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const result = [...SP_SIZES];
    // ```
    let mut result: [f32; 9] = SP_SIZES;
    for index in 0..SP_SIZES.len() {
        result[index] = SP_SIZES[index] * factor;
    }
    return result;
}

/// What:
/// `table_for_factor` gives the `to` side of the `Sp` table for a system text scale factor:
/// the base sizes scale linearly below 103 percent and above 200 percent,
/// and follow Google's non-linear rows between them.
/// Why:
/// Android's font scale grows small text more than large text,
/// and one function gives both the window's `Sp` global and the folder-name measurement the same table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function tableForFactor(factor: number): number[] {
///   if (!Number.isFinite(factor) || factor <= 0) return SP_SIZES;
///   if (factor < 1.03 || factor > 2.0) return SP_SIZES.map((size) => size * factor);
///   const key = keyOf(factor);
///   // exact table if key matches, otherwise interpolate neighbouring tables
///   ...
/// }
/// ```
pub fn table_for_factor(factor: f32) -> [f32; 9] {
    if !factor.is_finite() || factor <= 0.0 {
        return SP_SIZES;
    }
    if factor < FIRST_NONLINEAR_FACTOR || factor > 2.0 {
        return sizes_times_factor(factor);
    }
    let key: i32 = key_of(factor);
    let mut lower: Option<usize> = None;
    for (index, (scale, table)) in TABLES.iter().enumerate() {
        let table_key: i32 = key_of(*scale);
        if table_key == key {
            return *table;
        }
        if table_key < key {
            lower = Some(index);
        }
    }
    let Some(start_index) = lower else {
        return sizes_times_factor(factor);
    };
    // What:     `end_index` is the row after `start_index`.
    // Why:      a key of 200 percent already returned its row above,
    //           so `start_index` is never the last row and has a next row to interpolate toward.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const endIndex = startIndex + 1;
    // ```
    let end_index: usize = start_index + 1;
    let start_scale: f32 = scale_from_key(key_of(TABLES[start_index].0));
    let start_table: [f32; 9] = TABLES[start_index].1;
    let end_scale: f32 = scale_from_key(key_of(TABLES[end_index].0));
    let share: f32 = constrained_map(0.0, 1.0, start_scale, end_scale, factor);
    let end_table: [f32; 9] = TABLES[end_index].1;
    let mut result: [f32; 9] = SP_SIZES;
    for index in 0..SP_SIZES.len() {
        result[index] = lerp(start_table[index], end_table[index], share);
    }
    return result;
}

/// What:
/// `between` interpolates one size through `table` between the two base sizes at `position` and `position + 1`,
/// extending the last segment beyond 100.
/// Why:
/// it is the one interpolation step of `Sp.of`,
/// kept used by both the Slint global and the Rust measurement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function between(size: number, table: number[], position: number): number {
///   return table[position] + (table[position + 1] - table[position])
///     * (size - SP_SIZES[position]) / (SP_SIZES[position + 1] - SP_SIZES[position]);
/// }
/// ```
fn between(
    size: f32,
    table: &[f32; 9],
    position: usize,
) -> f32 {
    return table[position]
        + (table[position + 1] - table[position]) * (size - SP_SIZES[position])
            / (SP_SIZES[position + 1] - SP_SIZES[position]);
}

/// What:
/// `scaled_px` gives the length one base pixel size takes at the table `table`,
/// with the same piecewise linear interpolation as `Sp.of`.
/// Why:
/// the picker measures a folder name's width before Slint draws it,
/// and the measurement must use the size the drawn text will have.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function scaledPx(size: number, table: number[]): number {
///   if (size < SP_SIZES[0]) return size * table[0] / SP_SIZES[0];
///   const position = SP_SIZES.findIndex((_, i) => i < SP_SIZES.length - 1 && size < SP_SIZES[i + 1]);
///   return between(size, table, position < 0 ? SP_SIZES.length - 2 : position);
/// }
/// ```
pub fn scaled_px(
    size: f32,
    table: &[f32; 9],
) -> f32 {
    if size < SP_SIZES[0] {
        return size * table[0] / SP_SIZES[0];
    }
    let mut position: usize = SP_SIZES.len() - 2;
    for index in 0..SP_SIZES.len() - 1 {
        if size < SP_SIZES[index + 1] {
            position = index;
            break;
        }
    }
    return between(size, table, position);
}
