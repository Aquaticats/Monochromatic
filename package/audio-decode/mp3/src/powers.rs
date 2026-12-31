//! What:
//!     The two power tables of the MP3 decoder:
//!     `2^(n/16)`,
//!     which turns the bitstream's integer gains and scalefactors into a volume,
//!     and `level^(4/3)`,
//!     which turns each quantized frequency coefficient back into amplitude.
//! Why:
//!     Every band of every granule multiplies by both,
//!     so a song sounds the same on every computer only if both are rounded the same way there.
//!     The system maths library differs in the last bit between processors,
//!     so the values here are computed once from our deterministic `dpowf` and then looked up.
//!     `decode/requantize.rs` and `decode/stereo.rs` call `exp2_16`;
//!     `decode/requantize.rs`
//!     and `decode/huffman.rs` call `low` and `power`,
//!     which lazily builds `mid` and `all`;
//!     the tests call `low` and `four_thirds`.
//!
//! # What the two powers do to the sound
//!
//!     The encoder scales each band by a power of two in steps of 1.5 dB
//!     (a factor of `2^(1/4)` per step, because `4 * 1/4 = 1` bit).
//!     `exp2_16` gives finer steps of 3/8 dB and is read through `POW2_QUARTER` in
//!     `decode/requantize.rs` at four times the step index.
//!     A worked example:
//!     at 44.1 kHz a full-scale tone at gain `g` has amplitude about `level^(4/3) * 2^(g/4 - 52.5)`;
//!     raising `g` by four doubles the amplitude (about +6 dB),
//!     so `exp2_16(4)` is `2`, and `exp2_16(1)` is about `1.0443` (+0.375 dB).
//!
//!     The quantizer stores a coefficient as a small integer `level`,
//!     and the decoder expands it with the power law `level^(4/3)`:
//!     level 1 gives 1,
//!     level 2 gives `2.5198`,
//!     level 8 gives exactly 16,
//!     level 1000 gives about 10000.
//!     The curve is slightly steeper than proportional,
//!     which makes quiet coefficients relatively stronger than their integer code suggests,
//!     matching the ears' smaller sensitivity to error in loud sounds.
//!
//! # Tables of numbers
//!
//!     `SIXTEENTHS` holds one entry per sixteenth of a power of two;
//!     each entry is the bit pattern of `2^(k/16)` rounded the way `dpowf` rounds it,
//!     so a table lookup cannot drift from the reference by even one last bit.
//!     The `level^(4/3)` tables hold one `f64` per integer level:
//!     256 entries are built the first time any stream needs them,
//!     2048 entries when a stream uses a coefficient above 255,
//!     and all 8207 when it uses one above 2047.
//!     (8207 is one more than the largest level a Layer III stream can hold:
//!     15 plus 13 `linbits` is 8206.)
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function exp2_16(n: number): number;
//! export function low(): Float64Array;
//! export function power(low: Float64Array, level: number): number;
//! ```

/// Import a cell that is initialized at most once and then shared as `&'static`.
/// What:
///     `OnceLock<T>` is Rust's thread-safe lazy cell:
/// `get_or_init` runs the initialization function only on the first call and hands out a reference
///     that lives for the rest of the program.
///     Its siblings are `std::sync::LazyLock` (initialized by an expression at first read,
/// but cannot return a reference built inside the initializer) and `std::cell::OnceCell` (same idea,
/// but not safe to share between threads).
/// Why:
///     Building the `level^(4/3)` table costs as much as decoding tens of frames,
///     so most streams should never pay for the larger tables,
///     and several decoder threads may ask for the same table at once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a module-level `let table: Float64Array | undefined`
/// // assigned on first call and then returned does the same for single-threaded JS.
/// ```
use std::sync::OnceLock;

