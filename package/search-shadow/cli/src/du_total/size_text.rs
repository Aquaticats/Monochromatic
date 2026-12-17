//! What:
//! Turns a byte count into the text a `du` line shows for the size mode the caller asked for:
//! plain blocks (the default,
//! or `-k` / `-m` / `-B` / `--block-size`),
//! binary human sizes (`-h` / `--human-readable`),
//! or decimal human sizes (`--si`).
//! Why:
//! The answer replaces one line of `du`'s own output,
//! so a script that reads that line must see the same arithmetic and spelling GNU `du` uses.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // size-text.ts
//! export type OutputMode = { kind: 'human'; base: number } | { kind: 'blocks'; bytesPerBlock: number };
//! export function formatSize(bytes: number, mode: OutputMode): string { ... }
//! ```

/// What:
/// `pub(crate) enum OutputMode` is one of the two ways a `du` line prints its size:
/// a human-scaled number with a unit suffix,
/// or a whole count of blocks of a fixed byte size.
/// Why:
/// The argument parser records which option came last and this module applies it to the total.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OutputMode = { kind: 'human'; base: number } | { kind: 'blocks'; bytesPerBlock: number };
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum OutputMode {
    /// A number scaled to a unit suffix (`K` / `M` / ... for base 1024,
    /// `k` / `M` / ... for base 1000).
    Human {
        /// The factor between adjacent units:
        /// 1024 for `-h`,
        /// 1000 for `--si`.
        base: u64,
    },
    /// A whole count of blocks,
    /// each holding this many bytes.
    Blocks {
        /// The size in bytes of one output block (`1024` by default,
        /// `1` for `-B1`).
        bytes_per_block: u64,
    },
}

/// What:
/// `fn human_suffixes(base: u64) -> &'static [&'static str]` answers the unit suffixes a human number uses
/// after the byte-sized numbers.
/// Why:
/// GNU `du` spells binary kilo with an upper-case `K` and decimal kilo with a lower-case `k`,
/// while every larger unit is the same letter in both modes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const humanSuffixes = (base: number): readonly string[] => base === 1000 ? ['k', 'M', 'G', 'T', 'P', 'E'] : ['K', 'M', 'G', 'T', 'P', 'E'];
/// ```
fn human_suffixes(base: u64) -> &'static [&'static str] {
    if base == 1000 {
        return &["k", "M", "G", "T", "P", "E"];
    }
    return &["K", "M", "G", "T", "P", "E"];
}

/// What:
/// `fn ceil_division(numerator: u128, denominator: u128) -> u128` divides two numbers and rounds up to the next
/// whole number when anything remains.
/// Why:
/// GNU `du` sizes round up to the next displayed unit or block,
/// as captured on `du (GNU coreutils) 9.12` in `doc/du-total-from-the-filesystem.md`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ceilDivision = (n: bigint, d: bigint): bigint => n / d + (n % d === 0n ? 0n : 1n);
/// ```
fn ceil_division(
    numerator: u128,
    denominator: u128,
) -> u128 {
    // What:     The quotient is the whole part, and the remainder says whether one more whole is needed.
    // Why:      Both are integer operations on the wider `u128` type, whose siblings are `u64` (too narrow for the
    //           scaled value multiplied by ten) and `f64` (which rounds a large byte count imprecisely).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const quotient = numerator / denominator;
    // const remainder = numerator % denominator;
    // ```
    let quotient: u128 = numerator / denominator;
    let remainder: u128 = numerator % denominator;
    if remainder == 0 {
        return quotient;
    }
    return quotient + 1;
}

