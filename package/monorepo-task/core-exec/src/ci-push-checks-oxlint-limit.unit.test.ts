/**
 Controls for the time the Oxlint check gives one package: a linter that never ends is stopped with everything it started,
 the check goes on to the next package, and it says why the first is red.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  chmod,
  mkdir,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';

import {
  oxlintChangedPackages,
  runOxlintTask,
  type OxlintProgramAnswer,
} from '../dist/final/node/ci-push-checks-testing.mjs';
import { waitUntilProcessIsGone, } from './wait-until-a-process-is-gone-fixture.ts';

//region Fixtures

/**
 The package whose linter never ends.
 */
const HANGING_PACKAGE = 'package/hangs/core';

/**
 The package whose linter ends at once.
 */
const ENDING_PACKAGE = 'package/ends/core';

/**
 What stands before the number of the process the stand-in linter started.
 */
const HOLDER_MARK = 'holder ';

/**
 A stand-in for oxlint. In the hanging package it starts a process in a group of its own, and neither ends.
 */
const STAND_IN_OXLINT = `#!/usr/bin/env node
const { spawn } = require('node:child_process');
if (process.cwd().endsWith('${HANGING_PACKAGE}')) {
  const holder = spawn(process.execPath, ['--eval', 'setInterval(() => {}, 1000)'], { stdio: 'inherit', detached: true });
  console.log('${HOLDER_MARK}' + holder.pid);
  setInterval(() => {}, 1000);
} else {
  console.error('first line');
  console.log('Found 0 warnings and 0 errors.');
  process.stderr.write('second line without its line break');
}
`;

/**
 The limits the hanging linter is given, until one was long enough for it to start its process.
 */
const GROWING_LIMITS_MILLISECONDS = [
  1_000,
  10_000,
  60_000,
] as const;

/**
 A throwaway checkout with the stand-in oxlint and both packages.

 @param root - the folder it is made in

 @example
 ```ts
 await makeCheckout('/tmp/checkout');
 ```
 */
async function makeCheckout(root: string,): Promise<void> {
  /**
   Where the check looks for the repository's oxlint shim.
   */
  const oxlint = join(
    root,
    'node_modules',
    '.bin',
    'oxlint',
  );
  await Promise.all([
    dirname(oxlint,),
    join(
      root,
      HANGING_PACKAGE,
    ),
    join(
      root,
      ENDING_PACKAGE,
    ),
  ].map(async function make(folder,) {
    await mkdir(
      folder,
      { recursive: true, },
    );
  },),);
  await writeFile(
    oxlint,
    STAND_IN_OXLINT,
  );
  await chmod(
    oxlint,
    0o755,
  );
}

/**
 Lints the hanging package under one limit after another.

 @param root - the throwaway checkout

 @returns what each run left

 @example
 ```ts
 for await (const answer of answersUnderGrowingLimits('/tmp/checkout')) console.log(answer.stdout);
 ```
 */
async function* answersUnderGrowingLimits(root: string,): AsyncGenerator<OxlintProgramAnswer> {
  for (const limitMilliseconds of GROWING_LIMITS_MILLISECONDS) {
    yield runOxlintTask({
      folder: HANGING_PACKAGE,
      cwd: root,
      limitMilliseconds,
    },);
  }
}

//endregion Fixtures

await describe({
  name: 'the time one package is linted',
  children: [
    it({
      name: 'ends a linter that never does, with the process it started, and lets one that ends answer',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'a-linter-that-hangs-', },);
        await makeCheckout(folder.path,);
        for await (const answer of answersUnderGrowingLimits(folder.path,)) {
          // A busy machine can pass a short limit before the linter has started anything, so the next is longer.
          if (!answer.stdout
            .includes(HOLDER_MARK,)) continue;
          expect(answer.stoppedAfterMilliseconds,).toBeGreaterThan(0,);
          expect(answer.status,).toBe(1,);
          /**
           The number of the process it started in a group of its own.
           */
          const holder = Number(answer.stdout
            .split(HOLDER_MARK,)[1],);
          // That one is gone as well.
          expect(await waitUntilProcessIsGone(holder,),).toBe(true,);
          /**
           What it wrote to standard error, as often as it was passed on.
           */
          const errorTexts: string[] = [];
          expect(await runOxlintTask({
            folder: ENDING_PACKAGE,
            cwd: folder.path,
            passOnErrors: function keep(text,) {
              errorTexts.push(text,);
            },
          },),).toStrictEqual({
            status: 0,
            stdout: 'Found 0 warnings and 0 errors.\n',
          },);
          // In one piece, so that the lines of a package linted at the same time never come between, and with the line break it
          // lacks: the check's own error line comes next, and run 53015007846 lost one that stood behind such a text.
          expect(errorTexts,).toStrictEqual(['first line\nsecond line without its line break\n',],);
          return;
        }
        throw new Error('the linter started nothing under any limit',);
      },
    },),
    it({
      name: 'names a stopped package as stopped and still lints the next',
      fn: async () => {
        /**
         The lines the check printed.
         */
        const printed: string[] = [];
        /**
         The error lines it printed.
         */
        const errors: string[] = [];
        /**
         The packages it recorded as red.
         */
        const red: string[] = [];
        expect(await oxlintChangedPackages({
          since: 'a'.repeat(40,),
          cwd: '/checkout',
          runGit: async function listed() {
            return {
              status: 0,
              stdout: `${HANGING_PACKAGE}/src/a.ts\0${ENDING_PACKAGE}/src/b.ts\0`,
            };
          },
          runTask: async function lint({ folder, },) {
            return folder === HANGING_PACKAGE
              ? {
                status: 1,
                stdout: '',
                stoppedAfterMilliseconds: 300_000,
              }
              : {
                status: 0,
                stdout: 'Found 0 warnings and 0 errors.\n',
              };
          },
          hasTask: async function everyTask() {
            return true;
          },
          print: function keep(line,) {
            printed.push(line,);
          },
          printError: function keepError(line,) {
            errors.push(line,);
          },
          onRecord: async function record({ redPackages, },) {
            red.push(...redPackages,);
          },
        },),).toBe(1,);
        expect(errors,).toStrictEqual([
          `::error::${HANGING_PACKAGE} was stopped in Oxlint after 300 s, because its linter had not ended`,
        ],);
        expect(printed.join('\n',),).toContain(`Passed ${ENDING_PACKAGE}: 0 warnings and 0 errors`,);
        expect(red,).toStrictEqual([HANGING_PACKAGE,],);
      },
    },),
  ],
},);
