/**
 Controls for running one command with its output kept byte for byte: both
 streams keep a trailing newline and never gain one, a large input to a command
 that never reads it does not crash the caller, a missing executable refuses,
 the deadline kills with the signal or default, an abort without a deadline
 reaches a command trapping SIGTERM, and UTF-8 split between chunks stays whole.
 */

import {
  existsSync,
  watch,
} from 'node:fs';
import { join, } from 'node:path';

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  isMissingExecutable,
  runCommandKeepingItsOutput,
} from '../../dist/final/node/index.mjs';
import { createSandbox, } from '../fixture.cli-harness.ts';
import { it, } from '../fixture.test-limits.ts';

//region Fixtures

/**
 Bytes the input control writes past the pipe buffer to a command that exits
 without reading.
 */
const UNREAD_INPUT_BYTES = 1_048_576;

/**
 Milliseconds a command may run before the deadline control stops it.
 */
const DEADLINE_MS = 500;

/**
 The executable name no machine holds.
 */
const NO_SUCH_EXECUTABLE = 'mvm-test-no-such-executable-for-output-keeping';

//endregion Fixtures

await describe({
  name: runCommandKeepingItsOutput.name,
  concurrency: 1,
  children: [
    it({
      name: 'keeps the last newline each stream wrote',
      fn: async () => {
        /**
         What the command wrote on both streams with newlines at their ends.
         */
        const answer = await runCommandKeepingItsOutput({
          args: [
            '-e',
            String.raw`process.stdout.write('out\n'); process.stderr.write('err\n')`,
          ],
          executable: process.execPath,
        },);
        expect(answer.status,).toBe(0,);
        expect(answer.stdout,).toBe('out\n',);
        expect(answer.stderr,).toBe('err\n',);
      },
    },),
    it({
      name: 'lays the given variables over its own environment and leaves out one set to undefined',
      fn: async () => {
        /**
         What the command saw of a variable of its own, of the search path and of one that was taken away.
         */
        const answer = await runCommandKeepingItsOutput({
          args: [
            '-e',
            'process.stdout.write(JSON.stringify([process.env.MVM_TEST_LAID_OVER, process.env.PATH, process.env.HOME ?? null]))',
          ],
          env: {
            HOME: undefined,
            MVM_TEST_LAID_OVER: 'laid over',
          },
          executable: process.execPath,
        },);
        expect(JSON.parse(answer.stdout,),).toEqual([
          'laid over',
          process.env.PATH,
          null,
        ],);
      },
    },),
    it({
      name: 'adds no newline to either stream',
      fn: async () => {
        /**
         What the command wrote on both streams with no newline at their ends.
         */
        const answer = await runCommandKeepingItsOutput({
          args: [
            '-e',
            "process.stdout.write('out'); process.stderr.write('err')",
          ],
          executable: process.execPath,
        },);
        expect(answer.status,).toBe(0,);
        expect(answer.stdout,).toBe('out',);
        expect(answer.stderr,).toBe('err',);
      },
    },),
    it({
      name: 'takes the broken pipe of a large input a command never reads',
      fn: async () => {
        /**
         What the command answered after exiting before its input was read.
         */
        const answer = await runCommandKeepingItsOutput({
          args: [
            '-e',
            'process.exit(0)',
          ],
          executable: process.execPath,
          input: 'x'.repeat(UNREAD_INPUT_BYTES,),
        },);
        expect(answer.status,).toBe(0,);
        expect(answer.stdout,).toBe('',);
        expect(answer.stderr,).toBe('',);
      },
    },),
    it({
      name: 'refuses when the executable does not exist',
      fn: async () => {
        /**
         Failure thrown for the absent executable.
         */
        let failure: unknown;
        try {
          await runCommandKeepingItsOutput({
            args: [],
            executable: NO_SUCH_EXECUTABLE,
          },);
        }
        catch (error: unknown) {
          failure = error;
        }
        expect(isMissingExecutable(failure,),).toBe(true,);
      },
    },),
    it({
      name: 'stops a command at its deadline with SIGTERM and names it',
      fn: async () => {
        /**
         What the command answered when its deadline passed.
         */
        const answer = await runCommandKeepingItsOutput({
          args: [
            '-c',
            String.raw`printf 'began\n'; exec sleep 60`,
          ],
          executable: 'sh',
          timeoutMs: DEADLINE_MS,
        },);
        expect(answer.timedOut,).toBe(true,);
        expect(answer.signalName,).toBe('SIGTERM',);
        expect(answer.status,).toBeUndefined();
        expect(answer.stdout,).toBe('began\n',);
      },
    },),
    it({
      name: 'delivers an abort without a deadline as SIGTERM to a command that traps it',
      fn: async () => {
        /**
         Disposable home holding the marker the child writes once its trap is installed.
         */
        await using sandbox = await createSandbox({},);
        /**
         File whose appearance says the child traps SIGTERM.
         */
        const readyMarker = join(sandbox.home, 'ready',);
        /**
         Watches the folder for that marker before the child starts.
         */
        const watcher = watch(sandbox.home,);
        using _watching = {
          [Symbol.dispose](): void {
            watcher.close();
          },
        };
        /**
         Answers when the marker stands.
         */
        const ready = Promise.withResolvers<void>();
        watcher.on('change', function checkReady() {
          if (existsSync(readyMarker,))
            ready.resolve();
        });
        /**
         Abort signal handed to the command.
         */
        const stopping = new AbortController();
        /**
         What the command answers once SIGTERM reaches its trap.
         */
        const answering = runCommandKeepingItsOutput({
          args: [
            '-e',
            String.raw`process.on('SIGTERM', () => { process.stdout.write('caught-term\n'); process.exit(0); }); process.stdout.write('ready\n'); require('node:fs').writeFileSync(${JSON.stringify(readyMarker)}, ''); setInterval(() => {}, 1000)`,
          ],
          executable: process.execPath,
          signal: stopping.signal,
        },);
        // A command that ends before its trap stands ends the wait too, and the checks of its answer then fail.
        await Promise.race([
          ready.promise,
          answering,
        ],);
        stopping.abort();
        /**
         What the command answered when SIGTERM reached its trap.
         */
        const answer = await answering;
        expect(answer.status,).toBe(0,);
        expect(answer.stdout,).toBe('ready\ncaught-term\n',);
      },
    },),
    it({
      name: 'keeps a UTF-8 character split between two chunks whole',
      fn: async () => {
        /**
         What the command wrote as an ASCII letter, a split e-acute and a newline.
         */
        const answer = await runCommandKeepingItsOutput({
          args: [
            '-e',
            'process.stdout.write(Buffer.from([0x61, 0xc3])); setTimeout(() => process.stdout.write(Buffer.from([0xa9, 0x0a])), 50)',
          ],
          executable: process.execPath,
        },);
        expect(answer.status,).toBe(0,);
        expect(answer.stdout,).toBe('a\u00E9\n',);
      },
    },),
  ],
},);
