/**
 The loop that takes one reading a minute of a 4 KiB write-and-sync on each of two datasets, and the fail rule it ends on.

 Every reading here is the test's own: the stand-in hyperfine answers with a wall clock the test chose, the stand-in systemd answers
 with no unit, the kernel's records are the test's own text, and both datasets are folders inside this test's scratch folder. What is
 real is the loop, its four numbers a round, the line it writes, the seams the command runs with, and the status it ends on.

 @module
 */

import {
  appendFile,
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
import {
  type ArmMilliseconds,
  type CommandOutput,
  type TheReadingOptions,
  type TheReadingRequest,
  DEFAULT_BOUND_MILLISECONDS,
  DEFAULT_PERIOD_SECONDS,
  FAILED_LEVEL_EXIT_STATUS,
  NO_SYNC_ARM,
  SYNC_ARM,
  hyperfineJsonPathOf,
  millisecondsOfAHyperfineJson,
  parseTheReadingOptions,
  ReadingOptionsError,
  streaksAfter,
  failedOn,
  isoSecondsOf,
  startLineOf,
  startTheReadingMinute,
  waitMilliseconds,
  appendToFile,
  makeFolder,
  readTextFile,
} from '../dist/final/node/index.mjs';

//region The records the stand-ins answer with

/**
 How much of a round's wall clock hyperfine's JSON holds, in the shape hyperfine 2.0.0 exported on this machine on 2026-12-07
 (`keep/hyperfine-2.0.0-json-shape-capture-2026-12-07.json` holds the whole capture). Everything but the time is the capture's own.
 */
function hyperfineJsonOf(milliseconds: number,): string {
  return JSON.stringify({
    schema_version: 2,
    metadata: {
      hyperfine_version: '2.0.0',
      start_time: '2026-12-07T16:35:38Z',
      platform: { os: 'Linux', architecture: 'x86_64', },
    },
    primary_metric: 'time_wall_clock',
    results: [
      {
        command: 'a stand-in probe',
        measurements: [
          {
            time_wall_clock: { value: milliseconds / 1_000, unit: 'second', },
            time_cpu: { value: 5.9e-4, unit: 'second', },
            exit_code: 0,
          },
        ],
        summary: {
          time_wall_clock: {
            unit: 'second',
            count: 1,
            mean: milliseconds / 1_000,
            stddev: null,
            median: milliseconds / 1_000,
            min: milliseconds / 1_000,
            max: milliseconds / 1_000,
          },
        },
      },
    ],
  },);
}

/**
 The I/O pressure record's two lines, in the kernel's own words as this machine wrote them on 2026-12-07.
 */
const REAL_PRESSURE_RECORD: string = 'some avg10=3.81 avg60=5.61 avg300=5.62 total=44575384144\n'
  + 'full avg10=2.64 avg60=2.67 avg300=2.93 total=30499832637';

/**
 The load average record's line, as this machine wrote it on 2026-12-07.
 */
const REAL_LOAD_AVERAGE_RECORD: string = '9.90 11.41 11.56 11/5232 854312';

/**
 The answer a systemd question gets from a stand-in when no `pi-*` unit is going: the empty block a manager prints for no match.
 */
const NO_PI_UNIT_GOING: string = '';

/**
 One reading line, as the file holds it.
 */
type WrittenReading = {
  readonly round: number;
  readonly startedAt: string;
  readonly level: string;
  readonly datasets: ArmMilliseconds;
  readonly ioPressure: { readonly some: string; readonly full: string; };
  readonly loadAverage: { readonly one: number; readonly five: number; readonly fifteen: number; };
  readonly piUnits: number;
};

/**
 What one round's line or answer is asked with.
 */
type Asked = {
  readonly command: string;
  readonly words: readonly string[];
  readonly at: number;
};

/**
 The options a test changes from a hold of three seconds at a period of a second.
 */
type AChangedOption = {
  readonly holdSeconds?: number;
  readonly boundMilliseconds?: number;
};

/**
 One hold as a test sets it up: its options, its two folders, and every question its stand-ins were asked.
 */
type ATestHold = {
  readonly options: TheReadingOptions;
  readonly request: TheReadingRequest;
  readonly asked: Asked[];
  readonly printed: string[];
  readonly readingsFile: string;
};

/**
 Builds a stand-in that answers hyperfine with the wall clocks it is given in turn, and systemd with no unit.

 @param times - each round's measured arm and control arm, in milliseconds, in the order the rounds ask

 @param asked - the list every question is recorded in

 @returns the command runner

 @example
 ```ts
 const run = standInCommandOf({ times: [{ sync: 1, control: 1 }], asked, });
 ```
 */
function standInCommandOf({
  times,
  asked,
}: {
  readonly times: readonly { readonly sync: number; readonly control: number; }[];
  readonly asked: Asked[];
},): (request: {
  readonly command: string;
  readonly words: readonly string[];
  readonly folder?: string;
  readonly environment?: Readonly<Record<string, string>>;
  readonly timeoutMilliseconds?: number;
}) => Promise<CommandOutput> {
  /**
   How many arms have been timed, which picks the wall clock and the round.
   */
  const timed = { count: 0, };
  return async function answerOneQuestion(request,) {
    asked.push({
      command: request.command,
      words: request.words,
      at: Date.now(),
    },);
    if (request.command === 'systemctl') {
      return await Promise.resolve({
        status: 0,
        stdout: NO_PI_UNIT_GOING,
        stderr: '',
      },);
    }
    if (request.command !== 'hyperfine') {
      return await Promise.resolve({
        status: 1,
        stdout: '',
        stderr: `${request.command} is no stand-in here`,
      },);
    }
    /**
     Where this call's JSON is to be written.
     */
    const exported = request.words[request.words.indexOf('--export-json',) + 1] ?? '';
    /**
     The round this call belongs to, since each round times two arms on each of two datasets.
     */
    const round = Math.floor(timed.count / 4,);
    /**
     The arm this call times, which hyperfine is given as the last word of the one command word it takes.
     */
    const command = request.words.at(-1,) ?? '';
    const arm = command.endsWith(` ${NO_SYNC_ARM}`,) ? NO_SYNC_ARM : SYNC_ARM;
    /**
     The wall clock of this round and arm, which the last listed round answers for every round after it.
     */
    const listedIndex = Math.min(
      round,
      times.length - 1,
    );
    const listed = times[listedIndex];
    const milliseconds = (arm === SYNC_ARM)
      ? (listed?.sync ?? 0)
      : (listed?.control ?? 0);
    await writeFile(
      exported,
      hyperfineJsonOf(milliseconds,),
      'utf8',
    );
    timed.count += 1;
    return await Promise.resolve({
      status: 0,
      stdout: '',
      stderr: '',
    },);
  };
}

/**
 Builds one hold inside a scratch folder of its own, with both datasets standing in the same folder.

 @param times - each round's two wall clocks, in milliseconds

 @param overrides - the options this hold changes from a period of a second and a hold of three seconds

 @param wait - how the hold waits, which is the real timer unless a test hands over its own clock

 @param now - the clock, which is the wall clock unless a test hands over its own

 @returns the hold, its two folders made and its stand-ins wired

 @example
 ```ts
 const hold = await aTestHoldOf({ times: [{ sync: 1, control: 1 }], overrides: {}, });
 ```
 */
async function aTestHoldOf({
  times,
  overrides,
  wait = waitMilliseconds,
  now = function theClock(): Date {
    return new Date();
  },
}: {
  readonly times: readonly { readonly sync: number; readonly control: number; }[];
  readonly overrides: AChangedOption;
  readonly wait?: (milliseconds: number) => Promise<void>;
  readonly now?: () => Date;
},): Promise<ATestHold> {
  /**
   The folder this hold's files live in.
   */
  const folder = await mkdtemp(join(scratchRoot(), 'write-and-sync-hold-',),);
  /**
   Where the readings file is written.
   */
  const readingsFile = join(folder, 'probe-readings.jsonl',);
  /**
   The questions the stand-ins were asked.
   */
  const asked: Asked[] = [];
  /**
   The lines the loop printed.
   */
  const printed: string[] = [];
  /**
   What the hold was asked for.
   */
  const options: TheReadingOptions = {
    level: '20',
    holdSeconds: 3,
    boundMilliseconds: 1_000,
    periodSeconds: 1,
    readingsFile,
    programPath: join(folder, 'a stand-in probe',),
    homeFolder: folder,
    printTheStartLine: false,
    ...overrides,
  };
  /**
   The datasets, both in this folder: a fixture folder stands for a dataset.
   */
  const datasets = [
    { name: 'home', folder, source: 'a-stand-in/home', fileSystemType: 'zfs', },
    { name: 'cargo-build', folder, source: 'a-stand-in/cargo-build', fileSystemType: 'zfs', },
  ];
  return {
    options,
    asked,
    printed,
    readingsFile,
    request: {
      options,
      datasets,
      run: standInCommandOf({ times, asked, },),
      readText: async function readOneRecord(path,) {
        if (path === '/proc/pressure/io') {
          return REAL_PRESSURE_RECORD;
        }
        if (path === '/proc/loadavg') {
          return REAL_LOAD_AVERAGE_RECORD;
        }
        return await readFile(
          path,
          'utf8',
        );
      },
      appendText: appendToFile,
      makeFolder,
      wait,
      now,
      print: function keepThePrintedLine(line,) {
        printed.push(line,);
      },
    },
  };
}

/**
 Reads every line a hold's readings file holds.

 @param path - the readings file

 @returns one parsed reading per line

 @example
 ```ts
 const readings = await readingsIn('/a/probe-readings.jsonl');
 ```
 */
async function readingsIn(path: string,): Promise<WrittenReading[]> {
  /**
   What the readings file holds.
   */
  const shown = await readFile(
    path,
    'utf8',
  );
  return shown
    .split(
    '\n',
    )
    .filter(function isALine(line,) {
      return line !== '';
    },)
    .map(function asReading(line,) {
      return JSON.parse(line,) as WrittenReading;
    },);
}

//endregion The records the stand-ins answer with

//region The line a round writes

await describe({
  name: '',
  children: [
    describe({
      name: startTheReadingMinute.name,
      children: [
        it({
          name: 'writes one line a second, holding the round, its start, both arms of both datasets and what the machine looked like',
          fn: async () => {
            /**
             The hold, over three seconds at a period of one second and a bound its samples stay under.
             */
            const hold = await aTestHoldOf({
              times: [{ sync: 1, control: 0.8, },],
              overrides: {},
            },);
            /**
             The status the hold ended with.
             */
            const status = await startTheReadingMinute(hold.request,);
            /**
             The readings the file holds.
             */
            const readings = await readingsIn(hold.readingsFile,);
            expect(status,).toBe(0,);
            expect(readings.length,).toBeGreaterThanOrEqual(2,);
            expect(readings.map(function roundOf(reading,) {
              return reading.round;
            },),).toStrictEqual(readings.map(function counted(_reading, index,) {
              return index + 1;
            },));
            // oxlint-disable-next-line no-restricted-syntax/no-regex -- an ISO 8601 timestamp is a fixed field layout, and the input is one line this loop wrote
            expect(readings[0]?.startedAt,).toMatch(/^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}[+-]\d{2}:\d{2}$/u,);
            expect(readings[0]?.level,).toBe('20',);
            expect(readings[0]?.datasets,).toStrictEqual({
              home: { sync: 1, 'no-sync': 0.8, },
              'cargo-build': { sync: 1, 'no-sync': 0.8, },
            },);
            expect(readings[0]?.ioPressure,).toStrictEqual({
              some: 'some avg10=3.81 avg60=5.61 avg300=5.62 total=44575384144',
              full: 'full avg10=2.64 avg60=2.67 avg300=2.93 total=30499832637',
            },);
            expect(readings[0]?.loadAverage,).toStrictEqual({
              one: 9.9,
              five: 11.41,
              fifteen: 11.56,
            },);
            expect(readings[0]?.piUnits,).toBe(0,);
            expect(hold.printed,).toStrictEqual(readings.map(function lineOf(reading,) {
              return JSON.stringify(reading,);
            },),);
            await rm(
              hold.options.homeFolder,
              { recursive: true, force: true, },
            );
          },
          timeout: 30_000,
        },),
        it({
          name: 'takes its lines about a period apart',
          fn: async () => {
            /**
             The clock the hold reads, which only its waits advance.
             */
            const clock = { milliseconds: new Date('2026-12-07T12:00:00-05:00',)
              .getTime(), };
            /**
             Every wait the hold asked for, in milliseconds.
             */
            const waits: number[] = [];
            /**
             The hold, over three seconds at a period of one second, on a clock that advances by its waits alone.
             */
            const hold = await aTestHoldOf({
              times: [{ sync: 1, control: 1, },],
              overrides: {},
              wait: async function advance(milliseconds,) {
                waits.push(milliseconds,);
                clock.milliseconds += milliseconds;
              },
              now: function clockNow(): Date {
                return new Date(clock.milliseconds,);
              },
            },);
            await startTheReadingMinute(hold.request,);
            /**
             The readings the file holds.
             */
            const readings = await readingsIn(hold.readingsFile,);
            /**
             The gaps between one round's start and the next's, in milliseconds.
             */
            const gaps = readings
              .slice(1,)
              .map(function gapBefore(reading, index,) {
                return Date.parse(reading.startedAt,)
                  - Date.parse(readings[index]?.startedAt ?? reading.startedAt,);
              },);
            expect(readings.length,).toBe(4,);
            expect(gaps,).toStrictEqual([1_000, 1_000, 1_000,],);
            expect(waits,).toStrictEqual([1_000, 1_000, 1_000,],);
            await rm(
              hold.options.homeFolder,
              { recursive: true, force: true, },
            );
          },
          timeout: 30_000,
        },),
        it({
          name: 'times each arm once on each dataset with one hyperfine call each, exporting the JSON beside the readings',
          fn: async () => {
            /**
             The hold, over a second at a period of a second and a bound its samples stay under.
             */
            const hold = await aTestHoldOf({
              times: [{ sync: 1, control: 1, },],
              overrides: { holdSeconds: 1, },
            },);
            await startTheReadingMinute(hold.request,);
            /**
             The hyperfine calls the hold made.
             */
            const hyperfineCalls = hold.asked.filter(function isHyperfine(question,) {
              return question.command === 'hyperfine';
            },);
            /**
             The readings the file holds, which is one round per four calls.
             */
            const readings = await readingsIn(hold.readingsFile,);
            expect(hyperfineCalls.length,).toBe(readings.length * 4,);
            expect(hyperfineCalls[0]?.words,).toStrictEqual([
              '--runs',
              '1',
              '--shell=none',
              '--export-json',
              hyperfineJsonPathOf({
                readingsFile: hold.readingsFile,
                round: 1,
                dataset: 'home',
                arm: 'sync',
              },),
              '--',
              `${hold.options.programPath} ${hold.options.homeFolder} sync`,
            ],);
            // oxlint-disable-next-line no-restricted-syntax/no-regex -- the arm word ends hyperfine's one command word, and the input is one line this loop built
            expect(hyperfineCalls[1]?.words.at(-1,),).toMatch(/ no-sync$/u,);
            await rm(
              hold.options.homeFolder,
              { recursive: true, force: true, },
            );
          },
          timeout: 30_000,
        },),
      ],
    },),
    describe({
      name: 'the fail rule',
      children: [
        it({
          name: 'ends with status 3 after exactly two rounds when a dataset\'s sync takes over a bound of no milliseconds',
          fn: async () => {
            /**
             The hold, over an hour at a period of a second, with the criterion's bound lowered to nothing.
             */
            const hold = await aTestHoldOf({
              times: [{ sync: 1, control: 1, },],
              overrides: { holdSeconds: 3_600, boundMilliseconds: 0, },
            },);
            /**
             The status the hold ended with.
             */
            const status = await startTheReadingMinute(hold.request,);
            /**
             The readings the file holds.
             */
            const readings = await readingsIn(hold.readingsFile,);
            expect(status,).toBe(FAILED_LEVEL_EXIT_STATUS,);
            expect(readings.length,).toBe(2,);
            expect(readings.map(function roundOf(reading,) {
              return reading.round;
            },),).toStrictEqual([1, 2,],);
            /**
             The hyperfine calls two rounds make.
             */
            const hyperfineCalls = hold.asked.filter(function isHyperfine(question,) {
              return question.command === 'hyperfine';
            },);
            expect(hyperfineCalls.length,).toBe(8,);
            await rm(
              hold.options.homeFolder,
              { recursive: true, force: true, },
            );
          },
          timeout: 30_000,
        },),
        it({
          name: 'ends with status 0 at its hold\'s end when the samples stay under the bound',
          fn: async () => {
            /**
             The hold, over three seconds at a period of a second and a bound above its samples.
             */
            const hold = await aTestHoldOf({
              times: [{ sync: 1, control: 1, },],
              overrides: { boundMilliseconds: 1_000, },
            },);
            /**
             The status the hold ended with.
             */
            const status = await startTheReadingMinute(hold.request,);
            /**
             The readings the file holds.
             */
            const readings = await readingsIn(hold.readingsFile,);
            expect(status,).toBe(0,);
            expect(readings.length,).toBeGreaterThanOrEqual(3,);
            await rm(
              hold.options.homeFolder,
              { recursive: true, force: true, },
            );
          },
          timeout: 30_000,
        },),
        it({
          name: 'starts its count again when a round comes back under the bound, so two over it are never two in a row',
          fn: async () => {
            /**
             A round's two arms over a bound of five milliseconds, then under it, then over it again.
             */
            const hold = await aTestHoldOf({
              times: [
                { sync: 10, control: 1, },
                { sync: 1, control: 1, },
                { sync: 10, control: 1, },
                { sync: 1, control: 1, },
              ],
              overrides: { boundMilliseconds: 5, holdSeconds: 3, },
            },);
            /**
             The status the hold ended with.
             */
            const status = await startTheReadingMinute(hold.request,);
            expect(status,).toBe(0,);
            await rm(
              hold.options.homeFolder,
              { recursive: true, force: true, },
            );
          },
          timeout: 30_000,
        },),
      ],
    },),
    describe({
      name: streaksAfter.name,
      children: [
        it({
          name: 'adds one for a dataset whose sync took over the bound, and zero for one whose sample came back under it',
          fn: async () => {
            /**
             Two datasets, one over the bound and one under it.
             */
            const milliseconds: ArmMilliseconds = {
              home: { sync: 10, 'no-sync': 1, },
              'cargo-build': { sync: 1, 'no-sync': 1, },
            };
            /**
             What one round over a bound of five milliseconds leaves.
             */
            const streaks = streaksAfter({
              before: new Map([['home', 1,],],),
              milliseconds,
              boundMilliseconds: 5,
            },);
            expect([...streaks,],).toStrictEqual([['home', 2,], ['cargo-build', 0,],],);
            expect(failedOn({ streaks, },),).toBe(true,);
          },
        },),
        it({
          name: 'fails no level while every dataset is one round over the bound',
          fn: async () => {
            /**
             Two datasets, both over the bound once.
             */
            const milliseconds: ArmMilliseconds = {
              home: { sync: 10, 'no-sync': 1, },
              'cargo-build': { sync: 10, 'no-sync': 1, },
            };
            expect(failedOn({
              streaks: streaksAfter({
                before: new Map(),
                milliseconds,
                boundMilliseconds: 5,
              },),
            },),).toBe(false,);
          },
        },),
      ],
    },),
    describe({
      name: millisecondsOfAHyperfineJson.name,
      children: [
        it({
          name: "reads the wall clock hyperfine 2.0.0 exported, in milliseconds",
          fn: async () => {
            expect(millisecondsOfAHyperfineJson({ shown: hyperfineJsonOf(0.82,), },),).toBe(0.82,);
          },
        },),
        it({
          name: 'refuses an answer that is no JSON',
          fn: async () => {
            /**
             What was caught, which must name what could not be read.
             */
            let caught: unknown;
            try {
              millisecondsOfAHyperfineJson({ shown: 'not json', },);
            }
            catch (error) {
              caught = error;
            }
            expect((caught as Error).message,).toContain("hyperfine's JSON could not be read",);
          },
        },),
        it({
          name: 'refuses an answer whose result holds no measurement',
          fn: async () => {
            /**
             What was caught, which must name the first result.
             */
            let caught: unknown;
            try {
              millisecondsOfAHyperfineJson({ shown: '{"results":[{"command":"x"}]}', },);
            }
            catch (error) {
              caught = error;
            }
            expect((caught as Error).message,).toContain('holds no measurements list',);
          },
        },),
      ],
    },),
    describe({
      name: startLineOf.name,
      children: [
        it({
          name: 'caps the hold unit\'s swap at the memory value the line gives it, so the probe can never page the machine out',
          fn: async () => {
            /**
             The one command a session paste to hold the probe.
             */
            const line = startLineOf({
              options: {
                level: '20',
                holdSeconds: 28_800,
                boundMilliseconds: DEFAULT_BOUND_MILLISECONDS,
                periodSeconds: DEFAULT_PERIOD_SECONDS,
                readingsFile: '/a/temp/agent/a-search/keep/readings.jsonl',
                programPath: '/a/probe',
                homeFolder: '/a/temp/agent/a-search/keep',
                printTheStartLine: false,
              },
              commandPath: '/pkg/src/hold-the-write-and-sync-probe.ts',
              nodePath: '/usr/bin/node',
              now: new Date('2026-12-08T13:39:00-05:00',),
            },);
            // The swap cap is read off the memory cap the same line carries, so the two never disagree and no second number of the
            // probe's own exists. The line is one command's words, so the value is what stands between the setting's `=` and the
            // space after it.
            const memoryMarker = '--property=MemoryMax=';
            const memoryAt = line.indexOf(memoryMarker,);
            expect(memoryAt,).toBeGreaterThanOrEqual(0,);
            const [memory,] = line.slice(memoryAt + memoryMarker.length,)
              .split(' ',);
            expect(memory,).toBeDefined();
            expect(line,).toContain(`--property=MemorySwapMax=${String(memory,)}`,);
          },
        },),
      ],
    },),
    describe({
      name: parseTheReadingOptions.name,
      children: [
        it({
          name: 'reads the page\'s five arguments and defaults the bound to the criterion\'s and the period to a minute',
          fn: async () => {
            expect(parseTheReadingOptions({
              argv: [
                '--level=20',
                '--hold-seconds=28800',
                '--readings-file=/a/temp/agent/a-search/keep/readings.jsonl',
                '--program=/a/probe',
              ],
            },),).toStrictEqual({
              level: '20',
              holdSeconds: 28_800,
              boundMilliseconds: DEFAULT_BOUND_MILLISECONDS,
              periodSeconds: DEFAULT_PERIOD_SECONDS,
              readingsFile: '/a/temp/agent/a-search/keep/readings.jsonl',
              programPath: '/a/probe',
              homeFolder: '/a/temp/agent/a-search/keep',
              printTheStartLine: false,
            },);
          },
        },),
        it({
          name: 'reads the start-line word as the request for the command a session holds the probe with',
          fn: async () => {
            expect(parseTheReadingOptions({
              argv: [
                '--level=20',
                '--hold-seconds=60',
                '--readings-file=/a/r.jsonl',
                '--program=/a/probe',
                '--print-the-start-line',
              ],
            },).printTheStartLine,).toBe(true,);
          },
        },),
        it({
          name: 'keeps a bound of no milliseconds, which is the control that makes the fail rule fire at once',
          fn: async () => {
            expect(parseTheReadingOptions({
              argv: [
                '--level=20',
                '--hold-seconds=60',
                '--readings-file=/a/r.jsonl',
                '--program=/a/probe',
                '--bound-milliseconds=0',
              ],
            },).boundMilliseconds,).toBe(0,);
          },
        },),
        it({
          name: 'refuses an option this command does not take',
          fn: async () => {
            /**
             What was caught, which must name the option.
             */
            let caught: unknown;
            try {
              parseTheReadingOptions({
                argv: ['--level=20', '--hold-seconds=60', '--readings-file=/a/r.jsonl', '--program=/a/p', '--until=later',],
              },);
            }
            catch (error) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(ReadingOptionsError,);
            expect((caught as Error).message,).toContain('--until is not an option this command takes',);
          },
        },),
        it({
          name: 'refuses a word that is no option at all',
          fn: async () => {
            /**
             What was caught, which must name the word.
             */
            let caught: unknown;
            try {
              parseTheReadingOptions({ argv: ['20',], },);
            }
            catch (error) {
              caught = error;
            }
            expect((caught as Error).message,).toContain('"20" is not an option this command takes',);
          },
        },),
        it({
          name: 'refuses a hold that names no readings file',
          fn: async () => {
            /**
             What was caught, which must name the option.
             */
            let caught: unknown;
            try {
              parseTheReadingOptions({ argv: ['--level=20', '--hold-seconds=60', '--program=/a/p',], },);
            }
            catch (error) {
              caught = error;
            }
            expect((caught as Error).message,).toContain('--readings-file is required',);
          },
        },),
        it({
          name: 'refuses a bound below zero',
          fn: async () => {
            /**
             What was caught, which must name the option.
             */
            let caught: unknown;
            try {
              parseTheReadingOptions({
                argv: [
                  '--level=20',
                  '--hold-seconds=60',
                  '--readings-file=/a/r.jsonl',
                  '--program=/a/p',
                  '--bound-milliseconds=-1',
                ],
              },);
            }
            catch (error) {
              caught = error;
            }
            expect((caught as Error).message,).toContain('--bound-milliseconds must be zero or a number above it',);
          },
        },),
      ],
    },),
    describe({
      name: isoSecondsOf.name,
      children: [
        it({
          name: 'prints the clock the way date --iso-8601=seconds does, with its offset',
          fn: async () => {
            /**
             The reading that moment prints.
             */
            const shown = isoSecondsOf(new Date('2026-12-07T16:35:38Z',),);
            // oxlint-disable-next-line no-restricted-syntax/no-regex -- an ISO 8601 timestamp is a fixed field layout, and the input is one line this module printed
            expect(shown,).toMatch(/^2026-12-07T\d{2}:35:38[+-]\d{2}:\d{2}$/u,);
          },
        },),
      ],
    },),
    describe({
      name: 'the seams the command runs with',
      children: [
        it({
          name: 'reads a file as text and appends one line to another',
          fn: async () => {
            /**
             The folder this check writes in.
             */
            const folder = await mkdtemp(join(scratchRoot(), 'write-and-sync-seams-',),);
            /**
             The file the line is appended to.
             */
            const path = join(folder, 'a-file.txt',);
            await writeFile(path, 'one\n', 'utf8',);
            await appendToFile({ path, text: 'two\n', },);
            expect(await readTextFile(path,),).toBe('one\ntwo\n',);
            await appendFile(path, 'three\n', 'utf8',);
            expect(await readTextFile(path,),).toBe('one\ntwo\nthree\n',);
            await rm(folder, { recursive: true, force: true, },);
          },
        },),
        it({
          name: 'waits at least the milliseconds it was given',
          fn: async () => {
            /**
             When the wait started.
             */
            const started = Date.now();
            await waitMilliseconds(50,);
            expect(Date.now() - started,).toBeGreaterThanOrEqual(45,);
          },
        },),
      ],
    },),
  ],
},);
