// Monochromatic: build the x86-64 short-block tables only where used.
//! Hybrid synthesis stage 1:
//! the inverse MDCT with windowing and overlap-add.
//!
//! Per subband (32),
//! the 18 frequency lines run through an IMDCT — one 36-point
//! transform for long/start/stop blocks,
//! or three 12-point transforms for short
//! blocks — then the matching window (Long/Start/Short/Stop).
//! The first 18
//! samples overlap-add the previous granule's stored tail;
//! the second 18 become
//! the next overlap.
//! Odd subbands then get frequency inversion (every odd time
//! sample negated) to align with the synthesis filterbank.

mod cosine_and_window_tables;
mod granule_transform;
mod long_block_dot_products;
#[cfg(any(
    target_arch = "x86_64",
    target_arch = "aarch64",
    all(target_arch = "wasm32", target_feature = "simd128")
))]
mod long_subband_simd_kernels;
#[cfg(target_arch = "x86_64")]
mod short_subband_avx_kernel;
mod silent_subband;

pub use self::granule_transform::hybrid;
pub(crate) use self::granule_transform::{
    Above,
    hybrid_into,
};

#[cfg(test)]
#[path = "imdct_tests.rs"]
mod tests;
