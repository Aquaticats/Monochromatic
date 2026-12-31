//! What:
//!     The unit tests for the lane types in `lanes.rs` and `lanes/`:
//!     they compare the eight-lane types,
//!     [`Here`] on every target and [`Avx`] on x86-64 with AVX,
//!     against the plain array implementation [`Plain`] bit for bit
//!     on two hundred grids of ordinary,
//!     infinite,
//!     NaN,
//!     signed-zero and tiny floats.
//! Why:
//!     Every SIMD implementation is supposed to round each lane exactly as the scalar array does;
//!     these tests catch a lane operation that reorders arithmetic,
//!     drops a sign or mishandles NaN.
//!     The file is a sidecar of `lanes.rs` so the implementation file stays readable and the
//!     repository's test-sidecar rule is satisfied.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // A test file importing the lane types and comparing their results with Plain.
//! ```

/// What:
///     `super::Avx` is the x86-64 eight-lane AVX register type compared with [`Plain`] in the second test;
///     it exists only on x86-64,
///     so the `#[cfg(target_arch = "x86_64")]` compiles this import only on that architecture.
/// Why:
///     The alias butterfly uses `Avx` when the CPU has AVX,
///     and this test holds its operations to the same bits as the safe array version.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Avx } from './lanes/eight_values_in_one_avx_register.ts';
/// ```
#[cfg(target_arch = "x86_64")]
use super::Avx;
/// What:
///     `super::Here` is the target-baseline eight-lane type tested on every target;
///     `super::Lanes` is the eight-lane trait whose methods `everything` calls generically;
///     `super::Plain` is the safe array implementation used as the comparison.
/// Why:
///     The first test compares `Here` with `Plain`,
///     and every helper needs the trait or the fallback name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Here, type Lanes, Plain } from './lanes.ts';
/// ```
use super::{
    Here,
    Lanes,
    Plain,
};

/// What:
///     `bits_of` turns one `f32` sample into its 32-bit pattern with `to_bits`,
///     except that every NaN value becomes `u32::MAX` (all bits one).
///     `u32` is an unsigned 32-bit integer (siblings `i32`,
///     `u64` and `usize`),
///     chosen because `to_bits` returns exactly the 32 raw bits of one float.
/// Why:
///     Comparing bit patterns catches a one-bit rounding difference that comparing floats could hide;
///     folding NaNs together avoids a failure when two CPUs produce different NaN payloads
///     for the same invalid operation,
///     which the IEEE-754 standard leaves to the processor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function bitsOf(sample: number): number {
///   if (Number.isNaN(sample)) return 0xffffffff;
///   return floatBits(sample);
/// }
/// ```
fn bits_of(sample: f32) -> u32 {
    // What:     `sample.is_nan()` asks the float whether it represents "not a number";
    //           the `if`/`else` chain returns early or continues, and `to_bits()` reinterprets the
    //           float's 32 bits as a `u32` without changing them.
    // Why:      `u32::MAX` is a stable marker for every NaN variant, while `to_bits` is exact for
    //           every other value including `-0.0`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (Number.isNaN(sample)) return 0xffffffff;
    // else return floatBits(sample);
    // ```
    if sample.is_nan() {
        return u32::MAX;
    } else {
        return sample.to_bits();
    }
}

