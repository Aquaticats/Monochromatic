/**
 Unit tests for the live update run, using a Node script as a fake pnpm.

 @module
 */

import {
  mkdtemp,
  rm,
  writeFile,
} from 'node:fs/promises';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  describeUpdateFailure,
  runUpdate,
  STRICT_REQUIRES_SAVE_CODE,
  UPDATE_ARGS,
} from './update.ts';

/**
 Fake pnpm script location that removes itself when its `await using` scope ends.
 */
type FakeScript = AsyncDisposable & {
  /**
   Absolute script path.
   */
  readonly path: string;
};

/**
 Writes a Node script standing in for pnpm.

 @param source - script body

 @returns disposable script

 @example
 ```ts
 await using script = await fakeScript('process.exit(0)');
 ```
 */
async function fakeScript(source: string,): Promise<FakeScript> {
  /**
   Directory holding the script.
   */
  const dir = await mkdtemp(join(scratchRoot(), 'deps-update-fake-pnpm-',),);
  /**
   Script path.
   */
  const path = join(dir, 'pnpm.mjs',);
  await writeFile(path, source,);
  return {
    path,
    [Symbol.asyncDispose]: async function removeScript(): Promise<void> {
      await rm(dir, { recursive: true, force: true, },);
    },
  };
}

await describe({
  name: runUpdate.name,
  children: [
    it({
      name: 'passes update arguments and reports success',
      fn: async ctx => {
        // Forwarded stderr lines go through console.error; keep test output quiet.
        ctx.sinon.stub(console, 'error',);
        await using script = await fakeScript(
          `if (process.argv.slice(2).join(' ') !== ${JSON.stringify(UPDATE_ARGS.join(' ',),)}) process.exit(3);\n`
            + "console.error('progress');\n",
        );
        expect(await runUpdate({ cwd: scratchRoot(), command: process.execPath, commandArgs: [script.path,], },),).toEqual({
          ok: true,
        },);
      },
    },),
    it({
      name: 'captures stderr and exit code on failure',
      fn: async ctx => {
        /**
         Stub recording forwarded lines.
         */
        const forwarded = ctx.sinon.stub(console, 'error',);
        await using script = await fakeScript(
          `console.error('Error: ${STRICT_REQUIRES_SAVE_CODE}');\nprocess.exit(1);\n`,
        );
        /**
         Failed outcome.
         */
        const outcome = await runUpdate({ cwd: scratchRoot(), command: process.execPath, commandArgs: [script.path,], },);
        expect(outcome,).toEqual({
          ok: false,
          failure: 'exited',
          stderr: `Error: ${STRICT_REQUIRES_SAVE_CODE}`,
          exitCode: 1,
        },);
        expect(forwarded,).toHaveBeenCalledWith(`Error: ${STRICT_REQUIRES_SAVE_CODE}`,);
      },
    },),
    it({
      name: 'names the signal when a signal ends pnpm',
      fn: async ctx => {
        ctx.sinon.stub(console, 'error',);
        await using script = await fakeScript("process.kill(process.pid, 'SIGTERM');\n",);
        /**
         Failed outcome.
         */
        const outcome = await runUpdate({ cwd: scratchRoot(), command: process.execPath, commandArgs: [script.path,], },);
        expect(outcome.ok,).toBe(false,);
        if (outcome.ok)
          throw new Error('the signal-ended update must not report success',);
        expect(outcome.failure,).toBe('signaled',);
        expect('signalName' in outcome ? outcome.signalName : undefined,).toBe('SIGTERM',);
        expect('exitCode' in outcome,).toBe(false,);
      },
    },),
    it({
      name: 'reports a pnpm that never started with the spawn error instead of a signal',
      fn: async () => {
        /**
         Failed outcome from a command that cannot be spawned.
         */
        const outcome = await runUpdate({
          cwd: scratchRoot(),
          command: 'deps-update-no-such-pnpm-executable',
          commandArgs: [],
        },);
        expect(outcome.ok,).toBe(false,);
        if (outcome.ok)
          throw new Error('a pnpm that never started must not report success',);
        expect(outcome.failure,).toBe('not-started',);
        expect(outcome.stderr,).toBe('',);
        expect('reason' in outcome ? outcome.reason : '',).toContain('ENOENT',);
      },
    },),
  ],
},);

await describe({
  name: describeUpdateFailure.name,
  children: [
    it({
      name: 'names the exit status of pnpm that exited',
      fn: async () => {
        expect(describeUpdateFailure({ ok: false, failure: 'exited', exitCode: 1, stderr: '', },),).toBe(
          "pnpm update --recursive --no-save failed (exit 1); see pnpm's output above.",
        );
      },
    },),
    it({
      name: 'names the signal that ended pnpm',
      fn: async () => {
        expect(describeUpdateFailure({ ok: false, failure: 'signaled', signalName: 'SIGTERM', stderr: '', },),).toBe(
          "pnpm update --recursive --no-save failed: terminated by signal SIGTERM; see pnpm's output above.",
        );
      },
    },),
    it({
      name: 'says pnpm could not start, names the spawn error and does not point at output',
      fn: async () => {
        const message = describeUpdateFailure({
          ok: false,
          failure: 'not-started',
          reason: 'spawn pnpm ENOENT',
          stderr: '',
        },);
        expect(message,).toContain('could not start pnpm: spawn pnpm ENOENT');
        expect(message,).toContain('installed and on the search path');
        expect(message,).not.toContain('by signal');
        expect(message,).not.toContain('output above');
      },
    },),
  ],
},);
