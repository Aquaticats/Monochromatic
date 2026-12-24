/**
 The paths whose change selects every crate of the Rust lint check, which the catalogue and the check's own selection
 both read.

 @module
 */

/**
 The paths whose change selects every crate: the settings Cargo, Clippy and rustfmt read from the folders above each
 crate, what installs the toolchain and the tools of the job, and the job's own programs. A change to another workflow or
 another check's program cannot change a crate; the daily run lints every crate whatever changed.
 `ci-push-checks-rust-lint.unit.test.ts` holds the list against the imports of the job's programs.
 */
export const RUST_LINT_SHARED_INPUT_PATTERNS: readonly string[] = [
  '.cargo/config.toml',
  'clippy.toml',
  'rustfmt.toml',
  '.github/actions/pants-setup/',
  '.github/actions/repo-tools-setup/',
  '.github/actions/rust-toolchain-setup/',
  'package/monorepo-task/core-exec/src/ci-push-checks-rust-lint-job*',
  'package/monorepo-task/core-exec/src/rust-toolchain-setup.ts',
  'package/monorepo-task/core-exec/src/rust-ubuntu-packages.ts',
];
