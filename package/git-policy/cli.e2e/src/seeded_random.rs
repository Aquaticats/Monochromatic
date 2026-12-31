//! What:
//!  The replayable pseudo-random source for end-to-end workloads:
//!  a Mulberry32 generator seeded by JavaScript numbers,
//!  FNV-1a child-seed derivation over UTF-16 code units,
//!  and decimal seed parsing.
//! Why:
//!  One printed seed must replay every scenario's decisions,
//!  and the Rust runner must make the same decisions as the TypeScript reference for the recorded seeds `0`,
//!  `1` and `4294967295`.
//!  The generator keeps JavaScript's 32-bit wrapping arithmetic,
//!  negative-zero acceptance and exact rejection behavior.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // createSeededRandom, deriveSeed, parseSeed, SeededRandom, SeededRandomError
//! ```

/// Import the JavaScript string model that keeps unpaired UTF-16 surrogates.
/// What:
///     `JavaScriptText` is the sibling type that stores `Vec<u16>` rather than a Rust `String`,
/// so labels retain exact JavaScript code units.
/// Why:
///     Derivation hashes every UTF-16 index,
/// including unpaired surrogates,
///     which valid Rust UTF-8 text cannot hold.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { JavaScriptText } from './seeded-random-javascript-text';
/// ```
use crate::seeded_random_javascript_text::JavaScriptText;
/// Import JavaScript number spelling and whitespace trimming used by validation and parsing.
/// What:
///     `javascript_number_to_string` spells numbers for captured error messages
///     and derivation text,
/// while `trim_javascript_whitespace` mirrors `trim()`.
/// Why:
///     Rust's own formatting and trimming differ at negative zero,
///     exponent thresholds,
/// infinities and the no-break space.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { javascriptNumberToString, trimJavaScriptWhitespace } from './seeded-random-number-text';
/// ```
use crate::seeded_random_number_text::{
    is_safe_integer,
    javascript_number_to_string,
};
/// Import the trim of both ends as JavaScript does it.
use monochromatic_javascript_text::trim_javascript as trim_javascript_whitespace;

/// What:
///  The number one greater than the largest seed,
///  so seeds are `0..SEED_MODULUS`.
/// Why:
///  JavaScript's `createSeededRandom` and `parseSeed` share this exclusive upper bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const SEED_MODULUS = 4_294_967_296;
/// ```
pub const SEED_MODULUS: f64 = 4_294_967_296.0;

/// What:
///  The same seed upper bound as an exact unsigned integer.
/// Why:
///  Decimal seed parsing accumulates digits in `u64` before converting the
///  accepted value to the JavaScript-number seed,
///  so it needs the bound as an integer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SEED_MODULUS_INTEGER = 4_294_967_296n;
/// ```
const SEED_MODULUS_INTEGER: u64 = 4_294_967_296;

/// What:
///  FNV-1a 32-bit offset basis.
/// Why:
///  Child-seed derivation starts from this fixed hash value before the text walk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FNV_OFFSET = 0x81_1C_9D_C5;
/// ```
const FNV_OFFSET: u32 = 0x811C_9DC5;

/// What:
///  FNV-1a 32-bit prime.
/// Why:
///  Each hashed UTF-16 value multiplies the mixed hash by this constant modulo 2^32.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FNV_PRIME = 0x01_00_01_93;
/// ```
const FNV_PRIME: u32 = 0x0100_0193;

/// What:
///  Mulberry32 increment constant.
/// Why:
///  Every `next()` advances the generator state by adding this value modulo 2^32.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MULBERRY_INCREMENT = 0x6D_2B_79_F5;
/// ```
const MULBERRY_INCREMENT: u32 = 0x6D2B_79F5;

/// What:
///  Mulberry32 first shift.
/// Why:
///  The first mixing round xors the state with itself shifted right by this count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHIFT_A = 15;
/// ```
const SHIFT_A: u32 = 15;

/// What:
///  Mulberry32 second shift.
/// Why:
///  The inner mixing round xors its value with itself shifted right by this count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHIFT_B = 7;
/// ```
const SHIFT_B: u32 = 7;

/// What:
///  Mulberry32 final shift.
/// Why:
///  The final output xors the mixed value with itself shifted right by this count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHIFT_C = 14;
/// ```
const SHIFT_C: u32 = 14;

/// What:
///  Mulberry32 mixing multiplier.
/// Why:
///  It is or-ed with the first mixing value before multiplying the second round.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MIX_MULTIPLIER = 61;
/// ```
const MIX_MULTIPLIER: u32 = 61;

/// What:
///  An invalid seed text,
///  seed number,
///  integer range or empty pick request.
/// Why:
///  Every rejected seeded-random operation reports the same error type and exact message as the JavaScript reference,
///  so callers can distinguish it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class SeededRandomError extends Error {
///   constructor(message: string) {
///     super(message);
///     this.name = 'SeededRandomError';
///   }
/// }
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SeededRandomError {
    /// What:
    ///  The human-readable reason carried by the error.
    /// Why:
    ///  `String` owns the message so the error can outlive the call that made it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// message: string;
    /// ```
    message: String,
}

