/**
 Controls for the `spot-providers` command: each provider with a log line is
 printed once with its good or naughty verdict, its counts over the last day and
 over all lines, and its last taken-away moment and naughty window; an empty log
 prints one sentence.

 Every case starts the program the package's tests start as `mvm`: the built one
 unless another is named, such as the Rust one.

 @module
 */

import { existsSync, } from 'node:fs';
import {
  chmod,
  mkdir,
  mkdtemp,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import { MS_PER_DAY, MS_PER_HOUR, } from '@monochromatic-dev/const-core/ts';
import spawn, { SubprocessError, } from 'nano-spawn';

import { it, } from './fixture.test-limits.ts';
import { finishedInTime, } from './fixture.wait-with-an-end.ts';

/**
 The log file name today's spot-machine log uses.
 */
const SPOT_MACHINE_LOG_FILE_NAME = 'spot-machine-log.jsonl';

/**
 The older log file name today's spot-machine log rotates to.
 */
const SPOT_MACHINE_LOG_OLDER_FILE_NAME = 'spot-machine-log.1.jsonl';

/**
 Built `mvm` launcher under test.
 */
const CLI_PATH = join(
  import.meta.dirname,
  '..',
  'dist',
  'final',
  'node',
  'cli.mjs',
);

/**
 Program this case starts as `mvm`, and the words before the command line.
 */
const MVM_UNDER_TEST = (process.env.MVM_PROGRAM_UNDER_TEST ?? '') === ''
  ? {
    program: process.execPath,
    words: [CLI_PATH,],
  }
  : {
    program: process.env.MVM_PROGRAM_UNDER_TEST ?? '',
    words: [],
  };

/**
 The fixed moment every case judges its log at; a boundary input, not a capture.
 */
const FIXED_NOW_MS = Date.parse('2026-12-31T23:15:00.000Z',);

/**
 The moment a case's log line ended, an offset of the fixed clock.

 @param offsetMs - milliseconds before the fixed clock

 @returns that moment in ISO 8601 UTC text
 */
function momentBefore(offsetMs: number,): string {
  return new Date(FIXED_NOW_MS - offsetMs,).toISOString();
}

/**
 One case's disposable home with a `node` trap that marks a start and exits 77.
 */
type TestWorld = AsyncDisposable & {
  /**
   Disposable home directory handed to the command.
   */
  readonly home: string;
  /**
   File the trap writes when a program named node starts.
   */
  readonly marker: string;
  /**
   The only folder on the command's PATH.
   */
  readonly trapBin: string;
};

/**
 Writes one log file with the lines given, newline terminated.

 @param path - log file to write

 @param lines - line texts in file order
 */
async function writeLogFile(path: string, lines: readonly string[],): Promise<void> {
  await writeFile(
    path,
    `${lines.join('\n',)}\n`,
  );
}

/**
 Creates a disposable home holding the `node` trap.

 @returns the home, trap folder and marker, removed when its scope ends
 */
async function createWorld(): Promise<TestWorld> {
  const home = await mkdtemp(join(scratchRoot(), 'mvm-spot-providers-',),);
  const trapBin = join(home, 'trap-bin',);
  const marker = join(home, 'node-started',);
  await mkdir(trapBin, { recursive: true, },);
  const trap = join(trapBin, 'node',);
  await writeFile(
    trap,
    `#!${process.execPath}\nrequire('node:fs').writeFileSync(${JSON.stringify(marker,)}, 'started\\n');\nprocess.exit(77);\n`,
  );
  await chmod(trap, 0o700,);
  return {
    home,
    marker,
    trapBin,
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(
        home,
        {
          force: true,
          recursive: true,
        },
      );
    },
  };
}

/**
 Runs the command under test with the fixed clock and the `node` trap.

 @param logDir - folder holding the log files, or not existing

 @param world - disposable home and trap

 @returns what the command printed, ended with, and whether it started a program named node
 */
