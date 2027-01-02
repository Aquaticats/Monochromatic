//! What:
//!     A library that reads a machine-image recipe,
//!     refuses a wrong one and computes its digest.
//! Why:
//!     The part of mvm that bakes will run a recipe handed in as a folder or one script,
//!     so reading,
//!     checking and naming it live in one crate that asks no provider and bakes nothing.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // index.ts
//! export { MAX_RECIPE_BYTES, Recipe, RecipeFile, RecipeRefusal, System, readRecipe } from './recipe.ts';
//! ```

/// Everything a caller needs is exported here.
mod recipe;

pub use recipe::{
    MAX_RECIPE_BYTES,
    Recipe,
    RecipeFile,
    RecipeRefusal,
    System,
    read_recipe,
};
