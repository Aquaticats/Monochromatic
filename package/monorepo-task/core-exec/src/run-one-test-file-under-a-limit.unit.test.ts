/**
 Controls for the limit the unit test runner puts on each test file: a file that never ends is ended with everything it
 started and named, what an ended file left running holds nothing up, a runner that is ended takes what its files
 started with it, a file that holds a rented machine is left to end by itself, and a failed run loses no output.

 The program is started from its source, as each `BUILD` file starts it, in a repository made for the case.

 @module
 */

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import {
  mkdir,
  mkdtempDisposable,
  readFile,
  writeFile,
} from 'node:fs/promises';

import { join, } from 'node:path';
import { setTimeout as delay, } from 'node:timers/promises';
import { fileURLToPath, } from 'node:url';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

/**
 The program under test.
 */
const PROGRAM = fileURLToPath(new URL('root-unit-test-discovery.ts', import.meta.url,),);

/**
 The harness a fixture file imports, by its place in this repository because the fixture has no packages installed.
 */
const HARNESS = new URL('../../../test-harness/core/src/index.ts', import.meta.url,).href;

/**
 Variable that shortens the runner's limit for one file.
 */
const LIMIT_VARIABLE = 'MONOCHROMATIC_TEST_FILE_LIMIT_MILLISECONDS';

/**
 Variable that, made very large, leaves the runner one file at a time wherever this computer limits its processes.
 */
const FILE_TASKS_VARIABLE = 'MONOCHROMATIC_TEST_FILE_TASKS';

/**
 Pause between two looks for something a run is waited to do.
 */
const LOOK_INTERVAL_MILLISECONDS = 50;

/**
 Longest a whole run of the program, or a wait for a process to go, may take before the case gives up.
 */
const LAST_RESORT_MILLISECONDS = 120_000;

/**
 The first limit given to a run whose other files must end within it, and the longest one tried.
 */
const FIRST_LIMIT_MILLISECONDS = 5_000;
const LONGEST_LIMIT_MILLISECONDS = 40_000;

/**
 A test file of the fixture that runs one test.
 */
const ONE_TEST = [
  `import { describe, it } from '${HARNESS}';`,
  "await describe({ name: '', children: [it({ name: 'runs', fn: async () => {} })] });",
  '',
]
  .join('\n',);

/**
 A test file of the fixture that prints, starts a process of the given kind that keeps its output open, records its
 number, and then ends or does not.

 @param detached - whether that process leaves the file's group

 @param ends - whether the file ends by itself

 @returns the file's text
 */
function leavingAProcess({
  detached,
  ends,
}: {
  readonly detached: boolean;
  readonly ends: boolean;
},): string {
  return [
    "import { spawn } from 'node:child_process';",
    "import { writeFileSync } from 'node:fs';",
    `import { describe, it } from '${HARNESS}';`,
    "await describe({ name: '', children: [it({ name: 'starts a process', fn: async () => {",
    "  console.log('printed before the wait');",
    `  const child = spawn(process.execPath, ['--eval', 'setInterval(() => {}, 1000)'], { detached: ${String(detached,)}, stdio: ['ignore', 'inherit', 'inherit'] });`,
    "  writeFileSync('left-running.pid', String(child.pid));",
    '  child.unref();',
    `  if (!${String(ends,)}) await new Promise(() => { setInterval(() => {}, 1000); });`,
    '} })] });',
    '',
  ]
    .join('\n',);
}

/**
 What a fixture file recorded.

 @param path - file it writes to

 @returns the text, empty while the file does not stand
 */
async function recordedIn(path: string,): Promise<string> {
  try {
    return await readFile(path, 'utf8',);
  }
  catch (error) {
    if ((error as NodeJS.ErrnoException).code !== 'ENOENT') throw error;
    console.debug(`no fixture file has recorded a process: ${String(error,)}`,);
    return '';
  }
}

/**
 The last line a fixture file prints before it fails, after more text than a pipe holds.
 */
const LAST_PRINTED = 'the last line of the loud file';

/**
 Longest a case leaves the program's output unread while the program could already have ended.
 */
const READ_LATE_MILLISECONDS = 10_000;

/**
 A test file of the fixture that prints far more than a pipe holds and then fails.
 */
const LOUD_AND_FAILING = [
  `import { describe, it } from '${HARNESS}';`,
  "await describe({ name: '', children: [it({ name: 'prints and fails', fn: async () => {",
  `  const text = 'x'.repeat(2_000_000) + '\\n${LAST_PRINTED}\\n';`,
  '  await new Promise((resolve) => { process.stdout.write(text, () => { resolve(); }); });',
  "  throw new Error('meant to fail');",
  '} })] });',
  '',
]
  .join('\n',);

/**
 Runs the program in a package that holds the given test files.

 @param files - what each test file holds, by name

 @param environment - variables given beside this process's own

 @param endWith - signal the program is ended with once a file has recorded a process, left out to let it end by itself

 @param readLate - whether the output is left unread until the program ended or a while passed, as a slow reader leaves it

 @returns how the program ended, what it printed, how long it took, and the number of the process a file left, if it
 recorded one
 */
