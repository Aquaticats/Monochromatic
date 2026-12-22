//! What:
//!  The human lines the latency benchmark prints:
//!  one line of figures per scenario and one line per broken requirement.
//! Why:
//!  The lines are the run's printed evidence,
//!  and the recorded fixtures pin their column widths,
//!  labels and JavaScript one-decimal rounding.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { reportLine, violationLine } from './native-perf-lines.ts';
//! ```

/// What:
///  The bound violation shape a violation line describes.
/// Why:
///  Its optional round fields decide whether the round suffix is printed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { BoundViolation } from './native-perf-judge.ts';
/// ```
use crate::latency_judging::BoundViolation;
/// What:
///  The scenario report shape and kind a report line prints.
/// Why:
///  Only a commit report adds the paired-delta figures to the line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ScenarioKind, ScenarioReport } from './native-perf-measure.ts';
/// ```
use crate::latency_scenario_report::{
    ScenarioKind,
    ScenarioReport,
};

/// What:
///  `SCENARIO_COLUMN_WIDTH` is the width of the scenario column in printed lines.
///       `usize` is the list-length type Rust formatting widths accept (siblings `u32`,
///  `i32`).
/// Why:
///  Padding every scenario name aligns the figures beside one another.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SCENARIO_COLUMN_WIDTH = 22;
/// ```
const SCENARIO_COLUMN_WIDTH: usize = 22;

/// What:
///  Format a whole number of tenths with one decimal place and an optional minus sign.
/// Why:
///  The recorded rounding decision happens in integer tenths,
///  and splitting the last digit always writes exactly one fractional digit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function formatTenths(tenths: bigint, negative: boolean): string {
///   const digits = String(tenths);
///   const sign = negative ? '-' : '';
///   return digits.length === 1 ? `${sign}0.${digits}` : `${sign}${digits.slice(0, -1)}.${digits.slice(-1)}`;
/// }
/// ```
fn format_tenths(
    tenths: u128,
    negative: bool,
) -> String {
    // What: `tenths.to_string()` allocates the decimal digits of the unsigned 128-bit count.
    // Why:  the last digit is the first decimal place and the rest is the integer part.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const digits = String(tenths);
    // ```
    let digits: String = tenths.to_string();
    // What: `length` is the number of decimal digits.
    // Why:  a one-digit count needs a leading zero before the decimal point.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const length = digits.length;
    // ```
    let length: usize = digits.len();
    // What: `sign` is "-" for a negative input, even when rounding reached zero.
    // Why:  JavaScript toFixed keeps the negative sign for small negative values.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const sign = negative ? '-' : '';
    // ```
    let sign: &str = if negative { "-" } else { "" };
    if length == 1 {
        return format!("{sign}0.{digits}");
    }
    // What: `&digits[..split]` and `&digits[split..]` borrow the integer and fractional digits.
    // Why:  ASCII decimal digits split on a byte boundary safely at the last digit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const split = length - 1;
    // return `${sign}${digits.slice(0, split)}.${digits.slice(split)}`;
    // ```
    let split: usize = length - 1;
    let integer_part: &str = &digits[..split];
    let fractional_part: &str = &digits[split..];
    return format!("{sign}{integer_part}.{fractional_part}");
}

/// What:
///  Format a finite value at or past `1e21` the way JavaScript toFixed falls back to Number.toString.
/// Why:
///  A huge finite value has no fixed decimal form in the JavaScript specification,
///  so the port keeps its scientific notation instead of allocating enormous digit strings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hugeToFixed(magnitude: number, negative: boolean): string {
///   const text = magnitude.toExponential();
///   return `${negative ? '-' : ''}${text.replace('e', 'e+')}`;
/// }
/// ```
fn huge_to_fixed(
    magnitude: f64,
    negative: bool,
) -> String {
    // What: `format!("{:e}", magnitude)` writes Rust's shortest scientific form with a lowercase `e`.
    // Why:  it handles finite numbers too large for a fixed decimal string.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const scientific = magnitude.toExponential();
    // ```
    let scientific: String = format!("{:e}", magnitude);
    // What: `split_once('e')` separates the mantissa from the exponent text.
    // Why:  JavaScript writes an explicit plus sign for this range's positive exponent.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [mantissa, exponent] = scientific.split('e');
    // ```
    let Some((mantissa, exponent)) = scientific.split_once('e') else {
        return scientific;
    };
    // What: `sign` is "-" for a negative huge value.
    // Why:  both Node and the Rust port prepend the original sign.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const sign = negative ? '-' : '';
    // ```
    let sign: &str = if negative { "-" } else { "" };
    return format!("{sign}{mantissa}e+{exponent}");
}

