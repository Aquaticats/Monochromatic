/**
 The package test kinds check as the push checks start it: the program on a throwaway checkout, and its source readers on
 large and broken input.

 @module
 */

import { spawnSync, } from 'node:child_process';
import {
  chmod,
  mkdir,
  rm,
  writeFile,
} from 'node:fs/promises';
import {
  delimiter,
  dirname,
  join,
} from 'node:path';
import { fileURLToPath, } from 'node:url';

import {
  describe,
  expect,
  expectWithinTimesOfControl,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  fixtureGitEnvironment,
  standingGitProgram,
} from '@monochromatic-dev/test-harness-core/ts/git-fixture-environment-for-tests.ts';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  kotlinFactsOf,
  rustFactsOf,
  typeScriptFactsOf,
} from '../dist/final/node/package-test-kinds-testing.mjs';

/**
 The program as the workflow starts it.
 */
const PROGRAM = fileURLToPath(new URL('package-test-kinds.ts', import.meta.url,),);

/**
 A throwaway repository holding the files, the first ones added to its index.

 @param root - an empty folder

 @param added - files to add to the index

 @param untracked - files left untracked
 */
async function plantRepository({
  root,
  added,
  untracked = {},
}: {
  readonly root: string;
  readonly added: Readonly<Record<string, string>>;
  readonly untracked?: Readonly<Record<string, string>>;
},): Promise<void> {
  const env = fixtureGitEnvironment();
  spawnSync(standingGitProgram, ['init', '--quiet', root,], { env, },);
  for (const [path, text,] of Object.entries({ ...added, ...untracked, },)) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- a handful of planted files.
    await mkdir(dirname(join(root, path,),), { recursive: true, },);
    // oxlint-disable-next-line eslint/no-await-in-loop -- a handful of planted files.
    await writeFile(join(root, path,), text,);
  }
  spawnSync(standingGitProgram, ['-C', root, 'add', '--', ...Object.keys(added,),], { env, },);
}

/**
 Starts the program on a checkout.

 @param root - the checkout

 @param programsFirst - a folder whose programs are found before any other, when one is planted

 @returns its status and everything it printed
 */
function judge(
  root: string,
  programsFirst?: string,
): {
  readonly status: string;
  readonly printed: string;
} {
  const env = fixtureGitEnvironment();
  const result = spawnSync(process.execPath, [PROGRAM, root,], {
    env: programsFirst === undefined ? env : { ...env, PATH: `${programsFirst}${delimiter}${env.PATH ?? ''}`, },
    encoding: 'utf8',
  },);
  return {
    status: String(result.status,),
    printed: `${result.stdout}${result.stderr}`,
  };
}

/**
 A package whose only test a task discovers.
 */
const TESTED_PACKAGE: Readonly<Record<string, string>> = {
  'package/demo/thing/package.json': '{"name":"a"}',
  'package/demo/thing/BUILD': 'adhoc_tool(\n    name="test.unit",\n    runnable="//:node",\n    args=["-e", "run(\'root-unit-test-discovery\')"],\n)\n',
  'package/demo/thing/src/index.ts': 'export const one = 1;\n',
  'package/demo/thing/src/index.unit.test.ts': 'expectLinearTimeGrowth();\n',
};

/**
 How many times as much input the larger of two runs reads.
 */
const INPUT_GROWTH = 4;

/**
 How much longer than a linear reader the larger run may take, to allow for the noise of a shared computer. A reader
 whose time grew with the square of its input would take four times this.
 */
const NOISE_ALLOWANCE = 3;

/**
 Microseconds in one millisecond.
 */
const MICROSECONDS_PER_MILLISECOND = 1_000;

/**
 Least processor time a turn of the control takes. Linux counts a running thread in steps of one millisecond, and one read
 of the small Kotlin text takes half of that, so a turn of one read could answer nothing at all.
 */
const MEASURABLE_MILLISECONDS = 20;

/**
 A source reader under test and a text for it.
 */
type ReaderAndText = {
  readonly read: (input: { readonly sourceText: string; },) => unknown;
  readonly text: string;
};

/**
 Reads how much processor time this thread has used.

 Clock time also counts the pauses in which a busy or capped computer lets the thread do nothing: with a cap of a tenth of
 a processor four times the text took 57 times as long by the clock and 5 times by the processor (2027-01-02).

 @returns milliseconds since the thread began
 */
function usedMilliseconds(): number {
  /**
   What the thread used so far, in microseconds.
   */
  const { user, system, } = process.threadCpuUsage();
  return (user + system) / MICROSECONDS_PER_MILLISECOND;
}

/**
 Finds how many reads of a text take long enough to be measured.

 @param read - source reader under test

 @param text - text it reads

 @returns number of reads, at least one
 */
function readsThatCanBeMeasured({
  read,
  text,
}: ReaderAndText,): number {
  /**
   What the thread had used before.
   */
  const before = usedMilliseconds();
  /**
   Reads so far.
   */
  let reads = 0;
  while ((usedMilliseconds() - before) < MEASURABLE_MILLISECONDS) {
    read({ sourceText: text, },);
    reads += 1;
  }
  return reads;
}

/**
 One timed turn of a reader, for a comparison that takes turns.

 @param read - source reader under test

 @param text - text it reads

 @param reads - how many times it reads the text in a turn

 @returns turn that answers the milliseconds of processor time it took
 */
