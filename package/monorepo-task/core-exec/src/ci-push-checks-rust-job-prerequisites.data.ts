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
  /**
   Whether this limit applies only where no Namespace machine can run the task, so a Namespace machine keeps the usual
   limit.
   */
  readonly onlyWithoutNamespace?: boolean;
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
  // Its test task outlasts the 1,200 s every crate gets, and every test is bounded on its own by nextest: its
  // .config/nextest.toml gives slow-timeout 60 s and terminate-after 5, and the guest sweeps terminate-after 15, so a
  // hung test ends itself and the task limit only bounds the whole suite. Runs that cannot take a Namespace machine
  // (nightly, a fork, the way back variable, a plan on ubuntu-latest) need this longer limit; a Namespace machine keeps
  // the usual one. The value is one run of only this crate on a GitHub machine with this limit, plus five minutes.
  'package/git-policy/cli': {
    tasks: [],
    limitMilliseconds: 2_400_000,
    onlyWithoutNamespace: true,
  },
};