/// What:
///  Format a milliseconds value with JavaScript's `Number.prototype.toFixed(1)` rounding.
/// Why:
///  Rust's standard one-decimal formatting rounds ties to even,
///  while the recorded fixtures expect `1.25` as `1.3` and `0.35` as `0.3`,
///  which is rounding the exact binary value to the nearest tenth with ties upward.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function toFixedOne(milliseconds: number): string {
///   return milliseconds.toFixed(1);
/// }
/// ```
fn to_fixed_one(milliseconds: f64) -> String {
    if milliseconds.is_nan() {
        return String::from("NaN");
    }
    if milliseconds == f64::INFINITY {
        return String::from("Infinity");
    }
    if milliseconds == f64::NEG_INFINITY {
        return String::from("-Infinity");
    }
    // What: `negative` records whether JavaScript's `x < 0` branch applies; `-0.0` is not negative.
    // Why:  toFixed keeps a negative sign for any negative input, even one that rounds to zero.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let s = '';
    // if (x < 0) { s = '-'; x = -x; }
    // ```
    let negative: bool = milliseconds < 0.0;
    // What: `magnitude` is the non-negative value whose exact binary fraction is rounded.
    // Why:  the sign is applied after rounding the magnitude to tenths.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const magnitude = Math.abs(milliseconds);
    // ```
    let magnitude: f64 = milliseconds.abs();
    if magnitude >= 1e21 {
        return huge_to_fixed(magnitude, negative);
    }
    // What: `bits` is the raw IEEE-754 bit pattern of the finite magnitude.
    // Why:  extracting the mantissa and exponent gives the exact binary rational to round.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // No 1:1 TS analogue: JavaScript hides the floating-point bit layout.
    // ```
    let bits: u64 = magnitude.to_bits();
    // What: `exponent_bits` is the biased exponent and `fraction_bits` the trailing fraction.
    // Why:  a zero exponent marks a subnormal whose implicit leading bit is zero.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const exponentBits = Number((bits >> 52n) & 0x7ffn);
    // const fractionBits = bits & ((1n << 52n) - 1n);
    // ```
    let exponent_bits: i32 = ((bits >> 52) & 0x7ff) as i32;
    let fraction_bits: u64 = bits & ((1_u64 << 52) - 1);
    // What: `mantissa` and `exponent` represent the magnitude as `mantissa * 2^exponent`.
    // Why:  multiply by ten on the integer mantissa keeps rounding exact.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let mantissa = fractionBits;
    // let exponent = -1074;
    // if (exponentBits !== 0) { mantissa = fractionBits | (1n << 52n); exponent = exponentBits - 1023 - 52; }
    // ```
    let mut mantissa: u64 = fraction_bits;
    let mut exponent: i32 = -1074;
    if exponent_bits != 0 {
        mantissa = fraction_bits | (1_u64 << 52);
        exponent = exponent_bits - 1023 - 52;
    }
    // What: `numerator` is the exact mantissa of `magnitude * 10`.
    // Why:  rounding to one decimal place is rounding this scaled value to an integer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const numerator = mantissa * 10n;
    // ```
    let numerator: u128 = u128::from(mantissa) * 10;
    // What: `tenths` becomes the nearest integer to `magnitude * 10`, with a tie rounded upward.
    // Why:  this is the exact ECMAScript tie rule, independent of the decimal printing behavior.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let tenths: bigint;
    // if (exponent >= 0) tenths = numerator << BigInt(exponent);
    // else { /* quotient, remainder and half check */ }
    // ```
    let tenths: u128 = if exponent >= 0 {
        numerator << (exponent as u32)
    } else {
        let shift: u32 = (-exponent) as u32;
        if shift >= 128 {
            0
        } else {
            let quotient: u128 = numerator >> shift;
            let remainder: u128 = numerator & ((1_u128 << shift) - 1);
            if (remainder << 1) >= (1_u128 << shift) {
                quotient + 1
            } else {
                quotient
            }
        }
    };
    return format_tenths(tenths, negative);
}

