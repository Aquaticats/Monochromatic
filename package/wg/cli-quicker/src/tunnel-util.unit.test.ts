import {
  chmod,
  mkdir,
  mkdtemp,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import { executeHooks, } from '../dist/final/node/tunnel-util.mjs';
import { standInProgram, } from './fixture.stand-in-programs.ts';

await describe({
  name: executeHooks.name,
  // One at a time: each case owns the search path of the process.
  concurrency: 1,
  children: [
    it({
      name: 'runs every hook in declaration order through the shell with the interface name in place of %i',
      fn: async () => {
        /**
         Scratch directory holding the stand-in shell and its record.
         */
        const directory = await mkdtemp(join(scratchRoot(), 'wg-hooks-',),);
        /**
         File the stand-in shell appends each call to.
         */
        const record = join(directory, 'calls.jsonl',);
        /**
         Directory holding the stand-in `sh`.
         */
        const bin = join(directory, 'bin',);
        await mkdir(bin, { recursive: true, },);
        await writeFile(
          join(bin, 'sh',),
          standInProgram({
            source: `import { appendFileSync } from 'node:fs';
const args = process.argv.slice(2);
appendFileSync(${JSON.stringify(record,)}, JSON.stringify(args) + '\\n');
process.exit(0);`,
          },),
        );
        await chmod(join(bin, 'sh',), 0o700,);
        /**
         Search path the process had before this case.
         */
        const previousPath = process.env.PATH;
        process.env.PATH = bin;
        await using restore = {
          async [Symbol.asyncDispose](): Promise<void> {
            if (previousPath === undefined)
              delete process.env.PATH;
            else
              process.env.PATH = previousPath;
            await rm(directory, { recursive: true, force: true, },);
          },
        };
        await executeHooks({
          hooks: ['first %i', 'second %i',],
          interfaceName: 'wghook',
        },);
        /**
         Calls the stand-in shell received.
         */
        const calls = (await readFile(record, 'utf8',)).trim()
          .split('\n',)
          .map((line,) => JSON.parse(line,) as readonly string[]);
        expect(calls,).toEqual([
          ['-c', 'first wghook',],
          ['-c', 'second wghook',],
        ],);
      },
    },),
    it({
      name: 'stops before the next hook when one hook fails, so a failed hook refuses the lifecycle',
      fn: async () => {
        /**
         Scratch directory holding the stand-in shell and its record.
         */
        const directory = await mkdtemp(join(scratchRoot(), 'wg-hooks-fail-',),);
        /**
         Directory holding the stand-in `sh`.
         */
        const bin = join(directory, 'bin',);
        await mkdir(bin, { recursive: true, },);
        /**
         File the stand-in shell appends each call to.
         */
        const record = join(directory, 'calls.jsonl',);
        await writeFile(
          join(bin, 'sh',),
          standInProgram({
            source: `import { appendFileSync } from 'node:fs';
const args = process.argv.slice(2);
appendFileSync(${JSON.stringify(record,)}, JSON.stringify(args) + '\\n');
process.exit(1);`,
          },),
        );
        await chmod(join(bin, 'sh',), 0o700,);
        /**
         Search path the process had before this case.
         */
        const previousPath = process.env.PATH;
        process.env.PATH = bin;
        await using restore = {
          async [Symbol.asyncDispose](): Promise<void> {
            if (previousPath === undefined)
              delete process.env.PATH;
            else
              process.env.PATH = previousPath;
            await rm(directory, { recursive: true, force: true, },);
          },
        };
        /**
         What the call threw.
         */
        let caught: unknown;
        try {
          await executeHooks({
            hooks: ['first %i', 'second %i',],
            interfaceName: 'wghook',
          },);
        }
        catch (error) {
          caught = error;
        }
        expect((caught as Error).name,).toBe('CommandError',);
        /**
         Calls the stand-in shell received before the refusal.
         */
        const calls = (await readFile(record, 'utf8',)).trim()
          .split('\n',)
          .map((line,) => JSON.parse(line,) as readonly string[]);
        expect(calls,).toEqual([['-c', 'first wghook',],],);
      },
    },),
  ],
},);