async function runSpotProviders({
  logDir,
  world,
}: {
  readonly logDir: string;
  readonly world: TestWorld;
},): Promise<{
  readonly exitCode: number;
  readonly nodeStarted: boolean;
  readonly stderr: string;
  readonly stdout: string;
}> {
  try {
    const ended = await finishedInTime({
      running: spawn(
        MVM_UNDER_TEST.program,
        [
          ...MVM_UNDER_TEST.words,
          'spot-providers',
        ],
        {
          env: {
            HOME: world.home,
            MVM_SPOT_MACHINE_LOG_DIR: logDir,
            MVM_TEST_CLOCK_MS: String(FIXED_NOW_MS,),
            PATH: world.trapBin,
          },
        },
      ),
    },);
    return {
      exitCode: 0,
      nodeStarted: existsSync(world.marker,),
      stderr: ended.stderr,
      stdout: ended.stdout,
    };
  }
  catch (error: unknown) {
    if (!(error instanceof SubprocessError))
      throw error;
    return {
      exitCode: error.exitCode ?? 1,
      nodeStarted: existsSync(world.marker,),
      stderr: error.stderr,
      stdout: error.stdout,
    };
  }
}

await describe({
  name: 'spot-providers command',
  children: [
    it({
      name: 'prints each provider from a made-up log with its verdict, counts and naughty window without a backend or a program start',
      fn: async () => {
        await using world = await createWorld();
        const logDir = join(world.home, 'spot-log',);
        await mkdir(logDir, { recursive: true, },);
        const recentTakenAt = momentBefore(MS_PER_HOUR / 2,);
        const keptTodayAt = momentBefore(3 * MS_PER_HOUR,);
        const olderAt = momentBefore(2 * MS_PER_DAY,);
        await writeLogFile(join(logDir, SPOT_MACHINE_LOG_OLDER_FILE_NAME,), [
          JSON.stringify({ endedAt: olderAt, end: 'kept', provider: 'beam', readyAt: olderAt, },),
          JSON.stringify({ endedAt: olderAt, end: 'taken-away', provider: 'beam', readyAt: olderAt, reason: 'spot-taken-back', },),
          JSON.stringify({ endedAt: olderAt, end: 'kept', provider: 'gcloud', readyAt: olderAt, },),
          JSON.stringify({ endedAt: olderAt, end: 'taken-away', provider: 'aws', readyAt: olderAt, reason: 'spot-taken-back', },),
        ],);
        await writeLogFile(join(logDir, SPOT_MACHINE_LOG_FILE_NAME,), [
          JSON.stringify({ endedAt: recentTakenAt, end: 'taken-away', provider: 'beam', readyAt: keptTodayAt, reason: 'spot-taken-back', },),
          JSON.stringify({ endedAt: keptTodayAt, end: 'kept', provider: 'beam', readyAt: keptTodayAt, },),
          JSON.stringify({ endedAt: keptTodayAt, end: 'kept', provider: 'aws', readyAt: keptTodayAt, },),
          '{"provider":"beam",',
          JSON.stringify({ nonsense: true, },),
        ],);
        const result = await runSpotProviders({ logDir, world, },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stderr,).toBe('',);
        expect(result.nodeStarted,).toBe(false,);
        expect(result.stdout,).toBe([
          `aws: good; last day 1 kept, 0 taken away; all lines 1 kept, 1 taken away; last taken away ${olderAt}`,
          `beam: naughty; last day 1 kept, 1 taken away; all lines 2 kept, 2 taken away; last taken away ${recentTakenAt}, naughty until ${new Date((FIXED_NOW_MS - (MS_PER_HOUR / 2)) + MS_PER_HOUR,).toISOString()}`,
          'gcloud: good; last day 0 kept, 0 taken away; all lines 1 kept, 0 taken away; no machine taken away',
        ].join('\n',),);
      },
    },),
    it({
      name: 'prints one sentence and exits 0 when the log is empty',
      fn: async () => {
        await using world = await createWorld();
        const result = await runSpotProviders({
          logDir: join(world.home, 'no-log-here',),
          world,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stderr,).toBe('',);
        expect(result.nodeStarted,).toBe(false,);
        expect(result.stdout,).toBe('no spot provider is in the spot-machine log yet',);
      },
    },),
    it({
      name: 'prints one provider with a single kept line',
      fn: async () => {
        await using world = await createWorld();
        const logDir = join(world.home, 'spot-log',);
        await mkdir(logDir, { recursive: true, },);
        const keptAt = momentBefore(3 * MS_PER_HOUR,);
        await writeLogFile(join(logDir, SPOT_MACHINE_LOG_FILE_NAME,), [
          JSON.stringify({ endedAt: keptAt, end: 'kept', provider: 'beam', readyAt: keptAt, },),
        ],);
        const result = await runSpotProviders({ logDir, world, },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stderr,).toBe('',);
        expect(result.nodeStarted,).toBe(false,);
        expect(result.stdout,).toBe(
          'beam: good; last day 1 kept, 0 taken away; all lines 1 kept, 0 taken away; no machine taken away',
        );
      },
    },),
    it({
      name: 'prints a naughty provider with the end of its window',
      fn: async () => {
        await using world = await createWorld();
        const logDir = join(world.home, 'spot-log',);
        await mkdir(logDir, { recursive: true, },);
        const takenAt = momentBefore(MS_PER_HOUR / 2,);
        await writeLogFile(join(logDir, SPOT_MACHINE_LOG_FILE_NAME,), [
          JSON.stringify({ endedAt: takenAt, end: 'taken-away', provider: 'beam', readyAt: takenAt, reason: 'spot-taken-back', },),
        ],);
        const result = await runSpotProviders({ logDir, world, },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stderr,).toBe('',);
        expect(result.nodeStarted,).toBe(false,);
        expect(result.stdout,).toBe(
          `beam: naughty; last day 0 kept, 1 taken away; all lines 0 kept, 1 taken away; last taken away ${takenAt}, naughty until ${new Date(Date.parse(takenAt,) + MS_PER_HOUR,).toISOString()}`,
        );
      },
    },),
    it({
      name: 'prints a provider whose naughty window has just ended as good',
      fn: async () => {
        await using world = await createWorld();
        const logDir = join(world.home, 'spot-log',);
        await mkdir(logDir, { recursive: true, },);
        const takenAt = momentBefore(MS_PER_HOUR,);
        await writeLogFile(join(logDir, SPOT_MACHINE_LOG_FILE_NAME,), [
          JSON.stringify({ endedAt: takenAt, end: 'taken-away', provider: 'beam', readyAt: takenAt, reason: 'spot-taken-back', },),
        ],);
        const result = await runSpotProviders({ logDir, world, },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stderr,).toBe('',);
        expect(result.nodeStarted,).toBe(false,);
        expect(result.stdout,).toBe(
          `beam: good; last day 0 kept, 1 taken away; all lines 0 kept, 1 taken away; last taken away ${takenAt}`,
        );
      },
    },),
    it({
      name: 'skips torn and unknown lines and reads a line the writer is still appending as broken',
      fn: async () => {
        await using world = await createWorld();
        const logDir = join(world.home, 'spot-log',);
        await mkdir(logDir, { recursive: true, },);
        const keptAt = momentBefore(3 * MS_PER_HOUR,);
        const valid = JSON.stringify({ endedAt: keptAt, end: 'kept', provider: 'beam', readyAt: keptAt, },);
        await writeFile(
          join(logDir, SPOT_MACHINE_LOG_FILE_NAME,),
          [
            valid,
            '{"provider":"beam",',
            '[]',
            'null',
            JSON.stringify({ endedAt: keptAt, end: 'kept', provider: '', readyAt: keptAt, },),
            JSON.stringify({ endedAt: 'not a moment', end: 'kept', provider: 'beam', readyAt: keptAt, },),
            JSON.stringify({ endedAt: keptAt, end: 'taken-away', provider: 'beam', readyAt: keptAt, },),
            JSON.stringify({ endedAt: keptAt, end: 'gone', provider: 'beam', readyAt: keptAt, },),
            '   ',
            '{"provider":"beam",',
          ].join('\n',),
        );
        const result = await runSpotProviders({ logDir, world, },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stderr,).toBe('',);
        expect(result.nodeStarted,).toBe(false,);
        expect(result.stdout,).toBe(
          'beam: good; last day 1 kept, 0 taken away; all lines 1 kept, 0 taken away; no machine taken away',
        );
      },
    },),
    it({
      name: 'prints the empty sentence when the log folder cannot be read',
      fn: async () => {
        await using world = await createWorld();
        const logDir = join(world.home, 'unreadable-log',);
        await mkdir(logDir, { recursive: true, },);
        const keptAt = momentBefore(3 * MS_PER_HOUR,);
        await writeLogFile(join(logDir, SPOT_MACHINE_LOG_FILE_NAME,), [
          JSON.stringify({ endedAt: keptAt, end: 'kept', provider: 'beam', readyAt: keptAt, },),
        ],);
        await chmod(logDir, 0o000,);
        await using restore = {
          async [Symbol.asyncDispose](): Promise<void> {
            await chmod(logDir, 0o755,);
          },
        };
        const result = await runSpotProviders({ logDir, world, },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stderr,).toBe('',);
        expect(result.nodeStarted,).toBe(false,);
        expect(result.stdout,).toBe('no spot provider is in the spot-machine log yet',);
      },
    },),
  ],
},);