/// What:
///     `everything<L: Lanes>` runs every operation of the eight-lane trait `L` on the borrowed grid
///     `rows` and returns all results as a `Vec<u32>` of bit patterns:
///     the transposed rows,
///     the five pairwise operations (`add`,
///     `sub`,
///     `mul`,
///     `max` in both orders),
///     each row's reversal,
///     and a broadcast of one input value.
///     `L` is a type parameter constrained by [`Lanes`],
///     so one test body covers every implementation;
///     `Vec<u32>` is a heap-grown list (siblings `[u32; N]` and `&[u32]`) because the number of
///     results is only known while the loop runs.
/// Why:
///     Feeding the same operations to `Here`,
///     `Avx` and `Plain` produces comparable bit lists;
///     any difference points at the first operation whose rounding or lane order diverged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function everything<L extends Lanes>(rows: Float32Array[][]): number[] {
///   const x = rows.map(r => L.load(r));
///   const all: L[] = L.transpose(x);
///   // ... add/sub/mul/max/reversed/all ...
///   return all.flatMap(l => store(l).map(bitsOf));
/// }
/// ```
fn everything<L: Lanes>(rows: &[[f32; 8]; 8]) -> Vec<u32> {
    // What:     `rows.each_ref()` gives a borrowed reference to each row without consuming `rows`;
    //           `.map(L::load)` calls the trait's `load` function by path on each reference,
    //           producing an array `x` of eight `L` values; a function path is passed instead of a
    //           closure because no captured data is needed.
    // Why:      All operations below take eight-lane values, so first load the eight input rows.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const x = rows.map(row => L.load(row));
    // ```
    let x = rows.each_ref().map(L::load);
    // What:     `L::transpose(x)` turns the eight rows into eight columns;
    //           `.to_vec()` copies that array into a growable `Vec<L>` named `all`,
    //           and `let mut all` makes the vector writable for the `extend` and `push` calls below.
    // Why:      Starting the result list with the transposed values puts every lane position through
    //           every implementation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const all: L[] = [...L.transpose(x)];
    // ```
    let mut all: Vec<L> = L::transpose(x).to_vec();
    // What:     `x.iter().zip(&x[1..])` walks adjacent rows: `&x[1..]` is a borrowed slice of rows
    //           1 through 7 (range indexing), `zip` pairs each row `a` with the next row `b`,
    //           and `for (a, b) in ...` destructures each pair.
    // Why:      Pairing neighboring rows exercises every operation on values from different positions.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let i = 0; i + 1 < x.length; i++) { const a = x[i], b = x[i + 1]; ... }
    // ```
    for (a, b) in x.iter().zip(&x[1..]) {
        // What:     `all.extend([a.add(*b), a.sub(*b), a.mul(*b), a.max(*b), b.max(*a)]);`
        //           computes the five pairwise results into a temporary array,
        //           borrowing `b` through `*b` to call methods that take `Self` by value (`L: Copy`);
        //           `extend` appends every element of the array to `all`.
        // Why:      All four arithmetic operations and both max operand orders join the comparison list.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // all.push(a.add(b), a.sub(b), a.mul(b), a.max(b), b.max(a));
        // ```
        all.extend([a.add(*b), a.sub(*b), a.mul(*b), a.max(*b), b.max(*a)]);
        // What:     `all.push(a.reversed());` appends the reversed row as one more `L` value.
        // Why:      Reversal changes lane order, so its result must match the scalar implementation too.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // all.push(a.reversed());
        // ```
        all.push(a.reversed());
    }
    // What:     `all.push(L::all(rows[3][5]));` reads row 3 lane 5 with two array indexes and
    //           broadcasts that one float through the trait's test-only `all` helper into the list.
    // Why:      The broadcast operation is checked against `Plain::all` with a value from the grid.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // all.push(L.all(rows[3][5]));
    // ```
    all.push(L::all(rows[3][5]));
    // What:     `let mut bits = Vec::new();` starts an empty growable list of bit patterns;
    //           `Vec::new()` is the wrapper constructor that allocates nothing until the first push.
    // Why:      Every lane value from `all` is stored and turned into `u32` bits for the final comparison.
    // Gotcha:   `Vec::new()` is a growable heap list, not a fixed array like `[0.0; 8]` below.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bits: number[] = [];
    // ```
    let mut bits = Vec::new();
    // What:     `for l in all` consumes each `L` value from the vector in order.
    // Why:      Each value is stored into an ordinary array before its bits can be read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const l of all) {
    // ```
    for l in all {
        // What:     `let mut out = [0.0; 8];` makes a writable eight-float array with repeat syntax
        //           `[0.0; 8]`; then `l.store(&mut out)` lends that array mutably to the lane's `store`,
        //           which fills all eight slots with the stored lanes.
        // Why:      Converting a lane value to bits needs the eight floats in ordinary memory first.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const out = new Float32Array(8); l.store(out);
        // ```
        let mut out = [0.0; 8];
        l.store(&mut out);
        // What:     `out.map(bits_of)` runs the named function `bits_of` over the eight floats and
        //           returns eight `u32` values; `bits.extend(...)` appends them to the list.
        // Why:      The named function keeps the NaN rule in one place and passes no closure to `map`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // bits.push(...out.map(bitsOf));
        // ```
        // Which NaN comes of arithmetic is the CPU's business.
        bits.extend(out.map(bits_of));
    }
    // What:     `return bits` hands the finished bit list to the test's `assert_eq!`.
    // Why:      The caller compares two implementations' lists element by element.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return bits;
    // ```
    return bits;
}

