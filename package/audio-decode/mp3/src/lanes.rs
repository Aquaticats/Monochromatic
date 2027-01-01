//! What:
//!     Eight 32-bit floating-point numbers (`f32`,
//!     single-precision floats;
//!     the sibling `f64` keeps twice the fraction bits and half the lanes per register)
//!     held side by side so one operation applies to all eight.
//!     The trait [`Lanes`] names those operations;
//!     [`Plain`] keeps the eight numbers in an ordinary array and is the safe implementation every CPU can run;
//!     [`Here`] is the type the target's baseline instruction set uses without asking the CPU;
//!     [`Avx`] holds eight numbers in one 256-bit x86-64 AVX register on x86-64,
//!     and [`Two`] holds them as two four-number registers on x86-64 SSE,
//!     AArch64 NEON and WebAssembly `simd128`.
//! Why:
//!     The decoder runs the alias-reduction butterflies and the 32-point cosine transform on every frame,
//!     so the same arithmetic is written once against [`Lanes`] or the four-number trait [`Four`]
//!     and compiled into SSE,
//!     NEON,
//!     AVX or WebAssembly instructions.
//!     Every lane rounds its own result,
//!     so every implementation gives the same bits as [`Plain`],
//!     except which NaN payload an invalid arithmetic operation produces (the CPU decides that).
//!
//! # What the lanes do to the sound
//!
//!     The alias butterflies in `decode/antialias.rs` take eight spectral lines below a subband edge
//!     and eight above it and rotate each pair by the standard's orthogonal butterfly.
//!     With the first coefficient `ci = -0.6`,
//!     the weights are `cs = 1 / sqrt(1 + 0.36) = 0.85749` and `ca = -0.6 * cs = -0.51450`.
//!     A pair with lower line `1.0` and upper line `2.0` becomes
//!     `lower' = 1.0 * 0.85749 - 2.0 * (-0.51450) = 1.8865` and
//!     `upper' = 2.0 * 0.85749 + 1.0 * (-0.51450) = 1.2005`.
//!     The two energies before (`1.0² + 2.0² = 5.0`) and after (`1.8865² + 1.2005² = 5.0`) match:
//!     the rotation removes the aliasing the encoder's filterbank created without changing loudness.
//!     In the 32-point cosine transform (`decode/synthesis/dct32.rs`) each of the four lanes holds
//!     a different time sample of one subband,
//!     so a stage mixes 32 spectral values into 32 time samples for four time positions at once,
//!     and no lane ever needs a value from another lane.
//!     In the Layer I window (`decode/synthesis.rs`) one four-lane register accumulates
//!     sixteen window products into four consecutive output samples;
//!     multiplying and adding four samples per instruction is what keeps decoding faster than playback.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! interface Lanes {
//!   load(from: Float32Array): Lanes;
//!   store(to: Float32Array): void;
//!   add(other: Lanes): Lanes;
//!   sub(other: Lanes): Lanes;
//!   mul(other: Lanes): Lanes;
//!   reversed(): Lanes;
//! }
//! type Here = Lanes; // two SSE/NEON/simd128 registers on those targets, Plain otherwise
//! ```

