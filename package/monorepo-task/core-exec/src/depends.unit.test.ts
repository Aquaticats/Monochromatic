import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import spawn from 'nano-spawn';
import {
  existsSync,
  mkdirSync,
  readdirSync,
  readFileSync,
  rmSync,
  utimesSync,
  writeFileSync,
} from 'node:fs';
import { join, } from 'node:path';
import {
  setInterval as everyMs,
  setTimeout as delay,
} from 'node:timers/promises';

import { processIdsWithCmdline, } from '../dist/final/node/testing.mjs';

//region Bounds: no test waits forever on a child process

/**
 Longest a single CLI invocation may run before the test ends it, in milliseconds.

 Owner rule: nothing waits forever or indefinitely. Measured on 2026-11-07 with the file run alone through
 `node src/depends.unit.test.ts`: the whole file took about 5 s with 16 invocations in flight at once, and a run of the
 whole package took about 2.6 s per suite; this bound is far above both, so a pass never nears it, while a child
 stuck for good (a Node process that could not start a thread under a full process-count ceiling sleeps in `futex_do_wait`
 and never exits) ends the invocation here instead of holding the file open without end.
 */
const COMMAND_TIMEOUT_MS = 60_000;

/**
 Query and command bounds the bounded-wait tests hand to the CLI, in seconds.

 Short on purpose: each test waits for the bound to fire, and a fractional second is enough for a child that sleeps for
 {@link STUCK_CHILD_SLEEP_SECONDS}.
 */
const CLI_BOUND_SECONDS = 1;

/**
 How long the stuck stand-in child sleeps, in seconds; far above {@link CLI_BOUND_SECONDS}, so only the bound ends the wait,
 and short enough that a leftover shell child from a killed pipeline ends by itself soon after the test.
 */
const STUCK_CHILD_SLEEP_SECONDS = 30;

/**
 Exclusive upper bound of the random fraction that makes a stuck pipeline's `sleep` argument unique to one test run.
 */
const RANDOM_SUFFIX_RANGE = 1_000_000;

/**
 Milliseconds between two looks of the stop test.
 */
const SLEEP_APPEARS_POLL_MS = 50;

/**
 Milliseconds between two looks for a pipeline that was told to stop to leave the process table.
 */
const PIPELINE_GONE_POLL_MS = 50;

/**
 Longest a look waits for a pipeline already told to stop to leave the process table, in milliseconds.

 Kept below {@link STUCK_CHILD_SLEEP_SECONDS} so a pipeline that was never signalled is still there when the bound passes.
 */
const PIPELINE_GONE_WAIT_MS = 5_000;

/**
 Longest the control waits for a pipeline that ignores the stop signal, in milliseconds.
 */
const SIGNAL_IGNORING_CONTROL_WAIT_MS = 300;

/**
 Milliseconds the stop-before-spawn control leaves the stopped CLI paused before letting its spawn call return.
 */
const STOP_BEFORE_SPAWN_PAUSE_MS = 100;

/**
 How long the harness lets one bounded-wait test run, in milliseconds; above the CLI bound plus the Node start of both
 processes, below {@link COMMAND_TIMEOUT_MS} so the CLI's own message is what a failure shows.
 */
const BOUNDED_WAIT_TEST_TIMEOUT_MS = 30_000;

//endregion Bounds

/**
 Runs a shell command and resolves with its captured output.
 
 Wraps `nano-spawn` with `shell: true` to mirror the previous `promisify(exec)`
 contract: resolves `{ stdout, stderr }` on success and rejects with a
 `SubprocessError` (carrying `stdout`, `stderr`) on non-zero exit.
 
 @param command - Full shell command line to execute
 
 @returns Captured `stdout` and `stderr`
 
 @example
 ```ts
 const { stdout } = await execAsync('echo hi'); // stdout === 'hi'
 ```
 */
function execAsync(command: string,): Promise<{ readonly stdout: string; readonly stderr: string; }> {
  return spawn(command, { shell: true, timeout: COMMAND_TIMEOUT_MS, killSignal: 'SIGKILL', },);
}

/**
 Runs a shell command that must fail and resolves with the failure's captured `stderr`.

 @param command - Full shell command line to execute

 @returns Captured `stderr` of the failed run

 @throws When the command succeeds

 @example
 ```ts
 const stderr = await stderrOfFailure('node ./cli.ts --bad'); // stderr includes the CLI's message
 ```
 */
async function stderrOfFailure(command: string,): Promise<string> {
  try {
    await execAsync(command,);
  }
  catch (error) {
    return String((error as { readonly stderr?: string; }).stderr,);
  }
  throw new Error(`command succeeded but was expected to fail: ${command}`,);
}

/**
 Process ids of live `sleep <seconds>` processes with exactly this argument, read from `/proc`.
 
 Matches the argument vector, not a command line that merely mentions the text, so the CLI under test and the shell
 that started it never count. A process that ends between the listing and its read is skipped by the scan, while any
 other read failure still reaches this caller.
 
 @param seconds - Exact text of the one argument the `sleep` was given
 
 @returns Process ids still alive
 
 @example
 ```ts
 const alive = sleepPidsWithArgument('31.123456'); // [] once the pipeline is gone
 ```
 */
function sleepPidsWithArgument(seconds: string,): readonly number[] {
  return processIdsWithCmdline({
    entries: readdirSync('/proc',),
    expectedCmdline: `sleep\0${seconds}\0`,
    readCmdline: function readCmdline(entry,): string {
      return readFileSync(`/proc/${entry}/cmdline`, 'utf8',);
    },
  },);
}

/**
 Waits, bounded, for every `sleep <seconds>` process of a stopped pipeline to leave the process table.

 @param options - Exact sleep argument and bound to wait within

 @returns Process ids still alive when the bound passed

 @example
 ```ts
 const leftover = await waitUntilNoSleepPidsWithArgument({ seconds: '31.123456', waitMs: 5_000, },);
 ```
 */
async function waitUntilNoSleepPidsWithArgument({
  seconds,
  waitMs,
}: {
  readonly seconds: string;
  readonly waitMs: number;
},): Promise<readonly number[]> {
  /**
   When this wait stops looking.
   */
  const deadline = Date.now() + waitMs;
  let leftover = sleepPidsWithArgument(seconds,);
  while ((leftover.length > 0) && (Date.now() < deadline)) {
    // oxlint-disable-next-line no-await-in-loop -- one look after another
    await delay(PIPELINE_GONE_POLL_MS,);
    leftover = sleepPidsWithArgument(seconds,);
  }
  return leftover;
}