/// Import the trait whose `dpowf` method computes `x^y` with our own rounding.
/// What:
///     `Det` is the trait `dmath/mod.rs` defines on `f64` (and,
/// for its tests,
/// `f32`).
///     `Det::dpowf` is a power function built only from IEEE 754 operations that round identically on every target,
/// unlike the system `pow` which may differ in the last bit between processors.
/// Why:
///     A table entry must be bit-for-bit what the reference decoder computes,
///     so building the table calls `dpowf(4.0 / 3.0)` rather than `powf`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { dpowf } from '../dmath/mod.ts';
/// ```
use crate::dmath::Det;

/// What:
///     `LEVELS` is the number of possible quantized magnitudes a Layer III coefficient
///     can have after Huffman decoding:
///     levels `0` through `8206`.
///     It is `usize` (the unsigned integer wide enough to index memory on this platform,
///     siblings `u32`,
///     `u64` and `i32`) because it is used in `0..LEVELS` loops that index arrays.
/// Why:
///     It is one past the largest level `15 + 13 linbits` can produce,
///     so the full table has an entry for every value the decoder can ask for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LEVELS = 8207;
/// ```
pub const LEVELS: usize = 8207;
/// What:
///     `LOW` is the number of `level^(4/3)` entries in the first table,
///     levels `0..255`.
///     It is `usize` (siblings `u32`,
///     `u64`,
///     `i32`) because it is the length of a Rust array type and is used as a loop bound and index.
/// Why:
///     Building these 256 entries is cheap enough to do for every stream,
///     and almost every stream's largest coefficient is below 256.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LOW = 256;
/// ```
pub const LOW: usize = 256;
/// What:
///     `MID` is the number of `level^(4/3)` entries in the second table,
///     levels `0..2047`.
///     It is `usize` (siblings `u32`,
///     `u64`,
///     `i32`) because it sizes a boxed array and indexes it.
/// Why:
///     A stream with a few large coefficients should not pay for all 8207 entries;
///     the middle table covers the loud-but-ordinary case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MID = 2048;
/// ```
pub const MID: usize = 2048;

/// What:
///     `SIXTEENTHS` is the table of `2^(k/16)` for `k` from 0 to 15,
///     stored as exact IEEE 754 bit patterns (`f64::from_bits` reads a `u64` of raw bits as an `f64`,
///     a 64-bit float whose siblings are `f32`,
///     32-bit,
///     and `f128`).
///     The bits are the rounded result of `2.dpowf(k / 16.0)`,
///     not of the system's `pow`,
///     so the last bit is the same on every computer.
/// Why:
///     `exp2_16` splits a power of two into a whole exponent and one of these 16 fractions;
///     a lookup is exact and faster than calling `dpowf` for every band scale.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SIXTEENTHS: Float64Array = new Float64Array([
///   1.0, 1.0442737824274138, 1.0905077326652577, /* ... */ 1.3542555469368927,
/// ]);
/// ```
const SIXTEENTHS: [f64; 16] = [
    f64::from_bits(0x3FF0_0000_0000_0000),
    f64::from_bits(0x3FF0_B558_6CF9_890F),
    f64::from_bits(0x3FF1_72B8_3C7D_517B),
    f64::from_bits(0x3FF2_387A_6E75_6238),
    f64::from_bits(0x3FF3_06FE_0A31_B715),
    f64::from_bits(0x3FF3_DEA6_4C12_3422),
    f64::from_bits(0x3FF4_BFDA_D536_2A27),
    f64::from_bits(0x3FF5_AB07_DD48_5429),
    f64::from_bits(0x3FF6_A09E_667F_3BCC),
    f64::from_bits(0x3FF7_A114_73EB_0187),
    f64::from_bits(0x3FF8_ACE5_422A_A0DC),
    f64::from_bits(0x3FF9_C491_82A3_F090),
    f64::from_bits(0x3FFA_E89F_995A_D3AE),
    f64::from_bits(0x3FFC_199B_DD85_529C),
    f64::from_bits(0x3FFD_5818_DCFB_A487),
    f64::from_bits(0x3FFE_A4AF_A2A4_90DA),
];

