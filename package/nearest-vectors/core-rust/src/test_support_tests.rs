//! What:
//!     Small deterministic sample generators shared by this crate's sidecar tests.
//! Why:
//!     Several tests need nonzero vectors without a random-number dependency,
//!     and the same seed must give the same numbers on every run.

/// What:
///     `fn generate_i8(seed: u32, length: usize) -> Vec<i8>` makes a deterministic row of signed bytes.
///     `u32` is the unsigned 32-bit integer (siblings:
///     `usize`,
///     `u64`),
///     and `Vec<i8>` is an owned list of signed bytes.
/// Why:
///     Product tests compare every version on rows that cover the whole signed-byte range including -128.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function generateI8(seed: number, length: number): Int8Array { /* deterministic bytes */ }
/// ```
pub(crate) fn generate_i8(
    seed: u32,
    length: usize,
) -> Vec<i8> {
    // What:     `let mut state: u32 = seed;` is the generator's 32-bit state, changed by each step.
    // Why:      A tiny linear congruential generator needs no dependency and repeats exactly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let state = seed >>> 0;
    // ```
    let mut state: u32 = seed;
    // What:     `let mut result: Vec<i8> = Vec::with_capacity(length);` reserves the row's exact length.
    // Why:      The loop pushes exactly `length` bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const result = new Int8Array(length);
    // ```
    let mut result: Vec<i8> = Vec::with_capacity(length);
    // What:     `for _ in 0..length` runs once per byte in the row.
    // Why:      The row has exactly the requested width.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let index = 0; index < length; index += 1) { /* next byte */ }
    // ```
    for _ in 0..length {
        // What:     `state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);` advances the linear congruential generator with wrapping 32-bit arithmetic.
        // Why:      Wrapping arithmetic is the generator's definition and cannot panic on overflow.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // state = (Math.imul(state, 1664525) + 1013904223) >>> 0;
        // ```
        state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        // What:     `let raw: i32 = ((state >> 16) % 256) as i32 - 128;` takes the middle bits, reduces them to 0..255 and shifts to -128..127.
        //     `i32` is the signed 32-bit integer (siblings: `i64`, `u32`).
        // Why:      Signed bytes include -128 and 127, which tests the product's 16-bit intermediate.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const raw = ((state >>> 16) % 256) - 128;
        // ```
        let raw: i32 = ((state >> 16) % 256) as i32 - 128;
        // What:     `result.push(raw as i8)` narrows the number in range to a signed byte and appends it.
        // Why:      The row holds the generated signed bytes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // result.push(raw);
        // ```
        result.push(raw as i8);
    }
    // What:     Returns the generated row.
    // Why:      The caller fills a vector or a test fixture from it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return result;
    // ```
    return result;
}

/// What:
///     `fn generate_f32(seed: u32, length: usize) -> Vec<f32>` makes a deterministic row of `f32` numbers between -1 and 1.
///     `f32` is the 32-bit floating number (sibling:
///     `f64`),
///     matching an embedding's number type.
/// Why:
///     Tests add `f32` vectors through the collection's quantization and compare with a plain `f32` calculation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function generateF32(seed: number, length: number): Float32Array { /* deterministic floats */ }
/// ```
pub(crate) fn generate_f32(
    seed: u32,
    length: usize,
) -> Vec<f32> {
    // What:     `let mut state: u32 = seed;` is the generator's state.
    // Why:      The same seed gives the same numbers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let state = seed >>> 0;
    // ```
    let mut state: u32 = seed;
    // What:     `let mut result: Vec<f32> = Vec::with_capacity(length);` reserves the row's exact length.
    // Why:      The loop pushes exactly `length` floating numbers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const result = new Float32Array(length);
    // ```
    let mut result: Vec<f32> = Vec::with_capacity(length);
    // What:     `for _ in 0..length` runs once per floating number.
    // Why:      The row has the requested width.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let index = 0; index < length; index += 1) { /* next float */ }
    // ```
    for _ in 0..length {
        // What:     Advances the same linear congruential generator as `generate_i8`.
        // Why:      No external random-number crate is needed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // state = (Math.imul(state, 1664525) + 1013904223) >>> 0;
        // ```
        state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        // What:     `let unit: f32 = ((state >> 8) as f32) / 16_777_215.0;` maps twenty-four bits to the closed range zero to one.
        // Why:      A uniform fraction times two minus one gives numbers in -1 to 1.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const unit = ((state >>> 8) / 0xffffff);
        // ```
        let unit: f32 = ((state >> 8) as f32) / 16_777_215.0;
        // What:     `result.push(unit * 2.0 - 1.0)` maps the fraction into -1..1 and appends it.
        // Why:      Embedding numbers are signed and bounded, and nonzero samples keep the vector away from all-zero.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // result.push(unit * 2 - 1);
        // ```
        result.push(unit * 2.0 - 1.0);
    }
    // What:     Returns the generated row.
    // Why:      Tests build vectors from it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return result;
    // ```
    return result;
}