/// What:
///     `trait Lanes` is the contract for one group of eight `f32` values:
///     load eight from an array,
///     store eight back,
///     add,
///     subtract or multiply two groups lane by lane,
///     reverse the order,
///     and (only in tests) fill all eight with one value,
///     take the greater of two groups,
///     and transpose an eight-by-eight grid.
///     `Copy` means passing a value copies its bits rather than borrowing or moving ownership,
///     which lets every operation consume and return its own value.
/// Why:
///     The decoder writes the alias loop and the cosine transform once over the traits,
///     `L: Lanes` or `L: Four`,
///     and this trait is the narrow boundary between that portable code and each instruction set.
///     Reading the trait tells a reader every operation the portable code may ask a register type for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface Lanes {
///   load(from: Float32Array): Lanes;
///   store(to: Float32Array): void;
///   add(other: Lanes): Lanes;
///   sub(other: Lanes): Lanes;
///   mul(other: Lanes): Lanes;
///   reversed(): Lanes;
///   // test-only helpers: all, max, transpose
/// }
/// ```
#[allow(clippy::return_self_not_must_use)]
pub trait Lanes: Copy {
    /// What:
    ///     `load` reads eight consecutive `f32` values from the borrowed array `from`
    ///     and wraps them as `Self`.
    ///     `&[f32; 8]` is a read-only loan of exactly eight floats (siblings `&mut [f32; 8]`
    ///     and `&[f32]`),
    ///     so the caller keeps ownership and the length is known at compile time.
    /// Why:
    ///     Every lane operation starts by getting eight values from decoder arrays into registers.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// load(from: Float32Array): Lanes;
    /// ```
    fn load(from: &[f32; 8]) -> Self;
    /// What:
    ///     `store` writes the eight values of `self` back into the borrowed array `to` in lane order.
    ///     `&mut [f32; 8]` borrows the array for writing while keeping the caller as owner.
    /// Why:
    ///     The decoder needs the computed values back in ordinary arrays the next stage reads.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// store(to: Float32Array): void;
    /// ```
    fn store(
        self,
        to: &mut [f32; 8],
    );
    /// What:
    ///     `all` builds a group with the single value `x` repeated in all eight lanes;
    ///     it exists only in test builds (`#[cfg(test)]`).
    /// Why:
    ///     The lane tests use a broadcast value to check every operation against [`Plain`]
    ///     and to seed the Layer I window sums;
    ///     shipping code never needs a broadcast of eight values.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// all(x: number): Lanes;
    /// ```
    #[cfg(test)]
    fn all(x: f32) -> Self;
    /// What:
    ///     `add` returns the lane-by-lane sum `self + o`,
    ///     each of the eight additions rounding on its own in the same order as scalar code.
    /// Why:
    ///     The butterfly and cosine-transform stages add pairs of lanes;
    ///     keeping separate additions rather than one horizontal reduction keeps the bits identical to [`Plain`].
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// add(o: Lanes): Lanes;
    /// ```
    fn add(
        self,
        o: Self,
    ) -> Self;
    /// What:
    ///     `sub` returns the lane-by-lane difference `self - o`,
    ///     each subtraction rounding independently.
    /// Why:
    ///     The butterfly rotates a pair by subtracting the weighted upper line from the weighted lower one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// sub(o: Lanes): Lanes;
    /// ```
    fn sub(
        self,
        o: Self,
    ) -> Self;
    /// What:
    ///     `mul` returns the lane-by-lane product `self * o`,
    ///     each multiplication rounding independently.
    /// Why:
    ///     Multiplying by the butterfly weights and the cosine stage's constants is the other half
    ///     of every operation the decoder vectorizes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// mul(o: Lanes): Lanes;
    /// ```
    fn mul(
        self,
        o: Self,
    ) -> Self;
    /// What:
    ///     `max` returns the greater value of each lane pair,
    ///     choosing `o` when either side is NaN or the two agree (including `+0.0` and `-0.0`);
    ///     it exists only in test builds (`#[cfg(test)]`).
    /// Why:
    ///     The lane tests compare every operation with [`Plain`] in the presence of NaNs and signed zeros,
    ///     and this rule is the one [`Plain`] defines.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// max(o: Lanes): Lanes; // NaN and equal pairs pick o
    /// ```
    #[cfg(test)]
    fn max(
        self,
        o: Self,
    ) -> Self;
    /// What:
    ///     `reversed` returns the eight lanes in reverse order,
    ///     lane 7 moving to lane 0 and lane 0 to lane 7.
    /// Why:
    ///     The alias butterfly counts the eight lines below a subband edge from the edge outward,
    ///     while the array stores them lowest-index first;
    ///     reversing one operand lines each lower line up with its matching upper line.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// reversed(): Lanes; // [a,b,c,d,e,f,g,h] -> [h,g,f,e,d,c,b,a]
    /// ```
    fn reversed(self) -> Self;
    /// What:
    ///     `transpose` turns eight rows of eight lanes into eight columns:
    ///     output row `j` holds lane `j` of every input row;
    ///     it exists only in test builds (`#[cfg(test)]`).
    /// Why:
    ///     The test harness transposes a grid of random values to exercise every lane position
    ///     through all eight implementations of [`Lanes`].
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// transpose(rows: Lanes[]): Lanes[]; // out[j][i] = rows[i][j]
    /// ```
    #[cfg(test)]
    fn transpose(rows: [Self; 8]) -> [Self; 8];
}