function turnOf({
  read,
  text,
  reads,
}: ReaderAndText & { readonly reads: number; },): () => Promise<number> {
  return async function takesOneTurn(): Promise<number> {
    /**
     What the thread had used before.
     */
    const before = usedMilliseconds();
    for (let at = 0; at < reads; at += 1)
      read({ sourceText: text, },);
    return usedMilliseconds() - before;
  };
}

await describe({
  name: 'package-test-kinds program',
  children: [
    it({
      name: 'ends with status 0 and says so when every package has its tests',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'package-kinds-clean-', },);
        await plantRepository({ root: folder.path, added: TESTED_PACKAGE, },);
        const answer = judge(folder.path,);
        expect(answer.printed,).toContain('all 1 packages have the tests their kind needs',);
        expect(answer.status,).toBe('0',);
      },
    },),
    it({
      name: 'ends with status 1 for a new package not yet added to Git',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'package-kinds-new-', },);
        await plantRepository({
          root: folder.path,
          added: TESTED_PACKAGE,
          untracked: {
            'package/demo/new/package.json': '{"name":"b"}',
            'package/demo/new/src/index.ts': 'export const one = 1;\n',
          },
        },);
        const answer = judge(folder.path,);
        expect(answer.printed,).toContain('package/demo/new: holds code and no test of its own runs (PKG)',);
        expect(answer.status,).toBe('1',);
      },
    },),
    it({
      name: 'judges the working copy when a tracked file is deleted from it',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'package-kinds-deleted-', },);
        await plantRepository({ root: folder.path, added: TESTED_PACKAGE, },);
        await rm(join(folder.path, 'package/demo/thing/src/index.unit.test.ts',),);
        const answer = judge(folder.path,);
        expect(answer.printed,).toContain('package/demo/thing: holds code and no test of its own runs (PKG)',);
        expect(answer.status,).toBe('1',);
      },
    },),
    it({
      name: 'ends with status 1, names what Pants said and leaves the test tasks unjudged when Pants cannot read a BUILD file',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'package-kinds-unreadable-', },);
        await using programs = await usingTempDirectory({ prefix: 'package-kinds-stand-in-pants-', },);
        await plantRepository({
          root: folder.path,
          added: {
            ...TESTED_PACKAGE,
            'pants.toml': '[GLOBAL]\n',
          },
        },);
        // Stands for Pants, and answers as pants 2.34.0 did for an unterminated string: status 1, nothing listed.
        await writeFile(
          join(programs.path, 'pants',),
          '#!/bin/sh\necho "BuildFileSyntaxError: Error parsing BUILD file package/demo/thing/BUILD:1: unterminated string literal" >&2\nexit 1\n',
        );
        await chmod(join(programs.path, 'pants',), 0o755,);
        const answer = judge(folder.path, programs.path,);
        expect(answer.printed,).toContain('package/demo/thing/BUILD:1: unterminated string literal',);
        expect(answer.printed,).toContain('::error::Pants cannot read the BUILD files',);
        expect(answer.printed,).toContain('test tasks: not judged',);
        expect(answer.status,).toBe('1',);
      },
    },),
    describe({
      name: 'its source readers, on large and broken input',
      concurrency: 1,
      children: [
        ...[
          {
            name: 'TypeScript',
            read: typeScriptFactsOf,
            line: `spawn('node', ['a.mjs', \`\${name}.ts\`]); // comment /* and */ join(x, "y")\n`,
          },
          {
            name: 'Rust',
            read: rustFactsOf,
            line: '#[path = "a.rs"] mod a; /* /* nested */ */ let s = r#"raw"#; let c = \'x\';\n',
          },
          {
            name: 'Kotlin',
            read: kotlinFactsOf,
            line: '// comment /* and */ fun f() = liveHeapBytes("x") /* /* nested */ */ val r = """raw"""; val c = \'x\'\n',
          },
        ].map(function grows({ name, read, line, },) {
          return it({
            name: `reads ${name} in time that grows with its length`,
            fn: async () => {
              const small = line.repeat(5_000,);
              /**
               Reads in a turn, the same for both sides.
               */
              const reads = readsThatCanBeMeasured({
                read,
                text: small,
              },);
              await expectWithinTimesOfControl({
                what: `reading ${name} ${String(INPUT_GROWTH,)} times as long`,
                subject: turnOf({
                  read,
                  text: small.repeat(INPUT_GROWTH,),
                  reads,
                },),
                control: turnOf({
                  read,
                  text: small,
                  reads,
                },),
                mostTimes: INPUT_GROWTH * NOISE_ALLOWANCE,
              },);
            },
          },);
        },),
        ...[
          '/*',
          '"',
          '\'',
          '`',
          'r####"',
          '#[',
          'mod a {'.repeat(100_000,),
          '/*'.repeat(100_000,),
          '('.repeat(100_000,),
        ].map(function broken(source, index,) {
          return it({
            name: `reads unclosed or deeply nested source to its end, case ${String(index,)}`,
            fn: async () => {
              expect(typeScriptFactsOf({ sourceText: source, },).length,).toBe(source.length,);
              expect(rustFactsOf({ sourceText: source, },).length,).toBe(source.length,);
            },
          },);
        },),
      ],
    },),
  ],
},);