/// What:
///  Construction and inspection of a `SeededRandomError`.
/// Why:
///  Tests and callers compare its name and message against the captured TypeScript oracle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class SeededRandomError { name = 'SeededRandomError'; message: string; }
/// ```
impl SeededRandomError {
    /// What:
    ///  Build an error with the given message.
    /// Why:
    ///  Validation paths and callers both need one constructor for a reason string.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new SeededRandomError(message);
    /// ```
    pub fn new(message: impl Into<String>) -> Self {
        // What: `.into()` converts the borrowed or owned input into the owned `String` field.
        // Why: The error keeps its message after the caller's source value is gone.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { message: String(message) };
        // ```
        let owned: String = message.into();
        // What: Construct the error with the owned message field.
        // Why: The struct has one private field that owns the text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return new SeededRandomError(owned);
        // ```
        return Self {
            message: owned,
        };
    }

    /// What:
    ///  Borrow the error's message.
    /// Why:
    ///  Fixtures compare exact rejection text without moving the error.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.message
    /// ```
    pub fn message(&self) -> &str {
        // What: `.as_str()` borrows the owned String as a string slice.
        // Why: The caller reads the text without taking ownership.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.message;
        // ```
        return self.message.as_str();
    }

    /// What:
    ///  The JavaScript error class name.
    /// Why:
    ///  Captured error objects record `name: "SeededRandomError"` beside the message.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.name // 'SeededRandomError'
    /// ```
    pub const fn name(&self) -> &'static str {
        // What: Return the fixed class name string.
        // Why: Every error of this type has the same JavaScript name.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return 'SeededRandomError';
        // ```
        return "SeededRandomError";
    }
}

/// What:
///  Display a `SeededRandomError` as its message.
/// Why:
///  Rust diagnostics print the error's reason using its `Display` implementation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error.message
/// ```
impl std::fmt::Display for SeededRandomError {
    /// What:
    ///  Write the error's message into the formatter.
    /// Why:
    ///  `format!("{error}")` and error reporting show the captured reason.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// formatter.write(this.message);
    /// ```
    fn fmt(
        &self,
        formatter: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        // What: `.fmt(formatter)` writes the owned message through `Display for String`.
        // Why: It preserves the exact reason text without adding a prefix.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // formatter.write(this.message);
        // ```
        return self.message.fmt(formatter);
    }
}

/// What:
///  Mark `SeededRandomError` as a standard library error.
/// Why:
///  Callers and `?` can use the error with `Box<dyn std::error::Error>` and error chains.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // extends Error
/// ```
impl std::error::Error for SeededRandomError {}

/// What:
///  The result of parsing seed text:
///  the seed number and whether a fresh value was used.
/// Why:
///  Callers print or build a generator from the seed and need to know whether a missing value generated a fresh one;
///  the fresh callback result stays unvalidated.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ParsedSeed = { seed: number; generated: boolean };
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ParsedSeed {
    /// What:
    ///  The parsed or freshly generated seed as a JavaScript number.
    /// Why:
    ///  `f64` (not `u32`) preserves negative zero and unvalidated fresh values
    ///  such as `-1` or `4294967296` that the fixture records.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// seed: number;
    /// ```
    pub seed: f64,
    /// What:
    ///  Whether the fresh callback supplied the seed instead of decimal text.
    /// Why:
    ///  The caller reports that a new seed was generated when this is true.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// generated: boolean;
    /// ```
    pub generated: bool,
}

/// What:
///  A deterministic random source whose state advances on each draw.
/// Why:
///  Scenario decisions derive from one seed and replay in the same order as the TypeScript reference;
///  the type is convenient for Rust scenario code through `SeededRandom::new(seed)` and `fork(label)`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SeededRandom = { seed: number; next(): number; integer(...): number; ... };
/// ```
#[derive(Clone, Debug)]
pub struct SeededRandom {
    /// What:
    ///  The initial seed as a JavaScript number,
    ///  preserving negative zero.
    /// Why:
    ///  `fork` derives from the initial seed rather than current state,
    ///  and `-0` stays distinguishable by its sign bit even though draws match `0`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// seed: number;
    /// ```
    seed: f64,
    /// What:
    ///  The Mulberry32 state advanced by each draw.
    /// Why:
    ///  `u32` (not `u64`) matches the 32-bit wrapping arithmetic and makes `wrapping_add` and `wrapping_mul` explicit.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// let stateValue: number; // always a uint32
    /// ```
    state: u32,
}

/// What:
///  Create a seeded random source from a JavaScript-number seed.
/// Why:
///  This free function mirrors the TypeScript export and rejects the same
///  non-integers and out-of-range numbers with the same messages.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function createSeededRandom(seed: number): SeededRandom
/// ```
pub fn create_seeded_random(seed: f64) -> Result<SeededRandom, SeededRandomError> {
    // What: Delegate validation and construction to the type's JavaScript-number constructor.
    // Why: One validation rule serves the free function, `fork` and direct callers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return SeededRandom.fromNumber(seed);
    // ```
    return SeededRandom::from_number(seed);
}