/// What:
///     `Here` is the eight-lane type made of registers every CPU of the target has,
///     so the decoder never asks the operating system or CPU at run time before using it:
///     on x86-64 it is [`Two`] wrapping one SSE `__m128` per four lanes,
///     on AArch64 it is [`Two`] wrapping one NEON `float32x4_t` per four lanes,
///     on WebAssembly with `simd128` it is [`Two`] wrapping one `v128` per four lanes,
///     and on every other target it is [`Plain`].
///     The sibling [`Avx`] holds all eight in one x86-64 AVX register and needs a run-time AVX check,
///     so only code that already checked AVX names it.
/// Why:
///     AArch64 NEON and x86-64 SSE registers are 128 bits wide,
///     holding four `f32`s,
///     so eight values need two registers and each operation issues two instructions there;
///     x86-64 AVX's 256-bit register holds all eight in one instruction but is not on every x86-64 CPU.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Here = Two<SSE | NEON | Simd128>; // Plain on other targets
/// ```
#[cfg(target_arch = "x86_64")]
pub type Here = Two<std::arch::x86_64::__m128>;
/// What:
///     On AArch64,
///     `Here` is two NEON four-lane registers `float32x4_t`;
///     NEON is part of every AArch64 CPU,
///     so there is no check to make.
/// Why:
///     Android phones and Apple Silicon are AArch64;
///     two four-lane NEON registers process eight values per operation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Here = Two<Float32x4>; // NEON, two registers
/// ```
#[cfg(target_arch = "aarch64")]
pub type Here = Two<std::arch::aarch64::float32x4_t>;
/// What:
///     On WebAssembly with the `simd128` feature,
///     `Here` is two 128-bit `v128` registers;
///     without that feature the next alias below selects [`Plain`].
/// Why:
///     `v128` holds four floats on wasm,
///     so eight values use two registers,
///     just like SSE and NEON.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Here = Two<V128>; // two wasm simd128 registers
/// ```
#[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
pub type Here = Two<std::arch::wasm32::v128>;
/// What:
///     On a target with none of those baseline SIMD sets,
///     `Here` falls back to [`Plain`],
///     the safe array implementation.
/// Why:
///     The decoder still works on every CPU;
///     only the speed differs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Here = Plain;
/// ```
#[cfg(not(any(
    target_arch = "x86_64",
    target_arch = "aarch64",
    all(target_arch = "wasm32", target_feature = "simd128")
)))]
pub type Here = Plain;