/// What:
///     `exp2_16(n)` computes `2^(n/16)` for an integer `n` between `-16352` and `16383`,
///     the range where the answer is a normal `f64` (siblings `f32` and an integer answer):
///     the integer part `n >> 4` becomes the exponent bits of a power of two,
///     and the remainder `n & 15` selects the fraction from `SIXTEENTHS`.
///     It is a `const fn` so the compiler can precompute calls in constant initializers.
/// Why:
///     A band's gain in MP3 is an integer number of quarter-steps;
///     this turns it into the exact multiplier the reference uses,
///     and marking it `const` lets `POW2_QUARTER` in `requantize.rs` be a compile-time constant table.
/// Gotcha:
///     Rust's `>>` on a negative `i32` is arithmetic,
///     i.e. rounds toward negative infinity,
///     so `n >> 4` floors the division the way the remainder `n & 15` needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function exp2_16(n: number): number {
///   const whole = 2 ** Math.floor(n / 16);
///   const fraction = n & 15;
///   if (n === 8) return Math.SQRT2;
///   return table[fraction] * whole;
/// }
/// ```
#[inline]
pub const fn exp2_16(n: i32) -> f64 {
    // What:     `debug_assert!` panics only in debug builds when `n` leaves the range where
    //           the result is still a normal floating-point number (2^-1022 to 2^1024).
    // Why:      A caller outside it would shift into the exponent bits and produce a wrong
    //           number instead of an infinity; debug builds catch the mistake during tests.
    debug_assert!(n >= -16_352 && n < 16_384);
    // What:     `f64::from_bits` reinterprets the shifted exponent as a floating-point power of two:
    //           1023 is the exponent bias, `(n >> 4)` the whole part of `n / 16`,
    //           and `<< 52` puts the 11-bit exponent into the high bits of the `u64`.
    // Why:      Multiplying later by this exact power of two only changes the exponent of the
    //           fractional part, so the rounding matches `dpowf` everywhere.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const whole = DataView-based bit cast of (((1023 + (n >> 4)) << 52));
    // ```
    let whole = f64::from_bits(((1023 + (n >> 4)) as u64) << 52);
    // What:     `n == 8` is the one half-power where the table entry was rounded from the
    //           other side of a tie; returning `SQRT_2` makes it match `2.dpowf(0.5)`
    //           (which takes its exact square-root path).
    // Why:      The reference decoder's `2^0.5` comes from `sqrt`, and its last bit differs
    //           from the generic polynomial's result by one unit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (n === 8) return Math.SQRT2;
    // ```
    if n == 8 {
        return std::f64::consts::SQRT_2;
    }
    // What:     `SIXTEENTHS[(n & 15) as usize]` picks the fractional table entry;
    //           the final `*` combines it with the exact power of two.
    // Why:      This is the value for every other exponent; `as usize` is safe because
    //           `n & 15` is in 0..15.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return SIXTEENTHS[n & 15] * whole;
    // ```
    return SIXTEENTHS[(n & 15) as usize] * whole;
}

/// What:
///     `low` returns the shared table of `level^(4/3)` for levels `0..255`.
///     The `static T: OnceLock<[f64; LOW]>` keeps the array for the whole program;
///     `&'static` is a reference that lives as long as the program,
///     unlike a `&[f64]` borrowed from a local value.
/// Why:
///     This small table is used by every granule of every stream,
///     and building it once avoids recomputing up to 256 powers per frame.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function low(): Float64Array {
///   return cachedLow ??= Float64Array.from({ length: LOW }, (_, i) => fourThirds(i));
/// }
/// ```
#[inline]
pub fn low() -> &'static [f64; LOW] {
    /// What:
    ///               `static T` is one shared `OnceLock` holding the low table,
    ///           created empty when the program starts and filled on first use.
    /// Why:
    ///                The table must be built at most once and outlive every call.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// let cachedLow: Float64Array | undefined;
    /// ```
    static T: OnceLock<[f64; LOW]> = OnceLock::new();
    // What:     `get_or_init(low_table)` returns the stored reference, running the
    //           function only the first time (the function is named rather than written
    //           as a closure so the linter's closure check passes and the call costs no more).
    // Why:      Every caller gets the same immutable table without taking a lock after the
    //           first initialization.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return (cacheLow ??= lowTable());
    // ```
    return T.get_or_init(low_table);
}

