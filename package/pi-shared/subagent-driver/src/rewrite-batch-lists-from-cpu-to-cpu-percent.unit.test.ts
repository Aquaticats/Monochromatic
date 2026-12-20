/**
 Rewriting batch lists from the old `cpu` field to `cpuPercent`: one changed file replaced whole by a rename, and one line per file
 changed or left with why, both for one named list and for every list under a folder.

 @module
 */

import { execFile, } from 'node:child_process';
import {
  mkdtemp,
  readFile,
  rm,
  stat,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { promisify, } from 'node:util';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  rewriteBatchListAt,
  rewriteBatchListsInFolder,
} from '../dist/final/node/index.mjs';

/**
 Specialized promisified `execFile`, typed through Node's own adapter contract.
 */
const promisifyExecFile: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;
const execFileAsync = promisifyExecFile(execFile,);

/**
 The rewrite command's built entry.
 */
const COMMAND = new URL('../dist/final/node/rewrite-batch-lists-from-cpu-to-cpu-percent.mjs', import.meta.url,).pathname;

/**
 Makes a throwaway folder removed when the test ends.

 @returns the folder and its disposer
 */
async function makeFolder(): Promise<{
  readonly path: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
}> {
  const path = await mkdtemp(join(scratchRoot(), 'rewrite-batch-lists-',),);
  return {
    path,
    async [Symbol.asyncDispose]() {
      await rm(path, { recursive: true, force: true, },);
    },
  };
}

/**
 Runs the built rewrite command without a shell.

 @param words - its words

 @returns its status and both streams
 */
async function runCommand(words: readonly string[],): Promise<{
  readonly status: number;
  readonly stdout: string;
  readonly stderr: string;
}> {
  try {
    const done = await execFileAsync(process.execPath, [
      COMMAND,
      ...words,
    ], {
      encoding: 'utf8',
      timeout: 60_000,
    },);
    return {
      status: 0,
      stdout: done.stdout,
      stderr: done.stderr,
    };
  }
  catch (caught) {
    const failure = caught as {
      readonly code?: unknown;
      readonly stdout?: unknown;
      readonly stderr?: unknown;
    };
    return {
      status: ((typeof failure.code) === 'number') ? failure.code : 1,
      stdout: ((typeof failure.stdout) === 'string') ? failure.stdout : '',
      stderr: ((typeof failure.stderr) === 'string') ? failure.stderr : '',
    };
  }
}

