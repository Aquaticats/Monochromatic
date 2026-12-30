/**
 The starter of held batches: the controls the issue names. A launcher that is missing and a launcher that exits non-zero each end
 their batch with one line naming it as not started and why, and leave its file in the waiting folder; a batch that starts has its
 file moved and its start logged once.

 Every folder is the test's own under its temporary folder, with a home of its own. The launcher and the gate are stand-ins the test
 writes, `systemctl` is a stand-in on a `PATH` of the test's own, and no test starts a batch, a unit or a run.

 @module
 */

import { execFile, } from 'node:child_process';
import {
  chmod,
  mkdir,
  mkdtemp,
  readdir,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import { delimiter, dirname, join, } from 'node:path';
import { promisify, } from 'node:util';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  LAUNCHER_SECONDS,
  START_DEADLINE_SECONDS,
  millisecondsBeforeTheNextPass,
} from '../dist/final/node/index.mjs';

/**
 Specialized promisified `execFile`, typed through Node's own adapter contract.
 */
const promisifyExecFile: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;
const execFileAsync = promisifyExecFile(execFile,);

/**
 What a launcher of the test does when the starter runs it.
 */
const LAUNCHER_MODES = [
  'succeeds',
  'exits-non-zero',
  'says-a-round-failed-to-start',
  'starts-and-waits-past-the-questions-bound',
  'starts-and-waits-for-its-round',
  'finds-its-unit-already-running',
] as const;

/**
 One launcher mode of the test.
 */
type LauncherMode = (typeof LAUNCHER_MODES)[number];

/**
 How long the stand-in launcher of the kept case waits for its round, in milliseconds: the thirty seconds the runner of a question of
 the machine allows (`COMMAND_TIMEOUT_SECONDS` in `src/run-command.ts`, which that module does not export) and two more, because the
 launcher of 2026-12-04 was ended at exactly that bound with its batch already started.
 */
const A_WAIT_PAST_THE_QUESTIONS_BOUND_MILLISECONDS = 32_000;

/**
 How long the stand-in launcher of the cut-off case waits, in milliseconds, which is longer than the one second the pass is given as
 its bound in that test.
 */
const A_WAIT_LONGER_THAN_A_ONE_SECOND_BOUND_MILLISECONDS = 3_000;

/**
 The bound the case with two passes gives each pass, in seconds. The first pass waits it out whatever it is, and the second has to
 answer within it: one second was too short for that beside the package's other test files on 2026-12-23.
 */
const BOUND_OF_EACH_OF_TWO_PASSES_SECONDS = 10;

/**
 How long the stand-in launcher of the case with two passes waits on its first start, in milliseconds: well past the bound that ends it.
 */
const A_WAIT_PAST_THE_BOUND_OF_TWO_PASSES_MILLISECONDS: number = BOUND_OF_EACH_OF_TWO_PASSES_SECONDS * 3 * 1_000;

/**
 A folder the test throws away, holding the two queue folders, the runs folder, a home of its own, and the stand-in programs.
 */
