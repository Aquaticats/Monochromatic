#!/usr/bin/env node

/**
 Runs the explicit expensive unit test files of {@link EXPENSIVE_UNIT_TEST_FILES} through `root-unit-test-discovery`,
 one after another, so a single file failing names itself and the rest still run.

 The list is never discovered by a pattern, because three active expensive files rent billed machines and one calls
 paid embedding APIs. The discovery program starts each file with the preload that refuses a file that ran no test,
 gives a `.expensive.` file no time limit, and names each file as it starts and ends.

 @module
 */

import {
  spawn,
} from 'node:child_process';
import {
  once,
} from 'node:events';
import {
  join,
} from 'node:path';
import {
  fileURLToPath,
} from 'node:url';

import { EXPENSIVE_UNIT_TEST_FILES, } from './expensive-unit-test-files.ts';

/**
 Folder of the repository, where the discovery program runs.
 */
const REPOSITORY_ROOT = fileURLToPath(
  new URL(
    '../../../../',
    import.meta.url,
  ),
);

/**
 The discovery program that starts one test file with the preload and its package folder.
 */
const DISCOVERY_PROGRAM = join(
  REPOSITORY_ROOT,
  'package',
  'monorepo-task',
  'core-exec',
  'src',
  'root-unit-test-discovery.ts',
);

/**
 What stopped the run, when a file failed or could not be started.
 */
const failures: string[] = [];

/* oxlint-disable eslint/no-await-in-loop -- each suite runs alone so parallel load does not make the real-tsrs or TUI suite flaky. */
for (const file of EXPENSIVE_UNIT_TEST_FILES) {
  /**
   The discovery program running this one test file, with its output passed through.
   */
  const child = spawn(
    process.execPath,
    [
      DISCOVERY_PROGRAM,
      file,
    ],
    {
      cwd: REPOSITORY_ROOT,
      stdio: 'inherit',
    },
  );
  /**
   The status the discovery program ended with, which is null when a signal ended it.
   */
  const [code,] = await once(
    child,
    'exit',
  ) as readonly unknown[];
  if (code !== 0)
    failures.push(`${file}: ended with status ${String(code,)}`);
}
/* oxlint-enable eslint/no-await-in-loop */

if (failures.length > 0)
  throw new Error(`expensive unit test files failed:\n${failures.join('\n',)}`);