/// What:
///  Compare two `(key, index)` pairs by their float key.
/// Why:
///  Passing this named function to the stable sort keeps the key comparison free
///  of a capturing closure while preserving the input index on equal keys.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function compareKeyedIndices(left, right) { return left.key - right.key; }
/// ```
fn compare_keyed_indices(
    left: &(f64, usize),
    right: &(f64, usize),
) -> std::cmp::Ordering {
    // What: `.total_cmp` compares the two finite non-negative keys numerically.
    // Why: Keys are finite floats in `[0, 1)`, where total ordering matches `left.key - right.key`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return left.key - right.key;
    // ```
    return left.0.total_cmp(&right.0);
}

/// What:
///  Tell whether one character is an ASCII decimal digit.
/// Why:
///  The seed text check accepts only `0` through `9`,
///  and a named predicate avoids an uncaptured closure passed to `all`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// (character) => '0123456789'.includes(character)
/// ```
fn is_ascii_decimal_digit(character: char) -> bool {
    // What: `.is_ascii_digit()` accepts only `0` through `9`, matching DECIMAL_DIGITS.
    // Why: Non-ASCII digits such as full-width numerals are rejected.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return "0123456789".includes(character);
    // ```
    return character.is_ascii_digit();
}

/// What:
///  Operations the seeded random source offers.
/// Why:
///  Mirrors the TypeScript `SeededRandom` closure object with explicit
///  mutable state and Rust-idiomatic integer results.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // next, integer, pick, shuffle, fork, plus seed and constructor helpers
/// ```
impl SeededRandom {
    /// What:
    ///  Create a source from an unsigned 32-bit Rust seed.
    /// Why:
    ///  Scenario harness seeds are already validated `u32` values,
    ///  so this constructor is infallible and convenient for ordinary Rust callers.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// SeededRandom.new(1);
    /// ```
    pub fn new(seed: u32) -> Self {
        // What: `f64::from(seed)` widens the u32 seed without losing any bit.
        // Why: The JavaScript seed property is a number while state stays u32.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const seedNumber = seed;
        // ```
        let seed_number: f64 = f64::from(seed);
        // What: Construct the generator with the seed number and initial state.
        // Why: Mulberry32 starts its state at the seed value itself.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { seed: seedNumber, state: seed };
        // ```
        return Self {
            seed: seed_number,
            state: seed,
        };
    }

    /// What:
    ///  Create a source from a JavaScript number,
    ///  validating it as an unsigned 32-bit integer.
    /// Why:
    ///  The JavaScript constructor accepts `-0` and refuses fractional,
    ///  negative,
    ///  too-large and non-finite numbers,
    ///  preserving the exact error message.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// SeededRandom.fromNumber(seed)
    /// ```
    pub fn from_number(seed: f64) -> Result<Self, SeededRandomError> {
        // What: A valid seed is a safe integer at least zero and below SEED_MODULUS.
        // Why: `Number.isSafeInteger(seed) || seed < 0 || seed >= SEED_MODULUS`
        //  is the reference's rejection condition, where -0 compares equal to zero.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!Number.isSafeInteger(seed) || seed < 0 || seed >= SEED_MODULUS) throw ...
        // ```
        let is_valid_seed: bool = is_safe_integer(seed) && (0.0..SEED_MODULUS).contains(&seed);
        if !is_valid_seed {
            // What: `format!(...)` builds the captured message with JavaScript number spelling.
            // Why: The fixture pins the error text for every invalid seed.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new SeededRandomError(`seed must be an unsigned 32-bit integer, got ${String(seed)}`);
            // ```
            let message: String = format!(
                "seed must be an unsigned 32-bit integer, got {}",
                javascript_number_to_string(seed)
            );
            // What: `Err(SeededRandomError::new(message))` returns the failure variant.
            // Why: The caller receives the exact reason as a typed error.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new SeededRandomError(message);
            // ```
            return Err(SeededRandomError::new(message));
        }
        // What: Casting the validated number to `u32` gives Mulberry32's initial state.
        // Why: Every accepted value is an exact integer in `0..=u32::MAX`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const state = seed >>> 0;
        // ```
        let state: u32 = seed as u32;
        // What: Construct the source while keeping the original number seed, including its sign.
        // Why: `seed` property must remain `-0` when the input was negative zero.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { seed, state };
        // ```
        return Ok(Self {
            seed,
            state,
        });
    }

    /// What:
    ///  The initial seed as a JavaScript number,
    ///  preserving negative zero.
    /// Why:
    ///  Callers and tests inspect the seed property that `fork` uses.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// random.seed
    /// ```
    pub fn seed(&self) -> f64 {
        // What: Return the stored initial seed number unchanged.
        // Why: Negative zero's sign bit survives because no arithmetic touches it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.seed;
        // ```
        return self.seed;
    }

    /// What:
    ///  The initial seed as a `u32` for Rust callers.
    /// Why:
    ///  Harness code commonly needs the validated unsigned seed without casting.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// random.seed >>> 0
    /// ```
    pub fn seed_u32(&self) -> u32 {
        // What: Cast the stored number to u32; valid seeds fit exactly.
        // Why: A validated seed is always in the u32 range.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.seed >>> 0;
        // ```
        return self.seed as u32;
    }

