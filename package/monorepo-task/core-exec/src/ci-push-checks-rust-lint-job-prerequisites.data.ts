/**
 What a crate's lint needs of the runner before its own targets can run, and how long one of its targets may take, for
 the crates that need more than the job gives every crate.

 A target that needs a container image its `BUILD` file does not build is given the image here, by the task that builds it,
 which a developer's machine already holds.

 Imports nothing, because the job runs it with the runner's own Node.

 @module
 */

/**
 What one crate's lint needs before its targets.
 */
export type RustLintPrerequisite = {
  /**
   The tasks run before the crate's own, in order.
   */
  readonly tasks: readonly string[];
  /**
   How long one task of the crate may take before it is stopped, in milliseconds.
   */
  readonly limitMilliseconds: number;
};

/**
 The crates that need more than every crate gets, by folder.
 */
export const RUST_LINT_PREREQUISITES: Readonly<Record<string, RustLintPrerequisite>> = {
  // Its lint.clippy builds its own container image from the terminal's, then its runtime and grammars, then lints in that
  // container. The release workflow builds the terminal image first the same way (.github/workflows/ide-release.yml).
  'package/ide/app': {
    tasks: ['//package/terminal/app:image',],
    limitMilliseconds: 2_400_000,
  },
};
