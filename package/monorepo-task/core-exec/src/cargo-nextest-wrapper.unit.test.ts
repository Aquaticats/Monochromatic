/**
 Cases for the cargo-nextest wrapper: the link folder is first on PATH, the job's PATH carries CARGO_HOME/bin,
 `nextest run` gains `--no-fail-fast` unless it names a fail-fast option, and other calls, arguments, output,
 exit status and signals pass through to the real program.
 @module
 */

import {
  existsSync,
} from 'node:fs';
import {
  chmod,
  mkdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { availableParallelism, } from 'node:os';
import { dirname, join, } from 'node:path';
import { spawnSync, } from 'node:child_process';
import { fileURLToPath, } from 'node:url';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  CARGO_NEXTEST_FOLDER,
  cargoNextestSearchPathOf,
} from '../dist/final/node/ci-push-checks-rust-tests-testing.mjs';

/**
 Real program stand-in: records its arguments, prints one line, then exits or ends by a signal.
 */
const STAND_IN_SOURCE = `#!/usr/bin/env node
const fs = require('node:fs');
const args = process.argv.slice(2);
fs.writeFileSync(process.env.STAND_IN_RECORD, JSON.stringify(args));
process.stdout.write('real program output\\n');
if (process.env.STAND_IN_SIGNAL) process.kill(process.pid, process.env.STAND_IN_SIGNAL);
process.exit(Number(process.env.STAND_IN_STATUS ?? 0));
`;

/**
 Program name the wrapper hands over to.
 */
const PROGRAM_NAME = 'cargo-nextest';

/**
 What every run call gains so that a hanging test is ended and named.
 */
const HANGING_TEST_LIMIT = [
  '--tool-config-file',
  `ci-push-checks:${fileURLToPath(new URL('cargo-nextest-wrapper-ends-a-hanging-test.toml', import.meta.url,),)}`,
] as const;

/**
 Options a run can name to decide how many failures it reports.
 */
const FAIL_FAST_OPTIONS = [
  '--fail-fast',
  '--no-fail-fast',
  '--max-fail=3',
  '--ff',
  '--nff',
] as const;

/**
 Calls that are not `run` and must pass unchanged.
 */
const OTHER_CALLS = [
  'list',
  '--version',
  'archive',
] as const;

/**
 A crate whose tests mostly wait, and one whose tests keep nextest's own number at once.
 */
const CRATE_WHOSE_TESTS_WAIT = 'package/git-policy/cli';
const CRATE_WITH_THE_DEFAULT = 'package/git-policy/cli.fuzz';

/**
 How many tests of the waiting crate the wrapper asks for on each processor.
 */
const TESTS_FOR_EACH_PROCESSOR = 2;

/**
 Ways a call says itself how many tests run at once.
 */
const OWN_NUMBERS_AT_ONCE = [
  ['--test-threads', '1',],
  ['--test-threads=1',],
  ['--jobs', '3',],
  ['-j4',],
] as const;

/**
 The committed link the test runs, and the folder that holds it.
 */
const WRAPPER_FOLDER = dirname(
  fileURLToPath(new URL('on-search-path-before-the-real-cargo-nextest/cargo-nextest', import.meta.url,),),
);
/**
 Folder holding the Node executable that runs the link and the stand-in.
 */
const NODE_FOLDER = dirname(process.execPath,);

/**
 Write an executable stand-in cargo-nextest into a folder.

 @param folder - folder that receives the stand-in

 @example
 ```ts
 await writeStandIn('/tmp/real');
 ```
 */
async function writeStandIn(folder: string,): Promise<void> {
  await mkdir(folder, { recursive: true, },);
  const file = join(folder, PROGRAM_NAME,);
  await writeFile(file, STAND_IN_SOURCE,);
  await chmod(file, 0o755,);
}

/**
 Spawn one wrapper call against the stand-in.

 @param scratch - disposable folder for this call

 @param args - arguments after the wrapper's program name

 @param extra - extra environment variables for the stand-in

 @param realOnPath - whether the stand-in sits in a PATH folder after the wrapper

 @param homeBinOnPath - whether the job PATH already names CARGO_HOME/bin

 @param crate - crate folder below the disposable folder the call runs in, or this process's own folder when left out

 @returns the spawn result and the arguments the stand-in recorded
 */
