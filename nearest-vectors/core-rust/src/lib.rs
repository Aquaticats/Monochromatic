//! What:
//!     Finds each vector's nearest other vectors by cosine similarity,
//!     with every number of a vector kept as one signed byte in one block.
//!     A vector is added from `f32` numbers or from bytes made that way before,
//!     and its bytes can be read back.
//! Why:
//!     The first user compares passages of a repository by their embeddings;
//!     104969 vectors of 1024 numbers take about 105 MiB in this form,
//!     which is one byte per number and no copy per worker thread.
//!     The search is a library crate of its own because other tools can use it without that command.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `error.rs`:
//!   the refusal type and its printed sentences.
//! - `neighbour_ranking.rs`:
//!   the answer record and the worse-first order of candidates.
//! - `product.rs`:
//!   the plain product of two rows and the AVX2 version chosen at run time.
//! - `vector_collection.rs`:
//!   one block of signed bytes,
//!   its scaling and its stored inverse lengths.
//! - `neighbour_search.rs`:
//!   the search over the block with a caller's rule and chosen thread count.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export { Error } from './error.ts';
//! export { Neighbour } from './neighbour_ranking.ts';
//! export { Vectors } from './vector_collection.ts';
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

// `mod name;` pulls the sibling file into the crate; without `pub` it stays private to the crate.
/// The refusal type every fallible operation returns.
mod error;
/// The answer record and the candidate ordering of the search.
mod neighbour_ranking;
/// The nearest-neighbour search over the shared block.
mod neighbour_search;
/// The plain and AVX2 products of two rows.
mod product;
/// The one-block collection of vectors.
mod vector_collection;

/// What:
///     `pub use` hands a name from a private module out at the crate root.
/// Why:
///     Callers import the public surface from `monochromatic_nearest_vectors` without naming modules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { Error } from './error.ts';
/// ```
pub use crate::error::Error;
/// Hands out the answer record of one neighbour.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { Neighbour } from './neighbour_ranking.ts';
/// ```
pub use crate::neighbour_ranking::Neighbour;
/// Hands out the collection of vectors with its search methods.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { Vectors } from './vector_collection.ts';
/// ```
pub use crate::vector_collection::Vectors;

// What:     `#[cfg(test)]` compiles the next item only for tests; `mod name;` loads `name.rs` beside this file.
// Why:      Tests live in sidecar files, as the repository's Rust rule asks, and ship in no release build.
//
// In TS you'd write (pseudocode):
// ```ts
// // *.unit.test.ts files sit beside the source and are excluded from the build.
// ```
/// Sidecar test holding the full-size process's peak memory to a derived bound.
#[cfg(test)]
mod memory_bound_tests;
/// Sidecar tests for the search's ordering,
/// ties,
/// rule,
/// thread counts and refusals.
#[cfg(test)]
mod neighbour_search_tests;
/// Sidecar test of the answer against a plain `f32` calculation and its share of true neighbours.
#[cfg(test)]
mod plain_answer_tests;
/// Sidecar tests for the plain product and every faster version.
#[cfg(test)]
mod product_tests;
/// Sidecar speed test comparing the search with a plain `f32` search by turns in one run.
#[cfg(test)]
mod speed_tests;
/// Sidecar helpers shared by the tests.
#[cfg(test)]
mod test_support_tests;
/// Sidecar tests for the scaling,
/// stored bytes and refusals of the collection.
#[cfg(test)]
mod vector_collection_tests;
