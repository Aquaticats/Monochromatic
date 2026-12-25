/**
 The program a test in another language runs: what it passes through, and when it fails.

 It is run from its source here, as such a test runs it.

 @module
 */

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import {
  realpath,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { text, } from 'node:stream/consumers';
import { fileURLToPath, } from 'node:url';

import { describe, expect, it, } from '@monochromatic-dev/test-harness-core';

import { usingTempDirectory, } from '../dist/final/node/scratch-root.mjs';

/**
 The program, by its source.
 */
const PROGRAM = fileURLToPath(new URL(
  'count-disk-work-for-a-test-in-another-language.ts',
  import.meta.url,
),);

/**
 How long a run may take before it is killed, so that a program that hangs fails its case.
 */
const DEADLINE_MS = 120_000;

/**
 What one run of the program ended with.

 @param args - what the program is given

 @param input - its standard input

 @returns its status and both output streams

 @example
 ```ts
 await runProgram({ args: ['--', '/usr/bin/true',], input: '', });
 ```
 */
async function runProgram(
  {
    args,
    input,
  }: {
    readonly args: readonly string[];
    readonly input: string;
  },
): Promise<{
  readonly status: number;
  readonly outputText: string;
  readonly errorText: string;
}> {
  /**
   The running program.
   */
  const child = spawn(
    process.execPath,
    [
      PROGRAM,
      ...args,
    ],
    {
      env: { PATH: '/usr/bin:/bin', },
      timeout: DEADLINE_MS,
    },
  );
  child.stdin
    .end(input,);
  /**
   Both output streams and the status, read while the program runs.
   */
  const [
    outputText,
    errorText,
    ending,
  ] = await Promise.all([
    text(child.stdout,),
    text(child.stderr,),
    once(
      child,
      'close',
    ),
  ],);
  return {
    status: Number(ending[0],),
    outputText,
    errorText,
  };
}

await describe({
  name: 'count disk work for a test in another language',
  concurrency: 1,
  children: [
    it({
      name: 'passes the program its input and writes its output, when each file is read once',
      fn: async () => {
        await using scratch = await usingTempDirectory({ prefix: 'count-for-another-', },);
        const folder = await realpath(scratch.path,);
        const file = join(folder, 'file',);
        await writeFile(file, 'kept\n',);
        const run = await runProgram({
          args: [
            '--what',
            'joining',
            '--folder',
            folder,
            '--must-open',
            file,
            '--may-miss',
            join(folder, 'absent',),
            '--',
            process.execPath,
            '--eval',
            `const fs = require('node:fs'); process.stdout.write(fs.readFileSync(0));
             process.stdout.write(fs.readFileSync(process.argv[1])); fs.existsSync(process.argv[2]);`,
            file,
            join(folder, 'absent',),
          ],
          input: 'typed\n',
        },);
        // The counts go to standard error, so that standard output stays the program's own.
        expect(run.errorText,).toContain(`${file}: opens 1`,);
        expect(run.status,).toBe(0,);
        expect(run.outputText,).toBe('typed\nkept\n',);
      },
    },),
    it({
      name: 'fails, naming the count, when the program reads its file twice',
      fn: async () => {
        await using scratch = await usingTempDirectory({ prefix: 'count-for-another-twice-', },);
        const folder = await realpath(scratch.path,);
        const file = join(folder, 'file',);
        await writeFile(file, 'kept\n',);
        const single = await runProgram({
          args: [
            '--folder',
            folder,
            '--must-open',
            file,
            '--may-miss',
            join(folder, 'absent',),
            '--',
            process.execPath,
            '--eval',
            'const fs = require("node:fs"); fs.readFileSync(process.argv[1]); try { fs.openSync(process.argv[2]); } catch {}',
            file,
            join(folder, 'absent',),
          ],
          input: '',
        },);
        // A failed open of a path the run may miss passes, as a look for it does.
        expect(single.status,).toBe(0,);
        const twice = await runProgram({
          args: [
            '--what',
            'reading twice',
            '--folder',
            folder,
            '--must-open',
            file,
            '--',
            process.execPath,
            '--eval',
            'const fs = require("node:fs"); fs.readFileSync(process.argv[1]); fs.readFileSync(process.argv[1])',
            file,
          ],
          input: '',
        },);
        expect(twice.status,).toBe(1,);
        expect(twice.errorText,).toContain(`${file}: opens 2, at most 1 needed`,);
      },
    },),
    it({
      name: 'fails when the program starts another',
      fn: async () => {
        await using scratch = await usingTempDirectory({ prefix: 'count-for-another-started-', },);
        const folder = await realpath(scratch.path,);
        const file = join(folder, 'file',);
        await writeFile(file, 'kept\n',);
        const run = await runProgram({
          args: [
            '--folder',
            folder,
            '--must-open',
            file,
            '--',
            '/usr/bin/sh',
            '-c',
            '/usr/bin/cat "$1"; true',
            'sh',
            file,
          ],
          input: '',
        },);
        expect(run.status,).toBe(1,);
        expect(run.errorText,).toContain('started /usr/bin/cat, which the job does not need',);
      },
    },),
    it({
      name: 'passes one start of each program named by its file name, and no second or other one',
      fn: async () => {
        await using scratch = await usingTempDirectory({ prefix: 'count-for-another-starts-', },);
        const folder = await realpath(scratch.path,);
        const file = join(folder, 'file',);
        await writeFile(file, 'kept\n',);
        /**
         Any number of looks: how often a shell looks at the file it redirects from is its own affair.
         */
        const anyLook = JSON.stringify({
          under: folder,
          stats: 'any',
        },);
        const starting = async (script: string,) => await runProgram({
          args: [
            '--folder',
            folder,
            '--must-open',
            file,
            '--allow',
            anyLook,
            '--starts',
            'true',
            '--',
            '/usr/bin/sh',
            '-c',
            script,
            'sh',
            file,
          ],
          input: '',
        },);
        // The shell opens the file itself and the started program touches nothing that is counted,
        // since how a program such as `cat` reads a file differs between systems.
        expect((await starting(': < "$1"; /usr/bin/true; :',)).status,).toBe(0,);
        expect((await starting(': < "$1"; /usr/bin/true; /usr/bin/true; :',)).errorText,)
          .toContain('started true, which the job does not need',);
        expect((await starting(': < "$1"; /usr/bin/true; /usr/bin/false; :',)).errorText,)
          .toContain('started /usr/bin/false, which the job does not need',);
        expect((await starting(': < "$1"',)).errorText,)
          .toContain('never started true',);
      },
    },),
    it({
      name: 'allows more of a named kind for a path, and for everything below a folder',
      fn: async () => {
        await using scratch = await usingTempDirectory({ prefix: 'count-for-another-allow-', },);
        const folder = await realpath(scratch.path,);
        const file = join(folder, 'file',);
        await writeFile(file, 'kept\n',);
        const twice = async (allowances: readonly string[],) => await runProgram({
          args: [
            '--folder',
            folder,
            '--must-open',
            file,
            ...allowances.flatMap(allowance => [
              '--allow',
              allowance,
            ],),
            '--',
            process.execPath,
            '--eval',
            'const fs = require("node:fs"); fs.readFileSync(process.argv[1]); fs.readFileSync(process.argv[1])',
            file,
          ],
          input: '',
        },);
        const moreOfTheFile = JSON.stringify({
          path: file,
          opens: 2,
          reads: 'any',
          bytesRead: 'any',
        },);
        const anyLook = JSON.stringify({
          under: folder,
          stats: 'any',
        },);
        expect((await twice([
          anyLook,
          moreOfTheFile,
        ],)).status,).toBe(0,);
        // Looks alone allow no second open.
        expect((await twice([anyLook,],)).errorText,).toContain(`${file}: opens 2, at most 1 needed`,);
      },
    },),
    it({
      name: 'refuses an allowance it cannot read, since a misread one could let anything through',
      fn: async () => {
        for (const allowance of [
          '[]',
          '{"opens":2}',
          '{"path":"/a","under":"/a"}',
          '{"path":"/a","opened":2}',
          '{"path":"/a","opens":"two"}',
        ]) {
          // oxlint-disable-next-line no-await-in-loop -- each run is judged before the next is started
          const run = await runProgram({
            args: [
              '--allow',
              allowance,
              '--',
              '/usr/bin/true',
            ],
            input: '',
          },);
          expect(run.status,).toBe(1,);
          expect(run.errorText,).toContain('an allowance is one JSON object',);
        }
      },
    },),
    it({
      name: 'fails when no program is named',
      fn: async () => {
        const run = await runProgram({
          args: [],
          input: '',
        },);
        expect(run.status,).toBe(1,);
        expect(run.errorText,).toContain('name the program to count after --',);
      },
    },),
  ],
},);