async function runWrapper({
  scratch,
  args,
  extra = {},
  realOnPath = true,
  homeBinOnPath = true,
  crate,
}: {
  readonly scratch: string;
  readonly args: readonly string[];
  readonly extra?: Readonly<Record<string, string>>;
  readonly realOnPath?: boolean;
  readonly homeBinOnPath?: boolean;
  readonly crate?: string;
},): Promise<{
  readonly status?: number;
  readonly signal?: string;
  readonly stdout: string;
  readonly stderr: string;
  readonly recorded: readonly string[];
}> {
  const cargoHome = join(scratch, 'cargo-home',);
  const homeBin = join(cargoHome, 'bin',);
  const realFolder = join(scratch, 'real',);
  const record = join(scratch, 'record.json',);
  await (realOnPath ? writeStandIn(realFolder,) : writeStandIn(homeBin,));
  const folders = [
    WRAPPER_FOLDER,
    ...realOnPath ? [realFolder,] : [],
    NODE_FOLDER,
  ];
  if (homeBinOnPath)
    folders.push(homeBin,);
  const env = {
    PATH: folders.join(':',),
    CARGO_HOME: cargoHome,
    HOME: join(scratch, 'home',),
    STAND_IN_RECORD: record,
    ...extra,
  };
  if (crate !== undefined) await mkdir(join(scratch, crate,), { recursive: true, },);
  const run = spawnSync(
    join(WRAPPER_FOLDER, PROGRAM_NAME,),
    [...args,],
    {
      encoding: 'utf8',
      env,
      ...(crate === undefined ? {} : { cwd: join(scratch, crate,), }),
    },
  );
  const recorded = existsSync(record,)
    ? JSON.parse(await readFile(record, 'utf8',),) as string[]
    : [];
  if (run.error !== undefined) throw run.error;
  /**
   What every call yields, whatever ends the wrapper.
   */
  const base = {
    stdout: run.stdout,
    stderr: run.stderr,
    recorded,
  };
  if (run.status !== null) return { ...base, status: run.status, };
  if (run.signal === null) throw new Error('the wrapper ended with neither a status nor a signal',);
  return { ...base, signal: run.signal, };
}

/**
 The whole number that stands between two pieces of a text.
 @param options - text and the pieces around the number
 @returns number between the first `before` and the next `after`
 @throws When no whole number stands there.

 @example
 ```ts
 numberBetween({ text: 'period = "60s"', before: 'period = "', after: 's"', }); // 60
 ```
 */
function numberBetween({
  text,
  before,
  after,
}: {
  readonly text: string;
  readonly before: string;
  readonly after: string;
},): number {
  /**
   The text that follows the piece, empty when the piece is missing.
   */
  const [, behind = '',] = text.split(before,);
  /**
   The digits, empty when nothing stands there.
   */
  const [digits = '',] = behind.split(after,);
  if (digits === '') throw new Error(`the text holds no number behind ${before}`,);
  /**
   The number as a count.
   */
  const count = Number(digits,);
  if (!Number.isInteger(count,)) throw new Error(`no whole number stands behind ${before}`,);
  return count;
}