/// What:
///     `trait Four` is the contract for one baseline register of four `f32` values:
///     load four from an array,
///     store four back,
///     broadcast a value to all four lanes,
///     add,
///     subtract and multiply lane by lane,
///     take the greater of each lane pair,
///     reverse the four lanes,
///     and transpose a four-by-four grid.
///     `Copy` lets operations take and return values without ownership moves.
/// Why:
///     SSE,
///     NEON and `v128` registers hold four floats,
///     and the 32-point cosine transform (`decode/synthesis/dct32.rs`) holds four time samples in one register;
///     writing the transform against `F: Four` compiles the same code for each target's register type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface Four {
///   load(from: Float32Array): Four;
///   store(to: Float32Array): void;
///   all(x: number): Four;
///   add(o: Four): Four;
///   sub(o: Four): Four;
///   mul(o: Four): Four;
///   max(o: Four): Four;
///   reversed(): Four;
///   transpose(rows: Four[]): Four[];
/// }
/// ```
#[allow(dead_code)] // on a target without one
pub trait Four: Copy {
    /// What:
    ///     `load` reads four consecutive `f32` values from the borrowed array `from`
    ///     and wraps them in `Self`;
    ///     `&[f32; 4]` is a read-only loan of exactly four floats,
    ///     length checked at compile time.
    /// Why:
    ///     The transform starts by getting four decoder samples into one register.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// load(from: Float32Array): Four;
    /// ```
    fn load(from: &[f32; 4]) -> Self;
    /// What:
    ///     `store` writes the four lanes of `self` back into the borrowed array `to` in lane order;
    ///     `&mut [f32; 4]` lends the array for writing.
    /// Why:
    ///     The transform returns its results to ordinary arrays for the synthesis stage.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// store(to: Float32Array): void;
    /// ```
    fn store(
        self,
        to: &mut [f32; 4],
    );
    /// What:
    ///     `all` builds a four-lane register with `x` repeated in every lane.
    /// Why:
    ///     The cosine transform multiplies each lane by a constant scale and starts its window sum from zero;
    ///     a broadcast gives both without building an array.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// all(x: number): Four;
    /// ```
    fn all(x: f32) -> Self;
    /// What:
    ///     `add` returns the lane-by-lane sum `self + o`,
    ///     each of the four additions rounding on its own.
    /// Why:
    ///     Every butterfly and cosine-transform stage adds four samples at once in the same order as scalar code.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// add(o: Four): Four;
    /// ```
    fn add(
        self,
        o: Self,
    ) -> Self;
    /// What:
    ///     `sub` returns the lane-by-lane difference `self - o`,
    ///     each subtraction rounding on its own.
    /// Why:
    ///     The cosine transform's odd half subtracts reflected inputs before scaling them.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// sub(o: Four): Four;
    /// ```
    fn sub(
        self,
        o: Self,
    ) -> Self;
    /// What:
    ///     `mul` returns the lane-by-lane product `self * o`,
    ///     each of the four products rounding on its own.
    /// Why:
    ///     The cosine transform and the Layer I window multiply four samples by four weights per operation.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// mul(o: Four): Four;
    /// ```
    fn mul(
        self,
        o: Self,
    ) -> Self;
    /// What:
    ///     `max` returns the greater value of each lane pair,
    ///     choosing `o` when either side is NaN or the two agree (including `+0.0` and `-0.0`);
    ///     it exists only in test builds (`#[cfg(test)]`).
    /// Why:
    ///     The lane tests use it to hold the register implementations to [`Plain`]'s NaN and signed-zero rule.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// max(o: Four): Four; // NaN and equal pairs pick o
    /// ```
    #[cfg(test)]
    fn max(
        self,
        o: Self,
    ) -> Self;
    /// What:
    ///     `reversed` returns the four lanes in reverse order,
    ///     lane 3 first and lane 0 last.
    /// Why:
    ///     [`Two`] reverses its two four-lane halves by reversing each half and swapping them,
    ///     which is how the alias butterfly reverses eight lanes on SSE,
    ///     NEON and wasm.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// reversed(): Four; // [a,b,c,d] -> [d,c,b,a]
    /// ```
    fn reversed(self) -> Self;
    /// What:
    ///     `transpose` turns four rows of four lanes into four columns:
    ///     output row `j` holds lane `j` of every input row.
    /// Why:
    ///     The cosine transform produces 32 outputs per lane,
    ///     and transposing four rows puts each lane's values back into time-major output arrays.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// transpose(rows: Four[]): Four[]; // out[j][i] = rows[i][j]
    /// ```
    fn transpose(rows: [Self; 4]) -> [Self; 4];
}

