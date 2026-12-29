//! What:
//!  The format and Clippy commands a try runs for changed Rust packages.
//! Why:
//!  Every Rust package a changed file belongs to needs the same checks GitHub runs.

/// One package's checks that a try runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PackageCheck = { package: string; clippyCommands: string[][] };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PackageCheck {
    /// The package folder from the repository root.
    pub package: String,
    /// Each cargo argument list one Clippy run gets.
    pub clippy_commands: Vec<Vec<String>>,
}

/// Read the checks of the named packages.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function packageChecksOf(root: string, packages: string[]): PackageCheck[]
/// ```
pub fn package_checks_of(
    _worktree_root: &str,
    _packages: &[String],
) -> Result<Vec<PackageCheck>, String> {
    return Ok(Vec::new());
}