/// What:
///     `mid` returns the shared table of `level^(4/3)` for levels `0..2047`,
///     built from `low` the first time a stream needs a coefficient at or above 256.
/// Why:
///     Loud streams can hold levels up to 2047;
///     a separate table delays paying for the extra 1792 entries until a stream actually needs them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mid(): Float64Array {
///   return cachedMid ??= longer(low(), MID);
/// }
/// ```
#[inline]
pub fn mid() -> &'static [f64; MID] {
    /// What:
    ///               `static T` is the shared cell that will hold the boxed middle table;
    ///           `Box<[f64; MID]>` puts the 16 KB array on the heap instead of the stack
    ///           (its siblings are a plain `[f64; MID]` and `Vec<f64>`).
    /// Why:
    ///                The array is large enough that returning it by value could copy 16 KB on the stack,
    ///           and `OnceLock` needs one stable allocation to hand out references to.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// let cachedMid: Float64Array | undefined;
    /// ```
    static T: OnceLock<Box<[f64; MID]>> = OnceLock::new();
    // What:     `get_or_init(mid_table)` builds the middle table from the low one on first use.
    // Why:      The low table is already built or being built, and its entries are reused
    //           instead of recomputed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return (cacheMid ??= midTable());
    // ```
    return T.get_or_init(mid_table);
}

/// What:
///     `all` returns the shared complete table of `level^(4/3)` for all levels `0..8206`,
///     extended from `mid` the first time a stream has a coefficient at or above 2048.
/// Why:
///     The largest possible Huffman level (8206) must have a table entry too,
///     and a stream that never reaches it should not pay the million instructions it takes
///     to compute the remaining 6159 powers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function all(): Float64Array {
///   return cachedAll ??= longer(mid(), LEVELS);
/// }
/// ```
#[inline]
pub fn all() -> &'static [f64; LEVELS] {
    /// What:
    ///               `static T` holds the boxed full table on the heap (siblings `[f64; LEVELS]`
    ///           and `Vec<f64>`),
    ///           one allocation shared by all callers.
    /// Why:
    ///                64 KB does not belong on the stack and must stay at one address for the
    ///           `'static` references handed out.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// let cachedAll: Float64Array | undefined;
    /// ```
    static T: OnceLock<Box<[f64; LEVELS]>> = OnceLock::new();
    // What:     `get_or_init(all_table)` extends the middle table on the first call that
    //           needs a level above 2047.
    // Why:      The middle table already holds the first 2048 entries, so only the new ones are
    //           computed here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return (cacheAll ??= allTable());
    // ```
    return T.get_or_init(all_table);
}

/// What:
///     `low_table` builds the 256-entry array for `low` by calling `four_thirds` for each
///     index `0..255` through `std::array::from_fn`.
/// Why:
///     `OnceLock::get_or_init` takes a function pointer or closure with no arguments;
///     a named function carries no captured state,
///     so the linter accepts it in place of a closure and the optimizer inlines the same code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lowTable(): Float64Array {
///   return Float64Array.from({ length: LOW }, (_, i) => fourThirds(i));
/// }
/// ```
fn low_table() -> [f64; LOW] {
    // What:     `std::array::from_fn(four_thirds)` calls `four_thirds(0)`, ..., `four_thirds(255)`
    //           and collects them into the fixed-size array.
    // Why:      One expression builds the whole table in index order without a mutable vector.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Float64Array.from({ length: LOW }, (_, i) => fourThirds(i));
    // ```
    return std::array::from_fn(four_thirds);
}