async function run({
  files,
  environment = {},
  endWith,
  readLate = false,
}: {
  readonly files: Readonly<Record<string, string>>;
  readonly environment?: Readonly<Record<string, string>>;
  readonly endWith?: NodeJS.Signals;
  readonly readLate?: boolean;
},): Promise<{
  readonly status: number;
  readonly output: string;
  readonly milliseconds: number;
  readonly left?: number;
}> {
  /**
   The repository made for this run.
   */
  await using root = await mkdtempDisposable(join(scratchRoot(), 'unit-test-limit-',),);
  /**
   The package the program is started in.
   */
  const packageFolder = join(root.path, 'package', 'a', 'b',);
  await mkdir(
    join(packageFolder, 'src',),
    { recursive: true, },
  );
  await writeFile(join(root.path, 'pants.toml',), '',);
  await writeFile(join(root.path, 'unit_test_exempt_packages.json',), '{}',);
  await writeFile(join(packageFolder, 'BUILD',), '',);
  await Promise.all(Object.entries(files,)
    .map(async ([name, text,],) => await writeFile(join(packageFolder, 'src', name,), text,)),);
  /**
   When the program started.
   */
  const startedAt = performance.now();
  /**
   The program.
   */
  const child = spawn(
    process.execPath,
    [PROGRAM,],
    {
      cwd: packageFolder,
      env: {
        ...process.env,
        ...environment,
      },
      stdio: ['ignore', 'pipe', 'pipe',],
      timeout: LAST_RESORT_MILLISECONDS,
      killSignal: 'SIGKILL',
    },
  );
  /**
   What it printed, both streams in the order they arrived.
   */
  const printed: string[] = [];
  for (const stream of [child.stdout, child.stderr,]) {
    stream.setEncoding('utf8',)
      .on('data', (piece: string,) => {
        printed.push(piece,);
      },);
  }
  /**
   Settles when the program and its output ended, asked for now so an early end is not missed.
   */
  const closed = once(child, 'close',);
  if (readLate) {
    child.stdout.pause();
    /**
     Takes the wait's timer away once the program ended.
     */
    const waited = new AbortController();
    await Promise.race([
      once(child, 'exit',),
      delay(READ_LATE_MILLISECONDS, undefined, { signal: waited.signal, },),
    ],);
    waited.abort();
    child.stdout.resume();
  }
  /**
   File a fixture file writes the number of the process it started to.
   */
  const recordPath = join(packageFolder, 'left-running.pid',);
  if (endWith !== undefined) {
    /**
     When this wait gives up.
     */
    const deadline = Date.now() + LAST_RESORT_MILLISECONDS;
    // oxlint-disable-next-line no-await-in-loop -- one look after another
    while ((await recordedIn(recordPath,) === '') && (child.exitCode === null) && (Date.now() < deadline)) {
      // oxlint-disable-next-line no-await-in-loop -- one look after another
      await delay(LOOK_INTERVAL_MILLISECONDS,);
    }
    child.kill(endWith,);
  }
  /**
   Exit status, null when a signal ended the program.
   */
  const [code,] = await closed as readonly unknown[];
  /**
   Number the fixture file recorded, empty when none did.
   */
  const recorded = await recordedIn(recordPath,);
  return {
    status: (typeof code) === 'number' ? code : -1,
    output: printed.join('',),
    milliseconds: performance.now() - startedAt,
    ...(recorded === '' ? {} : { left: Number(recorded,), }),
  };
}

/**
 Waits for a process to be gone.

 @param pid - its number

 @returns whether it went before the last resort
 */
async function goes(pid: number,): Promise<boolean> {
  /**
   When this wait gives up.
   */
  const deadline = Date.now() + LAST_RESORT_MILLISECONDS;
  while (Date.now() < deadline) {
    try {
      process.kill(pid, 0,);
    }
    catch (error) {
      if ((error as NodeJS.ErrnoException).code === 'ESRCH') return true;
      throw error;
    }
    // oxlint-disable-next-line no-await-in-loop -- one look after another
    await delay(LOOK_INTERVAL_MILLISECONDS,);
  }
  return false;
}

/**
 Ends a process this case's fixture file started and the runner is meant to leave.

 @param pid - its number
 */
function endLeftProcess(pid: number,): void {
  process.kill(pid, 'SIGKILL',);
}

/**
 Runs a package whose other files must end within the limit, under longer limits until they did.

 @param files - the package's files, one of them never ending

 @returns the first run in which only the never ending file was ended
 */
async function runWithOneHungFile(files: Readonly<Record<string, string>>,) {
  for (let limit = FIRST_LIMIT_MILLISECONDS; limit <= LONGEST_LIMIT_MILLISECONDS; limit *= 2) {
    // oxlint-disable-next-line no-await-in-loop -- a longer limit is tried only after the shorter one was too short
    const ran = await run({
      files,
      environment: {
        [LIMIT_VARIABLE]: String(limit,),
        [FILE_TASKS_VARIABLE]: String(Number.MAX_SAFE_INTEGER,),
      },
    },);
    if (ran.output.includes('unit test file passed: src/quick.unit.test.ts',) && (ran.left !== undefined))
      return { ...ran, limit, };
  }
  throw new Error('the quick file never ended within any limit tried',);
}