//region Fixture Setup: temp directory with controllable source and output files

function setup() {
  const testFileDir = import.meta.dirname;
  const cliPath = join(testFileDir, 'depends.ts',);

  const packageDir = join(testFileDir, '..',);
  const timestamp = Date.now();
  const randomId = Math.random().toString(36,).slice(2, 8,);
  const testDir = join(packageDir, 'dist', 'temp', 'test',
    `cli-depends-${timestamp}-${randomId}`,);
  const srcDir = join(testDir, 'src',);
  const outDir = join(testDir, 'out',);
  const markerPath = join(testDir, 'ran.marker',);

  mkdirSync(srcDir, { recursive: true, },);
  mkdirSync(outDir, { recursive: true, },);

  return { cliPath, testDir, srcDir, outDir, markerPath, };
}

function teardown({ testDir, }: { testDir: string; },) {
  if (existsSync(testDir,))
    rmSync(testDir, { recursive: true, },);
}

//endregion Fixture Setup

//region Helpers

/**
 Options for {@link touch}.
 
 @example
 ```ts
 const options: TouchOptions = {
   path: join(srcDir, 'a.ts'),
   ageMs: 5000,
 };
 ```
 */
type TouchOptions = {
  /** Absolute file path */
  readonly path: string;
  /** How many milliseconds in the past to set mtime (0 = now) */
  readonly ageMs?: number;
};

/**
 Creates a file and optionally sets its mtime to the past.
 
 @param path - Absolute file path
 
 @param ageMs - How many milliseconds in the past to set mtime (0 = now)
 
 @example
 ```ts
 touch({ path: join(srcDir, 'a.ts'), ageMs: 5000 }); // 5 seconds old
 ```
 */
function touch({
  path,
  ageMs = 0,
}: TouchOptions,): void {
  writeFileSync(path, `file: ${path}`,);
  if (ageMs > 0) {
    const past = new Date(Date.now() - ageMs,);
    utimesSync(path, past, past,);
  }
}

/**
 Builds the command string that writes a marker file to prove execution.
 
 Output is collapsed, so we verify execution via side effects (file creation)
 rather than stdout content.
 
 @param markerPath - Absolute path to the marker file
 @returns Shell command string that creates the marker file
 
 @example
 ```ts
 const cmd = writeMarkerCmd(markerPath);
 ```
 */
function writeMarkerCmd(markerPath: string,): string {
  return `node -e "require('fs').writeFileSync('${markerPath}', 'ran')"`;
}

//endregion Helpers