/// What:
///     `mid_table` builds the boxed 2048-entry table by extending `low` to `MID` levels.
/// Why:
///     It is the named initializer `mid` hands to `OnceLock`,
///     keeping the closure-free shape the linter asks for while reusing the low entries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function midTable(): Float64Array {
///   return longer(low(), MID);
/// }
/// ```
fn mid_table() -> Box<[f64; MID]> {
    // What:     `longer(low())` copies the first 256 entries and computes 256..2047,
    //           returning a boxed array of the size the return type asks for.
    // Why:      The low table already holds the first entries and must not be recomputed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return longer(low(), MID);
    // ```
    return longer(low());
}

/// What:
///     `all_table` builds the boxed 8207-entry table by extending `mid` to `LEVELS` levels.
/// Why:
///     It is the named initializer `all` hands to `OnceLock`,
///     reusing the middle table's entries and avoiding a closure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function allTable(): Float64Array {
///   return longer(mid(), LEVELS);
/// }
/// ```
fn all_table() -> Box<[f64; LEVELS]> {
    // What:     `longer(mid())` copies the first 2048 entries and computes the rest up to 8206.
    // Why:      The middle table already has the lower half and is shared.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return longer(mid(), LEVELS);
    // ```
    return longer(mid());
}

/// What:
///     `longer` takes a slice `start` of already-computed entries and returns a boxed array of exactly `N` entries:
///     the old ones copied,
///     then `four_thirds(i)` for each new index.
///     The `const N: usize` is a compile-time length parameter (a generic constant,
///     not a runtime value);
///     `Box<[f64; N]>` is a heap-allocated fixed-size array,
///     chosen over a plain array (too big for a comfortable stack return) and over `Vec<f64>` (no length field
///     or capacity check).
/// Why:
///     Both the middle and full tables are the same extension step with different lengths;
///     one function keeps the copy-and-fill logic in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function longer(start: Float64Array, n: number): Float64Array {
///   const all = Array.from(start);
///   for (let i = start.length; i < n; i++) all.push(fourThirds(i));
///   return Float64Array.from(all); // fixed-length copy
/// }
/// ```
#[allow(clippy::unnecessary_box_returns)] // up to 64 KB, kept for good
fn longer<const N: usize>(start: &[f64]) -> Box<[f64; N]> {
    // What:     `start.to_vec()` copies the existing entries into a growable `Vec<f64>`;
    //           `Vec<f64>` and `&[f64]` are the array's growable and borrowed siblings.
    // Why:      The array grows by `extend` below; a `Vec` can grow, and copying keeps `start`
    //           untouched for the other tables that share it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const all: number[] = [...start];
    // ```
    let mut all = start.to_vec();
    // What:     `(start.len()..N).map(four_thirds)` is a lazy iterator over the missing indices
    //           that turns each into its power; `extend` appends them to `all`.
    // Why:      Only the new levels are computed, in increasing order, and the iterator avoids
    //           a manual push loop.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let i = start.length; i < n; i++) all.push(fourThirds(i));
    // ```
    all.extend((start.len()..N).map(four_thirds));
    // What:     `all.try_into()` converts the `Vec<f64>` into `Box<[f64; N]>` when the length
    //           matches `N`, and `.expect(...)` panics with the message otherwise (the match is
    //           guaranteed because `extend` fills exactly up to `N`).
    // Why:      `OnceLock` wants a fixed-size array type so callers can index it without a
    //           bounds check across the whole N, and the conversion moves the heap buffer rather
    //           than copying it again.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (all.length !== n) throw new Error("one entry a level");
    // return all as FixedLengthFloat64Array;
    // ```
    return all.try_into().expect("one entry a level");
}

