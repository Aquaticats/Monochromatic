//! What:
//!  What a ready package needs added to its `cargo` run.
//! Why:
//!  The variables and arguments come from the fixed preparations of the closure check,
//!  never from the manifest,
//!  and the preparation and the platform probes both build and read this shape
//!  without one of them reaching the other.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type PackageSetup = { environment: [string, string][]; arguments: string[] };
//! ```

/// What:
///  What a ready package needs added to its `cargo` run.
/// Why:
///  The variables and arguments come from the fixed preparations of this program,
///  never from the manifest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PackageSetup = { environment: [string, string][]; arguments: string[] };
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct PackageSetup {
    /// Variables set for the `cargo dylint` process,
    ///  in addition to the inherited environment.
    pub environment: Vec<(String, String)>,
    /// Arguments appended after `--` for `cargo check`.
    pub arguments: Vec<String>,
}