await describe({
  name: 'the limit of one test file',
  children: [
    it({
      name: 'ends a file that never ends with what it started, names it, prints what it had printed, and goes on',
      fn: async function endsAHungFile() {
        const ran = await runWithOneHungFile({
          'hung.unit.test.ts': leavingAProcess({ detached: true, ends: false, },),
          'quick.unit.test.ts': ONE_TEST,
        },);
        expect(ran.output,).toContain('unit test file started: src/hung.unit.test.ts',);
        expect(ran.output,).toContain('unit test files still running: src/hung.unit.test.ts (',);
        expect(ran.output,).toContain(`unit test file src/hung.unit.test.ts ran past its limit of ${String(ran.limit / 1_000,)} s`,);
        expect(ran.output,).toContain('---- what src/hung.unit.test.ts had printed when it was ended ----\nprinted before the wait',);
        expect(ran.output,).toContain('unit test file failed: src/hung.unit.test.ts',);
        expect(ran.status,).toBe(1,);
        // The file was given its whole limit before it was ended.
        expect(ran.milliseconds,).toBeGreaterThanOrEqual(ran.limit,);
        expect(await goes(ran.left ?? 0,),).toBe(true,);
      },
    },),
    it({
      name: 'gives what a running file started the signal it is ended with itself',
      fn: async function passesTheSignalOn() {
        const ran = await run({
          files: { 'hung.unit.test.ts': leavingAProcess({ detached: false, ends: false, },), },
          endWith: 'SIGTERM',
        },);
        expect(ran.left,).toBeDefined();
        expect(await goes(ran.left ?? 0,),).toBe(true,);
      },
    },),
    it({
      name: 'ends what an ended file left running in its group',
      fn: async function endsLeftovers() {
        const ran = await run({ files: { 'leaves.unit.test.ts': leavingAProcess({ detached: false, ends: true, },), }, },);
        expect(ran.output,).toContain('unit test file src/leaves.unit.test.ts ended with processes of its own still running',);
        expect(ran.output,).toContain('unit test file passed: src/leaves.unit.test.ts',);
        expect(ran.status,).toBe(0,);
        expect(await goes(ran.left ?? 0,),).toBe(true,);
      },
    },),
    it({
      name: 'ends although a process outside the group still holds an ended file\'s output',
      fn: async function givesUpOnHeldOutput() {
        const ran = await run({ files: { 'daemon.unit.test.ts': leavingAProcess({ detached: true, ends: true, },), }, },);
        endLeftProcess(ran.left ?? 0,);
        expect(ran.output,).toContain('a process it started outside its group still holds its output after ',);
        expect(ran.output,).toContain('unit test file passed: src/daemon.unit.test.ts',);
        expect(ran.status,).toBe(0,);
        // The run waited as long as it says it waits for output that is still held.
        const seconds = Number(ran.output.split('still holds its output after ',)[1]?.split(' s;',)[0],);
        expect(seconds,).toBeGreaterThan(0,);
        expect(ran.milliseconds,).toBeGreaterThanOrEqual(seconds * 1_000,);
      },
    },),
    it({
      name: 'prints everything a failed run printed before it ends, however late it is read',
      fn: async function keepsAllOutput() {
        const ran = await run({
          files: { 'loud.unit.test.ts': LOUD_AND_FAILING, },
          readLate: true,
        },);
        expect(ran.output,).toContain(LAST_PRINTED,);
        expect(ran.output,).toContain('unit test file failed: src/loud.unit.test.ts after ',);
        expect(ran.status,).toBe(1,);
      },
    },),
    it({
      name: 'never ends a file that holds a rented machine',
      fn: async function leavesExpensiveFiles() {
        // The expensive file waits three times the limit, and only naming it starts it.
        const ran = await run({
          files: {
            'slow.expensive.unit.test.ts': [
              `import { describe, it } from '${HARNESS}';`,
              "await describe({ name: '', children: [it({ name: 'waits', fn: async () => { await new Promise((resolve) => { setTimeout(resolve, 3000); }); } })] });",
              '',
            ]
              .join('\n',),
          },
          environment: {
            [LIMIT_VARIABLE]: '1000',
            usage_all: 'true',
          },
        },);
        expect(ran.output,).toContain('unit test file passed: src/slow.expensive.unit.test.ts',);
        expect(ran.status,).toBe(0,);
      },
    },),
    it({
      name: 'refuses a limit that is no whole number of milliseconds',
      fn: async function refusesABadLimit() {
        const ran = await run({
          files: { 'quick.unit.test.ts': ONE_TEST, },
          environment: { [LIMIT_VARIABLE]: 'soon', },
        },);
        expect(ran.output,).toContain(`${LIMIT_VARIABLE} must be a whole number of milliseconds above 0, not "soon"`,);
        expect(ran.status,).toBe(1,);
      },
    },),
  ],
},);
