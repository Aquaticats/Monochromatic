/**
 The paths whose change selects every crate of the closure rule check, which the catalogue and the check's own selection
 both read, and the rows of the tool lock those programs read by their content.

 A path stands here when the closure rule job, a program it runs, or the linter and Cargo it starts opens it for a package
 that did not change itself. A file beside those reads and not opened by them belongs in no entry; the daily run checks
 every Rust package whatever changed.

 @module
 */

//region The shared inputs of the closure rule check

/**
 The paths whose change selects every Rust package.

 Each path that is no program import names the program that opens it, because a machine cannot read that off the imports
 (`ci-push-checks-job-files-as-shared-inputs.ts` reads the job's programs from the commit under test).
 */
export const CLOSURE_RUST_SHARED_INPUT_PATTERNS: readonly string[] = [
  // The runner runs the closure-rust job defined in this file, and `jobProgramFilesOf` reads the job's lines to find
  // the programs its steps and composite actions start (`ci-push-checks-package-tests-job-files.ts:443`).
  '.github/workflows/push-checks.yml',
  // The closure-rust job uses both composite actions; each action's `action.yml` starts the program that installs the
  // toolchain and the repository tools, and `jobProgramFilesOf` reads them (`actionFilesUsedBy`).
  '.github/actions/rust-toolchain-setup/',
  '.github/actions/repo-tools-setup/',
  // Cargo reads the configuration from the folder above every package for `cargo fetch` (`cargo-fetch-locked-package.ts`),
  // the warm `cargo dylint` run (`lint-monochromatic-lint-warm.ts`) and the linter's `cargo metadata` and `cargo dylint`
  // calls, which all run with the checkout root as working directory.
  '.cargo/config.toml',
  // The linter's file walk applies the repository ignore files (`file_discovery.rs` builds `WalkBuilder` with the
  // standard filters), so this file decides which Rust files of every package the closure rule sees.
  '.gitignore',
  // The plan reads a change of the root BUILD by its content (`what-a-root-build-change-reaches.ts`), and the closure
  // job runs no Pants target, so that reading selects no crate; the file stays here only so that a plan given no reader
  // keeps it a shared input instead of selecting nothing.
  'BUILD',
  // The linter loads this nearest configuration for every package (`config_lookup.rs:353` joins the configuration name
  // and `config_lookup.rs:137` reads it), which sets `rust/avoidable-closure`'s severity and its library folder.
  'monochromatic-lint.config.jsonc',
  // Cargo builds the rule's Dylint library from this folder for every package (`closure_cargo.rs:523` passes it as
  // `--path`), reading its manifest, lock, toolchain file, Cargo configuration and compiled sources.
  'package/linter/monochromatic-lint-closure/.cargo/config.toml',
  'package/linter/monochromatic-lint-closure/Cargo.lock',
  'package/linter/monochromatic-lint-closure/Cargo.toml',
  'package/linter/monochromatic-lint-closure/rust-toolchain.toml',
  // The library sources `lib.rs` declares outside `#[cfg(test)]`, which `cargo dylint` compiles into the cdylib.
  'package/linter/monochromatic-lint-closure/src/capture.rs',
  'package/linter/monochromatic-lint-closure/src/declaration.rs',
  'package/linter/monochromatic-lint-closure/src/diagnostic.rs',
  'package/linter/monochromatic-lint-closure/src/lib.rs',
  'package/linter/monochromatic-lint-closure/src/message.rs',
  'package/linter/monochromatic-lint-closure/src/own_source.rs',
  'package/linter/monochromatic-lint-closure/src/placement.rs',
  'package/linter/monochromatic-lint-closure/src/static_bound.rs',
  // The job's programs and everything they import under this folder are read from the commit by
  // `ci-push-checks-job-files-as-shared-inputs.ts`; without that reader the whole folder stays a shared input.
  'package/monorepo-task/',
];

//endregion The shared inputs of the closure rule check

//region The tool lock rows the closure job reads

/**
 The rows of `chromapm.lock.json` the closure rule job reads, by the name `toolRowsOf` looks them up under.

 The lock holds one row for each tool, so it is compared by these rows alone: a change of another tool's row cannot change
 what the job installs or runs.
 */
export const CLOSURE_RUST_TOOL_LOCK_ROWS: readonly string[] = [
  // The Rust toolchain and its components: `rust-toolchain-setup.ts:51` and `:66` read its version and components, and
  // `lint-monochromatic-lint-warm.ts` reads the version for the warm run.
  'rust',
  // Zig, which `repo-tools-setup` installs, and `rust-closure-preparation-repository.ts` reads the version of for the
  // terminal package's offline inputs.
  'zig',
  // The Dylint rule's tools, which `repo-tools-setup` installs through the `cargo-binstall` row.
  'cargo-dylint',
  'dylint-link',
  // The linter binary, whose release archive `repo-tools-setup` downloads and verifies.
  'monochromatic-lint',
  // The installer of the two Dylint tools.
  'cargo-binstall',
];

//endregion The tool lock rows the closure job reads
