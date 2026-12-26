/**
 What the nightly fuzz check cannot read from the `BUILD` files: the tasks that cannot run on a hosted runner, the tools
 and crates a package's tasks need before they run, and the rows of the tool lock they run with.

 A need is `tool:<name>`, a tool the repository-tools step installs from `chromapm.lock.json`, `apt:<package>`, an
 Ubuntu package, `task:<address>`, a Pants task that runs first, `crates:<folder>`, another crate whose locked dependencies are
 fetched because a program the tasks start builds it offline, or `cachyos-image`, the pull of the CachyOS image the
 runner's processor supports, for a build that is told never to pull. A `task:` need also makes its package one the tasks
 read.

 @module
 */

import type {
  FuzzTaskExemption,
} from './ci-push-checks-fuzz-targets.ts';
import type { ContainerTestNeed, } from './ci-push-checks-container-tests.data.ts';

//region What no run can run

/**
 The tasks a hosted runner cannot run.
 */
export const FUZZ_TASK_EXEMPTIONS: readonly FuzzTaskExemption[] = [
  {
    address: '//package/upstream-fork/deepmerge-ts.fuzz:fuzz.declared-types',
    reason: 'it takes a required --seed argument, so a job that starts it with no arguments cannot run it',
  },
  {
    address: '//package/upstream-fork/deepmerge-ts.fuzz:fuzz',
    reason: 'its campaign runs one round after another until someone stops it; 866 rounds passed in run 51808412880 before '
      + 'the job was cancelled at its limit',
  },
  {
    address: '//package/git-policy/cli.fuzz:smoke',
    reason: 'its instrumented build compiles two large crates side by side, and both compilers are ended for memory on the '
      + '16 GB of a hosted runner (run 51808412880)',
  },
];

//endregion What no run can run

//region What a runner must be given

/**
 The packages and tasks that need something of the runner.
 */
export const FUZZ_TASK_NEEDS: readonly ContainerTestNeed[] = [
  {
    of: 'package/forbidden-strings/cli.fuzz',
    needs: [
      'tool:cargo-fuzz',
      'tool:cargo-shadow',
    ],
    reason: 'its smoke tasks run cargo fuzz over the sidecar\'s targets, and the one in a container records through '
      + 'cargo-shadow first',
  },
  {
    of: 'package/forbidden-strings/core.fuzz',
    needs: ['tool:cargo-fuzz',],
    reason: 'its smoke task runs cargo fuzz over the sidecar\'s targets',
  },
  {
    of: 'package/git-policy/cli.fuzz',
    needs: [
      'tool:cargo-fuzz',
      'tool:cargo-shadow',
      'tool:nextest',
      'crates:package/git-policy/cli.bench',
      'crates:package/git-policy/cli.container-tests',
      'crates:package/git-policy/cli.e2e',
      'crates:package/git-policy/cli.fuzz',
      'crates:package/git-policy/cli.mutation',
    ],
    reason: 'its smoke and planted tasks record through cargo-shadow, copy cargo-fuzz and cargo-nextest into the container, '
      + 'and start programs of package/git-policy/cli.container-tests, which Cargo builds offline',
  },
  {
    of: 'package/jsonc-edit/core-rust.fuzz',
    needs: ['tool:cargo-fuzz',],
    reason: 'its smoke task runs cargo fuzz over the sidecar\'s targets',
  },
  {
    of: 'package/linter/monochromatic-lint.fuzz',
    needs: [
      'tool:cargo-fuzz',
      'tool:cargo-shadow',
      'tool:nextest',
    ],
    reason: 'its smoke and planted tasks record through cargo-shadow, copy cargo-fuzz and cargo-nextest into the container, '
      + 'and run cargo nextest in the copied tree',
  },
  {
    of: 'package/xml-edit/core-rust.fuzz',
    needs: ['tool:cargo-fuzz',],
    reason: 'its smoke task runs cargo fuzz over the sidecar\'s targets',
  },
  {
    of: 'package/zfs/request-to-openzfs-kernel-device.fuzz',
    needs: [
      'tool:cargo-shadow',
      'crates:package/git-policy/cli.container-tests',
      'crates:package/git-policy/cli.fuzz',
    ],
    reason: 'its smoke task builds the gate image through a task of package/git-policy/cli, which runs cargo-shadow and '
      + 'builds package/git-policy/cli.container-tests offline',
  },
];

//endregion What a runner must be given

//region What of the tool lock the tasks run with

/**
 The rows of `chromapm.lock.json` every fuzz task runs with: what starts it, the compiler and fuzz tool its image or its
 runner builds with, and the tools its container copies. A change of one selects every task.
 */
export const TOOLS_EVERY_FUZZ_TASK_RUNS_WITH: readonly string[] = [
  'node',
  'pnpm',
  'pants',
  'rust',
  'cargo-nextest',
  'cargo-fuzz',
  'monochromatic-cargo-shadow',
];

//endregion What of the tool lock the tasks run with
