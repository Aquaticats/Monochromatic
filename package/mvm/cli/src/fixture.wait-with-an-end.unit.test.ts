/**
 Controls for the ends this package's tests put on waits that would otherwise have none.

 @module
 */

import { spawn as startProcess, } from 'node:child_process';
import { once, } from 'node:events';
import {
  mkdtempDisposable,
} from 'node:fs/promises';
import { connect, } from 'node:net';
import { join, } from 'node:path';
import { text, } from 'node:stream/consumers';

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import spawn from 'nano-spawn';

import { stepStandInPreamble, } from './fixture.leaving-daemon.ts';
import { it, } from './fixture.test-limits.ts';
import {
  endAtTheLastResort,
  finishedInTime,
  listenThatCloses,
  untilTheChildHasDone,
} from './fixture.wait-with-an-end.ts';

/**
 Bound that has to pass in a case: nothing under it ever ends by itself.
 */
const PASSING_BOUND_MS = 2_000;

/**
 Program that starts a process holding its output open, prints that process's number and ends.
 */
const LEAVES_ITS_OUTPUT_HELD = [
  "const { spawn } = require('node:child_process');",
  "const held = spawn(process.execPath, ['--eval', 'setInterval(() => {}, 1000)'], { detached: true, stdio: ['ignore', 'inherit', 'inherit'] });",
  'held.unref();',
  'console.log(held.pid);',
]
  .join('\n',);

/**
 Program that never ends.
 */
const NEVER_ENDS = 'setInterval(() => {}, 1000)';

/**
 Ends the process a case's child left running.

 @param printed - what the child printed, its number first
 */
function endHeld(printed: string,): void {
  process.kill(
    Number(printed.split('\n',)[0],),
    'SIGKILL',
  );
}

/**
 What a call threw.

 @param call - the call that is to fail

 @returns its message, or empty text when it did not fail
 */
async function failureOf(call: () => Promise<unknown>,): Promise<string> {
  try {
    await call();
    return '';
  }
  catch (error: unknown) {
    return String(error,);
  }
}

await describe({
  name: '',
  children: [
    describe({
      name: endAtTheLastResort.name,
      children: [
        it({
          name: 'closes a child whose output a process it started still holds, and says so',
          fn: async () => {
            const child = startProcess(
              process.execPath,
              ['--eval', LEAVES_ITS_OUTPUT_HELD,],
              { stdio: ['ignore', 'pipe', 'pipe',], },
            );
            const printed: string[] = [];
            child.stdout
              .setEncoding('utf8',)
              .on('data', (piece: string,) => {
                printed.push(piece,);
              },);
            const bound = endAtTheLastResort({ child, afterMilliseconds: PASSING_BOUND_MS, },);
            const closed = once(child, 'close',);
            await closed;
            endHeld(printed.join('',),);
            expect(() => {
              bound.throwIfEnded();
            },).toThrow('had not closed after',);
          },
        },),
        it({
          name: 'ends a child that never ends, and says so',
          fn: async () => {
            const child = startProcess(process.execPath, ['--eval', NEVER_ENDS,], { stdio: 'ignore', },);
            const bound = endAtTheLastResort({ child, afterMilliseconds: PASSING_BOUND_MS, },);
            await once(child, 'close',);
            expect(child.signalCode,).toBe('SIGKILL',);
            expect(() => {
              bound.throwIfEnded();
            },).toThrow('had not closed after',);
          },
        },),
        it({
          name: 'says nothing about a child that closed by itself',
          fn: async () => {
            const child = startProcess(process.execPath, ['--eval', '',], { stdio: 'ignore', },);
            const bound = endAtTheLastResort({ child, },);
            await once(child, 'close',);
            bound.throwIfEnded();
            expect(child.exitCode,).toBe(0,);
          },
        },),
      ],
    },),
    describe({
      name: finishedInTime.name,
      children: [
        it({
          name: 'fails a run whose output is still held rather than wait for it',
          fn: async () => {
            const running = spawn(process.execPath, ['--eval', LEAVES_ITS_OUTPUT_HELD,],);
            const printed: string[] = [];
            const child = await running.nodeChildProcess;
            child.stdout
              ?.on('data', (piece: string,) => {
                printed.push(piece,);
              },);
            const failure = await failureOf(async () =>
              await finishedInTime({ running, afterMilliseconds: PASSING_BOUND_MS, },));
            endHeld(printed.join('',),);
            expect(failure,).toContain('had not closed after',);
          },
        },),
        it({
          name: 'returns what a run returns, and throws what it throws',
          fn: async () => {
            const result = await finishedInTime({ running: spawn(process.execPath, ['--eval', 'console.log(1)',],), },);
            expect(result.stdout,).toBe('1',);
            const failure = await failureOf(async () =>
              await finishedInTime({ running: spawn(process.execPath, ['--eval', 'process.exit(3)',],), },));
            expect(failure,).toContain('exit code 3',);
          },
        },),
      ],
    },),
    describe({
      name: untilTheChildHasDone.name,
      children: [
        it({
          name: 'returns once the thing is seen, and gives up on a child that ended or does nothing',
          fn: async () => {
            const child = startProcess(process.execPath, ['--eval', NEVER_ENDS,], { stdio: 'ignore', },);
            const exited = once(child, 'exit',);
            await untilTheChildHasDone({ child, seen: async () => true, },);
            const idle = await failureOf(async () =>
              await untilTheChildHasDone({ child, seen: async () => false, afterMilliseconds: PASSING_BOUND_MS, },));
            child.kill('SIGKILL',);
            await exited;
            const ended = await failureOf(async () =>
              await untilTheChildHasDone({ child, seen: async () => false, },));
            expect(idle,).toContain('had not happened after',);
            expect(ended,).toContain('the child ended before',);
          },
        },),
      ],
    },),
    describe({
      name: listenThatCloses.name,
      children: [
        it({
          name: 'closes while a client that sent something is still connected',
          fn: async () => {
            await using folder = await mkdtempDisposable(join(scratchRoot(), 'mvm-listener-',),);
            const listener = await listenThatCloses(join(folder.path, 's',),);
            const client = connect(join(folder.path, 's',),);
            await once(client, 'connect',);
            // Dropping a connection that holds unread data reaches the client as a reset.
            client.on('error', (error: unknown,) => {
              console.debug(`the listener dropped the client: ${String(error,)}`,);
            },);
            // The close is bridged by hand, because events.once rejects on that error.
            const gone = new Promise<void>((resolve,) => {
              client.once('close', () => {
                resolve();
              },);
            },);
            client.end('sent',);
            client.resume();
            await listener.close();
            await gone;
            expect(client.destroyed,).toBe(true,);
          },
        },),
      ],
    },),
    describe({
      name: stepStandInPreamble.name,
      children: [
        it({
          name: 'ends a stand-in whose question the test never answers',
          fn: async () => {
            await using state = await mkdtempDisposable(join(scratchRoot(), 'mvm-stand-in-',),);
            const program = `${stepStandInPreamble({ state: state.path, answerWithinMs: PASSING_BOUND_MS, },)}\ndaemon.ask('leave');`;
            const child = startProcess(process.execPath, ['--eval', program,], { stdio: ['ignore', 'ignore', 'pipe',], },);
            const bound = endAtTheLastResort({ child, },);
            const closed = once(child, 'close',);
            const complaint = await text(child.stderr,);
            const [status,] = await closed as readonly unknown[];
            bound.throwIfEnded();
            expect(complaint,).toContain('the test never answered',);
            expect(status,).toBe(1,);
          },
        },),
      ],
    },),
  ],
},);
