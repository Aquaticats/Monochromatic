/**
 What the nightly container tests check cannot read from the `BUILD` files: the tasks that need more than Podman, and
 what a hosted runner must be given before a task or a package's tasks run.

 A need is `tool:<name>`, a tool the repository-tools step installs from `chromapm.lock.json`, `apt:<package>`, an
 Ubuntu package, `task:<address>`, a Pants task that runs first, `crates:<folder>`, another crate whose locked dependencies are fetched because a program the
 tasks start builds it offline, or `cachyos-image`, the pull of the CachyOS image the runner's processor supports, for a
 build that is told never to pull. A `task:` need also makes its package one the tasks read.

 @module
 */

import type { ContainerTestExemption, } from './ci-push-checks-container-tests-targets.ts';

/**
 The mark of a need that is a Pants task.
 */
export const TASK_NEED = 'task:';

//region What no run can run

/**
 The tasks that need more than Podman.
 */
export const CONTAINER_TEST_EXEMPTIONS: readonly ContainerTestExemption[] = [
  {
    address: '//package/git-policy/cli:test.service-manager',
    reason: 'it proves the wrapper binaries its arguments name, and without them it only prints its usage',
  },
  {
    address: '//package/git-policy/cli:test.service-manager.install',
    reason: 'it installs one released wrapper over another, both named by its arguments',
  },
  {
    address: '//package/ide/app:test.annotations-native',
    reason: 'it draws on a graphics card, which its container takes from /dev/dri',
  },
  {
    address: '//package/ide/app:test.native',
    reason: 'it draws on a graphics card, which its container takes from /dev/dri',
  },
  {
    address: '//package/ide/app:test.native.stress',
    reason: 'it repeats the native suite, which draws on a graphics card',
  },
];

//endregion What no run can run

//region What a runner must be given

/**
 What one package's tasks, or one task, needs before it runs.
 */
export type ContainerTestNeed = {
  /**
   A package folder, for every task of it, or one task's address.
   */
  readonly of: string;
  /**
   Each need, in the order they are met.
   */
  readonly needs: readonly string[];
  /**
   What the tasks do with it.
   */
  readonly reason: string;
};

/**
 The packages and tasks that need something of the runner.
 */
export const CONTAINER_TEST_NEEDS: readonly ContainerTestNeed[] = [
  {
    of: 'package/forbidden-strings/cli',
    needs: ['tool:cargo-shadow',],
    reason: 'its tasks record their inputs through cargo-shadow',
  },
  {
    of: 'package/git-policy/cli',
    needs: [
      'tool:cargo-shadow',
      'crates:package/git-policy/cli.bench',
      'crates:package/git-policy/cli.container-tests',
      'crates:package/git-policy/cli.e2e',
      'crates:package/git-policy/cli.fuzz',
      'crates:package/git-policy/cli.mutation',
    ],
    reason: 'its tasks start programs of package/git-policy/cli.container-tests, which Cargo builds offline, and its gate '
      + 'reads the lock of every sidecar offline too',
  },
  {
    of: 'package/ide/app',
    needs: [
      'apt:bubblewrap',
      'task://package/ide/app:image',
      'task://package/ide/app:fetch',
      'task://package/ide/app:runtime',
    ],
    reason: 'its image is built first so that no test spends its time limit on it, a test container has no network, so its '
      + 'Cargo dependencies are fetched first, its syntax tests read the language runtime that the runtime task prepares, '
      + 'and its language inspections start bubblewrap on the runner',
  },
  {
    of: '//package/ide/app:inspect.search-runtime',
    needs: ['tool:ripgrep',],
    reason: 'its target runs the root rg system binary, which resolves the locked ripgrep on PATH',
  },
  {
    of: 'package/linter/monochromatic-lint',
    needs: [
      'tool:cargo-shadow',
      'tool:nextest',
    ],
    reason: 'its container test records through cargo-shadow and copies the cargo-nextest of the runner into the image',
  },
  {
    of: '//package/linter/monochromatic-lint:test.processors',
    needs: ['task://package/linter/monochromatic-lint:test.processors.slice',],
    reason: 'its snapshot starts from the test image that a filtered container run builds',
  },
  {
    of: '//package/linter/monochromatic-lint:test.processors.anchor-control',
    needs: ['task://package/linter/monochromatic-lint:test.processors',],
    reason: 'it runs inside the snapshot that task builds',
  },
  {
    of: 'package/music-player/desktop-app',
    needs: ['task://package/music-player/desktop-app:image',],
    reason: 'building its image first keeps a test task from spending its own time limit on it',
  },
  {
    of: '//package/music-player/desktop-app:test.windows-gnu',
    needs: ['task://package/music-player/desktop-app:image.windows-gnu',],
    reason: 'its image for the Windows GNU target is built first for the same reason',
  },
  {
    of: 'package/claude-code-plugin/hooks-answered-by-one-service',
    needs: ['cachyos-image',],
    reason: 'its container test starts the CachyOS base image the host processor runs and asks systemd inside it, so the image is pulled first',
  },
  {
    of: 'package/mutation-test/cli',
    needs: ['task://package/mutation-test/cli:build',],
    reason: 'its integration test starts the built command line, which the test task does not build',
  },
  {
    of: 'package/search-shadow/cli',
    needs: [
      'apt:ripgrep',
      'cachyos-image',
    ],
    reason: 'it compares with a real rg, and builds its test image without pulling the base',
  },
  {
    of: '//package/zfs/request-to-openzfs-kernel-device:test.gate-image',
    needs: [
      'tool:cargo-shadow',
      'crates:package/git-policy/cli.container-tests',
    ],
    reason: 'its gate-image check builds the gate image through a task of package/git-policy/cli, and the tooling checks build no image',
  },
];

//endregion What a runner must be given

//region What of the tool lock the tasks run with

/**
 The rows of `chromapm.lock.json` every task runs with: what starts it, and the compiler and test runner its image or its
 runner builds with. A change of one selects every task.
 */
export const TOOLS_EVERY_CONTAINER_TEST_RUNS_WITH: readonly string[] = [
  'node',
  'pnpm',
  'pants',
  'rust',
  'cargo-nextest',
  'monochromatic-cargo-shadow',
];

/**
 The further rows one package's images or tasks build with, by package folder.
 */
export const TOOLS_OF_CONTAINER_TEST_FOLDER: Readonly<Record<string, readonly string[]>> = {
  'package/ide/app': ['cargo-about',],
  'package/zfs/request-to-openzfs-kernel-device': [
    'monochromatic-file-enforcer-cli',
    'monochromatic-lint',
  ],
};

//endregion What of the tool lock the tasks run with