await describe({
  name: '',
  children: [
    describe({
      name: rewriteBatchListAt.name,
      children: [
        it({
          name: 'rewrites cpu as cpuPercent in place and replaces the file whole by a rename',
          fn: async () => {
            await using folder = await makeFolder();
            const file = join(folder.path, 'batch-of-2026-12-20-a.json',);
            const initial = JSON.stringify([
              {
                name: 'a',
                branch: 'feat/a',
                cpu: 200,
                memory: '3G',
              },
            ], null, 2,);
            await writeFile(file, `${initial}\n`, 'utf8',);
            const before = await stat(file,);
            const rewritten = await rewriteBatchListAt({ file, },);
            expect(rewritten.changed,).toBe(true,);
            expect(rewritten.line,).toBe(`${file}: changed 1 field from cpu to cpuPercent`,);
            const after = await stat(file,);
            expect(after.ino,).not.toBe(before.ino,);
            const rewrittenBody: unknown = JSON.parse(await readFile(file, 'utf8',),);
            expect(rewrittenBody,).toEqual([
              {
                name: 'a',
                branch: 'feat/a',
                cpuPercent: 200,
                memory: '3G',
              },
            ],);
            const afterParse = JSON.parse(await readFile(file, 'utf8',),) as readonly Readonly<Record<string, unknown>>[];
            expect(Object.keys(afterParse[0] ?? {},),).toEqual([
              'name',
              'branch',
              'cpuPercent',
              'memory',
            ],);
          },
        },),
        it({
          name: 'leaves a list with no cpu field alone and says why',
          fn: async () => {
            await using folder = await makeFolder();
            const file = join(folder.path, 'batch-of-2026-12-20-a.json',);
            const original = JSON.stringify([{ name: 'a', branch: 'feat/a', cpuPercent: 200, },],);
            await writeFile(file, original, 'utf8',);
            const rewritten = await rewriteBatchListAt({ file, },);
            expect(rewritten,).toEqual({
              file,
              changed: false,
              line: `${file}: left unchanged: it names no cpu field`,
            },);
            expect(await readFile(file, 'utf8',),).toBe(original,);
          },
        },),
        it({
          name: 'leaves a list naming both fields, invalid JSON, or no array alone and says why',
          fn: async () => {
            await using folder = await makeFolder();
            const both = join(folder.path, 'both.json',);
            await writeFile(both, JSON.stringify([{ name: 'a', cpu: 200, cpuPercent: 200, },],), 'utf8',);
            expect((await rewriteBatchListAt({ file: both, },)).line,).toContain('entry 1 names both cpu and cpuPercent',);
            const badJson = join(folder.path, 'bad.json',);
            await writeFile(badJson, '{', 'utf8',);
            expect((await rewriteBatchListAt({ file: badJson, },)).line,).toContain('it is not JSON',);
            const notArray = join(folder.path, 'not-array.json',);
            await writeFile(notArray, '{"name":"a"}', 'utf8',);
            expect((await rewriteBatchListAt({ file: notArray, },)).line,).toContain('it holds no JSON array of entries',);
            const notObject = join(folder.path, 'not-object.json',);
            await writeFile(notObject, '[1]', 'utf8',);
            expect((await rewriteBatchListAt({ file: notObject, },)).line,).toContain('entry 1 is not a JSON object',);
            const missing = join(folder.path, 'missing.json',);
            expect((await rewriteBatchListAt({ file: missing, },)).line,).toContain('it could not be read',);
          },
        },),
      ],
    },),
    describe({
      name: rewriteBatchListsInFolder.name,
      children: [
        it({
          name: 'rewrites every batch list in the folder in name order and ignores other files',
          fn: async () => {
            await using folder = await makeFolder();
            await writeFile(join(folder.path, 'batch-of-2026-12-20-b.json',), JSON.stringify([{ name: 'b', cpu: 800, },],), 'utf8',);
            await writeFile(
              join(folder.path, 'batch-of-2026-12-20-a.json',),
              JSON.stringify([{ name: 'a', cpu: 200, },],),
              'utf8',
            );
            await writeFile(join(folder.path, 'notes.json',), JSON.stringify([{ name: 'n', cpu: 200, },],), 'utf8',);
            const results = await rewriteBatchListsInFolder({ folder: folder.path, },);
            expect(results.map(function fileOf(result,) {
              return result.file.slice(result.file.lastIndexOf('/') + 1,);
            },),).toEqual([
              'batch-of-2026-12-20-a.json',
              'batch-of-2026-12-20-b.json',
            ],);
            expect(results.every(function changed(result,) {
              return result.changed;
            },),).toBe(true,);
            expect(
              JSON.parse(await readFile(join(folder.path, 'notes.json',), 'utf8',),),
            ).toEqual([{ name: 'n', cpu: 200, },]);
          },
        },),
      ],
    },),
    describe({
      name: 'rewrite-batch-lists-from-cpu-to-cpu-percent',
      children: [
        it({
          name: 'prints one line per changed file and one per left file with why, for a folder and for one list',
          fn: async () => {
            await using folder = await makeFolder();
            const changed = join(folder.path, 'batch-of-2026-12-20-changed.json',);
            await writeFile(changed, JSON.stringify([
              { name: 'a', branch: 'feat/a', cpu: 200, },
              { name: 'b', branch: 'feat/b', cpu: 800, },
            ],), 'utf8',);
            const left = join(folder.path, 'batch-of-2026-12-20-left.json',);
            await writeFile(left, JSON.stringify([{ name: 'c', branch: 'feat/c', cpuPercent: 200, },],), 'utf8',);
            const ran = await runCommand([`--runs-folder=${folder.path}`,],);
            expect(ran.status,).toBe(0,);
            expect(ran.stdout,).toBe([
              `${changed}: changed 2 fields from cpu to cpuPercent`,
              `${left}: left unchanged: it names no cpu field`,
              '',
            ].join('\n',),);
            expect(ran.stderr,).toBe('',);
            const single = join(folder.path, 'batch-of-2026-12-20-single.json',);
            await writeFile(single, JSON.stringify([{ name: 'd', branch: 'feat/d', cpu: 400, },],), 'utf8',);
            const one = await runCommand([`--batch-file=${single}`,],);
            expect(one.status,).toBe(0,);
            expect(one.stdout,).toBe(`${single}: changed 1 field from cpu to cpuPercent\n`,);
            // A second pass finds nothing to move and leaves the same line for it.
            const again = await runCommand([`--batch-file=${single}`,],);
            expect(again.stdout,).toBe(`${single}: left unchanged: it names no cpu field\n`,);
          },
        },),
        it({
          name: 'refuses a command line naming both or neither source',
          fn: async () => {
            await using folder = await makeFolder();
            const neither = await runCommand([],);
            expect(neither.status,).not.toBe(0,);
            expect(neither.stderr,).toContain('name one batch list with --batch-file or one folder of them with --runs-folder',);
            const both = await runCommand([
              `--batch-file=${join(folder.path, 'a.json',)}`,
              `--runs-folder=${folder.path}`,
            ],);
            expect(both.status,).not.toBe(0,);
            expect(both.stderr,).toContain('name one batch list with --batch-file or one folder of them with --runs-folder',);
            const foreign = await runCommand(['--nothing=1',],);
            expect(foreign.stderr,).toContain('reads --batch-file and --runs-folder and nothing else',);
          },
        },),
      ],
    },),
  ],
},);