/// What:
///     `eight_values_as_an_array` holds [`Plain`],
///     the eight-float array implementation of [`Lanes`]
///     that safe code can run on any CPU and the lane tests hold every other implementation to.
/// Why:
///     Keeping the fallback and test oracle in its own file keeps the trait file about the contract
///     and lets the fallback compile only where it is the chosen implementation or a test build.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as plain from './lanes/eight_values_as_an_array.ts';
/// ```
mod eight_values_as_an_array;
/// What:
///     `eight_values_as_two_four_lane_registers` holds [`Two`],
///     which makes eight lanes from two four-lane baseline registers by running every operation on both halves.
/// Why:
///     SSE,
///     NEON and wasm each hold four floats per register,
///     so the same adapter turns all three into the eight-lane type [`Here`].
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as two from './lanes/eight_values_as_two_four_lane_registers.ts';
/// ```
mod eight_values_as_two_four_lane_registers;
/// What:
///     `eight_values_in_one_avx_register` holds [`Avx`],
///     eight `f32`s in one 256-bit x86-64 AVX register.
/// Why:
///     The AVX register does all eight lanes in one instruction,
///     and keeping it in its own file keeps its intrinsics and its AVX-only contract in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as avx from './lanes/eight_values_in_one_avx_register.ts';
/// ```
#[cfg(target_arch = "x86_64")]
mod eight_values_in_one_avx_register;
/// What:
///     `four_lane_register_on_aarch64` implements [`Four`] for the AArch64 NEON `float32x4_t` register.
/// Why:
///     Every AArch64 CPU has NEON,
///     so its four-lane operations need no run-time check;
///     keeping them target-gated keeps other builds free of NEON intrinsics.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as neon from './lanes/four_lane_register_on_aarch64.ts';
/// ```
#[cfg(target_arch = "aarch64")]
mod four_lane_register_on_aarch64;
/// What:
///     `four_lane_register_on_wasm_simd128` implements [`Four`] for the WebAssembly 128-bit `v128` register.
/// Why:
///     When the wasm build enables `simd128`,
///     four floats fit in one `v128` and need no run-time check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as wasm from './lanes/four_lane_register_on_wasm_simd128.ts';
/// ```
#[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
mod four_lane_register_on_wasm_simd128;
/// What:
///     `four_lane_register_on_x86_64` implements [`Four`] for the x86-64 SSE `__m128` register.
/// Why:
///     SSE is part of the x86-64 baseline,
///     so these four-lane operations need no run-time check;
///     their SSE intrinsics live in this file only.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as sse from './lanes/four_lane_register_on_x86_64.ts';
/// ```
#[cfg(target_arch = "x86_64")]
mod four_lane_register_on_x86_64;

/// What:
///     `Plain` is the eight-float array implementation of [`Lanes`],
///     compiled in test builds and on targets whose baseline has no SIMD lanes.
/// Why:
///     Every other implementation is tested bit for bit against it,
///     and it is the working fallback on CPUs without SSE,
///     NEON or `simd128`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Plain } from './lanes/eight_values_as_an_array.ts';
/// ```
#[cfg(any(
    test,
    not(any(
        target_arch = "x86_64",
        target_arch = "aarch64",
        all(target_arch = "wasm32", target_feature = "simd128")
    ))
))]
pub use eight_values_as_an_array::Plain;
/// What:
///     `Two` pairs two four-lane registers into one eight-lane [`Lanes`] value for [`Here`].
/// Why:
///     The three baseline four-lane register types share this one adapter instead of repeating it per target.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Two } from './lanes/eight_values_as_two_four_lane_registers.ts';
/// ```
pub use eight_values_as_two_four_lane_registers::Two;
/// What:
///     `Avx` is the x86-64 AVX eight-lane register exposed to code that already checked the CPU has AVX.
/// Why:
///     The alias butterfly selects it only inside an AVX-enabled function,
///     so callers need its name here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Avx } from './lanes/eight_values_in_one_avx_register.ts';
/// ```
#[cfg(target_arch = "x86_64")]
pub use eight_values_in_one_avx_register::Avx;

/// What:
///     `tests` is the sidecar test module `lanes_tests.rs` beside this file.
/// Why:
///     The tests hold every lane implementation to [`Plain`] and stay out of this file
///     so the trait and re-exports read without test fixtures;
///     the repository requires tests in sidecar files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './lanes_tests.ts'; // only in the test runner
/// ```
#[cfg(test)]
#[path = "lanes_tests.rs"]
mod tests;
