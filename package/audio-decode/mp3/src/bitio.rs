// Monochromatic: use the writer only in decoder tests.
//! MSB-first bit I/O over the main-data byte stream.
//!
//! MP3 main data (scalefactors + Huffman symbols) is a tight bitstream read
//! most-significant-bit-first,
//! decoupled from frame boundaries by the bit
//! reservoir — so the reader operates over a reassembled buffer,
//! not a raw frame.

// Parses untrusted bytes: narrowing casts are lint-enforced here (see the crate
// lint policy in Cargo.toml) -- every one is masked, typed, or states its bound.
#![warn(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_possible_wrap
)]

mod bit_reader;
#[cfg(test)]
mod bit_writer;
pub use bit_reader::BitReader;
#[cfg(test)]
pub use bit_writer::BitWriter;

#[cfg(test)]
#[path = "bitio_tests.rs"]
mod tests;
