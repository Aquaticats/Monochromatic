/**
 The streaming ssh call on a stand-in program: output that a process beside ssh
 still writes after ssh exited is read to its end.

 @module
 */

import {
  mkdir,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import { runHostSshStream, } from '../../../dist/final/node/index.mjs';

//region Fixtures

/**
 Milliseconds of quiet that end the wait in this test, fired here only after
 the next line arrived so the computer's speed cannot end it first.
 */
const QUIET_WAIT_MS = 3_000;

/**
 Lines written after ssh exited: more than one, so each quiet period ends
 after a line the call still has to read before the writer closes its pipe.
 */
const LATE_LINE_COUNT = 3;

/**
 Lines written after ssh exited, in the order they arrive.
 */
const LATE_LINES = Array.from(
  { length: LATE_LINE_COUNT, },
  function lineOf(
    _unused: unknown,
    index: number,
  ): string {
    return `line ${String(index + 1,)}`;
  },
);

/**
 Program that stands in for ssh: it hands its output pipe to a process of its
 own, waits until that writer is ready, and exits. The writer writes one line
 each time the test creates the next line file, so no timer decides when output
 arrives or when the quiet period ends.

 @param signals - folder the test creates line files in

 @returns source of the stand-in program
 */
function sshThatExitsFirst(signals: string,): string {
  /**
   Source of the writer process, started before ssh exits.
   */
  const writer = `import { existsSync, watch } from 'node:fs';
const lines = ${JSON.stringify(LATE_LINES,)};
const signalsFolder = ${JSON.stringify(signals,)};
let next = 0;
let exited = false;
function advance() {
  if (!exited) return;
  while (existsSync(signalsFolder + '/line-' + String(next))) {
    const line = lines[next];
    if (line === undefined) process.exit(0);
    process.stdout.write(line + '\\n');
    next += 1;
  }
  if (existsSync(signalsFolder + '/end')) process.exit(0);
}
watch(signalsFolder, advance);
process.on('disconnect', () => { exited = true; advance(); });
process.send('ready');
`;
  return `import { spawn } from 'node:child_process';
const writer = ${JSON.stringify(writer,)};
const child = spawn(process.execPath, ['--input-type=module', '-e', writer], { detached: true, stdio: ['ignore', 'inherit', 'ignore', 'ipc'] });
child.once('message', () => { process.exit(0); });
`;
}

//endregion Fixtures

await describe({
  name: runHostSshStream.name,
  children: [
    it({
      name: 'reads the output that still arrives after ssh exited',
      fn: async function lateOutput(): Promise<void> {
        await using folder = await usingTempDirectory({ prefix: 'ssh-stream-', },);
        /**
         Folder the test uses to release each line the writer writes.
         */
        const signals = join(
          folder.path,
          'signals',
        );
        await mkdir(
          signals,
          { recursive: true, },
        );
        /**
         File holding the stand-in program.
         */
        const program = join(
          folder.path,
          'ssh-that-exits-first.mts',
        );
        await writeFile(
          program,
          sshThatExitsFirst(signals,),
        );
        /**
         Lines the call handed on.
         */
        const lines: string[] = [];
        /**
         Resolved when the next line arrives.
         */
        let lineArrived = Promise.withResolvers<void>();
        /**
         Quiet-period timer handlers the call scheduled, in order.
         */
        const quietHandlers: (() => void)[] = [];
        /**
         Resolved when the call schedules a quiet-period timer.
         */
        let timerScheduled = Promise.withResolvers<void>();
        /**
         Real timer used by the test harness and other programs, restored after.
         */
        const realSetTimeout = globalThis.setTimeout;
        try {
          globalThis.setTimeout = (function captureQuietTimer(
            callback: (...args: unknown[]) => void,
            delay?: number,
            ...args: unknown[]
          ): ReturnType<typeof setTimeout> {
            if (delay !== QUIET_WAIT_MS)
              return realSetTimeout(callback, delay, ...args,);
            quietHandlers.push(function runScheduledTimer(): void {
              callback(...args,);
            },);
            timerScheduled.resolve();
            return 0 as unknown as ReturnType<typeof setTimeout>;
          }) as typeof setTimeout;
          /**
           What the call answered.
           */
          const answerPromise = runHostSshStream({
            args: [],
            folder: folder.path,
            leading: [program,],
            onStdoutLine: function keep(line: string,): void {
              lines.push(line,);
              lineArrived.resolve();
            },
            pipeQuietWaitMs: QUIET_WAIT_MS,
            program: process.execPath,
          },);
          await timerScheduled.promise;
          for (let index = 0; index < LATE_LINES.length; index += 1) {
            lineArrived = Promise.withResolvers<void>();
            await writeFile(
              join(
                signals,
                `line-${String(index,)}`,
              ),
              '',
            );
            await lineArrived.promise;
            /**
             Quiet-period timer that was waiting when this line arrived.
             */
            const quietHandler = quietHandlers.shift();
            expect(quietHandler,).toBeDefined();
            timerScheduled = Promise.withResolvers<void>();
            quietHandler?.();
            await new Promise(function realImmediate(resolve,) {
              setImmediate(resolve,);
            },);
            /**
             Whether the call began its quiet wait anew or ended on this line.
             */
            const nextEvent = await Promise.race([
              timerScheduled.promise.then(function waitBegun(): string {
                return 'timer';
              },),
              answerPromise.then(function ended(): string {
                return 'ended';
              },),
            ],);
            expect(nextEvent,).toBe('timer',);
          }
          await writeFile(
            join(signals, 'end',),
            '',
          );
          /**
           What the call answered.
           */
          const answer = await answerPromise;
          expect(answer.status,)
            .toBe(0,);
          expect(lines,)
            .toEqual(LATE_LINES,);
        }
        finally {
          globalThis.setTimeout = realSetTimeout;
          await writeFile(
            join(signals, 'end',),
            '',
          ).catch(function alreadyGone(): void {
            // The writer may already have ended on an earlier failure.
          },);
        }
      },
    },),
  ],
},);