    /// What:
    ///  Draw the next float in `[0, 1)` and advance the generator state.
    /// Why:
    ///  This is the Mulberry32 sequence every other operation consumes in order,
    ///  and wrapping 32-bit arithmetic reproduces JavaScript's bit patterns exactly.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// state = (state + 0x6D2B79F5) >>> 0;
    /// const first = Math.imul(state ^ (state >>> 15), state | 1);
    /// const second = first ^ (first + Math.imul(first ^ (first >>> 7), first | 61));
    /// return ((second ^ (second >>> 14)) >>> 0) / 4294967296;
    /// ```
    pub fn next_float(&mut self) -> f64 {
        // What: `.wrapping_add` adds the increment modulo 2^32, like JavaScript `>>> 0`.
        // Why: The state is unsigned 32-bit; overflow must wrap rather than fail.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // state = (state + MULBERRY_INCREMENT) >>> 0;
        // ```
        self.state = self.state.wrapping_add(MULBERRY_INCREMENT);
        // What: Shift the unsigned state right by SHIFT_A and xor it back into the state.
        // Why: `u32 >>` is JavaScript's unsigned `>>>`, unlike signed shift.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const mixedA = state ^ (state >>> 15);
        // ```
        let mixed_a: u32 = self.state ^ (self.state >> SHIFT_A);
        // What: Multiply by the state or-ed with 1 using wrapping 32-bit multiplication.
        // Why: `Math.imul` keeps the low 32 bits even when the product exceeds a safe integer range.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const first = Math.imul(mixedA, state | 1);
        // ```
        let first: u32 = mixed_a.wrapping_mul(self.state | 1);
        // What: Second mixing input xors `first` with itself shifted right by SHIFT_B.
        // Why: It is the first factor inside `Math.imul` for the inner round.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const innerInput = first ^ (first >>> 7);
        // ```
        let inner_input: u32 = first ^ (first >> SHIFT_B);
        // What: Multiply that inner input by `first | MIX_MULTIPLIER` modulo 2^32.
        // Why: This reproduces the inner `Math.imul` term bit for bit.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const inner = Math.imul(innerInput, first | 61);
        // ```
        let inner: u32 = inner_input.wrapping_mul(first | MIX_MULTIPLIER);
        // What: Add the inner product to `first` modulo 2^32.
        // Why: JavaScript adds as a double and then xor truncates to 32 bits, same as wrapping add here.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const added = first + inner;
        // ```
        let added: u32 = first.wrapping_add(inner);
        // What: Xor `first` with the added value to form the second round result.
        // Why: This is the outer xor in the Mulberry32 formula.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const second = first ^ added;
        // ```
        let second: u32 = first ^ added;
        // What: Fold the high bits down by shifting right SHIFT_C and xor.
        // Why: It finishes the avalanche step before converting to a float.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const mixed = (second ^ (second >>> 14)) >>> 0;
        // ```
        let mixed: u32 = second ^ (second >> SHIFT_C);
        // What: Divide the unsigned 32-bit result by SEED_MODULUS to place it in `[0, 1)`.
        // Why: The modulus is exactly 2^32 and the division is an exact binary scaling.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return mixed / SEED_MODULUS;
        // ```
        let value: f64 = f64::from(mixed) / SEED_MODULUS;
        // What: Return the drawn float.
        // Why: Every higher operation scales this sequence value.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return value;
        // ```
        return value;
    }

    /// What:
    ///  Draw an integer in the inclusive range after JavaScript's safe-integer validation.
    /// Why:
    ///  Scenario counts,
    ///  offsets and indices use this draw,
    ///  and rejected ranges must leave the generator state unchanged with the captured message.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// integer({ min, max }) {
    ///   if (!Number.isSafeInteger(min) || !Number.isSafeInteger(max) || max < min) throw ...
    ///   return min + Math.floor(next() * ((max - min) + 1));
    /// }
    /// ```
    pub fn integer(
        &mut self,
        min: f64,
        max: f64,
    ) -> Result<i64, SeededRandomError> {
        // What: Both bounds must be safe integers and max may not be smaller than min.
        // Why: Validation happens before `next()` so refused requests do not advance state.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!Number.isSafeInteger(min) || !Number.isSafeInteger(max) || max < min) throw ...
        // ```
        let has_valid_range: bool = is_safe_integer(min) && is_safe_integer(max) && max >= min;
        if !has_valid_range {
            // What: Build the exact captured range error with JavaScript number spelling.
            // Why: Fixtures pin both bounds in the message, including fractional values.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new SeededRandomError(`invalid integer range ${String(min)}..${String(max)}`);
            // ```
            let message: String = format!(
                "invalid integer range {}..{}",
                javascript_number_to_string(min),
                javascript_number_to_string(max)
            );
            // What: Return the validation failure without drawing.
            // Why: State must stay exactly where it was after a rejected request.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new SeededRandomError(message);
            // ```
            return Err(SeededRandomError::new(message));
        }
        // What: Count inclusive values in the range as a JavaScript double.
        // Why: The multiplication order `(max - min) + 1` matches the reference.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const span = (max - min) + 1;
        // ```
        let span: f64 = (max - min) + 1.0;
        // What: Draw one float, advancing state once.
        // Why: `integer` always consumes exactly one draw on a valid range, even when min equals max.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const value = next();
        // ```
        let value: f64 = self.next_float();
        // What: Multiply and floor to choose an offset within the inclusive span.
        // Why: JavaScript uses `Math.floor(next() * span)`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const offset = Math.floor(value * span);
        // ```
        let offset: f64 = (value * span).floor();
        // What: Add the offset to the lower bound in double arithmetic.
        // Why: Adding after flooring keeps negative ranges and large safe bounds exact.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const chosen = min + offset;
        // ```
        let chosen: f64 = min + offset;
        // What: Convert the safe integral result to `i64` for convenient Rust consumers.
        // Why: Every safe integer result fits `i64`, and the floor+integer bound is integral.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return Math.trunc(chosen);
        // ```
        let chosen_integer: i64 = chosen as i64;
        // What: Return the chosen integer.
        // Why: Higher operations use it as index, count or offset.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return chosen;
        // ```
        return Ok(chosen_integer);
    }

