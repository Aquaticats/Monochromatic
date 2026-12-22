//! What:
//!  The manifest dependency shape cases of round thirteen.
//! Why:
//!  Every taken shape,
//!  every library line shape,
//!  and the commented,
//!  deeper and elsewhere shapes keep their named Rust test.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/the-crate-split-rounds-left-round-thirteen-reads-the-programs-manifest.unit.test.ts
//! ```

/// Import the captured case runner.
use super::split_program_dependencies_runner::run_case;

/// TypeScript test:
/// round 13 does not read done when a crate a lifted library took stands as a table of its own,
/// `[dependencies.sysinfo]`,
/// and the line names the crate.
#[test]
fn taken_table_of_its_own() {
    run_case("taken-table-of-its-own");
}

/// TypeScript test:
/// round 13 does not read done when a crate a lifted library took stands as a table of its own under `[dev-dependencies]`,
/// `[dev-dependencies.sysinfo]`,
/// and the line names the crate.
#[test]
fn taken_dev_dependencies_table() {
    run_case("taken-dev-dependencies-table");
}

/// TypeScript test:
/// round 13 does not read done when a crate a lifted library took stands as a table of its own under
/// `[build-dependencies]`,
/// `[build-dependencies.sysinfo]`,
/// and the line names the crate.
#[test]
fn taken_build_dependencies_table() {
    run_case("taken-build-dependencies-table");
}

/// TypeScript test:
/// round 13 does not read done when a crate a lifted library took stands as a table of its own under a target,
/// `[target.'cfg(unix)'.dependencies.sysinfo]`,
/// and the line names the crate.
#[test]
fn taken_target_dependencies_table() {
    run_case("taken-target-dependencies-table");
}

/// TypeScript test:
/// round 13 does not read done when a crate a lifted library took stands as a dotted key,
/// `sysinfo.workspace = true`,
/// and the line names the crate.
#[test]
fn taken_dotted_workspace() {
    run_case("taken-dotted-workspace");
}

/// TypeScript test:
/// round 13 does not read done when a crate a lifted library took stands as a dotted key with another field,
/// `sysinfo.version = "0.30"`,
/// and the line names the crate.
#[test]
fn taken_dotted_version() {
    run_case("taken-dotted-version");
}

/// TypeScript test:
/// round 13 does not read done when a crate a lifted library took stands as a quoted key,
/// `"sysinfo" = "0.30"`,
/// and the line names the crate.
#[test]
fn taken_quoted_key() {
    run_case("taken-quoted-key");
}

/// TypeScript test:
/// round 13 does not read done when a crate a lifted library took stands as a bare key under a target's
/// `[target.'cfg(unix)'.dev-dependencies]`,
/// and the line names the crate.
#[test]
fn taken_target_dev_dependencies_bare() {
    run_case("taken-target-dev-dependencies-bare");
}

/// TypeScript test:
/// round 13 does not read done when a crate a lifted library took stands as a bare key under a target's
/// `[target.'cfg(unix)'.build-dependencies]`,
/// and the line names the crate.
#[test]
fn taken_target_build_dependencies_bare() {
    run_case("taken-target-build-dependencies-bare");
}

/// TypeScript test:
/// round 13 does not read done when a crate a lifted library took stands as a table of its own under a target's
/// `[target.'cfg(unix)'.dev-dependencies]`,
/// `[target.'cfg(unix)'.dev-dependencies.sysinfo]`,
/// and the line names the crate.
#[test]
fn taken_target_dev_dependencies_table() {
    run_case("taken-target-dev-dependencies-table");
}

/// TypeScript test:
/// round 13 does not read done when a crate a lifted library took stands as a table of its own under a target's
/// `[target.'cfg(unix)'.build-dependencies]`,
/// `[target.'cfg(unix)'.build-dependencies.sysinfo]`,
/// and the line names the crate.
#[test]
fn taken_target_build_dependencies_table() {
    run_case("taken-target-build-dependencies-table");
}

/// TypeScript test:
/// round 13 does not read done when a crate a lifted library took stands as a dotted key under a target's
/// `[target.'cfg(unix)'.dev-dependencies]`,
/// and the line names the crate.
#[test]
fn taken_target_dev_dependencies_dotted() {
    run_case("taken-target-dev-dependencies-dotted");
}

/// TypeScript test:
/// round 13 does not read done when a crate a lifted library took stands as a quoted key under a target's
/// `[target.'cfg(unix)'.build-dependencies]`,
/// and the line names the crate.
#[test]
fn taken_target_build_dependencies_quoted() {
    run_case("taken-target-build-dependencies-quoted");
}

/// TypeScript test:
/// round 13 reads done when a program file names a lifted library's crate and the manifest holds its line as a table of
/// its own.
#[test]
fn library_shape_table() {
    run_case("library-shape-table");
}

/// TypeScript test:
/// round 13 reads done when a program file names a lifted library's crate and the manifest holds its line as a dotted
/// key.
#[test]
fn library_shape_dotted() {
    run_case("library-shape-dotted");
}

/// TypeScript test:
/// round 13 reads done when a program file names a lifted library's crate and the manifest holds its line as a quoted
/// key.
#[test]
fn library_shape_quoted() {
    run_case("library-shape-quoted");
}

/// TypeScript test:
/// round 13 reads done when a commented-out table header and a header after a `#` are the only places the crate stands.
#[test]
fn commented_shape() {
    run_case("commented-shape");
}

/// TypeScript test:
/// round 13 reads not done once when the crate stands in a deeper table,
/// `[dependencies.sysinfo.features]`.
#[test]
fn deeper_shape() {
    run_case("deeper-shape");
}

/// TypeScript test:
/// round 13 reads done when the crate stands only in a `[workspace.dependencies]` table and in a `[package.metadata]`
/// table.
#[test]
fn workspace_and_metadata_shape() {
    run_case("workspace-and-metadata-shape");
}
