/**
 The streaming ssh call on a stand-in program: output that a process beside ssh
 still writes after ssh exited is read to its end.

 @module
 */

import { writeFile, } from 'node:fs/promises';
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
 Milliseconds of quiet that end the wait in this test: several times
 {@link LINE_GAP_MS}, so a busy computer is not taken for a quiet pipe.
 */
const QUIET_WAIT_MS = 3_000;

/**
 Milliseconds between two lines the process beside ssh writes.
 */
const LINE_GAP_MS = 500;

/**
 Lines written after ssh exited: together they take longer than {@link QUIET_WAIT_MS}.
 */
const LATE_LINES = Array.from(
  { length: (QUIET_WAIT_MS / LINE_GAP_MS) + 2, },
  function lineOf(
    _unused: unknown,
    index: number,
  ): string {
    return `line ${String(index + 1,)}`;
  },
);

/**
 Program that stands in for ssh: it hands its output pipe to a process of its
 own, which writes the late lines one by one, and exits at once.
 */
const SSH_THAT_EXITS_FIRST = `import { spawn } from 'node:child_process';
const writer = \`const lines = ${JSON.stringify(LATE_LINES,)}; const next = () => { const line = lines.shift(); if (line === undefined) return; process.stdout.write(line + '\\\\n'); setTimeout(next, ${String(LINE_GAP_MS,)}); }; next();\`;
spawn(process.execPath, ['-e', writer], { detached: true, stdio: ['ignore', 'inherit', 'ignore'] }).unref();
process.exit(0);
`;

//endregion Fixtures

await describe({
  name: runHostSshStream.name,
  children: [
    it({
      name: 'reads the output that still arrives after ssh exited',
      fn: async function lateOutput(): Promise<void> {
        await using folder = await usingTempDirectory({ prefix: 'ssh-stream-', },);
        /**
         File holding the stand-in program.
         */
        const program = join(
          folder.path,
          'ssh-that-exits-first.mts',
        );
        await writeFile(
          program,
          SSH_THAT_EXITS_FIRST,
        );
        /**
         Lines the call handed on.
         */
        const lines: string[] = [];
        /**
         What the call answered.
         */
        const answer = await runHostSshStream({
          args: [],
          folder: folder.path,
          leading: [program,],
          onStdoutLine: function keep(line: string,): void {
            lines.push(line,);
          },
          pipeQuietWaitMs: QUIET_WAIT_MS,
          program: process.execPath,
        },);
        expect(answer.status,)
          .toBe(0,);
        expect(lines,)
          .toEqual(LATE_LINES,);
      },
    },),
  ],
},);
