/**
 Starts the `readme-images` command as a user does, for the runs that end at its usage text.

 The child's `PATH` holds no program, so no run can start a container.

 @module
 */

import { fileURLToPath, } from 'node:url';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  environmentACheckChildIsGiven,
} from '@monochromatic-dev/test-harness-core/ts/git-fixture-environment-for-tests.ts';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import spawn, {
  type Subprocess,
  type SubprocessError,
} from 'nano-spawn';

import { USAGE, } from './cli.ts';

//region Constants

/**
 Command file the package's manifest names.
 */
const COMMAND_PATH = fileURLToPath(new URL('../bin/readme-images.ts', import.meta.url,),);

/**
 How the usage text opens, naming the command.
 */
const USAGE_OPENING = 'Usage: readme-images ';

/**
 Bound of one command run.
 */
const COMMAND_DEADLINE_MS = 60_000;

//endregion Constants

//region Helpers

/**
 Run the command with a home of its own and no program on its `PATH`.

 @param args - command-line arguments

 @param folder - disposable folder the command is started in

 @returns finished run; rejects on any exit status but 0

 @example
 ```ts
 await startCommand({ args: ['--help'], folder: '/a/disposable/folder' });
 ```
 */
function startCommand({
  args,
  folder,
}: {
  readonly args: readonly string[];
  readonly folder: string;
},): Subprocess {
  return spawn(process.execPath, [COMMAND_PATH, ...args,], {
    cwd: folder,
    env: {
      ...environmentACheckChildIsGiven({
        folder,
        home: folder,
        runtime: folder,
        temporary: folder,
      },),
      PATH: folder,
    },
    stdin: 'ignore',
    timeout: COMMAND_DEADLINE_MS,
  },);
}

//endregion Helpers

await describe({
  name: 'the started readme-images command',
  children: [
    it({
      name: 'prints its usage on standard output and exits 0 for --help',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'readme-images-started-', },);
        /**
         Finished help run.
         */
        const result = await startCommand({ args: ['--help',], folder: folder.path, },);
        // The captured stream has lost the one newline that ends the usage text.
        expect(`${result.stdout}\n`,).toBe(USAGE,);
        expect(result.stdout.startsWith(USAGE_OPENING,),).toBe(true,);
        expect(result.stderr,).toBe('',);
      },
      timeout: COMMAND_DEADLINE_MS,
    },),
    it({
      name: 'prints its usage on standard error and exits 1 when given nothing',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'readme-images-started-', },);
        /**
         How the run ended; only an exit status other than 0 rejects it.
         */
        const [ending,] = await Promise.allSettled([startCommand({ args: [], folder: folder.path, },),],);
        expect(ending.status,).toBe('rejected',);
        /**
         Failed run with what it printed.
         */
        const failure = (ending as PromiseRejectedResult).reason as SubprocessError;
        expect(failure.exitCode,).toBe(1,);
        expect(failure.stdout,).toBe('',);
        expect(failure.stderr,).toBe(USAGE,);
      },
      timeout: COMMAND_DEADLINE_MS,
    },),
  ],
},);
