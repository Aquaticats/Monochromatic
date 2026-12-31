//! Read the player's audio formats from a caller-owned byte source.
//!
//! The library owns packet interpretation.
//! The apps own access to files,
//! cancellation and sound output.
//! See the package README for source provenance.

#![forbid(unsafe_code)]
