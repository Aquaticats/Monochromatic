#!/usr/bin/env node

/**
 The "Test the program and the crates it is built from" step of `.github/workflows/system-monitor-release.yml`.

 The other crates come first, because they take seconds. The program's own tests are then built as the release is, with
 the same profile, lock and embedded notices, so every library is compiled once for the tests and the release, and the
 window test starts the very program the next step packs.

 Imports only `node:` modules and sibling files that do, so it runs on the runner's own Node. Reads `RUNNER_TEMP`.

 @example
 ```bash
 node package/monorepo-task/core-exec/src/system-monitor-release-tests.ts
 ```
 */

import { mkdir, } from 'node:fs/promises';
import { join, } from 'node:path';

import { runNeededStep, } from './ci-push-checks-package-tests-task.ts';
import { fetchCrate, } from './ci-push-checks-rust-tests-run.ts';
import { compositorFailureOf, } from './ci-push-checks-rust-tests-window-compositor.ts';
import {
  failWith,
  requiredEnvironment,
  runProgramOrEnd,
  runStep,
} from './github-actions-step-support.ts';
import { PANTS_PROGRAM, } from './pants-task-invocation.ts';

/**
 The crate the released program is.
 */
const PROGRAM_CRATE = 'package/system-monitor/app';

/**
 The task that tests each other crate of this repository whose code is in the program;
 `system-monitor-release-tests.unit.test.ts` holds the list to the manifests. The crate that asks ZFS is tested through
 `test.debug`, which runs its Rust tests alone: its `test` task also builds a container image for the checks of its own
 test machine, and nothing of that is in the program.
 */
const OTHER_CRATE_TEST_TASKS: readonly string[] = [
  '//package/system-monitor/core-rust:test',
  '//package/mounted-volumes/core-rust:test',
  '//package/zfs/request-to-openzfs-kernel-device:test.debug',
];

await runStep(async function testTheRelease(): Promise<void> {
  /**
   The checkout root.
   */
  const cwd = process.cwd();
  /**
   The folder the nested compositor makes its socket in, which a runner without a login session does not have.
   */
  const runtimeFolder = join(
    requiredEnvironment('RUNNER_TEMP',),
    'window-test-runtime',
  );
  await runProgramOrEnd({
    file: PANTS_PROGRAM,
    args: [
      '--no-pantsd',
      'export-codegen',
      ...OTHER_CRATE_TEST_TASKS,
    ],
    cwd,
  },);
  /**
   Whether the window test has its compositor, from the cache or built here.
   */
  const compositor = await compositorFailureOf({
    cwd,
    fetch: fetchCrate,
    runNeeded: runNeededStep,
  },);
  if (compositor.reason !== '') {
    failWith({
      message: `::error::The window test cannot run: ${compositor.reason}`,
      status: 1,
    },);
  }
  await mkdir(
    runtimeFolder,
    {
      mode: 0o700,
      recursive: true,
    },
  );
  await runProgramOrEnd({
    file: 'cargo',
    args: [
      'nextest',
      'run',
      '--release',
      '--locked',
      // The window test is left out of an ordinary run, because it needs the compositor.
      '--run-ignored',
      'all',
    ],
    cwd: join(
      cwd,
      PROGRAM_CRATE,
    ),
    env: { XDG_RUNTIME_DIR: runtimeFolder, },
  },);
},);
