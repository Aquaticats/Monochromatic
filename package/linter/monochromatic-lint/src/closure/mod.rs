//! What:
//!  The closure check's modules:
//!  its cargo processes,
//!  Dylint driver probe,
//!  prerequisite probes,
//!  report parsing and findings.
//! Why:
//!  `rust/avoidable-closure` runs one type-aware check over a Cargo package,
//!  and its parts depend on one another in one order,
//!  from the machine facts and reports to the step a run calls.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `closure_package_setup.rs`:
//!   what a ready package needs added to its cargo run and the result of checking its prerequisites.
//! - `closure_lockfile.rs`:
//!   the lockfile a git answer is measured against.
//! - `closure_offline_answer.rs`:
//!   what a failed offline cargo answer says and the messages the dependency probe makes of it.
//! - `closure_packages.rs`:
//!   grouping of the files that select the closure check by owning package.
//! - `closure_report.rs`:
//!   cargo's JSON records read into closure-check reports.
//! - `closure_manifest.rs`:
//!   the per-package prerequisite manifest of the closure check.
//! - `closure_probe_ghostty.rs`:
//!   the libghostty offline inputs that the terminal's fetch task prepared.
//! - `closure_findings.rs`:
//!   mapping of compiler reports to findings with the configured severity.
//! - `closure_cargo_dependencies.rs`:
//!   the offline dependency probe:
//!   whether every platform's dependencies are already in the cargo cache.
//! - `closure_probe_platform.rs`:
//!   the prerequisites that prepare a build:
//!   the IDE artifacts and the Android cross-compilation.
//! - `closure_probe.rs`:
//!   machine prerequisite checks of the closure check.
//! - `closure_shared.rs`:
//!   the numbered shared target folders,
//!   their locks and the old-compiler cleanup.
//! - `closure_shared_hash.rs`:
//!   the rule library's build-input hash and hash folder path.
//! - `closure_shared_build.rs`:
//!   the rule library's one cargo build and its copied `--lib-path` file.
//! - `closure_shared_library.rs`:
//!   one run's lease of the shared target folder and its built rule library.
//! - `closure_cargo.rs`:
//!   the `cargo` processes of the closure check.
//! - `closure_driver_probe.rs`:
//!   where this machine keeps its Dylint driver and what it reports about the driver and the cargo cache.
//! - `closure_driver.rs`:
//!   the offline check that the Dylint driver exists or can be built from the cargo cache.
//! - `closure_driver_gaps.rs`:
//!   the driver verdict for each library and the compiler facts it records.
//! - `closure_step_shared.rs`:
//!   one package's shared target folder,
//!   built library and one-time driver build.
//! - `closure_step_package.rs`:
//!   one package's outcome of the closure check,
//!   with the skip and failure words it carries.
//! - `closure_step.rs`:
//!   the closure check as a step of a lint run.
//!
//! Test sidecars stand beside the modules they test,
//! and `closure_stub_cargo.rs` and `closure_binary_tests.rs` are the test target's stand-in and black-box controls.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // src/closure/index.ts
//! export * from './closure_step.ts';
//! ```

/// The `cargo` processes of the closure check.
mod closure_cargo;
/// The offline dependency probe of the closure check:
///  whether every platform's dependencies are already in the cargo cache.
mod closure_cargo_dependencies;
/// The offline check that the Dylint driver exists or can be built from the cargo cache.
mod closure_driver;
/// The driver verdict for each library and the compiler facts it records.
mod closure_driver_gaps;
/// Where this machine keeps its Dylint driver,
///  and what it reports about the driver and the cargo cache.
mod closure_driver_probe;
/// Mapping of compiler reports to findings with the configured severity.
mod closure_findings;
/// The lockfile a git answer is measured against.
mod closure_lockfile;
/// The per-package prerequisite manifest of the closure check.
mod closure_manifest;
/// What a failed offline cargo answer says,
///  and the messages the dependency probe makes of it.
mod closure_offline_answer;
/// What:
///  What a ready package needs added to its `cargo` run.
/// Why:
///  The preparation and the platform probes build and read this shape without reaching into each other.
mod closure_package_setup;
/// Grouping of the files that select the closure check by owning package.
mod closure_packages;
/// Machine prerequisite checks of the closure check.
mod closure_probe;
/// The libghostty offline inputs that the terminal's fetch task prepared.
mod closure_probe_ghostty;
/// The prerequisites that prepare a build:
///  the IDE artifacts and the Android cross-compilation.
mod closure_probe_platform;
/// Cargo's JSON records read into closure-check reports.
mod closure_report;
/// The numbered shared target folders,
/// their locks and the old-compiler cleanup.
mod closure_shared;
/// The rule library's one cargo build and its copied `--lib-path` file.
mod closure_shared_build;
/// The rule library's build-input hash and hash folder path.
mod closure_shared_hash;
/// One run's lease of the shared target folder and its built rule library.
mod closure_shared_library;
/// The closure check as a step of a lint run.
mod closure_step;
/// One package's outcome of the closure check,
///  with the skip and failure words it carries.
mod closure_step_package;
/// One package's shared target folder,
/// built library and one-time driver build.
mod closure_step_shared;

/// The diagnostic code the closure check reports,
///  exported so the executable's black-box tests need not repeat the string.
pub use closure_findings::RULE;

/// The variable that keeps `rustup` from installing a toolchain a directory's file names,
///  which the semantic toolchain probe shares with the closure check's cargo processes.
#[cfg(feature = "semantic")]
pub(crate) use closure_cargo_dependencies::RUSTUP_INSTALLS_NOTHING;

/// The closure check as a step of a lint run.
pub(crate) use closure_step::{
    ClosureOutcome,
    run_closure_step,
};

/// Compiles the stub `cargo` that the closure-check tests run instead of the real one.
#[cfg(test)]
pub(crate) mod closure_stub_support;