    /// What:
    ///  Draw an integer from Rust `i64` bounds as a convenience wrapper.
    /// Why:
    ///  Harness code holding integer constants can call the generator without writing floating-point suffixes,
    ///  while still getting JavaScript validation.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// random.integer({ min, max });
    /// ```
    pub fn integer_i64(
        &mut self,
        min: i64,
        max: i64,
    ) -> Result<i64, SeededRandomError> {
        // What: Convert both i64 bounds to f64 for the JavaScript-compatible check.
        // Why: Values beyond safe integers are then rejected by the shared validation.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const minNumber = Number(min);
        // const maxNumber = Number(max);
        // ```
        let min_number: f64 = min as f64;
        let max_number: f64 = max as f64;
        // What: Delegate the draw to the JavaScript-number method and propagate its result.
        // Why: The `?` operator returns early on a range error and otherwise unwraps the integer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return random.integer({ min: minNumber, max: maxNumber }); // throws on refusal
        // ```
        return self.integer(min_number, max_number);
    }

    /// What:
    ///  Pick one element from a non-empty slice,
    ///  advancing state once.
    /// Why:
    ///  Scenario code chooses files,
    ///  actions and identifiers through `pick`;
    ///  an empty slice is refused before any draw.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// pick(items) {
    ///   if (items.length === 0) throw new SeededRandomError('cannot pick from an empty array');
    ///   return items[integer({ min: 0, max: items.length - 1 })];
    /// }
    /// ```
    pub fn pick<'a, T>(
        &mut self,
        items: &'a [T],
    ) -> Result<&'a T, SeededRandomError> {
        // What: An empty slice has no element to choose.
        // Why: The reference refuses it before drawing, so the sequence is untouched.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (items.length === 0) throw new SeededRandomError('cannot pick from an empty array');
        // ```
        if items.is_empty() {
            // What: Return the fixed empty-pick error.
            // Why: The caller named an unusable array before any state transition.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new SeededRandomError('cannot pick from an empty array');
            // ```
            return Err(SeededRandomError::new("cannot pick from an empty array"));
        }
        // What: The largest valid index is the slice length minus one, converted to f64.
        // Why: The reference calls its inclusive integer draw over `0..items.length - 1`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const max = items.length - 1;
        // ```
        let max_index: f64 = (items.len() - 1) as f64;
        // What: Draw the index with `integer`, propagating a range error.
        // Why: The `?` operator returns the error while keeping the state change already made.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const index = this.integer({ min: 0, max: items.length - 1 });
        // ```
        let index: i64 = self.integer(0.0, max_index)?;
        // What: Convert the non-negative index to usize for slice access.
        // Why: Slice indexing uses platform `usize`; the validated range is non-negative.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const at = index;
        // ```
        let at: usize = usize::try_from(index)
            // What: `.expect(...)` unwraps the validated index conversion or panics.
            // Why: The integer draw never returns a negative index for this range.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const at = index;
            // ```
            .expect("a picked non-negative index fits in usize");
        // What: `.get(at)` returns `Option<&T>` because the index could theoretically be absent.
        // Why: The reference checks `chosen === undefined` after its draw.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const chosen = items[at];
        // ```
        let chosen: Option<&'a T> = items.get(at);
        match chosen {
            // What: `Some(item)` extracts the present reference to the chosen element.
            // Why: A present element is returned unchanged.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return chosen;
            // ```
            Some(item) => return Ok(item),
            // What: `None` is the absent branch after the draw.
            // Why: The reference raises the same empty-array message when the chosen value is undefined.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new SeededRandomError('cannot pick from an empty array');
            // ```
            None => return Err(SeededRandomError::new("cannot pick from an empty array")),
        }
    }

    /// What:
    ///  Pick one present element from a slice whose entries model JavaScript `undefined`.
    /// Why:
    ///  JavaScript `pick([undefined])` draws once and then raises the empty-pick message;
    ///  `Option<T>` represents each present or undefined element so the
    ///  Rust port can reproduce that state transition exactly.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// pick(items: Array<T | undefined>): T
    /// ```
    pub fn pick_optional<'a, T>(
        &mut self,
        items: &'a [Option<T>],
    ) -> Result<&'a T, SeededRandomError> {
        // What: An empty slice is refused before any draw just like `pick`.
        // Why: The length check happens before index selection in the reference.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (items.length === 0) throw new SeededRandomError('cannot pick from an empty array');
        // ```
        if items.is_empty() {
            // What: Return the fixed empty-pick error without drawing.
            // Why: No element exists even as an undefined slot.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new SeededRandomError('cannot pick from an empty array');
            // ```
            return Err(SeededRandomError::new("cannot pick from an empty array"));
        }
        // What: Compute the inclusive upper index for the draw.
        // Why: Pick chooses an index across every slot including undefined ones.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const max = items.length - 1;
        // ```
        let max_index: f64 = (items.len() - 1) as f64;
        // What: Draw the index, propagating any error.
        // Why: The draw advances state before the undefined check, as in JavaScript.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const index = this.integer({ min: 0, max: items.length - 1 });
        // ```
        let index: i64 = self.integer(0.0, max_index)?;
        // What: Convert the index to usize for slice access.
        // Why: The validated index is non-negative and within the slice.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const at = index;
        // ```
        let at: usize = usize::try_from(index)
            // What: `.expect(...)` unwraps the non-negative index conversion.
            // Why: A draw in `0..items.length - 1` can never be negative.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const at = index;
            // ```
            .expect("a picked non-negative index fits in usize");
        // What: `.get(at)` yields the optional slot, whose value may be `None` for JavaScript undefined.
        // Why: The reference treats an undefined chosen value as the empty-pick failure.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const chosen = items[at];
        // ```
        let chosen: Option<&'a Option<T>> = items.get(at);
        match chosen {
            // What: `Some(Some(item))` means the slot exists and holds a defined value.
            // Why: Only a defined value can be returned to the caller.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (chosen !== undefined) return chosen;
            // ```
            Some(Some(item)) => return Ok(item),
            // What: `Some(None)` means the drawn slot held JavaScript undefined.
            // Why: The reference draws first and then raises the same empty-array message.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new SeededRandomError('cannot pick from an empty array');
            // ```
            Some(None) => {
                return Err(SeededRandomError::new("cannot pick from an empty array"));
            }
            // What: `None` means the index was absent after the draw.
            // Why: The reference treats an absent slot the same as undefined.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new SeededRandomError('cannot pick from an empty array');
            // ```
            None => return Err(SeededRandomError::new("cannot pick from an empty array")),
        }
    }

    /// What:
    ///  Return a shuffled copy of a slice while leaving the input unchanged.
    /// Why:
    ///  Workloads reorder candidate paths or actors reproducibly;
    ///  stable sorting by one fresh key per element matches JavaScript `toSorted`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// shuffle(items) {
    ///   return items.map(item => ({ key: next(), item }))
    ///     .toSorted((left, right) => left.key - right.key)
    ///     .map(entry => entry.item);
    /// }
    /// ```
    pub fn shuffle<T: Clone>(
        &mut self,
        items: &[T],
    ) -> Vec<T> {
        // What: Draw one key for every input position in original order.
        // Why: Keys are consumed from the sequence before any sorting happens.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const keyed = items.map(item => ({ key: next(), item }));
        // ```
        let mut keys: Vec<f64> = Vec::with_capacity(items.len());
        for _ in items {
            // What: `self.next_float()` produces the next key float and advances state.
            // Why: Every item, including a single or duplicate item, consumes exactly one draw.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const key = next();
            // ```
            let key: f64 = self.next_float();
            // What: `.push(key)` appends the key for this input position.
            // Why: Keys stay aligned with original indices.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // keys.push(key);
            // ```
            keys.push(key);
        }
        // What: Pair each key with its original input index for a stable sort.
        // Why: Sorting pairs avoids moving generic values and preserves duplicate items.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const order = items.map((_, index) => ({ key: keys[index], index }));
        // ```
        let mut keyed_order: Vec<(f64, usize)> = Vec::with_capacity(items.len());
        for (index, key) in keys.into_iter().enumerate() {
            // What: `.push((key, index))` records one key with its original position.
            // Why: The comparator orders by key while equal keys keep index order.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // order.push({ key, index });
            // ```
            keyed_order.push((key, index));
        }
        // What: `.sort_by(...)` performs a stable sort with the named key comparator.
        // Why: JavaScript `toSorted` is stable, so equal keys keep original order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // order.sort((left, right) => left.key - right.key);
        // ```
        keyed_order.sort_by(compare_keyed_indices);
        // What: `Vec::with_capacity` allocates room for the shuffled copy.
        // Why: Every input element appears once in the returned copy.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const result = [];
        // ```
        let mut shuffled: Vec<T> = Vec::with_capacity(items.len());
        for (_key, index) in keyed_order {
            // What: `.clone()` duplicates the chosen item to keep the input slice untouched.
            // Why: The reference returns mapped item values without mutating its input.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // result.push(items[index]);
            // ```
            let item: T = items[index].clone();
            // What: `.push(item)` appends the copied item to the output order.
            // Why: The output must contain the shuffled sequence.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // result.push(item);
            // ```
            shuffled.push(item);
        }
        // What: Return the shuffled copy.
        // Why: The caller receives a new Vec order while the original slice stays unchanged.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return result;
        // ```
        return shuffled;
    }

    /// What:
    ///  Create an independent child source from this source's initial seed and a label.
    /// Why:
    ///  Forks let scenarios filter or reorder work without shifting another scenario's decisions;
    ///  the parent state is never advanced by a fork.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// fork(label) { return createSeededRandom(deriveSeed({ seed, label })); }
    /// ```
    pub fn fork(
        &self,
        label: impl Into<JavaScriptText>,
    ) -> SeededRandom {
        // What: Derive a child seed from the initial seed number and label text.
        // Why: The reference hashes `this.seed`, not the current generator state.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const derived = deriveSeed({ seed: this.seed, label });
        // ```
        let derived_seed: u32 = derive_seed_from_number(self.seed, label);
        // What: Build the independent child source from the derived unsigned seed.
        // Why: A derived FNV-1a value is always a valid u32 seed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return createSeededRandom(derived);
        // ```
        return SeededRandom::new(derived_seed);
    }
}