await describe({
  name: 'cargo-nextest wrapper',
  children: [
    it({
      name: 'puts the link folder first on PATH and CARGO_HOME/bin after it',
      fn: async function pathOrder() {
        const path = cargoNextestSearchPathOf({
          cwd: '/repo',
          pathValue: '/usr/bin',
          cargoHome: '',
          home: '/home/runner',
        },);
        expect(path.split(':',),).toStrictEqual([
          `/repo/${CARGO_NEXTEST_FOLDER}`,
          '/home/runner/.cargo/bin',
          '/usr/bin',
        ],);
      },
    },),
    it({
      name: 'adds --no-fail-fast behind nextest run and keeps an argument with a space',
      fn: async function addsNoFailFast() {
        await using scratch = await usingTempDirectory({ prefix: 'cargo-nextest-wrapper-', },);
        const result = await runWrapper({
          scratch: scratch.path,
          args: ['nextest', 'run', '--filter-expr', 'test(a b)',],
        },);
        expect(result.status,).toBe(0,);
        expect(result.recorded,).toStrictEqual([
          'nextest',
          'run',
          '--no-fail-fast',
          ...HANGING_TEST_LIMIT,
          '--filter-expr',
          'test(a b)',
        ],);
        expect(result.stdout,).toContain('real program output',);
      },
    },),
    it({
      name: 'adds --no-fail-fast behind a direct run call',
      fn: async function addsNoFailFastDirectRun() {
        await using scratch = await usingTempDirectory({ prefix: 'cargo-nextest-wrapper-', },);
        const result = await runWrapper({
          scratch: scratch.path,
          args: ['run', '--lib',],
        },);
        expect(result.status,).toBe(0,);
        expect(result.recorded,).toStrictEqual(['run', '--no-fail-fast', ...HANGING_TEST_LIMIT, '--lib',],);
      },
    },),
    it({
      name: 'runs the number of tests for each processor that is set for a crate whose tests mostly wait',
      fn: async function runsMoreAtOnce() {
        await using scratch = await usingTempDirectory({ prefix: 'cargo-nextest-wrapper-', },);
        const result = await runWrapper({
          scratch: scratch.path,
          args: ['nextest', 'run', '--lib',],
          crate: CRATE_WHOSE_TESTS_WAIT,
        },);
        expect(result.recorded,).toStrictEqual([
          'nextest',
          'run',
          '--test-threads',
          String(TESTS_FOR_EACH_PROCESSOR * availableParallelism(),),
          '--no-fail-fast',
          ...HANGING_TEST_LIMIT,
          '--lib',
        ],);
      },
    },),
    it({
      name: 'keeps the default number at once in another crate',
      fn: async function keepsDefaultAtOnce() {
        await using scratch = await usingTempDirectory({ prefix: 'cargo-nextest-wrapper-', },);
        const result = await runWrapper({
          scratch: scratch.path,
          args: ['nextest', 'run',],
          crate: CRATE_WITH_THE_DEFAULT,
        },);
        expect(result.recorded,).toStrictEqual(['nextest', 'run', '--no-fail-fast', ...HANGING_TEST_LIMIT,],);
      },
    },),
    ...OWN_NUMBERS_AT_ONCE.map(words => it({
      name: `leaves a run naming ${words.join(' ',)} its own number at once`,
      fn: async function leavesOwnNumber() {
        await using scratch = await usingTempDirectory({ prefix: 'cargo-nextest-wrapper-', },);
        const result = await runWrapper({
          scratch: scratch.path,
          args: ['nextest', 'run', ...words,],
          crate: CRATE_WHOSE_TESTS_WAIT,
        },);
        expect(result.recorded,).toStrictEqual([
          'nextest',
          'run',
          '--no-fail-fast',
          ...HANGING_TEST_LIMIT,
          ...words,
        ],);
      },
    },),),
    it({
      name: 'leaves the number at once to an environment that names it',
      fn: async function leavesNumberToEnvironment() {
        await using scratch = await usingTempDirectory({ prefix: 'cargo-nextest-wrapper-', },);
        const result = await runWrapper({
          scratch: scratch.path,
          args: ['nextest', 'run',],
          extra: { NEXTEST_TEST_THREADS: '5', },
          crate: CRATE_WHOSE_TESTS_WAIT,
        },);
        expect(result.recorded,).toStrictEqual(['nextest', 'run', '--no-fail-fast', ...HANGING_TEST_LIMIT,],);
      },
    },),
    ...FAIL_FAST_OPTIONS.map(option => it({
      name: `leaves a run naming ${option} its own choice`,
      fn: async function leavesOption() {
        await using scratch = await usingTempDirectory({ prefix: 'cargo-nextest-wrapper-', },);
        const result = await runWrapper({
          scratch: scratch.path,
          args: ['nextest', 'run', option, '--lib',],
        },);
        expect(result.status,).toBe(0,);
        expect(result.recorded,).toStrictEqual(['nextest', 'run', ...HANGING_TEST_LIMIT, option, '--lib',],);
      },
    },),),
    ...OTHER_CALLS.map(call => it({
      name: `passes ${call} unchanged`,
      fn: async function leavesCall() {
        await using scratch = await usingTempDirectory({ prefix: 'cargo-nextest-wrapper-', },);
        const result = await runWrapper({
          scratch: scratch.path,
          args: ['nextest', call,],
        },);
        expect(result.status,).toBe(0,);
        expect(result.recorded,).toStrictEqual(['nextest', call,],);
      },
    },),),
    it({
      name: 'passes a red run exit status and output through',
      fn: async function keepsRedStatus() {
        await using scratch = await usingTempDirectory({ prefix: 'cargo-nextest-wrapper-', },);
        const result = await runWrapper({
          scratch: scratch.path,
          args: ['nextest', 'run',],
          extra: { STAND_IN_STATUS: '100', },
        },);
        expect(result.status,).toBe(100,);
        expect(result.stdout,).toContain('real program output',);
      },
    },),
    it({
      name: 'ends by the signal the real program ends by',
      fn: async function keepsSignal() {
        await using scratch = await usingTempDirectory({ prefix: 'cargo-nextest-wrapper-', },);
        const result = await runWrapper({
          scratch: scratch.path,
          args: ['nextest', 'run',],
          extra: { STAND_IN_SIGNAL: 'SIGTERM', },
        },);
        expect(result.signal,).toBe('SIGTERM',);
        expect(result.status,).toBeUndefined();
      },
    },),
    it({
      name: 'finds the real program in CARGO_HOME/bin when the job PATH names that folder',
      fn: async function findsHomeBinOnPath() {
        await using scratch = await usingTempDirectory({ prefix: 'cargo-nextest-wrapper-', },);
        const result = await runWrapper({
          scratch: scratch.path,
          args: ['nextest', 'run',],
          realOnPath: false,
        },);
        expect(result.status,).toBe(0,);
        expect(result.recorded,).toStrictEqual(['nextest', 'run', '--no-fail-fast', ...HANGING_TEST_LIMIT,],);
      },
    },),
    it({
      name: 'finds the real program in CARGO_HOME/bin when PATH does not name that folder',
      fn: async function findsHomeBinOffPath() {
        await using scratch = await usingTempDirectory({ prefix: 'cargo-nextest-wrapper-', },);
        const result = await runWrapper({
          scratch: scratch.path,
          args: ['nextest', 'run',],
          realOnPath: false,
          homeBinOnPath: false,
        },);
        expect(result.status,).toBe(0,);
        expect(result.recorded,).toStrictEqual(['nextest', 'run', '--no-fail-fast', ...HANGING_TEST_LIMIT,],);
      },
    },),
    it({
      name: 'gives a hanging wait the time to say what it waited for before the test is ended',
      fn: async function hangingWaitSpeaksFirst() {
        /**
         The limit of a test, as the wrapper hands it to nextest.
         */
        const limit = await readFile(new URL('cargo-nextest-wrapper-ends-a-hanging-test.toml', import.meta.url,), 'utf8',);
        /**
         The waits every Rust test shares.
         */
        const waits = await readFile(
          new URL('../../../waiting-in-tests/core-rust/src/waits_and_time_limits.rs', import.meta.url,),
          'utf8',
        );
        /**
         The seconds after which the runner ends a test.
         */
        const endedAfter = numberBetween({ text: limit, before: 'slow-timeout = { period = "', after: 's"', },)
          * numberBetween({ text: limit, before: 'terminate-after = ', after: ' }', },);
        /**
         The seconds after which a wait gives up and names what never came.
         */
        const speaksAfter = numberBetween({
          text: waits,
          before: 'pub const A_HANG: Duration = Duration::from_secs(',
          after: ')',
        },);
        expect(speaksAfter,).toBeLessThan(endedAfter,);
      },
    },),
    it({
      name: 'ends red when no real program is found',
      fn: async function missingRealProgram() {
        await using scratch = await usingTempDirectory({ prefix: 'cargo-nextest-wrapper-', },);
        const run = spawnSync(
          join(WRAPPER_FOLDER, PROGRAM_NAME,),
          ['nextest', 'run',],
          {
            encoding: 'utf8',
            env: {
              PATH: [WRAPPER_FOLDER, NODE_FOLDER,].join(':',),
              CARGO_HOME: join(scratch.path, 'empty-cargo-home',),
              HOME: join(scratch.path, 'home',),
            },
          },
        );
        expect(run.status,).not.toBe(0,);
        expect(run.stderr,).toContain('found no real cargo-nextest',);
      },
    },),
  ],
},);
