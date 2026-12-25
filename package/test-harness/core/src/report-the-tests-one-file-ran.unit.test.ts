/**
 The line a passing test file ends with, and the files that fail although every test in them passed or none ran.

 Each case writes a test file of its own, which imports the built harness, and runs it in a process of its own: with the
 preload, as the program behind a `test.unit` task starts it, or without it, as a person runs a file by hand.

 @module
 */

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import {
  mkdtempDisposable,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { text, } from 'node:stream/consumers';
import { fileURLToPath, } from 'node:url';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core';
import { scratchRoot, } from '../dist/final/node/scratch-root.mjs';

/**
 The built harness each fixture file imports.
 */
const HARNESS = new URL('../dist/final/node/index.mjs', import.meta.url,).href;

/**
 The preload of the programs that start test files.
 */
const PRELOAD = new URL('refuse-a-test-file-that-ran-no-test.ts', import.meta.url,).href;

/**
 Name each fixture file is written under, which its line and refusals carry.
 */
const FIXTURE = 'fixture.unit.test.ts';

/**
 Name of a second fixture file, which the first one starts.
 */
const OTHER_FIXTURE = 'other.unit.test.ts';

/**
 Environment variable the harness marks the process of a test file with, which this file's own process set.
 */
const MARK = 'MONOCHROMATIC_TEST_FILE_PROCESS';

/**
 Symbol under which a file that cannot import the harness says how many tests it ran, as the preload reads it.
 */
const OUTSIDE = 'number of tests a script ran with no shared harness, read as it exits';

/**
 The first words of every fixture file that uses the harness.
 */
const IMPORTS = `import { describe, it } from ${JSON.stringify(HARNESS,)};\n`;

/**
 What one run of a fixture file left.
 */
type FixtureRun = {
  /**
   Exit status.
   */
  readonly code: number;
  /**
   Everything the run printed, standard output first.
   */
  readonly output: string;
  /**
   Last line of standard error that holds anything.
   */
  readonly lastLine: string;
  /**
   How many lines of the run open a passing file's line.
   */
  readonly passLines: number;
};

/**
 Runs one fixture file.

 @param program - the fixture file's text

 @param other - text of the second file the first one starts, when it starts one

 @param preloaded - whether the file is started as the program behind `test.unit` starts it

 @returns what the run left

 @example
 ```ts
 await runFixture({ program: `${IMPORTS}await describe({ name: '', children: [] });`, });
 ```
 */
async function runFixture({
  program,
  other,
  preloaded = true,
}: {
  readonly program: string;
  readonly other?: string;
  readonly preloaded?: boolean;
},): Promise<FixtureRun> {
  /**
   Folder of this run's files and logs, removed when the case ends.
   */
  await using folder = await mkdtempDisposable(join(
    scratchRoot(),
    'test-file-line-',
  ),);
  await writeFile(
    join(folder.path, 'package.json',),
    '{ "type": "module" }\n',
  );
  await writeFile(
    join(folder.path, FIXTURE,),
    program,
  );
  if (other !== undefined) {
    await writeFile(
      join(folder.path, OTHER_FIXTURE,),
      other,
    );
  }
  /**
   This file's environment without the mark of this file's process, which the preload would take away and a run by hand
   never has.
   */
  const { [MARK]: ownMark, ...environment } = process.env;
  /**
   The fixture's process.
   */
  const child = spawn(
    process.execPath,
    [
      ...preloaded ? [`--import=${PRELOAD}`,] : [],
      join(folder.path, FIXTURE,),
    ],
    {
      cwd: folder.path,
      env: {
        ...environment,
        MONOCHROMATIC_LOG_DIRECTORY: join(folder.path, 'logs',),
      },
      stdio: [
        'ignore',
        'pipe',
        'pipe',
      ],
    },
  );
  /**
   Both streams and the end of the process, read together so that neither pipe fills.
   */
  const [stdout, stderr,] = await Promise.all([
    text(child.stdout,),
    text(child.stderr,),
    once(
      child,
      'close',
    ),
  ],);
  /**
   Both streams, with a break between them so that a last line without one does not join the next stream's first.
   */
  const output = `${stdout}\n${stderr}`;
  return {
    code: child.exitCode ?? Number.NaN,
    output,
    lastLine: stderr.trimEnd()
      .split('\n',)
      .at(-1,) ?? '',
    passLines: output.split('\n',)
      .filter(function opensAPassLine(line: string,): boolean {
        return line.startsWith('[PASS] ',);
      },)
      .length,
  };
}

/**
 Names of tests a fixture gives an empty body, so that an expected count is read from the list.
 */
const TWO_TESTS = ['first', 'second',] as const;

/**
 `it` calls with an empty body, one for each name, as fixture text.

 @param names - test names

 @returns the calls, separated by commas

 @example
 ```ts
 emptyTests(['a',],);
 ```
 */
function emptyTests(names: readonly string[],): string {
  return names.map(function oneTest(name: string,): string {
    return `it({ name: '${name}', fn: async () => {} })`;
  },)
    .join(', ',);
}

/**
 Tests in each timed suite.
 */
const TESTS_TIMED = 3_000;

/**
 Rounds of each arm timed, after one of each that warms the process up.
 */
const ROUNDS_TIMED = 5;

/**
 Most the counted arm may cost beside the uncounted one. Three runs of this measure on 2026-12-24, at a load average
 near 90 on 32 processors, read 0.95 to 1.04, and single rounds 0.81 to 1.19.
 */
const MOST_COUNTING_MAY_COST = 2;

/**
 Times each way of starting a file is timed, taking turns.
 */
const STARTS_TIMED = 5;

/**
 Most a start with the preload may take beside a start without it, each way's fastest. Thirty starts of each way on
 2026-12-24, at a load average near 75 on 32 processors, read medians of 980 ms without and 930 ms with, so the preload
 is below what that computer can tell apart.
 */
const MOST_THE_PRELOAD_MAY_COST = 2;

/**
 A file that ends with its line and status 0.
 */
type PassingCase = {
  readonly name: string;
  readonly program: string;
  /**
   What follows the file's name in the line.
   */
  readonly says: string;
};

/**
 Files that pass, each with what its line says.
 */
const PASSING: readonly PassingCase[] = [
  {
    name: 'counts the tests of suites that have no name, which print nothing else',
    program: `await describe({ name: '', children: [${emptyTests(TWO_TESTS,)}] });`,
    says: `${TWO_TESTS.length} tests`,
  },
  {
    name: 'says one test in the singular',
    program: `await describe({ name: 'named', children: [${emptyTests(TWO_TESTS.slice(0, 1,),)}] });`,
    says: '1 test',
  },
  {
    name: 'adds up several suites and a test at the top level',
    program: `await describe({ name: '', children: [${emptyTests(TWO_TESTS,)}] });\n`
      + `await describe({ name: 'again', children: [${emptyTests(TWO_TESTS,)}] });\n`
      + `await ${emptyTests(TWO_TESTS.slice(0, 1,),)};`,
    says: `${TWO_TESTS.length + TWO_TESTS.length + 1} tests`,
  },
  {
    name: 'counts a test once however often it or its suite repeats',
    program: `await describe({ name: '', repeats: 2, children: [`
      + `describe({ name: 'inner', repeats: 1, children: [${emptyTests(TWO_TESTS,)}] }), `
      + `it({ name: 'repeated', repeats: 3, fn: async () => {} }), `
      + `it({ name: 'left out', skip: true, fn: async () => {} })] });`,
    says: `${TWO_TESTS.length + 1} tests, 1 skipped`,
  },
  {
    name: 'counts a test that is expected to throw and does',
    program: `await describe({ name: '', children: [it({ name: 'throws', fails: true, fn: async () => { throw new Error('expected') } })] });`,
    says: '1 test',
  },
  {
    name: 'passes a file where everything is skipped and says so',
    program: `await describe({ name: '', children: [it({ name: 'left out', skip: 'no device', fn: async () => {} })] });`,
    says: '0 tests, 1 skipped',
  },
  {
    name: 'counts a skipped suite as a suite, because the tests in it are never looked at',
    program: `await describe({ name: '', children: [${emptyTests(TWO_TESTS,)}, `
      + `describe({ name: 'elsewhere', skip: true, children: [${emptyTests(TWO_TESTS,)}] })] });`,
    says: `${TWO_TESTS.length} tests, 1 suite skipped`,
  },
  {
    name: 'leaves out what a test body runs itself, which is what that test is about',
    program: `await describe({ name: '', children: [it({ name: 'runs descriptors', fn: async () => {`
      + ` await describe({ name: 'inner', children: [${emptyTests(TWO_TESTS,)}] });`
      + ` await ${emptyTests(TWO_TESTS.slice(0, 1,),)}; } })] });`,
    says: '1 test',
  },
  {
    name: 'says a failure the file caught itself, beside the tests that passed',
    program: `try { await describe({ name: '', children: [${emptyTests(TWO_TESTS,)}, `
      + `it({ name: 'throws', fn: async () => { throw new Error('caught') } })] }) } catch {}`,
    says: `${TWO_TESTS.length} tests, 1 failure the file caught`,
  },
  {
    name: 'keeps its line when the file exits by itself after its suites',
    program: `await describe({ name: '', children: [${emptyTests(TWO_TESTS,)}] });\nprocess.exit(0);`,
    says: `${TWO_TESTS.length} tests`,
  },
  {
    name: 'ends with one line when a worker thread of a test runs tests of its own',
    program: `import { Worker, isMainThread } from 'node:worker_threads';\n`
      + `if (isMainThread) { await describe({ name: '', children: [it({ name: 'starts a worker', fn: async () => {`
      + ` await new Promise((resolve, reject) => new Worker(new URL(import.meta.url)).on('error', reject)`
      + `.on('exit', resolve)); } })] }) }\n`
      + `else { await describe({ name: '', children: [${emptyTests(TWO_TESTS,)}] }) }`,
    says: '1 test',
  },
];

/**
 A file that fails although no test of it failed.
 */
type RefusedCase = {
  readonly name: string;
  readonly program: string;
  /**
   Words its refusal holds.
   */
  readonly says: string;
};

/**
 Files that are refused, each with words of its refusal.
 */
const REFUSED: readonly RefusedCase[] = [
  {
    name: 'refuses a suite without children',
    program: `${IMPORTS}await describe({ name: '', children: [] });`,
    says: 'no test ran in this file: none of its suites holds an it',
  },
  {
    name: 'refuses suites that hold only empty suites',
    program: `${IMPORTS}await describe({ name: 'outer', children: [describe({ name: 'inner', children: [] })] });`,
    says: 'no test ran in this file: none of its suites holds an it',
  },
  {
    name: 'refuses a file that never awaits its suite',
    program: `${IMPORTS}describe({ name: '', children: [${emptyTests(TWO_TESTS,)}] });`,
    says: 'no describe or it ran',
  },
  {
    name: 'refuses a file that uses no harness',
    program: 'console.log(\'checked nothing the harness knows of\');',
    says: 'no describe or it ran',
  },
  {
    name: 'refuses a process.exit inside a test, naming what was still running',
    program: `${IMPORTS}await describe({ name: 'outer', children: [it({ name: 'quits', fn: async () => { process.exit(0) } })] });`,
    says: 'still running: suite "outer", test "quits"',
  },
  {
    name: 'refuses a test that never settles while nothing keeps the process alive',
    program: `${IMPORTS}void describe({ name: '', children: [it({ name: 'never', fn: () => new Promise(() => {}) })] }).then(() => {});`,
    says: 'still running: test "never"',
  },
];

/**
 A file that times the same suite counted and uncounted, taking turns, and writes the ratio of the two arms' fastest
 rounds. A suite that a test body runs is not counted, so the two arms differ by the counting alone.
 */
const TIMING_FIXTURE = [
  IMPORTS,
  `const many = () => describe({ name: '', children: Array.from({ length: ${TESTS_TIMED} }, `
    + `(_, index) => it({ name: 'test ' + index, fn: async () => {} })) });`,
  'async function cpuOf(run) { const before = process.cpuUsage(); await run(); '
    + 'const used = process.cpuUsage(before); return used.user + used.system; }',
  'const counted = () => many();',
  `const uncounted = async () => { await it({ name: 'holds', fn: async () => { await many(); } }); };`,
  'await counted(); await uncounted();',
  'const rounds = [];',
  `for (let round = 0; round < ${ROUNDS_TIMED}; round += 1) rounds.push([await cpuOf(uncounted), await cpuOf(counted)]);`,
  `process.stdout.write('RATIO ' + Math.min(...rounds.map((row) => row[1])) / Math.min(...rounds.map((row) => row[0])) + '\\n');`,
]
  .join('\n',);

await describe({
  name: 'the line a test file ends with',
  children: [
    ...PASSING.map(function passingCase(testCase: PassingCase,) {
      return it({
        name: testCase.name,
        fn: async function endsWithItsLine(): Promise<void> {
          const run = await runFixture({ program: `${IMPORTS}${testCase.program}`, },);
          expect(run.lastLine,).toBe(`[PASS] ${FIXTURE}: ${testCase.says}`,);
          expect(run.passLines,).toBe(1,);
          expect(run.code,).toBe(0,);
        },
      },);
    },),
    ...REFUSED.map(function refusedCase(testCase: RefusedCase,) {
      return it({
        name: testCase.name,
        fn: async function isRefused(): Promise<void> {
          const run = await runFixture({ program: testCase.program, },);
          expect(run.lastLine,).toContain(`[error] [${FIXTURE}] [FAIL] `,);
          expect(run.lastLine,).toContain(testCase.says,);
          expect(run.passLines,).toBe(0,);
          expect(run.code,).toBe(1,);
        },
      },);
    },),
    it({
      name: 'gives a failing file no line',
      fn: async function failsWithoutALine(): Promise<void> {
        const run = await runFixture({
          program: `${IMPORTS}await describe({ name: '', children: [${emptyTests(TWO_TESTS,)}, `
            + `it({ name: 'throws', fn: async () => { throw new Error('not caught') } })] });`,
        },);
        expect(run.output,).toContain('[throws] [FAIL]',);
        expect(run.passLines,).toBe(0,);
        expect(run.code === 0,).toBe(false,);
      },
    },),
    it({
      name: 'gives a file whose test ran out of time no line',
      fn: async function timesOutWithoutALine(): Promise<void> {
        const run = await runFixture({
          program: `${IMPORTS}await describe({ name: '', children: [it({ name: 'slow', timeout: 1, `
            + `fn: () => new Promise((resolve) => setTimeout(resolve, 50)) })] });`,
        },);
        expect(run.output,).toContain('[slow] [FAIL]',);
        expect(run.passLines,).toBe(0,);
        expect(run.code === 0,).toBe(false,);
      },
    },),
    it({
      name: 'writes the line of a file run by hand, which the harness alone judges',
      fn: async function byHand(): Promise<void> {
        const run = await runFixture({
          program: `${IMPORTS}await describe({ name: '', children: [${emptyTests(TWO_TESTS,)}] });`,
          preloaded: false,
        },);
        expect(run.lastLine,).toBe(`[PASS] ${FIXTURE}: ${TWO_TESTS.length} tests`,);
        expect(run.code,).toBe(0,);
      },
    },),
    it({
      name: 'keeps a test file that a test starts quiet, so that the file ends with its own line alone',
      fn: async function quietChild(): Promise<void> {
        const run = await runFixture({
          program: `${IMPORTS}import { spawnSync } from 'node:child_process';\n`
            + `await describe({ name: '', children: [it({ name: 'starts a test file', fn: async () => {`
            + ` const child = spawnSync(process.execPath, [${JSON.stringify(OTHER_FIXTURE,)}], { encoding: 'utf8' });`
            + ` process.stdout.write('CHILD ' + child.status + ' ' + child.stdout + child.stderr); } })] });`,
          other: `${IMPORTS}await describe({ name: '', children: [${emptyTests(TWO_TESTS,)}] });`,
        },);
        expect(run.output,).toContain('CHILD 0 ',);
        expect(run.output,).not.toContain(`${OTHER_FIXTURE}:`,);
        expect(run.lastLine,).toBe(`[PASS] ${FIXTURE}: 1 test`,);
        expect(run.passLines,).toBe(1,);
      },
    },),
    it({
      name: 'gives a file that a test starts as a runner does its own line and refusal',
      fn: async function runnerChild(): Promise<void> {
        const run = await runFixture({
          program: `${IMPORTS}import { spawnSync } from 'node:child_process';\n`
            + `await describe({ name: '', children: [it({ name: 'runs a test file', fn: async () => {`
            + ` const child = spawnSync(process.execPath, ['--import=' + ${JSON.stringify(PRELOAD,)}, `
            + `${JSON.stringify(OTHER_FIXTURE,)}], { encoding: 'utf8' });`
            + ` process.stdout.write('CHILD ' + child.status + ' ' + child.stderr); } })] });`,
          other: `${IMPORTS}await describe({ name: '', children: [] });`,
        },);
        expect(run.output,).toContain(`CHILD 1 [error] [${OTHER_FIXTURE}] [FAIL] `,);
        expect(run.lastLine,).toBe(`[PASS] ${FIXTURE}: 1 test`,);
      },
    },),
    it({
      name: 'leaves a program that a test forks without the preload',
      fn: async function forkedProgram(): Promise<void> {
        const run = await runFixture({
          program: `${IMPORTS}import { fork } from 'node:child_process';\n`
            + `await describe({ name: '', children: [it({ name: 'forks', fn: async () => {`
            + ` await new Promise((resolve) => fork(${JSON.stringify(OTHER_FIXTURE,)}).on('exit', (code) => {`
            + ` process.stdout.write('FORK ' + code); resolve(); })); } })] });`,
          other: String.raw`process.stdout.write('a program that runs no test\n');`,
        },);
        expect(run.output,).toContain('FORK 0',);
        expect(run.code,).toBe(0,);
      },
    },),
    it({
      name: 'writes the line of a file that counts its tests itself, where the harness cannot be imported',
      fn: async function outsideTheHarness(): Promise<void> {
        const run = await runFixture({
          program: `globalThis[Symbol.for(${JSON.stringify(OUTSIDE,)})] = ${TWO_TESTS.length};`,
        },);
        expect(run.lastLine,).toBe(`[PASS] ${FIXTURE}: ${TWO_TESTS.length} tests`,);
        expect(run.code,).toBe(0,);
      },
    },),
    it({
      name: 'starts a file with the preload at little cost beside starting it without',
      fn: async function preloadCostsLittle(): Promise<void> {
        /**
         The same file for both ways.
         */
        const program = `${IMPORTS}await describe({ name: '', children: [${emptyTests(TWO_TESTS,)}] });`;
        /**
         Milliseconds of each start, with the preload and without it.
         */
        const times: { readonly with: number[]; readonly without: number[]; } = {
          with: [],
          without: [],
        };
        for (let turn = 0; turn < STARTS_TIMED; turn += 1) {
          for (const preloaded of [true, false,]) {
            /**
             When this start began.
             */
            const began = performance.now();
            // oxlint-disable-next-line no-await-in-loop -- the two ways take turns, one process at a time.
            const run = await runFixture({
              program,
              preloaded,
            },);
            times[preloaded ? 'with' : 'without'].push(performance.now() - began,);
            expect(run.code,).toBe(0,);
          }
        }
        expect(Math.min(...times.with,) / Math.min(...times.without,),).toBeLessThan(MOST_THE_PRELOAD_MAY_COST,);
      },
    },),
    it({
      name: 'counts a file of many tests at little cost beside running them',
      fn: async function countingCostsLittle(): Promise<void> {
        const run = await runFixture({ program: TIMING_FIXTURE, },);
        expect(run.code,).toBe(0,);
        /**
         Processor time of the counted arm over the uncounted one, each arm's fastest round.
         */
        const ratio = Number(run.output
          .split('RATIO ',)
          .at(1,)
          ?.split('\n',)
          .at(0,),);
        expect(ratio,).toBeLessThan(MOST_COUNTING_MAY_COST,);
      },
    },),
  ],
},);