/// What:
///  Derive an unsigned 32-bit child seed from a `u32` seed and label with FNV-1a.
/// Why:
///  Rust scenario code usually holds a validated `u32` seed and a plain label,
///  so this is the convenient entry point for child derivation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// deriveSeed({ seed, label })
/// ```
pub fn derive_seed(
    seed: u32,
    label: impl Into<JavaScriptText>,
) -> u32 {
    // What: Widen the u32 seed to the JavaScript-number value used in the hashed text.
    // Why: The derivation text starts with `String(seed)`; the number is exact.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const seedNumber = seed;
    // ```
    let seed_number: f64 = f64::from(seed);
    // What: Delegate hashing to the JavaScript-number derivation.
    // Why: Both entry points share one text-building and FNV-1a implementation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return deriveSeedFromNumber(seedNumber, label);
    // ```
    return derive_seed_from_number(seed_number, label);
}

/// What:
///  Derive an unsigned 32-bit child seed from a JavaScript-number seed and label.
/// Why:
///  The hashed text is `<String(seed)>:<label>` encoded as UTF-16 code units,
///  and every index hashes `text.codePointAt(index)` exactly as the reference does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function deriveSeed({ seed, label }) {
///   const text = `${String(seed)}:${label}`;
///   return Array.from({ length: text.length }, (_, i) => text.codePointAt(i) ?? 0)
///     .reduce((hash, unit) => Math.imul(hash ^ unit, FNV_PRIME) >>> 0, FNV_OFFSET);
/// }
/// ```
pub fn derive_seed_from_number(
    seed: f64,
    label: impl Into<JavaScriptText>,
) -> u32 {
    // What: Convert the label into exact UTF-16 code units.
    // Why: Labels may contain astral characters or unpaired surrogates.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const labelText = label;
    // ```
    let label_text: JavaScriptText = label.into();
    // What: Build the decimal seed text in JavaScript number spelling.
    // Why: JavaScript `String(seed)` normalizes `-0` to `0`, exponents and negatives.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const seedText = String(seed);
    // ```
    let seed_text: String = javascript_number_to_string(seed);
    // What: Start the combined `seed:label` UTF-16 code-unit vector.
    // Why: The hash walks one text with the colon between seed text and label.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = `${seedText}:${labelText}`;
    // ```
    let mut code_units: Vec<u16> = Vec::new();
    code_units.extend(seed_text.encode_utf16());
    // What: Push the colon code unit U+003A between the seed and label.
    // Why: The reference template includes the literal colon.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // codeUnits.push(":".charCodeAt(0));
    // ```
    code_units.push(u16::from(b':'));
    code_units.extend_from_slice(label_text.code_units());
    // What: Wrap the combined units in `JavaScriptText` for indexed codePointAt reads.
    // Why: It exposes the same `codePointAt(index)` operation the reference calls.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = { codeUnits };
    // ```
    let text: JavaScriptText = JavaScriptText::from_code_units(code_units);
    // What: Start the FNV-1a hash from its 32-bit offset basis.
    // Why: Every derivation begins from this fixed value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let hash = FNV_OFFSET;
    // ```
    let mut hash: u32 = FNV_OFFSET;
    // What: Visit every UTF-16 index from zero through text length minus one.
    // Why: JavaScript `Array.from({length: text.length})` iterates exactly those indices.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let index = 0; index < text.length; index += 1) { ... }
    // ```
    for index in 0..text.utf16_length() {
        // What: Read the codePointAt value for this index, or zero if absent.
        // Why: The reference `text.codePointAt(index) ?? 0` hashes that exact numeric value.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const unit = text.codePointAt(index) ?? 0;
        // ```
        let unit: u32 = text.code_point_at(index).unwrap_or(0);
        // What: Xor the hash with the unit and multiply by FNV_PRIME modulo 2^32.
        // Why: `Math.imul(...) >>> 0` is exactly u32 wrapping multiplication.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // hash = Math.imul(hash ^ unit, FNV_PRIME) >>> 0;
        // ```
        hash = (hash ^ unit).wrapping_mul(FNV_PRIME);
    }
    // What: Return the final unsigned 32-bit hash.
    // Why: That value is the child seed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return hash;
    // ```
    return hash;
}

