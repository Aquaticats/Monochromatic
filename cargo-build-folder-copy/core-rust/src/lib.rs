//! What:
//!  The crate root of the Cargo build-folder copy library:
//!  it declares the one folder every file of this crate stands in.
//! Why:
//!  A crate needs one root,
//!  and the placement data gives this library one target folder,
//!  holding the copy of one Cargo workspace's build folder,
//!  its clean,
//!  its publish and the words it answers with.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // src/index.ts
//! export * from './copying_a_build_folder/index';
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Copies one Cargo workspace's build folder from a source checkout into a destination,
/// cleans it and publishes it under the destination's name.
pub mod copying_a_build_folder;
