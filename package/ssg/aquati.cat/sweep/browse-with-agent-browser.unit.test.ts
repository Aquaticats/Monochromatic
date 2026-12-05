/**
 Tests that a browser command whose process ends before reading its standard input reports that process's own answer.

 Publish run 47505051987 lost its sweep when writing a command's standard input raised EPIPE, because
 `agent-browser` had already exited and nothing listened for the error, so Node ended the whole sweep. A stand-in
 `agent-browser` on `PATH` exits at once without reading, and the input is far larger than a pipe holds, so the write
 meets a closed pipe.

 @module
 */

import {
  chmod,
  mkdtempDisposable,
  writeFile,
} from 'node:fs/promises';
import {
  delimiter,
  join,
} from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import { runBrowserCommand, } from '../dist/final/node/index.mjs';

/**
 The exit status the stand-in ends with, so the answer is told from a crash or a default.
 */
const STAND_IN_EXIT_STATUS = 3;

/**
 What the stand-in writes before it exits.
 */
const STAND_IN_ANSWER = '{"success":true}';

/**
 Characters of standard input, many times the 64 KiB a Linux pipe holds, so the write cannot finish before the
 stand-in has exited.
 */
const INPUT_LENGTH = 4_000_000;

await describe({
  name: runBrowserCommand.name,
  children: [
    it({
      name: 'reports the exit status and output of a process that ends before reading its standard input',
      fn: async function reportsAnEarlyEnd(): Promise<void> {
        await using folder = await mkdtempDisposable(join(
          scratchRoot(),
          'agent-browser-stand-in-',
        ),);
        /**
         The stand-in, which answers and exits without reading its input.
         */
        const standIn = join(
          folder.path,
          'agent-browser',
        );
        await writeFile(
          standIn,
          `#!/usr/bin/env node\nprocess.stdout.write('${STAND_IN_ANSWER}');\nprocess.exit(${STAND_IN_EXIT_STATUS});\n`,
        );
        await chmod(
          standIn,
          0o755,
        );
        /**
         The search path before the stand-in was put first.
         */
        const searchPath = process.env.PATH ?? '';
        process.env.PATH = `${folder.path}${delimiter}${searchPath}`;
        using _searchPathRestored = {
          [Symbol.dispose](): void {
            process.env.PATH = searchPath;
          },
        };
        /**
         The command's answer.
         */
        const answer = await runBrowserCommand({
          sessionName: 'stand-in-session',
          words: ['eval', '--stdin',],
          standardInput: 'x'.repeat(INPUT_LENGTH,),
          timeoutMilliseconds: 30_000,
        },);

        expect(answer.exitCode,).toBe(STAND_IN_EXIT_STATUS,);
        expect(answer.stdout,).toBe(STAND_IN_ANSWER,);
        expect(answer.endedAtDeadline,).toBe(false,);
      },
    },),
  ],
},);
