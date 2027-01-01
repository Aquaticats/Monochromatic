/**
 The paths whose change selects every crate of the Rust lint check, which the catalogue and the check's own selection
 both read.

 @module
 */

/**
 The paths whose change selects every crate: the settings Cargo, Clippy and rustfmt read from the folders above each
 crate, what installs the toolchain and the rules of what code is asked about. A change to a job program selects that
 job's crate sample instead; the daily run lints every crate whatever changed.
 */
export const RUST_LINT_SHARED_INPUT_PATTERNS: readonly string[] = [
  '.cargo/config.toml',
  'clippy.toml',
  'rustfmt.toml',
  '.github/actions/rust-toolchain-setup/',
  'package/monorepo-task/core-exec/src/package-test-kinds-excuses.ts',
  'package/monorepo-task/core-exec/src/package-test-kinds-rust-tokens.ts',
  'package/monorepo-task/core-exec/src/rust-cfg-predicate-for-targets.ts',
  'package/monorepo-task/core-exec/src/rust-code-for-other-systems.ts',
  'package/monorepo-task/core-exec/src/rust-released-mac-manifests.ts',
  'package/monorepo-task/core-exec/src/rust-released-mac-programs.ts',
  'package/monorepo-task/core-exec/src/rust-toolchain-setup.ts',
  'package/monorepo-task/core-exec/src/rust-ubuntu-packages.ts',
  'package/crate-release/cli/releasable-crates.json',
];