/// What:
///  Format a millisecond figure with one decimal and the ` ms` unit.
/// Why:
///  Every report and violation line prints figures through the same conversion.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function formatted(milliseconds: number): string { return `${milliseconds.toFixed(1)} ms`; }
/// ```
fn formatted(milliseconds: f64) -> String {
    // What: `to_fixed_one` performs the recorded JavaScript rounding.
    // Why:  Rust's own formatting would round some exact ties differently.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `${milliseconds.toFixed(1)} ms`;
    // ```
    let digits: String = to_fixed_one(milliseconds);
    return format!("{digits} ms");
}

/// What:
///  Build one printed line of figures for a scenario report.
/// Why:
///  The line lets a reader compare the sides' medians and p95,
///  and a commit line also shows its paired-delta spread while the judge uses each round.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function reportLine(entry: ScenarioReport): string
/// ```
pub fn report_line(entry: &ScenarioReport) -> String {
    // What: `scenario_column` pads the scenario name to the fixed column width.
    // Why:  figures start at the same column for short names and are not truncated for long ones.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const scenarioColumn = entry.scenario.padEnd(SCENARIO_COLUMN_WIDTH);
    // ```
    let scenario_column: String =
        format!("{:<width$}", entry.scenario, width = SCENARIO_COLUMN_WIDTH);
    // What: `parts` holds one printed field per entry, joined later by two spaces.
    // Why:  the recorded report line is the fields joined with exactly two spaces.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [entry.scenario.padEnd(22), ...].join('  ');
    // ```
    let mut parts: Vec<String> = Vec::<String>::new();
    parts.push(scenario_column);
    // What: `format!` builds each labeled millisecond field.
    // Why:  the labels and order are pinned by the fixture corpus.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // `direct median ${formatted(entry.direct.median)}`
    // ```
    parts.push(format!("direct median {}", formatted(entry.direct.median)));
    parts.push(format!(
        "wrapped median {}",
        formatted(entry.wrapped.median)
    ));
    parts.push(format!(
        "added median {}",
        formatted(entry.added_median_milliseconds)
    ));
    parts.push(format!(
        "added p95 {}",
        formatted(entry.added_p95_milliseconds)
    ));
    // What: A commit report also prints the paired-delta median, p95 and maximum.
    // Why:  a forwarded report has no commit spread and omits those fields.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (entry.kind === 'commit') parts.push(...['paired delta median ...', 'p95 ...', 'max ...']);
    // ```
    if entry.kind == ScenarioKind::Commit {
        parts.push(format!(
            "paired delta median {}",
            formatted(entry.paired_delta.median)
        ));
        parts.push(format!("p95 {}", formatted(entry.paired_delta.p95)));
        parts.push(format!("max {}", formatted(entry.paired_delta.maximum)));
    }
    return parts.join("  ");
}

/// What:
///  Build one printed line for a requirement a scenario broke.
/// Why:
///  A commit violation also names its round and native time,
///  while a forwarded violation or a partial record prints no round suffix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function violationLine(violation: BoundViolation): string
/// ```
pub fn violation_line(violation: &BoundViolation) -> String {
    // What: Match both optional fields together; only a complete pair adds the round suffix.
    // Why:  the fixture corpus records omission when either optional field is absent.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const round = violation.round === undefined || violation.nativeMilliseconds === undefined ? '' : ` (round ${violation.round}, native Git ${formatted(violation.nativeMilliseconds)})`;
    // ```
    let round_suffix: String = match (violation.round, violation.native_milliseconds) {
        (Some(round), Some(native_milliseconds)) => {
            // What: `formatted(native_milliseconds)` prints the direct time with one decimal and ` ms`.
            // Why:  the suffix names the round and what real Git took in it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // ` (round ${String(round)}, native Git ${formatted(native_milliseconds)})`
            // ```
            format!(
                " (round {round}, native Git {})",
                formatted(native_milliseconds)
            )
        }
        _ => String::new(),
    };
    return format!(
        "OVER BOUND: {} {} {} >= {}{}",
        violation.scenario,
        violation.statistic,
        formatted(violation.value),
        formatted(violation.limit),
        round_suffix
    );
}

/// Controls for the human report lines stay out of release builds.
#[cfg(test)]
#[path = "latency_report_lines_tests.rs"]
mod tests;