/// What:
///     `next_value` advances the borrowed `state: &mut u32` with a 32-bit linear congruential step
///     and maps its top four bits to one edge-case float:
///     `+0.0`,
///     `-0.0`,
///     NaN,
///     infinity,
///     a tiny subnormal (f32::MIN_POSITIVE / 4.0),
///     or a random finite bit pattern from the remaining cases.
///     `&mut u32` is a mutable loan of one unsigned 32-bit integer (siblings `&u32` read-only and `u32` by value);
///     `f32` is the lane type.
/// Why:
///     The lane tests must cover signed zeros,
///     NaN,
///     infinities and tiny values where SIMD and scalar instructions can differ,
///     and the generator gives the same sequence on every run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function nextValue(state: { value: number }): number {
///   state.value = (Math.imul(state.value, 1664525) + 1013904223) >>> 0;
///   // pick from cases by the top 4 bits, else a masked float bit pattern
/// }
/// ```
fn next_value(state: &mut u32) -> f32 {
    // What:     `*state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);`
    //           advances the generator: `wrapping_mul` and `wrapping_add` keep the low 32 bits
    //           modulo 2^32 (no overflow panic), and `*state = ...` writes through the mutable loan.
    // Why:      A deterministic 32-bit sequence gives the tests repeatable inputs without randomness.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // state.value = (Math.imul(state.value, 1664525) + 1013904223) >>> 0;
    // ```
    *state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
    // What:     `match *state >> 28 { ... }` shifts the top four bits to values 0 to 15 and
    //           pattern-matches them; each arm returns early from `next_value` with that case's float;
    //           `_` is the wildcard arm for the remaining values.
    // Why:      The top bits spread the five special cases evenly and leave most cases as ordinary floats.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (state.value >>> 28) {
    //   case 0: return 0.0; case 1: return -0.0; case 2: return NaN; case 3: return Infinity;
    //   case 4: return MIN_POSITIVE / 4; default: return bitsToFloat(...);
    // }
    // ```
    match *state >> 28 {
        0 => return 0.0,
        1 => return -0.0,
        2 => return f32::NAN,
        3 => return f32::INFINITY,
        4 => return f32::MIN_POSITIVE / 4.0,
        // What:     `f32::from_bits(state.rotate_left(9) & 0xBFFF_FFFF)` builds a float from a
        //           32-bit pattern: `rotate_left(9)` mixes the state bits, `& 0xBFFF_FFFF` clears the
        //           sign bit and the exponent's top bit (keeping a finite range); `from_bits` wraps the
        //           bits as an `f32` without conversion.
        // Why:      A varied finite bit pattern exercises arbitrary mantissas while avoiding overflow
        //           to infinity in the arithmetic under test.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return floatFromBits(((state.value << 9) | (state.value >>> 23)) & 0xbfffffff);
        // ```
        _ => return f32::from_bits(state.rotate_left(9) & 0xBFFF_FFFF),
    }
}

/// What:
///     `next_rows` builds one eight-by-eight grid of floats by calling `next_value` for every slot in row-major order,
///     returning a fixed `[[f32; 8]; 8]` array.
///     `state: &mut u32` is the generator state lent mutably so all 64 draws advance one sequence.
/// Why:
///     The two tests each generate 200 grids with the same helper and compare two lane types on identical inputs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function nextRows(state: { value: number }): number[][] {
///   const rows = Array.from({ length: 8 }, () => new Float32Array(8));
///   for (const row of rows) for (let i = 0; i < 8; i++) row[i] = nextValue(state);
///   return rows;
/// }
/// ```
fn next_rows(state: &mut u32) -> [[f32; 8]; 8] {
    // What:     `let mut rows = [[0.0; 8]; 8];` builds eight rows, each an eight-float array
    //           filled with `0.0`, by nesting the array-repeat syntax; `mut` lets the loops write it.
    // Why:      A fixed-size grid on the stack is the shape `everything` takes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rows = [[...new Array(8).fill(0)], ...]; // eight rows
    // ```
    let mut rows = [[0.0; 8]; 8];
    // What:     `for row in &mut rows` walks the eight rows by mutable reference.
    // Why:      Each row's eight floats are filled from the shared generator next.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const row of rows) {
    // ```
    for row in &mut rows {
        // What:     `for value in row` walks the eight mutable float slots of this row.
        // Why:      Each slot receives the next generated edge-case float.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        //   for (let i = 0; i < 8; i++) row[i] = nextValue(state);
        // ```
        for value in row {
            // What:     `*value = next_value(state);` calls the helper with the borrowed generator
            //           and writes its returned float through the mutable slot reference.
            // Why:      Row-major filling keeps the generated sequence identical to the original test.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            //   row[i] = nextValue(state);
            // ```
            *value = next_value(state);
        }
    }
    // What:     `return rows` hands the filled grid to the test.
    // Why:      The caller compares the same grid data across two implementations.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return rows;
    // ```
    return rows;
}