type TestFolder = {
  readonly path: string;
  readonly waiting: string;
  readonly started: string;
  readonly runs: string;
  readonly home: string;
  readonly bins: string;
  readonly gate: string;
  readonly launcher: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Writes a stand-in program the test runs with node, which is how this package runs its own commands.

 @param file - the program's path

 @param body - its body, as TypeScript that node runs by stripping its types

 @returns nothing
 
 @example
 ```ts
 await writeStandIn({ file: '/t/gate.ts', body: 'console.log("yes")', });
 ```
 */
async function writeStandIn({
  file,
  body,
}: {
  readonly file: string;
  readonly body: string;
}): Promise<void> {
  await writeFile(file, `${body}\n`,);
}

/**
 Writes the stand-in `systemctl` the starter asks how many rounds are running, which is a shell program because it stands in for a
 program of this machine and prints the text `systemctl` prints.

 @param file - the program's path

 @param units - how many `pi-` units it prints
 
 @example
 ```ts
 await writeSystemctl({ file: '/t/bin/systemctl', units: 3 },);
 ```
 */
async function writeSystemctl({
  file,
  units,
}: {
  readonly file: string;
  readonly units: number;
},): Promise<void> {
  /**
   The listing's lines, one per running run.
   */
  const lines = Array.from(
    { length: units, },
    function unit(_, index) {
      return `pi-a-run-${String(index,)}.service loaded active running a run of the test`;
    },
  ).join('\n',);
  await writeFile(file, `#!/usr/bin/env bash\nprintf '%s\\n' ${JSON.stringify(lines,)}\n`,);
  await chmod(file, 0o700,);
}

/**
 Makes one folder for a test, with a gate that answers the way the test says and a launcher that does what it says.

 @param request - the gate's answer, the launcher's mode, how many rounds the stand-in manager says run, and the batches held

 @returns the folder, its queue folders, and how to remove it

 @example
 ```ts
 await using folder = await makeFolder({ gateSays: 'yes', launcherMode: 'succeeds', roundsGoing: 3, held: { '98-a-round': 'a-round\n' } },);
 ```
 */
async function makeFolder({
  gateSays,
  launcherMode,
  roundsGoing,
  held,
}: {
  readonly gateSays: 'yes' | 'no';
  readonly launcherMode: LauncherMode;
  readonly roundsGoing: number;
  readonly held: Readonly<Record<string, string>>;
},): Promise<TestFolder> {
  /**
   The folder.
   */
  const path = await mkdtemp(join(scratchRoot(), 'pi-held-batch-starter-',),);
  /**
   The folder of held batches.
   */
  const waiting = join(path, 'waiting',);
  /**
   The folder a started batch's file moves to.
   */
  const started = join(path, 'started',);
  /**
   The runs folder.
   */
  const runs = join(path, 'runs',);
  /**
   The home of the test's own.
   */
  const home = join(path, 'home',);
  /**
   The folder of stand-in programs.
   */
  const bins = join(path, 'bin',);
  await Promise.all([waiting, started, runs, home, bins,].map(async function make(folder,) {
    await mkdir(folder, { recursive: true, },);
  },));
  await Promise.all(Object.entries(held,)
    .map(async function writeOne([name, content,],) {
      await writeFile(join(waiting, name,), content,);
    },));
  /**
   The stand-in gate, which prints its answer and the line that says why.
   */
  const gate = join(path, 'gate.ts',);
  await writeStandIn({
    file: gate,
    body: [
      `console.log(${JSON.stringify(gateSays,)});`,
      `console.log('the pool cut 0 run(s) in the last 15 minutes; the resume loop wrote no line about a cut round in its last pass; the resume loop is active');`,
    ].join('\n',),
  },);
  /**
   The stand-in launcher, which does what this test's mode says.
   */
  const launcher = join(path, 'launcher.ts',);
  /**
   What the stand-in launcher does.
   */
  const bodies: Readonly<Record<LauncherMode, string>> = {
    'succeeds': [
      `const batch = process.argv.find((word) => word.startsWith('--batch=')).slice('--batch='.length);`,
      `console.log('starting ' + batch + ' (1 rounds; 3 running)');`,
      `console.log(batch + ': 0 of 1 rounds not yet started, 0 failed to start; 4 rounds running');`,
    ].join('\n',),
    'exits-non-zero': [
      `console.error('Error: the batch list could not be read');`,
      `process.exitCode = 2;`,
    ].join('\n',),
    'says-a-round-failed-to-start': [
      `const batch = process.argv.find((word) => word.startsWith('--batch=')).slice('--batch='.length);`,
      `console.log('FAILED TO START: ' + batch + '-round (see ' + batch + '-round-start-failure.log)');`,
      `process.exitCode = 1;`,
    ].join('\n',),
    // The launcher of 2026-12-04, as its streams held it: the line the command that starts the batch's unit prints is the one a
    // reader of the pass's log saw, because the launcher holds its own lines until its wait for the round is over.
    'starts-and-waits-past-the-questions-bound': [
      `const batch = process.argv.find((word) => word.startsWith('--batch=')).slice('--batch='.length);`,
      `const runs = process.argv.find((word) => word.startsWith('--runs-folder=')).slice('--runs-folder='.length);`,
      `console.log('started launch-batch-of-2026-11-29-' + batch + '.service; output in ' + runs + '/batch-of-2026-11-29-' + batch + '.out');`,
      `await new Promise((resolve) => setTimeout(resolve, ${String(A_WAIT_PAST_THE_QUESTIONS_BOUND_MILLISECONDS,)}));`,
      `console.log('starting ' + batch + ' (1 rounds; 3 running)');`,
      `console.log('the start of ' + batch + ' ended with status 0');`,
      `console.log(batch + ': 0 of 1 rounds not yet started, 0 failed to start; 4 rounds running');`,
    ].join('\n',),
    // A launcher that waits for its round on the first start of a batch and finds the batch's unit up already on the second, which is
    // the shape the launcher of this package has for a batch whose rounds run: the manager names a unit once, so the second start of
    // one batch starts nothing. Its own marker file is what tells the two starts apart.
    'finds-its-unit-already-running': [
      `const batch = process.argv.find((word) => word.startsWith('--batch=')).slice('--batch='.length);`,
      `const runs = process.argv.find((word) => word.startsWith('--runs-folder=')).slice('--runs-folder='.length);`,
      `const fs = await import('node:fs');`,
      `const marker = ${JSON.stringify(join(path, 'a-batch-that-started-once',),)};`,
      `if (fs.existsSync(marker)) {`,
      `  console.log('the start of ' + batch + ' ended with status 1; its unit launch-batch-of-2026-11-29-' + batch + '.service is active, so the batch is already running and this start started nothing');`,
      `  console.log(batch + ': 0 of 1 rounds not yet started, 0 failed to start; 4 rounds running');`,
      `} else {`,
      `  fs.writeFileSync(marker, '');`,
      `  console.log('started launch-batch-of-2026-11-29-' + batch + '.service; output in ' + runs + '/batch-of-2026-11-29-' + batch + '.out');`,
      `  await new Promise((resolve) => setTimeout(resolve, ${String(A_WAIT_PAST_THE_BOUND_OF_TWO_PASSES_MILLISECONDS,)}));`,
      `  console.log('starting ' + batch + ' (1 rounds; 3 running)');`,
      `  console.log('the start of ' + batch + ' ended with status 0');`,
      `  console.log(batch + ': 0 of 1 rounds not yet started, 0 failed to start; 4 rounds running');`,
      `}`,
    ].join('\n',),
    'starts-and-waits-for-its-round': [
      `const batch = process.argv.find((word) => word.startsWith('--batch=')).slice('--batch='.length);`,
      `const runs = process.argv.find((word) => word.startsWith('--runs-folder=')).slice('--runs-folder='.length);`,
      `console.log('started launch-batch-of-2026-11-29-' + batch + '.service; output in ' + runs + '/batch-of-2026-11-29-' + batch + '.out');`,
      `await new Promise((resolve) => setTimeout(resolve, ${String(A_WAIT_LONGER_THAN_A_ONE_SECOND_BOUND_MILLISECONDS,)}));`,
      `console.log('starting ' + batch + ' (1 rounds; 3 running)');`,
      `console.log('the start of ' + batch + ' ended with status 0');`,
      `console.log(batch + ': 0 of 1 rounds not yet started, 0 failed to start; 4 rounds running');`,
    ].join('\n',),
  };
  await writeStandIn({
    file: launcher,
    body: bodies[launcherMode],
  },);
  await writeSystemctl({
    file: join(bins, 'systemctl',),
    units: roundsGoing,
  },);
  return {
    path,
    waiting,
    started,
    runs,
    home,
    bins,
    gate,
    launcher,
    async [Symbol.asyncDispose]() {
      await rm(path, { recursive: true, force: true, },);
    },
  };
}

/**
 Runs the starter as a program, with the test's stand-in `systemctl` ahead of the programs this machine has.

 @param request - the folder it works in, the launcher it starts, how many passes it makes, and how long each of its starts may wait

 @returns the status and both streams

 @example
 ```ts
 const ran = await runTheStarter({ folder, launcher: folder.launcher },);
 ```
 */
async function runTheStarter({
  folder,
  launcher,
  passes = 1,
  launcherSeconds,
}: {
  readonly folder: TestFolder;
  readonly launcher: string;
  readonly passes?: number;
  readonly launcherSeconds?: number;
}): Promise<{
  readonly status: number;
  readonly stdout: string;
  readonly stderr: string;
}> {
  try {
    /**
     What the starter printed.
     */
    const done = await execFileAsync(process.execPath, [
      new URL('start-held-batches-at-the-writers-pace.ts', import.meta.url,).pathname,
      `--waiting-folder=${folder.waiting}`,
      `--started-folder=${folder.started}`,
      `--gate=${folder.gate}`,
      `--launcher=${launcher}`,
      `--runs-folder=${folder.runs}`,
      `--checkout-folder=${folder.path}`,
      `--passes=${String(passes,)}`,
      '--pass-seconds=1',
      '--deadline-seconds=60',
      ...((launcherSeconds === undefined) ? [] : [`--launcher-seconds=${String(launcherSeconds,)}`,]),
    ], {
      cwd: folder.path,
      env: {
        PATH: [folder.bins, dirname(process.execPath,), '/usr/bin',].join(delimiter,),
        HOME: folder.home,
        DBUS_SESSION_BUS_ADDRESS: '',
      },
      encoding: 'utf8',
      timeout: 300_000,
    },);
    return {
      status: 0,
      stdout: done.stdout,
      stderr: done.stderr,
    };
  }
  catch (caught) {
    /**
     What the failure carries.
     */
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

/**
 Runs the starter when the environment says a copy of it started it.

 @param folder - the folder it works in

 @returns the status and what it complained about
 */
async function refusedByItself({ folder, }: { readonly folder: TestFolder },): Promise<{
  readonly status: number;
  readonly stderr: string;
}> {
  try {
    /**
     What the command printed.
     */
    const done = await execFileAsync(process.execPath, [
      new URL('start-held-batches-at-the-writers-pace.ts', import.meta.url,).pathname,
      `--waiting-folder=${folder.waiting}`,
      `--started-folder=${folder.started}`,
      `--gate=${folder.gate}`,
      `--launcher=${folder.launcher}`,
      `--checkout-folder=${folder.path}`,
      '--passes=1',
    ], {
      cwd: folder.path,
      env: {
        PATH: [folder.bins, dirname(process.execPath,), '/usr/bin',].join(delimiter,),
        HOME: folder.home,
        MONOCHROMATIC_ROUND_TOOL_STARTED_BY: 'start-held-batches-at-the-writers-pace',
      },
      encoding: 'utf8',
      timeout: 180_000,
    },);
    return {
      status: 0,
      stderr: done.stderr,
    };
  }
  catch (caught) {
    /**
     What the failure carries.
     */
    const failure = caught as {
      readonly code?: unknown;
      readonly stderr?: unknown;
    };
    return {
      status: ((typeof failure.code) === 'number') ? failure.code : 1,
      stderr: ((typeof failure.stderr) === 'string') ? failure.stderr : '',
    };
  }
}

/**
 Runs the starter for one pass, naming no interval between passes, so the interval is the shipped one and the run's own ending is
 what the bound is read against.

 @param folder - the folder it works in

 @param boundMilliseconds - the bound the test gives the command, which is far below the shipped interval

 @returns the status, both streams, and whether the bound is what ended the command

 @example
 ```ts
 const ran = await runOnePassWithinABound({ folder, boundMilliseconds: 30_000 },);
 ```
 */
async function runOnePassWithinABound({
  folder,
  boundMilliseconds,
}: {
  readonly folder: TestFolder;
  readonly boundMilliseconds: number;
}): Promise<{
  readonly status: number;
  readonly stdout: string;
  readonly stderr: string;
  readonly killedByTheBound: boolean;
}> {
  try {
    /**
     What the starter printed.
     */
    const done = await execFileAsync(process.execPath, [
      new URL('start-held-batches-at-the-writers-pace.ts', import.meta.url,).pathname,
      `--waiting-folder=${folder.waiting}`,
      `--started-folder=${folder.started}`,
      `--gate=${folder.gate}`,
      `--launcher=${folder.launcher}`,
      `--runs-folder=${folder.runs}`,
      `--checkout-folder=${folder.path}`,
      '--passes=1',
    ], {
      cwd: folder.path,
      env: {
        PATH: [folder.bins, dirname(process.execPath,), '/usr/bin',].join(delimiter,),
        HOME: folder.home,
        DBUS_SESSION_BUS_ADDRESS: '',
      },
      encoding: 'utf8',
      timeout: boundMilliseconds,
    },);
    return {
      status: 0,
      stdout: done.stdout,
      stderr: done.stderr,
      killedByTheBound: false,
    };
  }
  catch (caught) {
    /**
     What the failure carries.
     */
    const failure = caught as {
      readonly code?: unknown;
      readonly killed?: unknown;
      readonly stdout?: unknown;
      readonly stderr?: unknown;
    };
    return {
      status: ((typeof failure.code) === 'number') ? failure.code : 1,
      stdout: ((typeof failure.stdout) === 'string') ? failure.stdout : '',
      stderr: ((typeof failure.stderr) === 'string') ? failure.stderr : '',
      killedByTheBound: failure.killed === true,
    };
  }
}

await describe({
  name: millisecondsBeforeTheNextPass.name,
  children: [
    it({
      name: 'ends a counted run with its last pass, waits the whole interval between two passes of the unit\'s own run, and ends at the deadline either way',
      fn: async () => {
        expect(millisecondsBeforeTheNextPass({
          passesMade: 1,
          mostPasses: 1,
          now: 0,
          deadline: 60_000,
          passMilliseconds: 300_000,
        },),).toEqual({},);
        expect(millisecondsBeforeTheNextPass({
          passesMade: 1,
          mostPasses: Number.POSITIVE_INFINITY,
          now: 0,
          deadline: 60_000,
          passMilliseconds: 300_000,
        },),).toEqual({ milliseconds: 300_000, },);
        expect(millisecondsBeforeTheNextPass({
          passesMade: 1,
          mostPasses: Number.POSITIVE_INFINITY,
          now: 60_000,
          deadline: 60_000,
          passMilliseconds: 300_000,
        },),).toEqual({},);
      },
    },),
  ],
},);

await describe({
  name: 'LAUNCHER_SECONDS',
  children: [
    it({
      name: 'holds the launcher\'s own wait for its rounds to start, so a batch that started is never read as one that did not',
      fn: async () => {
        expect(LAUNCHER_SECONDS,).toBeGreaterThan(START_DEADLINE_SECONDS,);
      },
    },),
  ],
},);

await describe({
  name: '',
  children: [
    describe({
      name: 'start-held-batches-at-the-writers-pace',
      children: [
        it({
          name: 'a launcher that is not there ends its batch as not started, names why, and leaves the file in the waiting folder',
          fn: async () => {
            await using folder = await makeFolder({
              gateSays: 'yes',
              launcherMode: 'succeeds',
              roundsGoing: 3,
              held: { '98-a-round': 'a-round\n', },
            },);
            /**
             What the starter printed when the launcher it names is not there, which is the state of 2026-12-02.
             */
            const ran = await runTheStarter({
              folder,
              launcher: join(folder.path, 'a-launcher-the-cleaner-removed.ts',),
            },);
            /**
             The lines of the pass that name a batch.
             */
            const lines = ran.stdout.split('\n',)
              .filter(function isAboutTheStart(line,) {
                return line.includes('a-round',);
              },);
            expect(lines.filter(function isNotStarted(line,) {
              return line.startsWith('NOT STARTED: a-round (',);
            },),).toHaveLength(1,);
            expect(ran.stdout,).toContain('Cannot find module',);
            expect(ran.stdout,).not.toContain('started the held batch',);
            // The file stays, with the count of its failed starts beside it: the next pass takes the same batch again, which is what
            // the queue is for, until that count reaches the pass's bound.
            expect((await readdir(folder.waiting,)).toSorted(),).toEqual(['.98-a-round.failed-starts', '98-a-round',],);
            expect(await readdir(folder.started,),).toEqual([],);
          },
        },),
        it({
          name: 'a launcher that exits non-zero ends its batch as not started, names what it printed, and leaves the file where it is',
          fn: async () => {
            await using folder = await makeFolder({
              gateSays: 'yes',
              launcherMode: 'exits-non-zero',
              roundsGoing: 3,
              held: { '98-a-round': 'a-round\n', },
            },);
            /**
             What the starter printed.
             */
            const ran = await runTheStarter({ folder, launcher: folder.launcher, },);
            expect(ran.stdout,).toContain('NOT STARTED: a-round (Error: the batch list could not be read); its file 98-a-round stays in the waiting folder',);
            expect(ran.stdout,).not.toContain('started the held batch',);
            expect((await readdir(folder.waiting,)).toSorted(),).toEqual(['.98-a-round.failed-starts', '98-a-round',],);
            expect(await readdir(folder.started,),).toEqual([],);
          },
        },),
        it({
          name: 'a launcher whose own line says a round failed to start carries that line as the reason',
          fn: async () => {
            await using folder = await makeFolder({
              gateSays: 'yes',
              launcherMode: 'says-a-round-failed-to-start',
              roundsGoing: 3,
              held: { '98-a-round': 'a-round\n', },
            },);
            /**
             What the starter printed.
             */
            const ran = await runTheStarter({ folder, launcher: folder.launcher, },);
            expect(ran.stdout,).toContain('NOT STARTED: a-round (FAILED TO START: a-round-round (see a-round-round-start-failure.log))',);
            expect((await readdir(folder.waiting,)).toSorted(),).toEqual(['.98-a-round.failed-starts', '98-a-round',],);
          },
        },),
        it({
          name: 'a run asked for one pass ends at its own exit, far inside the interval between two passes',
          fn: async () => {
            await using folder = await makeFolder({
              gateSays: 'no',
              launcherMode: 'succeeds',
              roundsGoing: 3,
              held: { '98-a-round': 'a-round\n', },
            },);
            /**
             What the run printed, bounded far below the five minutes the command waits between two passes.
             */
            const ran = await runOnePassWithinABound({
              folder,
              boundMilliseconds: 30_000,
            },);
            // The exit is the command's own: a run that ends because the test's bound killed it says so, and fails here.
            expect(ran.killedByTheBound,).toBe(false,);
            expect(ran.status,).toBe(0,);
            expect(ran.stdout,).toContain('holding 1 batch(es), first 98-a-round',);
          },
        },),
        it({
          name: 'a batch that starts has its file moved once and its start logged once, and the next pass finds nothing held',
          fn: async () => {
            await using folder = await makeFolder({
              gateSays: 'yes',
              launcherMode: 'succeeds',
              roundsGoing: 3,
              held: {
                '98-a-round': 'a-round\n',
                '99-b-round': 'b-round\n',
              },
            },);
            /**
             What the starter printed over two passes.
             */
            const ran = await runTheStarter({
              folder,
              launcher: folder.launcher,
              passes: 2,
            },);
            expect(ran.status,).toBe(0,);
            expect(ran.stdout.split('\n',)
              .filter(function isAStart(line,) {
                return line.startsWith('starting the held batch a-round',);
              },),).toHaveLength(1,);
            expect(ran.stdout.split('\n',)
              .filter(function isAStart(line,) {
                return line.startsWith('starting the held batch b-round',);
              },),).toHaveLength(1,);
            expect(ran.stdout,).toContain('started the held batch a-round; its file 98-a-round moved to the folder of started batches',);
            expect(ran.stdout,).toContain('started the held batch b-round; its file 99-b-round moved to the folder of started batches',);
            expect(await readdir(folder.waiting,),).toEqual([],);
            expect((await readdir(folder.started,)).toSorted(),).toEqual(['98-a-round', '99-b-round',],);
            // The second pass found the queue empty: neither batch was started a second time, which is what says a file moves once.
            expect(ran.stdout.split('\n',)
              .filter(function isAStart(line,) {
                return line.startsWith('starting the held batch',);
              },),).toHaveLength(2,);
          },
        },),
        it({
          name: 'a pass the gate refuses holds the whole queue and prints the gate\'s own reason',
          fn: async () => {
            await using folder = await makeFolder({
              gateSays: 'no',
              launcherMode: 'succeeds',
              roundsGoing: 3,
              held: { '98-a-round': 'a-round\n', },
            },);
            /**
             What the starter printed.
             */
            const ran = await runTheStarter({ folder, launcher: folder.launcher, },);
            expect(ran.stdout,).toContain('holding 1 batch(es), first 98-a-round (the pool cut 0 run(s) in the last 15 minutes',);
            expect(ran.stdout,).not.toContain('starting the held batch',);
            expect(await readdir(folder.waiting,),).toEqual(['98-a-round',],);
          },
        },),
        it({
          name: 'a pass that finds a held file gone after it listed the queue says so and starts nothing for it',
          fn: async () => {
            await using folder = await makeFolder({
              gateSays: 'yes',
              launcherMode: 'succeeds',
              roundsGoing: 3,
              held: { '98-a-round': 'a-round\n', },
            },);
            /**
             A gate that removes the held file before the pass reads it, which is what the session does when it sets a batch aside.
             */
            const gate = join(folder.path, 'gate-that-withdraws.ts',);
            await writeStandIn({
              file: gate,
              body: [
                `import { rm } from 'node:fs/promises';`,
                `await rm(${JSON.stringify(join(folder.waiting, '98-a-round',),)}, { force: true });`,
                `console.log('yes');`,
                `console.log('the pool cut 0 run(s) in the last 15 minutes');`,
              ].join('\n',),
            },);
            /**
             What the starter printed.
             */
            const ran = await execFileAsync(process.execPath, [
              new URL('start-held-batches-at-the-writers-pace.ts', import.meta.url,).pathname,
              `--waiting-folder=${folder.waiting}`,
              `--started-folder=${folder.started}`,
              `--gate=${gate}`,
              `--launcher=${folder.launcher}`,
              `--runs-folder=${folder.runs}`,
              `--checkout-folder=${folder.path}`,
              '--passes=1',
            ], {
              cwd: folder.path,
              env: {
                PATH: [folder.bins, dirname(process.execPath,), '/usr/bin',].join(delimiter,),
                HOME: folder.home,
                DBUS_SESSION_BUS_ADDRESS: '',
              },
              encoding: 'utf8',
              timeout: 300_000,
            },);
            expect(ran.stdout,).toContain('the held file 98-a-round left the folder after this pass listed it; nothing is started for it',);
            expect(ran.stdout,).not.toContain('starting the held batch',);
          },
        },),
        it({
          name: 'a gate that cannot answer holds the queue and says what the gate did, never reading it as yes',
          fn: async () => {
            await using folder = await makeFolder({
              gateSays: 'yes',
              launcherMode: 'succeeds',
              roundsGoing: 3,
              held: { '98-a-round': 'a-round\n', },
            },);
            /**
             A gate that fails, which is the shape the day-old cleaner left of the launcher.
             */
            const gate = join(folder.path, 'gate-that-fails.ts',);
            await writeStandIn({
              file: gate,
              body: [
                `console.error('Error: the gate is gone');`,
                `process.exitCode = 1;`,
              ].join('\n',),
            },);
            /**
             What the starter printed.
             */
            const ran = await execFileAsync(process.execPath, [
              new URL('start-held-batches-at-the-writers-pace.ts', import.meta.url,).pathname,
              `--waiting-folder=${folder.waiting}`,
              `--started-folder=${folder.started}`,
              `--gate=${gate}`,
              `--launcher=${folder.launcher}`,
              `--runs-folder=${folder.runs}`,
              `--checkout-folder=${folder.path}`,
              '--passes=1',
            ], {
              cwd: folder.path,
              env: {
                PATH: [folder.bins, dirname(process.execPath,), '/usr/bin',].join(delimiter,),
                HOME: folder.home,
                DBUS_SESSION_BUS_ADDRESS: '',
              },
              encoding: 'utf8',
              timeout: 300_000,
            },);
            expect(ran.stdout,).toContain('holding 1 batch(es), first 98-a-round (the gate could not answer (Error: the gate is gone))',);
            expect(ran.stdout,).not.toContain('starting the held batch',);
            expect(await readdir(folder.waiting,),).toEqual(['98-a-round',],);
          },
        },),
        it({
          name: 'refuses a line that names no waiting folder, no started folder, no gate or no launcher',
          fn: async () => {
            await using folder = await makeFolder({
              gateSays: 'yes',
              launcherMode: 'succeeds',
              roundsGoing: 3,
              held: {},
            },);
            /**
             The words every run of this command needs.
             */
            const whole = [
              `--waiting-folder=${folder.waiting}`,
              `--started-folder=${folder.started}`,
              `--gate=${folder.gate}`,
              `--launcher=${folder.launcher}`,
              `--checkout-folder=${folder.path}`,
              '--passes=0',
            ];
            /* oxlint-disable eslint/no-await-in-loop -- one refused line after another, each its own process, which is what a
               test of four refusals is. See doc/lint/sequential-awaits.md. */
            for (const missing of ['--waiting-folder=', '--started-folder=', '--gate=', '--launcher=',]) {
              try {
                await execFileAsync(process.execPath, [
                  new URL('start-held-batches-at-the-writers-pace.ts', import.meta.url,).pathname,
                  ...whole.filter(function isNotThisOption(word,) {
                    return !word.startsWith(missing,);
                  },),
                ], {
                  cwd: folder.path,
                  env: { PATH: [folder.bins, dirname(process.execPath,), '/usr/bin',].join(delimiter,), HOME: folder.home, },
                  encoding: 'utf8',
                  timeout: 180_000,
                },);
                throw new Error(`a line with no ${missing} was accepted`,);
              }
              catch (caught) {
                /**
                 What the failure carries.
                 */
                const failure = caught as { readonly stderr?: unknown };
                expect(String(failure.stderr,),).toContain(`${missing.slice(0, -1,)} is required`,);
              }
            }
            /* oxlint-enable eslint/no-await-in-loop */
          },
        },),
        it({
          name: 'refuses to be started by a copy of itself, and starts nothing',
          fn: async () => {
            await using folder = await makeFolder({
              gateSays: 'yes',
              launcherMode: 'succeeds',
              roundsGoing: 3,
              held: { '98-a-round': 'a-round\n', },
            },);
            /**
             What the command answered when the environment says a copy of it started it.
             */
            const ran = await refusedByItself({ folder, },);
            expect(ran.status,).not.toBe(0,);
            expect(ran.stderr,).toContain('was started by a copy of itself, which the project forbids',);
            expect(await readFile(join(folder.waiting, '98-a-round',), 'utf8',),).toBe('a-round\n',);
          },
        },),
        it({
          name: 'a launcher that had started its batch and was still waiting for its round is not reported as not started, and its file moves with no count beside it',
          timeout: 300_000,
          fn: async () => {
            await using folder = await makeFolder({
              gateSays: 'yes',
              launcherMode: 'starts-and-waits-past-the-questions-bound',
              roundsGoing: 3,
              held: { '98-a-round': 'a-round\n', },
            },);
            /**
             What the starter printed over two passes, the launcher of the first of them waiting past the thirty seconds the runner
             of a question allows, which is the state of 2026-12-04.
             */
            const ran = await runTheStarter({
              folder,
              launcher: folder.launcher,
              passes: 2,
              launcherSeconds: 60,
            },);
            expect(ran.status,).toBe(0,);
            // The launcher's own lines are the pass's answer for a batch that started, and it never said the batch did not start.
            expect(ran.stdout,).toContain('started launch-batch-of-2026-11-29-a-round.service; output in ',);
            expect(ran.stdout,).toContain('a-round: 0 of 1 rounds not yet started, 0 failed to start; 4 rounds running',);
            expect(ran.stdout,).not.toContain('NOT STARTED',);
            expect(ran.stdout,).toContain('started the held batch a-round; its file 98-a-round moved to the folder of started batches',);
            // The file left the waiting folder with no count of a failed start beside it, and the pass after it started nothing.
            expect(await readdir(folder.waiting,),).toEqual([],);
            expect(await readdir(folder.started,),).toEqual(['98-a-round',],);
            expect(ran.stdout.split('\n',)
              .filter(function isAStart(line,) {
                return line.startsWith('starting the held batch',);
              },),).toHaveLength(1,);
          },
        },),
        it({
          name: 'a launcher this pass ended by its own bound is named in one line, and its file stays with no count of a failed start',
          timeout: 300_000,
          fn: async () => {
            await using folder = await makeFolder({
              gateSays: 'yes',
              launcherMode: 'starts-and-waits-for-its-round',
              roundsGoing: 3,
              held: { '98-a-round': 'a-round\n', },
            },);
            /**
             What the starter printed when the one second it gives its launcher ended a launcher that had started the batch's unit
             and was waiting for its round.
             */
            const ran = await runTheStarter({
              folder,
              launcher: folder.launcher,
              launcherSeconds: 1,
            },);
            expect(ran.stdout,).toContain('the launcher for a-round was still running after 1 second, so this pass ended it; the batch may be starting, and its file 98-a-round stays in the waiting folder, with no count of a failed start beside it',);
            // Nothing said the start failed, so the entry is not named as not started, and no count of a failed start stands beside it.
            expect(ran.stdout,).not.toContain('NOT STARTED',);
            expect(ran.stdout,).not.toContain('started the held batch',);
            expect(await readdir(folder.waiting,),).toEqual(['98-a-round',],);
            expect(await readdir(folder.started,),).toEqual([],);
          },
        },),
        it({
          name: 'a batch whose rounds are already running is started no second time: the later pass prints the launcher\'s own line for it and moves its file',
          fn: async () => {
            await using folder = await makeFolder({
              gateSays: 'yes',
              launcherMode: 'finds-its-unit-already-running',
              roundsGoing: 3,
              held: { '98-a-round': 'a-round\n', },
            },);
            /**
             The round's one run folder, which the test writes as the first start of that round left it.
             */
            const runFolder = join(folder.runs, 'a-round-1',);
            await mkdir(runFolder, { recursive: true, },);
            /**
             What the starter printed over two passes: the first ends the launcher it started by its own bound, and the second finds
             the batch's unit up and starts nothing.
             */
            const ran = await runTheStarter({
              folder,
              launcher: folder.launcher,
              passes: 2,
              launcherSeconds: BOUND_OF_EACH_OF_TWO_PASSES_SECONDS,
            },);
            expect(ran.status,).toBe(0,);
            // The first pass ended its launcher, which said nothing about the batch: the file stayed with no count of a failed start.
            expect(ran.stdout,).not.toContain('NOT STARTED',);
            // The second pass said what the launcher said: the unit is up already, so this start started nothing, and the file moved.
            expect(ran.stdout,).toContain('the start of a-round ended with status 1; its unit launch-batch-of-2026-11-29-a-round.service is active, so the batch is already running and this start started nothing',);
            expect(ran.stdout,).toContain('started the held batch a-round; its file 98-a-round moved to the folder of started batches',);
            // Nothing of the batch was started a second time: the round has the one run folder it had, the file left the queue, and no
            // count of a failed start was written beside it at any point.
            expect((await readdir(folder.runs,)).filter(function isItsRunFolder(entry,) {
              return entry.startsWith('a-round-',);
            },),).toEqual(['a-round-1',],);
            expect(await readdir(folder.waiting,),).toEqual([],);
            expect(await readdir(folder.started,),).toEqual(['98-a-round',],);
            expect(ran.stdout.split('\n',)
              .filter(function isAStart(line,) {
                return line.startsWith('starting the held batch',);
              },),).toHaveLength(2,);
          },
        },),
      ],
    },),
  ],
},);
