//! What:
//!  Report every place outside tests where Rust code takes connections without the shared library.
//! Why:
//!  The decision makes `package/connection-between-a-client-and-its-server` the only place that takes connections.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // report listener calls outside tests, then apply the configured allow list and report dead entries
//! ```

/// Import owned findings and severity.
use crate::diagnostic::{
    Diagnostic,
    Severity,
};
/// Import the retained Rust parse.
use crate::rust_source::RustSource;

/// The rule identifier every finding carries.
pub const RULE: &str = "rust/only-the-library-takes-connections";

/// What:
///  Report listener sites in one Rust source.
/// Why:
///  One stub until the detection lands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkOnlyTheLibraryTakesConnections(context: RustSource, severity: Severity): Diagnostic[] {
///   return [];
/// }
/// ```
pub fn check_only_the_library_takes_connections(
    _context: &RustSource,
    _severity: Severity,
) -> Vec<Diagnostic> {
    // What: the empty result of the stub.
    // Why: the tests written first must fail against it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [];
    // ```
    return Vec::<Diagnostic>::new();
}

/// Keep behavior fixtures out of release artifacts.
#[cfg(test)]
#[path = "rust_only_the_library_takes_connections_tests.rs"]
mod tests;
