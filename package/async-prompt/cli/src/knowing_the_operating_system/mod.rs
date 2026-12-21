//! What:
//! Knows which operating system the program runs on,
//! and the path rules that differ between them.
//! Why:
//! One binary carries the Unix and Windows folder rules,
//! so tests on Linux can exercise the Windows rule as a plain input.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `operating_system.rs`:
//!   the two operating systems and which one this binary runs on.
//! - `paths_on_the_operating_system.rs`:
//!   checks whether a path is absolute on one system and joins a folder path the way it writes it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // knowing_the_operating_system/index.ts
//! export * from './operating_system';
//! export * from './paths_on_the_operating_system';
//! ```

/// What:
/// The two operating systems whose rules this program follows.
/// Why:
/// The folder rules differ between them and a test on Linux has to pick the Windows rule as a value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './operating_system.ts';
/// ```
pub mod operating_system;

/// What:
/// Path checks and path joining that differ between Unix and Windows.
/// Why:
/// Tests run on Linux,
/// so the Windows spelling and absoluteness are worked out from the given values instead of the host.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './paths_on_the_operating_system.ts';
/// ```
pub mod paths_on_the_operating_system;
