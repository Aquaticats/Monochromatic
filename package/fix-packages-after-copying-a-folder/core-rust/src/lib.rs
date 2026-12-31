//! What:
//!  The crate root of the copied-folder repair library.
//! Why:
//!  A crate needs one root,
//!  and the placement data gives this library one target folder,
//!  holding the repair a copied folder's installed packages get and the words it prints.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // src/index.ts
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Repairs the packages and tools installed in a copied folder,
/// without a network,
/// so they work at its new place,
/// and prints each command it runs.
pub mod repairing_installed_packages;