/// What:
///  Parse decimal seed text or generate a fresh seed from a callback.
/// Why:
///  The runner accepts an unsigned 32-bit decimal seed and,
///  when the text is blank,
///  asks the callback for a fresh one without validating the callback's result,
///  matching the captured `parseSeed` behavior.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseSeed({ text, fresh }): { seed: number; generated: boolean }
/// ```
pub fn parse_seed<F>(
    text: &str,
    fresh: F,
) -> Result<ParsedSeed, SeededRandomError>
where
    F: FnOnce() -> f64,
{
    // What: Trim only ECMAScript whitespace from both ends of the seed text.
    // Why: JavaScript checks `text.trim() === ''` and parses the trimmed spelling.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const trimmed = text.trim();
    // ```
    let trimmed: &str = trim_javascript_whitespace(text);
    if trimmed.is_empty() {
        // What: Call the fresh callback exactly once when the trimmed text is empty.
        // Why: The fixture records `freshCalls` as one for blank input and zero otherwise.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { seed: fresh(), generated: true };
        // ```
        let fresh_value: f64 = fresh();
        // What: Return the callback value unchanged as a generated seed.
        // Why: The reference passes the fresh callback result through without validation.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { seed: freshValue, generated: true };
        // ```
        return Ok(ParsedSeed {
            seed: fresh_value,
            generated: true,
        });
    }
    // What: Check that every character of the trimmed text is an ASCII decimal digit.
    // Why: `Number` also reads signs, hex, exponents and fractions, so the reference checks digits first.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const allDigits = trimmed.split('').every(ch => '0123456789'.includes(ch));
    // ```
    let all_decimal_digits: bool = trimmed.chars().all(is_ascii_decimal_digit);
    if !all_decimal_digits {
        // What: Build the captured message with the original untrimmed text.
        // Why: The reference interpolates `text`, not `trimmed`, in the rejection message.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new SeededRandomError(`seed must be a decimal unsigned 32-bit integer, got ${text}`);
        // ```
        let message: String = format!("seed must be a decimal unsigned 32-bit integer, got {text}");
        // What: Return the non-decimal rejection.
        // Why: The caller gets the exact reason and the callback was never called.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new SeededRandomError(message);
        // ```
        return Err(SeededRandomError::new(message));
    }
    // What: Accumulate decimal digits in a u64 while detecting values above the seed limit.
    // Why: Any value at or above SEED_MODULUS is rejected; saturation avoids overflow on long text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const seed = Number(trimmed);
    // ```
    let mut accumulated: u64 = 0;
    for character in trimmed.chars() {
        // What: The digit value is the character's ASCII code minus `'0'`.
        // Why: The digit-check branch guarantees this subtraction yields 0..9.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const digit = character.charCodeAt(0) - 48;
        // ```
        let digit: u64 = u64::from(u32::from(character) - u32::from('0'));
        // What: Multiply by ten and add the digit with saturation at u64::MAX.
        // Why: Saturation keeps any huge decimal string above the 32-bit seed bound.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // accumulated = accumulated * 10 + digit;
        // ```
        accumulated = accumulated.saturating_mul(10).saturating_add(digit);
    }
    // What: Check that the parsed value fits in an unsigned 32-bit seed.
    // Why: The accepted range ends at 4294967295, one below SEED_MODULUS.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!Number.isSafeInteger(seed) || seed < 0 || seed >= SEED_MODULUS) throw ...
    // ```
    let seed_fits: bool = accumulated < SEED_MODULUS_INTEGER;
    if !seed_fits {
        // What: Build the same non-decimal message with the original text.
        // Why: All out-of-range decimal text shares this rejection message in the reference.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new SeededRandomError(`seed must be a decimal unsigned 32-bit integer, got ${text}`);
        // ```
        let message: String = format!("seed must be a decimal unsigned 32-bit integer, got {text}");
        // What: Return the range rejection.
        // Why: The text was decimal but outside the accepted unsigned 32-bit range.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new SeededRandomError(message);
        // ```
        return Err(SeededRandomError::new(message));
    }
    // What: Convert the accepted value to a JavaScript number.
    // Why: `ParsedSeed::seed` is f64 because fresh calls may carry non-u32 numbers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const seed = accumulated;
    // ```
    let seed: f64 = accumulated as f64;
    // What: Return the parsed seed marked as not generated.
    // Why: The text supplied it, so `generated` is false.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { seed, generated: false };
    // ```
    return Ok(ParsedSeed {
        seed,
        generated: false,
    });
}

/// Test the parser's empty input rule before opening the random source.
/// A replay with an explicit seed works without a random device.
pub fn seed_is_supplied(text: &str) -> bool {
    return !trim_javascript_whitespace(text).is_empty();
}

/// What:
///  Unit tests for the seeded random generator and its fixtures.
/// Why:
///  Keeps test functions in a sidecar file as the repository's Rust rules require.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // see seeded_random_tests.rs
/// ```
#[cfg(test)]
#[path = "seeded_random_tests.rs"]
mod tests;