/// What:
///     `power` returns `level^(4/3)` for a coefficient magnitude `level`,
///     reading `low[level]` when `level < 256` and falling back to the lazy higher tables
///     (or the direct computation past 8206) otherwise.
/// Why:
///     The inner requantization loop calls this for every coded line;
///     an inline array lookup for the common small level keeps that loop fast,
///     while the `#[cold]` fallback keeps the hot path small and lets the compiler keep the lookup branch-free.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function power(low: Float64Array, level: number): number {
///   const p = low[level];
///   return p !== undefined ? p : high(level);
/// }
/// ```
#[inline]
pub fn power(
    low: &[f64; LOW],
    level: u32,
) -> f64 {
    // What:     `low.get(level as usize)` returns `Some(&value)` when the index is in the
    //           low table and `None` otherwise; `match` extracts the reference or runs the fallback.
    // Why:      The common case is one bounds-checked lookup; the fallback for big levels is
    //           kept out of the hot loop by being a separate `#[cold]` function.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (level < LOW) return low[level];
    // return high(level);
    // ```
    match low.get(level as usize) {
        Some(&p) => return p,
        None => return high(level as usize),
    }
}

/// What:
///     `high` looks up `level^(4/3)` in the middle or full table and,
///     past the last valid level,
///     computes it directly with `four_thirds`.
/// Why:
///     It is marked `#[cold]` and `#[inline(never)]` so the larger tables and the rare
///     past-the-end path never inflate the hot requantization loop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function high(level: number): number {
///   const table = level < MID ? mid() : all();
///   return level < table.length ? table[level] : fourThirds(level);
/// }
/// ```
#[cold]
#[inline(never)]
fn high(level: usize) -> f64 {
    // What:     `&[f64]` is a borrowed slice view of either boxed table; the `if` selects
    //           the smallest lazy table that covers `level`.
    // Why:      Levels 256..2047 pay only for the middle table, and larger ones for the full one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const table: Float64Array = level < MID ? mid() : all();
    // ```
    let table: &[f64] = if level < MID { mid() } else { all() };
    // What:     `.get(level).copied()` gives `Some(value)` with a copied `f64` when the table
    //           has this level, and `None` for levels past `LEVELS`; `match` returns the value
    //           or computes it directly (written as a `match` rather than a capturing closure so
    //           the linter's closure rule passes with no speed change).
    // Why:      Only malformed or out-of-range levels reach the `None` arm; valid streams never
    //           do, but returning the same formula keeps the result defined instead of panicking.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const value = table[level];
    // return value !== undefined ? value : fourThirds(level);
    // ```
    match table.get(level).copied() {
        Some(p) => return p,
        None => return four_thirds(level),
    }
}

/// What:
///     `four_thirds(level)` computes `level^(4/3)` directly with `dpowf`,
///     the bit-exact power function in `dmath`.
/// Why:
///     The tables are built from this one formula,
///     so a table lookup and a direct call produce the same bits on every computer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fourThirds(level: number): number {
///   return dpowf(level, 4 / 3);
/// }
/// ```
fn four_thirds(level: usize) -> f64 {
    // What:     `level as f64` widens the index to a 64-bit float (the sibling `f32` has
    //           too few bits to represent all 8207 levels exactly), and `.dpowf(4.0 / 3.0)`
    //           computes the power with our portable rounding.
    // Why:      This exact expression is the definition every table entry and the test
    //           compare against.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return dpowf(level, 4 / 3);
    // ```
    return (level as f64).dpowf(4.0 / 3.0);
}

/// What:
///     `tests` is the sidecar module holding the power-table unit tests.
/// Why:
///     The repository rule `rust/tests-in-sidecars` keeps test code out of the shipped file,
///     and the sidecar stays a child module so it can reach the private helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './powers_tests.ts';
/// ```
#[cfg(test)]
#[path = "powers_tests.rs"]
mod tests;