await describe({
  name: '',
  children: [
    describe({
      name: 'task-depends file-based staleness',
      children: [
        it({
          name: 'runs command when no output files exist',
          fn: async () => {
            const fixtures = setup();
            const { cliPath, srcDir, outDir, markerPath, } = fixtures;

            touch({ path: join(srcDir, 'a.ts',), },);

            await execAsync(
              `node ${cliPath} -s "${srcDir}/**" -o "${outDir}/**" -- ${
                writeMarkerCmd(markerPath,)
              }`,
            );

            expect(existsSync(markerPath,),).toBe(true,);

            teardown(fixtures,);
          },
        },),
        it({
          name: 'runs command when sources are newer than outputs',
          fn: async () => {
            const fixtures = setup();
            const { cliPath, srcDir, outDir, markerPath, } = fixtures;

            touch({ path: join(outDir, 'a.js',), ageMs: 5_000, },);
            touch({ path: join(srcDir, 'a.ts',), },);

            await execAsync(
              `node ${cliPath} -s "${srcDir}/**" -o "${outDir}/**" -- ${
                writeMarkerCmd(markerPath,)
              }`,
            );

            expect(existsSync(markerPath,),).toBe(true,);

            teardown(fixtures,);
          },
        },),
        it({
          name: 'skips command when outputs are newer than sources',
          fn: async () => {
            const fixtures = setup();
            const { cliPath, srcDir, outDir, markerPath, } = fixtures;

            touch({ path: join(srcDir, 'a.ts',), ageMs: 5_000, },);
            touch({ path: join(outDir, 'a.js',), },);

            await execAsync(
              `node ${cliPath} -s "${srcDir}/**" -o "${outDir}/**" -- ${
                writeMarkerCmd(markerPath,)
              }`,
            );

            expect(existsSync(markerPath,),).toBe(false,);

            teardown(fixtures,);
          },
        },),
        it({
          name: 'verbose flag logs staleness reason',
          fn: async () => {
            const fixtures = setup();
            const { cliPath, srcDir, outDir, markerPath, } = fixtures;

            touch({ path: join(srcDir, 'a.ts',), },);

            const { stderr, } = await execAsync(
              `node ${cliPath} -v -s "${srcDir}/**" -o "${outDir}/**" -- ${
                writeMarkerCmd(markerPath,)
              }`,
            );

            expect(stderr,).toContain('[task-depends]',);
            expect(stderr,).toContain('stale',);

            teardown(fixtures,);
          },
        },),
        it({
          name: 'verbose flag calls one matched file a file and two files',
          fn: async () => {
            const fixtures = setup();
            const { cliPath, srcDir, outDir, markerPath, } = fixtures;
            /**
             The command whose verbose lines are read, run once for each number of source files.
             */
            const command = `node ${cliPath} -v -s "${srcDir}/**" -o "${outDir}/**" -- ${writeMarkerCmd(markerPath,)}`;

            touch({ path: join(srcDir, 'a.ts',), },);
            const one = await execAsync(command,);
            expect(one.stderr,).toContain('matched 1 file\n',);

            touch({ path: join(srcDir, 'b.ts',), },);
            const two = await execAsync(command,);
            expect(two.stderr,).toContain('matched 2 files\n',);

            teardown(fixtures,);
          },
        },),
        it({
          name: 'verbose flag logs up-to-date message when skipping',
          fn: async () => {
            const fixtures = setup();
            const { cliPath, srcDir, outDir, markerPath, } = fixtures;

            touch({ path: join(srcDir, 'a.ts',), ageMs: 5_000, },);
            touch({ path: join(outDir, 'a.js',), },);

            const { stderr, } = await execAsync(
              `node ${cliPath} -v -s "${srcDir}/**" -o "${outDir}/**" -- ${
                writeMarkerCmd(markerPath,)
              }`,
            );

            expect(stderr,).toContain('fresh',);

            teardown(fixtures,);
          },
        },),
        it({
          name: 'accepts multiple --sources globs',
          fn: async () => {
            const fixtures = setup();
            const { cliPath, testDir, srcDir, outDir, markerPath, } = fixtures;

            const libDir = join(testDir, 'lib',);
            mkdirSync(libDir, { recursive: true, },);
            touch({ path: join(srcDir, 'a.ts',), },);
            touch({ path: join(libDir, 'b.ts',), },);

            await execAsync(
              `node ${cliPath} -s "${srcDir}/**" -s "${libDir}/**" -o "${outDir}/**" -- ${
                writeMarkerCmd(markerPath,)
              }`,
            );

            expect(existsSync(markerPath,),).toBe(true,);

            teardown(fixtures,);
          },
        },),
        it({
          name: 'accepts multiple --outputs globs',
          fn: async () => {
            const fixtures = setup();
            const { cliPath, testDir, srcDir, outDir, markerPath, } = fixtures;

            const dist2Dir = join(testDir, 'dist2',);
            mkdirSync(dist2Dir, { recursive: true, },);
            touch({ path: join(srcDir, 'a.ts',), ageMs: 5_000, },);
            touch({ path: join(outDir, 'a.js',), },);
            touch({ path: join(dist2Dir, 'b.js',), },);

            await execAsync(
              `node ${cliPath} -s "${srcDir}/**" -o "${outDir}/**" -o "${dist2Dir}/**" -- ${
                writeMarkerCmd(markerPath,)
              }`,
            );

            expect(existsSync(markerPath,),).toBe(false,);

            teardown(fixtures,);
          },
        },),
        it({
          name: 'runs when source files exist but no output files match',
          fn: async () => {
            const fixtures = setup();
            const { cliPath, srcDir, outDir, markerPath, } = fixtures;

            touch({ path: join(srcDir, 'a.ts',), },);

            await execAsync(
              `node ${cliPath} -s "${srcDir}/**" -o "${outDir}/**" -- ${
                writeMarkerCmd(markerPath,)
              }`,
            );

            expect(existsSync(markerPath,),).toBe(true,);

            teardown(fixtures,);
          },
        },),
        it({
          name: 'skips when source glob matches nothing and output files exist',
          fn: async () => {
            const fixtures = setup();
            const { cliPath, srcDir, outDir, markerPath, } = fixtures;

            // Empty source glob → no timestamps → sourceTime = -Infinity → fresh
            // Use srcDir (exists) with a non-matching extension to avoid ENOENT on missing dirs
            touch({ path: join(outDir, 'a.js',), },);

            await execAsync(
              `node ${cliPath} -s "${srcDir}/**/*.xyz" -o "${outDir}/**" -- ${
                writeMarkerCmd(markerPath,)
              }`,
            );

            expect(existsSync(markerPath,),).toBe(false,);

            teardown(fixtures,);
          },
        },),
        it({
          name: 'treats a missing literal source path as contributing no timestamps',
          fn: async () => {
            const fixtures = setup();
            const { cliPath, testDir, outDir, markerPath, } = fixtures;
            const missingPath = join(testDir, 'missing.ts',);

            touch({ path: join(outDir, 'a.js',), },);

            await execAsync(
              `node ${cliPath} -s "${missingPath}" -o "${outDir}/**" -- ${
                writeMarkerCmd(markerPath,)
              }`,
            );

            expect(existsSync(markerPath,),).toBe(false,);

            teardown(fixtures,);
          },
        },),
      ],
    },),
    describe({
      name: 'task-depends sh: output with Infinity/-Infinity',
      children: [
        it({
          name: 'runs command when sh: output returns -Infinity (missing)',
          fn: async () => {
            const fixtures = setup();
            const { cliPath, markerPath, } = fixtures;

            await execAsync(
              `node ${cliPath} -s "sh:echo Infinity" -o "sh:echo -Infinity" -- ${
                writeMarkerCmd(markerPath,)
              }`,
            );

            expect(existsSync(markerPath,),).toBe(true,);

            teardown(fixtures,);
          },
        },),
        it({
          name: 'skips command when sh: output returns Infinity (exists)',
          fn: async () => {
            const fixtures = setup();
            const { cliPath, markerPath, } = fixtures;

            await execAsync(
              `node ${cliPath} -s "sh:echo -Infinity" -o "sh:echo Infinity" -- ${
                writeMarkerCmd(markerPath,)
              }`,
            );

            expect(existsSync(markerPath,),).toBe(false,);

            teardown(fixtures,);
          },
        },),
        it({
          name: 'newest strategy hides -Infinity when mixed with Infinity',
          fn: async () => {
            const fixtures = setup();
            const { cliPath, markerPath, } = fixtures;

            // With default newest: Math.max(Infinity, -Infinity) = Infinity → fresh
            await execAsync(
              `node ${cliPath} -s "sh:echo -Infinity" -o "sh:echo Infinity" -o "sh:echo -Infinity" -- ${
                writeMarkerCmd(markerPath,)
              }`,
            );

            expect(existsSync(markerPath,),).toBe(false,);

            teardown(fixtures,);
          },
        },),
        it({
          name: 'oldest strategy catches -Infinity in mixed outputs',
          fn: async () => {
            const fixtures = setup();
            const { cliPath, markerPath, } = fixtures;

            // With oldest: Math.min(Infinity, -Infinity) = -Infinity → stale
            await execAsync(
              `node ${cliPath} -s "sh:echo 0" --output-time-strategy oldest -o "sh:echo Infinity" -o "sh:echo -Infinity" -- ${
                writeMarkerCmd(markerPath,)
              }`,
            );

            expect(existsSync(markerPath,),).toBe(true,);

            teardown(fixtures,);
          },
        },),
        it({
          name: 'skips when all sh: outputs return Infinity',
          fn: async () => {
            const fixtures = setup();
            const { cliPath, markerPath, } = fixtures;

            await execAsync(
              `node ${cliPath} -s "sh:echo -Infinity" -o "sh:echo Infinity" -o "sh:echo Infinity" -- ${
                writeMarkerCmd(markerPath,)
              }`,
            );

            expect(existsSync(markerPath,),).toBe(false,);

            teardown(fixtures,);
          },
        },),
        it({
          name: 'verbose flag logs resolved timestamp',
          fn: async () => {
            const fixtures = setup();
            const { cliPath, markerPath, } = fixtures;

            const { stderr, } = await execAsync(
              `node ${cliPath} -v -s "sh:echo Infinity" -o "sh:echo -Infinity" -- ${
                writeMarkerCmd(markerPath,)
              }`,
            );

            expect(stderr,).toContain('Infinity',);
            expect(stderr,).toContain('-Infinity',);

            teardown(fixtures,);
          },
        },),
      ],
    },),
    describe({
      name: 'task-depends sh: source with Infinity/-Infinity',
      children: [
        it({
          name: 'runs when sh: source returns Infinity (dirty)',
          fn: async () => {
            const fixtures = setup();
            const { cliPath, outDir, markerPath, } = fixtures;

            touch({ path: join(outDir, 'a.js',), },);

            await execAsync(
              `node ${cliPath} -s "sh:echo Infinity" -o "${outDir}/**" -- ${
                writeMarkerCmd(markerPath,)
              }`,
            );

            expect(existsSync(markerPath,),).toBe(true,);

            teardown(fixtures,);
          },
        },),
        it({
          name: 'skips when sh: source returns -Infinity (clean)',
          fn: async () => {
            const fixtures = setup();
            const { cliPath, outDir, markerPath, } = fixtures;

            touch({ path: join(outDir, 'a.js',), },);

            await execAsync(
              `node ${cliPath} -s "sh:echo -Infinity" -o "${outDir}/**" -- ${
                writeMarkerCmd(markerPath,)
              }`,
            );

            expect(existsSync(markerPath,),).toBe(false,);

            teardown(fixtures,);
          },
        },),
      ],
    },),
    describe({
      name: 'task-depends sh: timestamp output',
      children: [
        it({
          name: 'uses unix epoch seconds from sh: command stdout',
          fn: async () => {
            const fixtures = setup();
            const { cliPath, outDir, markerPath, } = fixtures;

            // Source returns a timestamp far in the future (year 2040)
            // Output files are from now; source is newer → stale
            touch({ path: join(outDir, 'a.js',), },);

            await execAsync(
              `node ${cliPath} -s "sh:echo 2208988800" -o "${outDir}/**" -- ${
                writeMarkerCmd(markerPath,)
              }`,
            );

            expect(existsSync(markerPath,),).toBe(true,);

            teardown(fixtures,);
          },
        },),
        it({
          name: 'uses unix epoch milliseconds from sh: command stdout',
          fn: async () => {
            const fixtures = setup();
            const { cliPath, outDir, markerPath, } = fixtures;

            // Source returns a timestamp far in the future (year 2040, in ms)
            touch({ path: join(outDir, 'a.js',), },);

            await execAsync(
              `node ${cliPath} -s "sh:echo 2208988800000" -o "${outDir}/**" -- ${
                writeMarkerCmd(markerPath,)
              }`,
            );

            expect(existsSync(markerPath,),).toBe(true,);

            teardown(fixtures,);
          },
        },),
        it({
          name: 'uses ISO 8601 date from sh: command stdout',
          fn: async () => {
            const fixtures = setup();
            const { cliPath, outDir, markerPath, } = fixtures;

            // Source returns a date far in the future
            touch({ path: join(outDir, 'a.js',), },);

            await execAsync(
              `node ${cliPath} -s "sh:echo 2040-01-01T00:00:00Z" -o "${outDir}/**" -- ${
                writeMarkerCmd(markerPath,)
              }`,
            );

            expect(existsSync(markerPath,),).toBe(true,);

            teardown(fixtures,);
          },
        },),
        it({
          name: 'skips when sh: timestamp is older than outputs',
          fn: async () => {
            const fixtures = setup();
            const { cliPath, outDir, markerPath, } = fixtures;

            // Source returns a very old timestamp (year 2000)
            touch({ path: join(outDir, 'a.js',), },);

            await execAsync(
              `node ${cliPath} -s "sh:echo 946684800" -o "${outDir}/**" -- ${
                writeMarkerCmd(markerPath,)
              }`,
            );

            expect(existsSync(markerPath,),).toBe(false,);

            teardown(fixtures,);
          },
        },),
        it({
          name: 'uses timestamp from sh: output command',
          fn: async () => {
            const fixtures = setup();
            const { cliPath, srcDir, markerPath, } = fixtures;

            // Output returns a very old timestamp → older than sources → stale
            touch({ path: join(srcDir, 'a.ts',), },);

            await execAsync(
              `node ${cliPath} -s "${srcDir}/**" -o "sh:echo 946684800" -- ${
                writeMarkerCmd(markerPath,)
              }`,
            );

            expect(existsSync(markerPath,),).toBe(true,);

            teardown(fixtures,);
          },
        },),
      ],
    },),
    describe({
      name: 'task-depends sh: command errors',
      children: [
        it({
          name: 'throws when sh: command fails with non-zero exit',
          fn: async () => {
            const fixtures = setup();
            const { cliPath, outDir, markerPath, } = fixtures;

            await expect(
              execAsync(
                `node ${cliPath} -s "sh:exit 1" -o "${outDir}/**" -- ${
                  writeMarkerCmd(markerPath,)
                }`,
              ),
            )
              .rejects
              .toThrow();

            teardown(fixtures,);
          },
        },),
        it({
          name: 'throws when sh: command returns unparseable output',
          fn: async () => {
            const fixtures = setup();
            const { cliPath, markerPath, } = fixtures;

            await expect(
              execAsync(
                `node ${cliPath} -o "sh:echo hello" -- ${writeMarkerCmd(markerPath,)}`,
              ),
            )
              .rejects
              .toThrow();

            teardown(fixtures,);
          },
        },),
        it({
          name: 'throws when sh: command returns empty output',
          fn: async () => {
            const fixtures = setup();
            const { cliPath, markerPath, } = fixtures;

            await expect(
              execAsync(
                `node ${cliPath} -o "sh:echo" -- ${writeMarkerCmd(markerPath,)}`,
              ),
            )
              .rejects
              .toThrow();

            teardown(fixtures,);
          },
        },),
      ],
    },),
    describe({
      name: 'task-depends time strategies',
      children: [
        it({
          name: 'source-time-strategy oldest uses minimum source timestamp',
          fn: async () => {
            const fixtures = setup();
            const { cliPath, outDir, markerPath, } = fixtures;

            // Two sources: one very old (epoch), one very new (now)
            // With oldest: min picks the old one → old > new output → false → fresh
            touch({ path: join(outDir, 'a.js',), },);

            await execAsync(
              `node ${cliPath} --source-time-strategy oldest -s "sh:echo 946684800" -s "sh:echo 2208988800" -o "${outDir}/**" -- ${
                writeMarkerCmd(markerPath,)
              }`,
            );

            expect(existsSync(markerPath,),).toBe(false,);

            teardown(fixtures,);
          },
        },),
        it({
          name: 'source-time-strategy newest uses maximum source timestamp',
          fn: async () => {
            const fixtures = setup();
            const { cliPath, outDir, markerPath, } = fixtures;

            // Same sources as above, but with newest: max picks the new one → new > output → stale
            touch({ path: join(outDir, 'a.js',), },);

            await execAsync(
              `node ${cliPath} --source-time-strategy newest -s "sh:echo 946684800" -s "sh:echo 2208988800" -o "${outDir}/**" -- ${
                writeMarkerCmd(markerPath,)
              }`,
            );

            expect(existsSync(markerPath,),).toBe(true,);

            teardown(fixtures,);
          },
        },),
        it({
          name: 'output-time-strategy oldest catches missing output in mixed list',
          fn: async () => {
            const fixtures = setup();
            const { cliPath, srcDir, outDir, markerPath, } = fixtures;

            // File output exists (fresh) + sh: output is -Infinity (missing)
            // With oldest: min picks -Infinity → source > -Infinity → stale
            touch({ path: join(srcDir, 'a.ts',), },);
            touch({ path: join(outDir, 'a.js',), },);

            await execAsync(
              `node ${cliPath} --output-time-strategy oldest -s "${srcDir}/**" -o "${outDir}/**" -o "sh:echo -Infinity" -- ${
                writeMarkerCmd(markerPath,)
              }`,
            );

            expect(existsSync(markerPath,),).toBe(true,);

            teardown(fixtures,);
          },
        },),
        it({
          name: 'output-time-strategy newest hides missing output in mixed list',
          fn: async () => {
            const fixtures = setup();
            const { cliPath, srcDir, outDir, markerPath, } = fixtures;

            // Same setup but with newest: max picks the real mtime → source (old) < output → fresh
            touch({ path: join(srcDir, 'a.ts',), ageMs: 5_000, },);
            touch({ path: join(outDir, 'a.js',), },);

            await execAsync(
              `node ${cliPath} --output-time-strategy newest -s "${srcDir}/**" -o "${outDir}/**" -o "sh:echo -Infinity" -- ${
                writeMarkerCmd(markerPath,)
              }`,
            );

            expect(existsSync(markerPath,),).toBe(false,);

            teardown(fixtures,);
          },
        },),
        it({
          name: 'rejects invalid strategy value',
          fn: async () => {
            const fixtures = setup();
            const { cliPath, srcDir, outDir, } = fixtures;

            await expect(
              execAsync(
                `node ${cliPath} --source-time-strategy invalid -s "${srcDir}/**" -o "${outDir}/**" -- echo test`,
              ),
            )
              .rejects
              .toThrow();

            teardown(fixtures,);
          },
        },),
        it({
          name: 'sh: strategy receives timestamps via stdin and returns aggregated value',
          fn: async () => {
            const fixtures = setup();
            const { cliPath, outDir, markerPath, } = fixtures;

            // Custom strategy using sort -n | head -1 (minimum, like oldest)
            // Two sources: year 2000 (946684800s) and year 2040 (2208988800s)
            // Strategy receives parsed ms values, picks minimum (year 2000) → older than output → fresh
            touch({ path: join(outDir, 'a.js',), },);

            await execAsync(
              `node ${cliPath} --source-time-strategy "sh:sort -n | head -1" -s "sh:echo 946684800" -s "sh:echo 2208988800" -o "${outDir}/**" -- ${
                writeMarkerCmd(markerPath,)
              }`,
            );

            expect(existsSync(markerPath,),).toBe(false,);

            teardown(fixtures,);
          },
        },),
        it({
          name: 'sh: strategy can use sort -rn for maximum (newest)',
          fn: async () => {
            const fixtures = setup();
            const { cliPath, outDir, markerPath, } = fixtures;

            // Custom strategy using sort -rn | head -1 (maximum, like newest)
            // Max picks year 2040 → newer than output → stale
            touch({ path: join(outDir, 'a.js',), },);

            await execAsync(
              `node ${cliPath} --source-time-strategy "sh:sort -rn | head -1" -s "sh:echo 946684800" -s "sh:echo 2208988800" -o "${outDir}/**" -- ${
                writeMarkerCmd(markerPath,)
              }`,
            );

            expect(existsSync(markerPath,),).toBe(true,);

            teardown(fixtures,);
          },
        },),
        it({
          name: 'accepts sh: prefix for output-time-strategy',
          fn: async () => {
            const fixtures = setup();
            const { cliPath, srcDir, markerPath, } = fixtures;

            // Custom output strategy: sort -n picks minimum → -Infinity dominates → stale
            touch({ path: join(srcDir, 'a.ts',), },);

            await execAsync(
              `node ${cliPath} --output-time-strategy "sh:sort -n | head -1" -s "${srcDir}/**" -o "sh:echo Infinity" -o "sh:echo -Infinity" -- ${
                writeMarkerCmd(markerPath,)
              }`,
            );

            expect(existsSync(markerPath,),).toBe(true,);

            teardown(fixtures,);
          },
        },),
        it({
          name: 'rejects a sh: strategy that exits zero with empty stdout',
          fn: async () => {
            const fixtures = setup();
            const { cliPath, outDir, markerPath, } = fixtures;

            touch({ path: join(outDir, 'a.js',), },);

            const stderr = await stderrOfFailure(
              `node ${cliPath} --source-time-strategy "sh:true" -s "sh:echo 2208988800" -o "${outDir}/**" -- ${
                writeMarkerCmd(markerPath,)
              }`,
            );

            expect(stderr,).toContain('returned unparseable output',);
            expect(existsSync(markerPath,),).toBe(false,);

            teardown(fixtures,);
          },
        },),
      ],
    },),
    describe({
      name: 'task-depends no sources behavior',
      children: [
        it({
          name: 'skips when no -s flags and output returns Infinity',
          fn: async () => {
            const fixtures = setup();
            const { cliPath, markerPath, } = fixtures;

            // No sources → sourceTime = -Infinity → -Infinity > Infinity → false → fresh
            await execAsync(
              `node ${cliPath} -o "sh:echo Infinity" -- ${writeMarkerCmd(markerPath,)}`,
            );

            expect(existsSync(markerPath,),).toBe(false,);

            teardown(fixtures,);
          },
        },),
        it({
          name: 'skips when no -s flags and output returns -Infinity',
          fn: async () => {
            const fixtures = setup();
            const { cliPath, markerPath, } = fixtures;

            // No sources → sourceTime = -Infinity → -Infinity > -Infinity → false → fresh
            await execAsync(
              `node ${cliPath} -o "sh:echo -Infinity" -- ${writeMarkerCmd(markerPath,)}`,
            );

            expect(existsSync(markerPath,),).toBe(false,);

            teardown(fixtures,);
          },
        },),
        it({
          name: 'runs with explicit Infinity source and -Infinity output',
          fn: async () => {
            const fixtures = setup();
            const { cliPath, markerPath, } = fixtures;

            // Explicit "always dirty" source pattern for gate checks
            await execAsync(
              `node ${cliPath} -s "sh:echo Infinity" -o "sh:echo -Infinity" -- ${
                writeMarkerCmd(markerPath,)
              }`,
            );

            expect(existsSync(markerPath,),).toBe(true,);

            teardown(fixtures,);
          },
        },),
      ],
    },),
    describe({
      name: 'task-depends combined file and sh: checks',
      children: [
        it({
          name: 'skips when file sources are newer and sh: output is Infinity',
          fn: async () => {
            const fixtures = setup();
            const { cliPath, srcDir, markerPath, } = fixtures;

            // Source is now, output sh: returns Infinity → source_mtime > Infinity → false → fresh
            // This is correct: Infinity means "output exists and is infinitely fresh"
            touch({ path: join(srcDir, 'a.ts',), },);

            await execAsync(
              `node ${cliPath} -s "${srcDir}/**" -o "sh:echo Infinity" -- ${
                writeMarkerCmd(markerPath,)
              }`,
            );

            expect(existsSync(markerPath,),).toBe(false,);

            teardown(fixtures,);
          },
        },),
        it({
          name: 'runs when file sources are newer and sh: output returns old timestamp',
          fn: async () => {
            const fixtures = setup();
            const { cliPath, srcDir, markerPath, } = fixtures;

            touch({ path: join(srcDir, 'a.ts',), },);

            await execAsync(
              `node ${cliPath} -s "${srcDir}/**" -o "sh:echo 946684800" -- ${
                writeMarkerCmd(markerPath,)
              }`,
            );

            expect(existsSync(markerPath,),).toBe(true,);

            teardown(fixtures,);
          },
        },),
        it({
          name: 'skips when both file and sh: checks are fresh',
          fn: async () => {
            const fixtures = setup();
            const { cliPath, srcDir, outDir, markerPath, } = fixtures;

            touch({ path: join(srcDir, 'a.ts',), ageMs: 5_000, },);
            touch({ path: join(outDir, 'a.js',), },);

            await execAsync(
              `node ${cliPath} -s "${srcDir}/**" -o "${outDir}/**" -o "sh:echo Infinity" -- ${
                writeMarkerCmd(markerPath,)
              }`,
            );

            expect(existsSync(markerPath,),).toBe(false,);

            teardown(fixtures,);
          },
        },),
      ],
    },),
    describe({
      name: 'task-depends output collapsing',
      children: [
        it({
          name: 'hides stdout on successful command execution',
          fn: async () => {
            const fixtures = setup();
            const { cliPath, srcDir, outDir, } = fixtures;

            touch({ path: join(srcDir, 'a.ts',), },);

            const { stdout, } = await execAsync(
              `node ${cliPath} -s "${srcDir}/**" -o "${outDir}/**" -- echo HIDDEN_OUTPUT`,
            );

            expect(stdout,).not.toContain('HIDDEN_OUTPUT',);

            teardown(fixtures,);
          },
        },),
        it({
          name: 'shows stdout on failed command execution',
          fn: async () => {
            const fixtures = setup();
            const { cliPath, srcDir, outDir, } = fixtures;

            touch({ path: join(srcDir, 'a.ts',), },);

            try {
              await execAsync(
                `node ${cliPath} -s "${srcDir}/**" -o "${outDir}/**" -- node -e "console.log('VISIBLE_OUTPUT'); process.exit(1)"`,
              );
              expect(true,).toBe(false,);
            }
            catch (error) {
              const execError = error as { stdout: string; stderr: string; };
              expect(execError.stdout,).toContain('VISIBLE_OUTPUT',);
            }

            teardown(fixtures,);
          },
        },),
        it({
          name: 'shows stderr on failed command execution',
          fn: async () => {
            const fixtures = setup();
            const { cliPath, srcDir, outDir, } = fixtures;

            touch({ path: join(srcDir, 'a.ts',), },);

            try {
              await execAsync(
                `node ${cliPath} -s "${srcDir}/**" -o "${outDir}/**" -- node -e "console.error('ERROR_OUTPUT'); process.exit(1)"`,
              );
              expect(true,).toBe(false,);
            }
            catch (error) {
              const execError = error as { stdout: string; stderr: string; };
              expect(execError.stderr,).toContain('ERROR_OUTPUT',);
            }

            teardown(fixtures,);
          },
        },),
      ],
    },),
    describe({
      name: 'task-depends error handling',
      children: [
        it({
          name: 'propagates command failure exit code',
          fn: async () => {
            const fixtures = setup();
            const { cliPath, srcDir, outDir, } = fixtures;

            touch({ path: join(srcDir, 'a.ts',), },);

            await expect(
              execAsync(
                `node ${cliPath} -s "${srcDir}/**" -o "${outDir}/**" -- node -e "process.exit(42)"`,
              ),
            )
              .rejects
              .toThrow();

            teardown(fixtures,);
          },
        },),
        it({
          name: 'allowFailure flag suppresses command failure',
          fn: async () => {
            const fixtures = setup();
            const { cliPath, srcDir, outDir, } = fixtures;

            touch({ path: join(srcDir, 'a.ts',), },);

            const result = await execAsync(
              `node ${cliPath} -a -s "${srcDir}/**" -o "${outDir}/**" -- node -e "process.exit(1)"`,
            );

            expect(result,).toBeDefined();

            teardown(fixtures,);
          },
        },),
        it({
          name: 'fails when no -o provided',
          fn: async () => {
            const fixtures = setup();
            const { cliPath, srcDir, } = fixtures;

            await expect(
              execAsync(`node ${cliPath} -s "${srcDir}/**" -- echo test`,),
            )
              .rejects
              .toThrow();

            teardown(fixtures,);
          },
        },),
        it({
          name: 'fails when no command provided',
          fn: async () => {
            const fixtures = setup();
            const { cliPath, srcDir, outDir, } = fixtures;

            await expect(
              execAsync(`node ${cliPath} -s "${srcDir}/**" -o "${outDir}/**"`,),
            )
              .rejects
              .toThrow();

            teardown(fixtures,);
          },
        },),
      ],
    },),
    describe({
      name: 'task-depends bounded waits',
      children: [
        it({
          name: 'ends a sh: source item that outlives --query-timeout-seconds and names the bound',
          timeout: BOUNDED_WAIT_TEST_TIMEOUT_MS,
          fn: async () => {
            const fixtures = setup();
            const { cliPath, outDir, markerPath, } = fixtures;

            const stderr = await stderrOfFailure(
              `node ${cliPath} --query-timeout-seconds ${CLI_BOUND_SECONDS} -s "sh:exec sleep ${STUCK_CHILD_SLEEP_SECONDS}" -o "${outDir}/**" -- ${
                writeMarkerCmd(markerPath,)
              }`,
            );

            expect(stderr,).toContain(`timed out after ${CLI_BOUND_SECONDS} seconds`,);
            expect(existsSync(markerPath,),).toBe(false,);

            teardown(fixtures,);
          },
        },),
        it({
          name: 'ends a sh: time strategy that outlives --query-timeout-seconds and names the bound',
          timeout: BOUNDED_WAIT_TEST_TIMEOUT_MS,
          fn: async () => {
            const fixtures = setup();
            const { cliPath, outDir, markerPath, } = fixtures;

            const stderr = await stderrOfFailure(
              `node ${cliPath} --query-timeout-seconds ${CLI_BOUND_SECONDS} --source-time-strategy "sh:exec sleep ${STUCK_CHILD_SLEEP_SECONDS}" -s "sh:echo 1" -s "sh:echo 2" -o "${outDir}/**" -- ${
                writeMarkerCmd(markerPath,)
              }`,
            );

            expect(stderr,).toContain(`timed out after ${CLI_BOUND_SECONDS} seconds`,);
            expect(existsSync(markerPath,),).toBe(false,);

            teardown(fixtures,);
          },
        },),
        it({
          name: 'ends a command that outlives --command-timeout-seconds and names the bound',
          timeout: BOUNDED_WAIT_TEST_TIMEOUT_MS,
          fn: async () => {
            const fixtures = setup();
            const { cliPath, } = fixtures;

            const stderr = await stderrOfFailure(
              `node ${cliPath} --command-timeout-seconds ${CLI_BOUND_SECONDS} -s "sh:echo Infinity" -o "sh:echo -Infinity" -- sleep ${STUCK_CHILD_SLEEP_SECONDS}`,
            );

            expect(stderr,).toContain(`timed out after ${CLI_BOUND_SECONDS} seconds`,);

            teardown(fixtures,);
          },
        },),
        it({
          name: 'leaves no pipeline member of a timed-out sh: source item running',
          timeout: BOUNDED_WAIT_TEST_TIMEOUT_MS,
          fn: async () => {
            const fixtures = setup();
            const { cliPath, outDir, } = fixtures;
            // A fresh fraction makes the argument unique to this run, so no other process on the host can match it.
            const pipelineSleep = `${STUCK_CHILD_SLEEP_SECONDS + 1}.${Math.floor(Math.random() * RANDOM_SUFFIX_RANGE,)}`;

            await stderrOfFailure(
              `node ${cliPath} --query-timeout-seconds ${CLI_BOUND_SECONDS} -s "sh:sleep ${pipelineSleep} | cat" -o "${outDir}/**" -- true`,
            );
            const leftover = await waitUntilNoSleepPidsWithArgument({
              seconds: pipelineSleep,
              waitMs: PIPELINE_GONE_WAIT_MS,
            },);
            for (const pid of leftover)
              process.kill(pid, 'SIGKILL',);
            if (leftover.length > 0)
              throw new Error(`sleep ${pipelineSleep} was still running after ${String(PIPELINE_GONE_WAIT_MS)} ms: pids ${leftover.join(', ')}`,);

            expect(leftover,).toEqual([],);

            teardown(fixtures,);
          },
        },),
        it({
          name: 'leaves no pipeline member of a timed-out command running',
          timeout: BOUNDED_WAIT_TEST_TIMEOUT_MS,
          fn: async () => {
            const fixtures = setup();
            const { cliPath, } = fixtures;
            const pipelineSleep = `${STUCK_CHILD_SLEEP_SECONDS + 1}.${Math.floor(Math.random() * RANDOM_SUFFIX_RANGE,)}`;

            await stderrOfFailure(
              `node ${cliPath} --command-timeout-seconds ${CLI_BOUND_SECONDS} -s "sh:echo Infinity" -o "sh:echo -Infinity" -- sh -c "sleep ${pipelineSleep} | cat"`,
            );
            const leftover = await waitUntilNoSleepPidsWithArgument({
              seconds: pipelineSleep,
              waitMs: PIPELINE_GONE_WAIT_MS,
            },);
            for (const pid of leftover)
              process.kill(pid, 'SIGKILL',);
            if (leftover.length > 0)
              throw new Error(`sleep ${pipelineSleep} was still running after ${String(PIPELINE_GONE_WAIT_MS)} ms: pids ${leftover.join(', ')}`,);

            expect(leftover,).toEqual([],);

            teardown(fixtures,);
          },
        },),
        it({
          name: 'ends the command and its pipeline when task-depends itself is told to stop',
          timeout: BOUNDED_WAIT_TEST_TIMEOUT_MS,
          fn: async () => {
            const fixtures = setup();
            const { cliPath, } = fixtures;
            const pipelineSleep = `${STUCK_CHILD_SLEEP_SECONDS + 1}.${Math.floor(Math.random() * RANDOM_SUFFIX_RANGE,)}`;
            /**
             The CLI, running a pipeline that would outlive the test.
             */
            const running = spawn(
              'node',
              [
                cliPath,
                '-s',
                'sh:echo Infinity',
                '-o',
                'sh:echo -Infinity',
                '--',
                'sh',
                '-c',
                `sleep ${pipelineSleep} | cat`,
              ],
            );
            const cli = await running.nodeChildProcess;
            // The pipeline appears when the machine gets to it, among dozens of programs this file starts at once: the look
            // ends with the pipeline, with a CLI that ended without one, or with the time the harness gives the test.
            for await (const _tick of everyMs(SLEEP_APPEARS_POLL_MS,)) {
              if ((sleepPidsWithArgument(pipelineSleep,).length > 0) || (cli.exitCode !== null))
                break;
            }
            const startedBeforeStop = sleepPidsWithArgument(pipelineSleep,);
            cli.kill('SIGTERM',);
            // The CLI was stopped on purpose, so its outcome is not the point; only what it left behind matters.
            await Promise.allSettled([running,],);
            const leftover = await waitUntilNoSleepPidsWithArgument({
              seconds: pipelineSleep,
              waitMs: PIPELINE_GONE_WAIT_MS,
            },);
            for (const pid of leftover)
              process.kill(pid, 'SIGKILL',);
            if (leftover.length > 0)
              throw new Error(`sleep ${pipelineSleep} was still running after ${String(PIPELINE_GONE_WAIT_MS)} ms: pids ${leftover.join(', ')}`,);

            expect(startedBeforeStop.length,).toBeGreaterThan(0,);
            expect(leftover,).toEqual([],);

            teardown(fixtures,);
          },
        },),
        it({
          name: 'ends the command and its pipeline when stopped before its spawn returns',
          timeout: BOUNDED_WAIT_TEST_TIMEOUT_MS,
          fn: async () => {
            const fixtures = setup();
            const { cliPath, testDir, } = fixtures;
            const pipelineSleep = `${STUCK_CHILD_SLEEP_SECONDS + 1}.${Math.floor(Math.random() * RANDOM_SUFFIX_RANGE,)}`;
            const spawnedMark = join(testDir, 'spawned.marker',);
            const resumeMark = join(testDir, 'resume.marker',);
            const preloadPath = join(testDir, 'pause-after-spawn.cjs',);
            writeFileSync(preloadPath, `const childProcess = require('node:child_process');
const fs = require('node:fs');
const originalSpawn = childProcess.spawn;
childProcess.spawn = function pauseAfterSpawn(file, args) {
  const child = originalSpawn.apply(this, arguments);
  if ((file === 'sh') && Array.isArray(args) && (args[0] === '-c') && process.env.TASK_DEPENDS_STOP_TEST_MARK) {
    fs.writeFileSync(process.env.TASK_DEPENDS_STOP_TEST_MARK, String(child.pid));
    const sleeper = new Int32Array(new SharedArrayBuffer(4));
    while (!fs.existsSync(process.env.TASK_DEPENDS_STOP_TEST_GO ?? ''))
      Atomics.wait(sleeper, 0, 0, 5);
  }
  return child;
};
require('node:module').syncBuiltinESMExports();
`,);
            /**
             The CLI, paused inside its spawn call with the pipeline already started and before its guard attaches.
             */
            const running = spawn(
              'node',
              [
                cliPath,
                '-s',
                'sh:echo Infinity',
                '-o',
                'sh:echo -Infinity',
                '--',
                'sh',
                '-c',
                `sleep ${pipelineSleep} | cat`,
              ],
              {
                env: {
                  ...process.env,
                  NODE_OPTIONS: `${process.env.NODE_OPTIONS ?? ''} --require ${preloadPath}`.trim(),
                  TASK_DEPENDS_STOP_TEST_MARK: spawnedMark,
                  TASK_DEPENDS_STOP_TEST_GO: resumeMark,
                },
              },
            );
            const cli = await running.nodeChildProcess;
            for await (const _tick of everyMs(SLEEP_APPEARS_POLL_MS,)) {
              if ((existsSync(spawnedMark,)
                && (sleepPidsWithArgument(pipelineSleep,).length > 0))
                || (cli.exitCode !== null))
                break;
            }
            const startedBeforeStop = sleepPidsWithArgument(pipelineSleep,);
            cli.kill('SIGTERM',);
            await delay(STOP_BEFORE_SPAWN_PAUSE_MS,);
            writeFileSync(resumeMark, '',);
            await Promise.allSettled([running,],);
            const leftover = await waitUntilNoSleepPidsWithArgument({
              seconds: pipelineSleep,
              waitMs: PIPELINE_GONE_WAIT_MS,
            },);
            for (const pid of leftover)
              process.kill(pid, 'SIGKILL',);
            if (leftover.length > 0)
              throw new Error(`sleep ${pipelineSleep} was still running after ${String(PIPELINE_GONE_WAIT_MS)} ms: pids ${leftover.join(', ')}`,);

            expect(startedBeforeStop.length,).toBeGreaterThan(0,);
            expect(leftover,).toEqual([],);

            teardown(fixtures,);
          },
        },),
        it({
          name: 'still reports a pipeline that ignores the stop signal as left over',
          timeout: BOUNDED_WAIT_TEST_TIMEOUT_MS,
          fn: async () => {
            const pipelineSleep = `${STUCK_CHILD_SLEEP_SECONDS + 1}.${Math.floor(Math.random() * RANDOM_SUFFIX_RANGE,)}`;
            /**
             A detached pipeline whose members inherit an ignored SIGTERM, so only SIGKILL ends it.
             */
            const running = spawn(
              'sh',
              [
                '-c',
                `trap '' TERM; sleep ${pipelineSleep} | cat`,
              ],
              { detached: true, },
            );
            const child = await running.nodeChildProcess;
            const processGroupId = child.pid;
            if (processGroupId === undefined)
              throw new Error('the control pipeline did not report a process id',);
            for await (const _tick of everyMs(SLEEP_APPEARS_POLL_MS,)) {
              if ((sleepPidsWithArgument(pipelineSleep,).length > 0) || (child.exitCode !== null))
                break;
            }
            process.kill(-processGroupId, 'SIGTERM',);
            const leftover = await waitUntilNoSleepPidsWithArgument({
              seconds: pipelineSleep,
              waitMs: SIGNAL_IGNORING_CONTROL_WAIT_MS,
            },);
            // The group holds the shell and every member of the pipeline. A second kill of a member by its own id
            // met a process already gone and turned a run red.
            process.kill(-processGroupId, 'SIGKILL',);
            await Promise.allSettled([running,],);

            expect(leftover.length,).toBeGreaterThan(0,);
          },
        },),
        it({
          name: 'lets a command that finishes inside --command-timeout-seconds succeed',
          timeout: BOUNDED_WAIT_TEST_TIMEOUT_MS,
          fn: async () => {
            const fixtures = setup();
            const { cliPath, markerPath, } = fixtures;

            await execAsync(
              `node ${cliPath} --command-timeout-seconds ${STUCK_CHILD_SLEEP_SECONDS} -s "sh:echo Infinity" -o "sh:echo -Infinity" -- ${
                writeMarkerCmd(markerPath,)
              }`,
            );

            expect(existsSync(markerPath,),).toBe(true,);

            teardown(fixtures,);
          },
        },),
      ],
    },),
  ],
},);