/// What:
///     `the_registers_here_do_what_plain_does` is the test that runs 200 generated grids through
///     [`everything`] for [`Here`] and [`Plain`] and asserts their bit lists are equal.
/// Why:
///     It proves the target's baseline SIMD four-lane registers (SSE on x86-64,
///     NEON on AArch64,
///     `simd128` on wasm) produce the same bits as the safe array fallback.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the registers here do what plain does', () => {
///   let state = 1;
///   for (let i = 0; i < 200; i++) expect(everything(Here, nextRows(state))).toEqual(everything(Plain, nextRows(state)));
/// });
/// ```
#[test]
fn the_registers_here_do_what_plain_does() {
    // What:     `let mut state = 1u32;` initializes the generator state with the integer literal
    //           `1u32` (an unsigned 32-bit integer).
    // Why:      A fixed seed makes the sequence repeatable.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let state = 1;
    // ```
    let mut state = 1u32;
    // What:     `for _ in 0..200` repeats the comparison 200 times; `_` discards the loop index.
    // Why:      Enough varied grids catch rounding and lane-order differences without slowing tests.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let i = 0; i < 200; i++) {
    // ```
    for _ in 0..200 {
        // What:     `let rows = next_rows(&mut state);` generates one grid, lending the state mutably.
        // Why:      Both implementations must receive the same grid.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const rows = nextRows(state);
        // ```
        let rows = next_rows(&mut state);
        // What:     `assert_eq!(everything::<Here>(&rows), everything::<Plain>(&rows));` runs the
        //           generic `everything` with `Here` and with `Plain` (the `::<...>` turbofish picks the
        //           type argument explicitly) and checks the two bit lists are equal, panicking with both
        //           lists on a mismatch.
        // Why:      A difference means a baseline SIMD lane operation does not match the scalar oracle.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(everything(Here, rows)).toEqual(everything(Plain, rows));
        // ```
        assert_eq!(everything::<Here>(&rows), everything::<Plain>(&rows));
    }
}

/// What:
///     `the_avx_register_does_what_plain_does` is the x86-64 test that runs the same 200 generated
///     grids through [`everything`] for [`Avx`] and [`Plain`] and asserts equal bit lists,
///     returning early when the CPU has no AVX.
///     `#[cfg(target_arch = "x86_64")]` compiles it only on x86-64.
/// Why:
///     The alias butterfly uses `Avx` on every AVX machine;
///     this test holds its eight-lane operations
///     (including the AVX transpose) to the safe array implementation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the avx register does what plain does', () => {
///   if (!cpuHasAvx()) return;
///   // 200 grids comparing everything(Avx, rows) with everything(Plain, rows)
/// });
/// ```
#[cfg(target_arch = "x86_64")]
#[test]
fn the_avx_register_does_what_plain_does() {
    // What:     `if !super::super::decode::isa::use_simd() { return; }` asks the decoder whether
    //           this build and CPU select SIMD kernels (on x86-64 that means the CPU reported AVX);
    //           `!` negates the boolean and the early `return` skips the test on a CPU without AVX.
    // Why:      Calling an AVX instruction on a CPU without AVX would crash; the guard keeps the test
    //           runnable everywhere.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!cpuHasAvx()) return;
    // ```
    if !super::super::decode::isa::use_simd() {
        return;
    }
    // What:     `let mut state = 1u32;` starts the same deterministic generator as the first test.
    // Why:      Both tests use identical inputs, so any difference is the implementation's.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let state = 1;
    // ```
    let mut state = 1u32;
    // What:     The `for _ in 0..200` loop repeats the AVX-versus-plain comparison on fresh grids.
    // Why:      It mirrors the baseline test's 200 cases.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let i = 0; i < 200; i++) {
    // ```
    for _ in 0..200 {
        // What:     `let rows = next_rows(&mut state);` draws the next eight-by-eight grid.
        // Why:      The AVX and Plain calls below compare the same inputs.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const rows = nextRows(state);
        // ```
        let rows = next_rows(&mut state);
        // What:     `assert_eq!(everything::<Avx>(&rows), everything::<Plain>(&rows));` checks that
        //           the eight-lane AVX register operations produce the same bits as the plain array.
        // Why:      It is the AVX register's oracle test for every lane operation including transpose.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(everything(Avx, rows)).toEqual(everything(Plain, rows));
        // ```
        assert_eq!(everything::<Avx>(&rows), everything::<Plain>(&rows));
    }
}
