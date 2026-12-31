// Monochromatic: the test-only math checks still use all lane operations.
//! Eight `f32`s side by side,
//! for code that is written once and compiled for more
//! than one instruction set.
//!
//! Every operation is the plain one on each value,
//! rounded on its own,
//! so all
//! implementations give the same bits.
//! [`Plain`] is safe code for any CPU and what
//! the tests hold the others to;
//! [`Here`] is what every CPU of the target has.

/// Eight values,
/// and what the encoder does with them.
#[allow(clippy::return_self_not_must_use)]
pub trait Lanes: Copy {
    fn load(from: &[f32; 8]) -> Self;
    fn store(
        self,
        to: &mut [f32; 8],
    );
    #[cfg(test)]
    fn all(x: f32) -> Self;
    fn add(
        self,
        o: Self,
    ) -> Self;
    fn sub(
        self,
        o: Self,
    ) -> Self;
    fn mul(
        self,
        o: Self,
    ) -> Self;
    /// The greater of each two,
    /// `o` if one is NaN.
    #[cfg(test)]
    fn max(
        self,
        o: Self,
    ) -> Self;
    /// Last value first.
    fn reversed(self) -> Self;
    /// Rows to columns.
    #[cfg(test)]
    fn transpose(rows: [Self; 8]) -> [Self; 8];
}

/// [`Lanes`] in the registers every CPU of this target has,
/// so nothing is asked at
/// run time.
/// The compiler turns [`Plain`] into one value at a time there.
#[cfg(target_arch = "x86_64")]
pub type Here = Two<std::arch::x86_64::__m128>;
#[cfg(target_arch = "aarch64")]
pub type Here = Two<std::arch::aarch64::float32x4_t>;
#[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
pub type Here = Two<std::arch::wasm32::v128>;
#[cfg(not(any(
    target_arch = "x86_64",
    target_arch = "aarch64",
    all(target_arch = "wasm32", target_feature = "simd128")
)))]
pub type Here = Plain;

/// Four values in a register of the target's baseline.
#[allow(dead_code)] // on a target without one
pub trait Four: Copy {
    fn load(from: &[f32; 4]) -> Self;
    fn store(
        self,
        to: &mut [f32; 4],
    );
    fn all(x: f32) -> Self;
    fn add(
        self,
        o: Self,
    ) -> Self;
    fn sub(
        self,
        o: Self,
    ) -> Self;
    fn mul(
        self,
        o: Self,
    ) -> Self;
    fn max(
        self,
        o: Self,
    ) -> Self;
    fn reversed(self) -> Self;
    fn transpose(rows: [Self; 4]) -> [Self; 4];
}

mod eight_values_as_an_array;
mod eight_values_as_two_four_lane_registers;
#[cfg(target_arch = "x86_64")]
mod eight_values_in_one_avx_register;
#[cfg(target_arch = "aarch64")]
mod four_lane_register_on_aarch64;
#[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
mod four_lane_register_on_wasm_simd128;
#[cfg(target_arch = "x86_64")]
mod four_lane_register_on_x86_64;

#[cfg(any(
    test,
    not(any(
        target_arch = "x86_64",
        target_arch = "aarch64",
        all(target_arch = "wasm32", target_feature = "simd128")
    ))
))]
pub use eight_values_as_an_array::Plain;
pub use eight_values_as_two_four_lane_registers::Two;
#[cfg(target_arch = "x86_64")]
pub use eight_values_in_one_avx_register::Avx;

#[cfg(test)]
#[path = "lanes_tests.rs"]
mod tests;
