//! What:
//!     A library that reads a machine-image recipe,
//!     refuses a wrong one and computes its digest.
//! Why:
//!     The part of mvm that bakes will run a recipe handed in as a folder or one script,
//!     so reading,
//!     checking and naming it live in one crate that asks no provider and bakes nothing.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `refusal.rs`:
//!   the refusal sentence error.
//! - `system.rs`:
//!   the systems,
//!   their known bases and usable recipe names.
//! - `bounds.rs`:
//!   the bound on recipe bytes taken from the message bound.
//! - `hex.rs`:
//!   lower-case hexadecimal text of digest bytes.
//! - `recipe_file.rs`:
//!   one recipe file its shape.
//! - `reading_one_file.rs`:
//!   reading and hashing one regular file once.
//! - `folder_files.rs`:
//!   walking a recipe folder once into its files.
//! - `manifest.rs`:
//!   checking `recipe.json` and its targets.
//! - `digest.rs`:
//!   the canonical digest of a recipe.
//! - `recipe_reader.rs`:
//!   the public reader and its result types.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // index.ts
//! export { MAX_RECIPE_BYTES, Recipe, RecipeFile, RecipeRefusal, System, readRecipe } from './recipe_reader.ts';
//! ```

/// The bound on how many bytes a recipe may hold.
mod bounds;
/// Computes a recipe's digest.
mod digest;
/// Reads a recipe folder in one pass.
mod folder_files;
/// Lower-case hexadecimal text.
mod hex;
/// Checks a folder's `recipe.json`.
mod manifest;
/// Reads one regular file in one pass.
mod reading_one_file;
/// One recipe file.
mod recipe_file;
/// The public reader.
mod recipe_reader;
/// The refusal sentence error.
mod refusal;
/// The systems,
/// their bases and recipe names.
mod system;

/// Re-exports the bound on recipe bytes.
pub use bounds::MAX_RECIPE_BYTES;
/// Re-exports one recipe file.
pub use recipe_file::RecipeFile;
/// Re-exports the public recipe and reader.
pub use recipe_reader::{
    Recipe,
    read_recipe,
};
/// Re-exports the refusal error.
pub use refusal::RecipeRefusal;
/// Re-exports the system words.
pub use system::System;