/// What:
/// `fn human_size(bytes: u64, base: u64) -> String` spells a byte count the way GNU `du -h` (`base` 1024)
/// or `du --si` (`base` 1000) does:
/// whole bytes under one unit,
/// one decimal place under ten units,
/// and a whole number from ten units up,
/// always rounding up.
/// Why:
/// The answer line takes the place of `du`'s own line,
/// so its size has to read the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function humanSize(bytes: number, base: number): string { ... }
/// ```
fn human_size(
    bytes: u64,
    base: u64,
) -> String {
    if bytes < base {
        return bytes.to_string();
    }
    let suffixes: &'static [&'static str] = human_suffixes(base);
    // What:     `u128::from` widens the byte count and the base so the scaling arithmetic cannot overflow.
    // Why:      A large file system's byte count times ten can exceed `u64`'s largest value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytesWide = BigInt(bytes);
    // const baseWide = BigInt(base);
    // ```
    let bytes_wide: u128 = u128::from(bytes);
    let base_wide: u128 = u128::from(base);
    let mut unit: u128 = base_wide;
    let mut suffix_index: usize = 0;

    // What:     Move to the next larger unit while the count reaches it and a suffix remains.
    // Why:      This picks the unit that keeps the number below one of that unit's own base.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (suffixIndex + 1 < suffixes.length && bytesWide >= unit * baseWide) { unit *= baseWide; suffixIndex++; }
    // ```
    while suffix_index + 1 < suffixes.len() && bytes_wide >= unit * base_wide {
        unit *= base_wide;
        suffix_index += 1;
    }

    loop {
        // What:     `tenths` is the value in tenths of the chosen unit, rounded up.
        // Why:      One decimal place is what `du -h` shows below ten units.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const tenths = ceilDivision(bytesWide * 10n, unit);
        // ```
        let tenths: u128 = ceil_division(bytes_wide * 10, unit);
        if tenths < 100 {
            // What:     Under ten units, show one decimal place (`1.0K`).
            // Why:      That is the shape GNU `du -h` prints in this range.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return `${tenths / 10n}.${tenths % 10n}${suffixes[suffixIndex]}`;
            // ```
            let whole: u128 = tenths / 10;
            let fraction: u128 = tenths % 10;
            return format!("{whole}.{fraction}{}", suffixes[suffix_index]);
        }
        // What:     From ten units up, round to a whole unit.
        // Why:      GNU `du -h` drops the decimal there (`10K`, `805G`).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const whole = ceilDivision(tenths, 10n);
        // ```
        let whole: u128 = ceil_division(tenths, 10);
        if whole >= base_wide && suffix_index + 1 < suffixes.len() {
            // What:     Rounding reached one whole of the next larger unit (`1048575` bytes becomes `1.0M`).
            // Why:      The captured `du -h` output promotes the unit rather than printing `1024K`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // unit *= baseWide; suffixIndex++; continue;
            // ```
            unit *= base_wide;
            suffix_index += 1;
            continue;
        }
        return format!("{whole}{}", suffixes[suffix_index]);
    }
}

/// What:
/// `pub(crate) fn format_size(bytes: u64, mode: &OutputMode) -> String` formats one total as the `du` line asks.
/// Why:
/// Both stdout and the explanatory line on stderr use this one formatting rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function formatSize(bytes: number, mode: OutputMode): string {
///   if (mode.kind === 'human') return humanSize(bytes, mode.base);
///   return String(ceilDivision(BigInt(bytes), BigInt(mode.bytesPerBlock)));
/// }
/// ```
pub(crate) fn format_size(
    bytes: u64,
    mode: &OutputMode,
) -> String {
    match mode {
        OutputMode::Human {
            base,
        } => return human_size(bytes, *base),
        OutputMode::Blocks {
            bytes_per_block,
        } => {
            // What:     `u128` holds the block count before the final narrowing.
            // Why:      A single division cannot overflow, but the shared helper works in `u128`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const blocks = ceilDivision(BigInt(bytes), BigInt(bytesPerBlock));
            // ```
            let blocks: u128 = ceil_division(u128::from(bytes), u128::from(*bytes_per_block));
            return blocks.to_string();
        }
    }
}

/// What:
/// The unit tests of the size text.
/// Why:
/// The rounding rules are read off a capture of GNU `du`,
/// so they are pinned in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './size-text.unit.test.ts';
/// ```
#[cfg(test)]
#[path = "size_text_tests.rs"]
mod tests;
