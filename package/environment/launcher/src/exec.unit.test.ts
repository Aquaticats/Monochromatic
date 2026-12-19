/**
 Tests running a child program and reporting its exit status.

 @module
 */

import {
  chmod,
  mkdtempDisposable,
  writeFile,
} from 'node:fs/promises';
import { constants, } from 'node:os';
import { join, } from 'node:path';

import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  runProgram,
} from '../dist/final/node/index.mjs';

//region Constants

/**
 Exit status Node reports for a parent killed by SIGTERM through the test helper.
 */
const SIGNAL_EXIT_CODE_OFFSET = 128;

/**
 Test exit status the child chooses.
 */
const CHOSEN_EXIT_CODE = 7;

//endregion Constants

await describe({
  name: '',
  children: [
    describe({
      name: runProgram.name,
      children: [
        it({
          name: 'returns the child exit status',
          fn: async () => {
            const status = await runProgram({
              program: process.execPath,
              args: ['--eval', `process.exit(${String(CHOSEN_EXIT_CODE,)})`,],
              env: {},
            },);
            expect(status,).toBe(CHOSEN_EXIT_CODE,);
          },
        },),
        it({
          name: 'returns 128 plus the signal number when the child dies by signal',
          fn: async () => {
            const status = await runProgram({
              program: process.execPath,
              args: ['--eval', "process.kill(process.pid, 'SIGTERM')",],
              env: {},
            },);
            expect(status,).toBe(SIGNAL_EXIT_CODE_OFFSET + constants.signals.SIGTERM,);
          },
        },),
        it({
          name: 'returns 127 and reports a program that cannot be found',
          fn: async () => {
            await using dir = await mkdtempDisposable(join(scratchRoot(), 'launcher-exec-',),);
            const status = await runProgram({
              program: join(dir.path, 'missing-program',),
              args: [],
              env: {},
            },);
            expect(status,).toBe(127,);
          },
        },),
        it({
          name: 'returns 126 and reports a program that cannot start',
          fn: async () => {
            await using dir = await mkdtempDisposable(join(scratchRoot(), 'launcher-exec-',),);
            const file = join(dir.path, 'not-executable',);
            await writeFile(file, '#!/bin/sh\nexit 0\n', 'utf8',);
            await chmod(file, 0o644,);
            const status = await runProgram({
              program: file,
              args: [],
              env: {},
            },);
            expect(status,).toBe(126,);
          },
        },),
      ],
    },),
  ],
},);
