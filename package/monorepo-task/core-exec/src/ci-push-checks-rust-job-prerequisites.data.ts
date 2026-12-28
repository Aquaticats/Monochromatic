/**
 What a crate needs of the runner before its own targets can run, and how long one of its targets may take, for the
 crates that need more than a job gives every crate. The Rust lint and Rust tests jobs both read it.

 A target that needs a container image its `BUILD` file does not build is given the image here, by the task that builds it,
 which a developer's machine already holds.

 Imports nothing, because the jobs run it with the runner's own Node.

 @module
 */

/**
 What one crate needs before its targets.
 */
export type RustJobPrerequisite = {
  /**
   The tasks run before the crate's own, in order.
   */
  readonly tasks: readonly string[];
  /**
   How long one task of the crate may take before it is stopped, in milliseconds.
   */
  readonly limitMilliseconds: number;
  /**
   The jobs in which the crate's tasks run on the runner,
   so its prerequisite tasks are left out because they prepare its container image only.
   */
  readonly hostBuildJobs?: readonly string[];
};

/**
 The crates that need more than every crate gets, by folder.
 */
export const RUST_JOB_PREREQUISITES: Readonly<Record<string, RustJobPrerequisite>> = {
  // Outside the host build jobs, its lint.clippy and its test each work in its container image, which is built first so
  // that no task spends its own time limit on it. The release workflows give their tests job the id `tests`, and it runs
  // this crate's tasks on the runner itself as `rust-tests` does.
  'package/ide/app': {
    tasks: ['//package/ide/app:image',],
    limitMilliseconds: 2_400_000,
    hostBuildJobs: [
      'rust-lint',
      'rust-tests',
      'tests',
    ],
  },
};
