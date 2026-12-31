//! Huffman decoding of the quantized spectrum.
//!
//! The `big_values` region is `2 * big_values` lines decoded as **pairs** (x,
//! y)
//! by up to three sub-regions,
//! each using one of the 32 ISO pair-tables (square,
//! side `dim`,
//! with a `linbits` escape on the max value).
//! After it,
//! the `count1`
//! region decodes **quads** (v,
//! w,
//! x,
//! y ∈ {0,
//! ±1}) with one of two tables.
//! The
//! rest of the 576 lines are implicit zeros.
//!
//! Following the AAC decoder's approach,
//! the *logic* here is proven with
//! synthetic tables;
//! the real ISO codebooks are transcribed into [`tables`] and
//! gated by Kraft/prefix-free validation.
//! A table is two parallel arrays —
//! `codes[i]`/`lens[i]` in (x·dim + y) raster order — matched MSB-first.

// Parses untrusted bytes: narrowing casts are lint-enforced here (see the crate
// lint policy in Cargo.toml) -- every one is masked, typed, or states its bound.
#![warn(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_possible_wrap
)]

mod bit_cache;
mod canonical_codebook;
mod fast_pair_table;
mod fast_quad_table;
mod granule_decoder;
mod line_sinks;
mod lut_filling;
mod pair_decoder;
mod pair_table;
mod quad_table;
#[cfg(any(test, fuzzing))]
mod reference_decoder;
mod region_bounds;
mod short_block_sink;

pub use canonical_codebook::HuffBook;
pub use granule_decoder::{
    decode,
    decode_dequant_long,
};
pub(crate) use granule_decoder::decode_dequant_coded;
pub use pair_table::PairTable;
pub use quad_table::QuadTable;
pub(crate) use short_block_sink::decode_dequant_short;
#[cfg(any(test, fuzzing))]
pub use reference_decoder::decode_reference;

#[cfg(test)]
use self::fast_pair_table::{
    build_pair,
    fast_pair,
};
#[cfg(test)]
use self::region_bounds::region_bounds;

#[cfg(test)]
#[path = "huffman_tests.rs"]
mod tests;
