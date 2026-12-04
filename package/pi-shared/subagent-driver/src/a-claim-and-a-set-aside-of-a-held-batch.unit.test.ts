/**
 The claim one pass takes on a held file, the count of its failed starts, and the file it is set aside in: the controls of issue 6425's
 state `F8`.

 Each control owns its waiting folder, its started folder, its set-aside folder and the stand-in programs it runs: a gate that answers
 the way the control says, a launcher that does what the control's `modes.json` says for each batch, and a stand-in `systemctl` on a
 `PATH` of the test's own. No control waits on a real clock beyond the pause its own stand-in launcher takes, none reads this machine's
 process table, and none reads its units: the stand-in `systemctl` prints the rounds running.

 @module
 */

import {
  type ChildProcess,
  execFile,
  spawn,
} from 'node:child_process';
import {
  appendFile,
  chmod,
  mkdir,
  mkdtemp,
  readdir,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import {
  delimiter,
  dirname,
  join,
} from 'node:path';
import { promisify, } from 'node:util';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import { errorCodeOf, } from '../dist/final/node/index.mjs';

/**
 Specialized promisified `execFile`, typed through Node's own adapter contract.
 */
const promisifyExecFile: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;
const execFileAsync = promisifyExecFile(execFile,);

/**
 What the stand-in launcher does with one batch, which the control writes into `modes.json`.
 */
const LAUNCHER_MODES = [
  'succeeds',
  'fails',
  'succeeds-slowly',
] as const;

/**
 One mode of the stand-in launcher.
 */
type LauncherMode = (typeof LAUNCHER_MODES)[number];

/**
 How long the stand-in launcher of `succeeds-slowly` takes, which is the window a second pass claims the same file in.
 */
const SLOW_LAUNCHER_MILLISECONDS = 3_000;

/**
 How long after the first pass the second one is started, which is far inside the pause the stand-in launcher takes: the first pass
 holds its claim for that whole pause, so the second pass meets the claim rather than racing the first for the queue's listing.
 */
const SECOND_PASS_STAGGER_MILLISECONDS = 300;

/**
 The bound the controls that never reach it hand in, which is not the number the command ships: a control names its own bound, so no
 control asserts the shipped one by typing it.
 */
const A_BOUND_NO_CONTROL_MEANS_TO_REACH = 5;

/**
 The count of failed starts the merge `b25c1adb47` set an entry aside at, which the control of an entry whose start always fails hands in
 so that it reaches that bound and makes one pass more than the count.
 */
const THE_COUNT_THE_MERGE_SHIPPED = 7;

/**
 The passes the control that every entry's start fails makes, which is one more than `THE_COUNT_THE_MERGE_SHIPPED`.
 */
const PASSES_OVER_THE_COUNT_THE_MERGE_SHIPPED = THE_COUNT_THE_MERGE_SHIPPED + 1;

/**
 How many rounds the stand-in manager reports in the control whose pass may take four batches, which is fewer than the 25 that keep a
 pass to one batch: seven is the README's own figure, seven rounds running while seven batches were held.
 */
const FEWER_ROUNDS_THAN_KEEP_A_PASS_TO_ONE_BATCH = 7;

/**
 How long one look of a wait waits before it looks again.
 */
const LOOK_AGAIN_MILLISECONDS = 20;

/**
 The code the operating system gives a path that is not there.
 */
const MISSING_PATH_CODE = 'ENOENT';

/**
 The command this file runs, which is the starter of held batches.
 */
const STARTER = new URL('start-held-batches-at-the-writers-pace.ts', import.meta.url,).pathname;

/**
 A folder the test throws away: the three queue folders, the runs folder, a home of its own, the stand-in programs, and the log the
 stand-in launcher writes each launch into.
 */
type TestFolder = {
  readonly path: string;
  readonly waiting: string;
  readonly started: string;
  readonly setAside: string;
  readonly runs: string;
  readonly home: string;
  readonly bins: string;
  readonly gate: string;
  readonly launcher: string;
  readonly launches: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Waits a while, which a wait of this file uses between two looks and a control uses to order two passes.

 @param milliseconds - how long to wait
 */
async function pause({ milliseconds, }: { readonly milliseconds: number },): Promise<void> {
  await new Promise(function aPause(resolve,) {
    setTimeout(resolve, milliseconds,);
  },);
}

/**
 Writes the stand-in gate, which answers `yes` and one line saying why, as the package's own gate does.

 @param file - the gate's path
 */
async function writeGate({ file, }: { readonly file: string },): Promise<void> {
  await writeFile(file, [
    `console.log('yes');`,
    `console.log('the pool cut 0 run(s) in the last 15 minutes; the resume loop wrote no line about a cut round in its last pass; the resume loop is active');`,
  ].join('\n',),);
}

/**
 Writes the stand-in launcher: it appends its batch to the launch log before anything else, then does what `modes.json` says for that
 batch, so a control counts the launches it caused and never asks the machine which processes run.

 @param file - the launcher's path

 @param folder - the folder holding its modes and its launch log
 */
async function writeLauncher({
  file,
  folder,
}: {
  readonly file: string;
  readonly folder: string;
},): Promise<void> {
  await writeFile(file, [
    `import { appendFile, readFile } from 'node:fs/promises';`,
    `import { join } from 'node:path';`,
    `import { setTimeout as wait } from 'node:timers/promises';`,
    `const batch = process.argv.find((word) => word.startsWith('--batch=')).slice('--batch='.length);`,
    `await appendFile(join(${JSON.stringify(folder,)}, 'launches.log'), batch + '\\n');`,
    `const modes = JSON.parse(await readFile(join(${JSON.stringify(folder,)}, 'modes.json'), 'utf8'));`,
    `const mode = modes[batch] ?? 'succeeds';`,
    `if (mode === 'fails') {`,
    `  console.error('Error: the batch list could not be read');`,
    `  process.exitCode = 2;`,
    `} else if (mode === 'succeeds-slowly') {`,
    `  await wait(${String(SLOW_LAUNCHER_MILLISECONDS,)});`,
    `  console.log('starting ' + batch + ' (1 rounds; 3 running)');`,
    `  console.log(batch + ': 0 of 1 rounds not yet started, 0 failed to start; 4 rounds running');`,
    `} else {`,
    `  console.log('starting ' + batch + ' (1 rounds; 3 running)');`,
    `  console.log(batch + ': 0 of 1 rounds not yet started, 0 failed to start; 4 rounds running');`,
    `}`,
  ].join('\n',),);
}

/**
 Writes the stand-in `systemctl` the starter asks how many rounds are running, which prints one `pi-` line per round.

 @param file - the program's path

 @param units - how many `pi-` units it prints
 */
async function writeSystemctl({
  file,
  units,
}: {
  readonly file: string;
  readonly units: number;
},): Promise<void> {
  /**
   The listing's lines, one per running run, as the format `printf` prints: the escapes are the script's, and the count the starter
   reads is the count of `pi-` lines the machine's own `systemctl` prints.
   */
  const lines = Array.from(
    { length: units, },
    function unit(_, index) {
      return `pi-a-run-${String(index,)}.service loaded active running a run of the test`;
    },
  ).join(String.raw`\n`,);
  await writeFile(file, `#!/usr/bin/env bash\nprintf '${lines}\\n'\n`,);
  await chmod(file, 0o700,);
}

/**
 Makes one folder for a control, with the stand-in programs it runs and the batches it holds.

 @param request - the held files and their content, what each batch's launcher does, how many rounds the stand-in manager says run,
 and whether the gate waits for the first launch

 @returns the folder, its three queue folders, and how to remove it
 */
async function makeFolder({
  held,
  modes,
  roundsGoing,
}: {
  readonly held: Readonly<Record<string, string>>;
  readonly modes: Readonly<Record<string, LauncherMode>>;
  readonly roundsGoing: number;
},): Promise<TestFolder> {
  /**
   The folder.
   */
  const path = await mkdtemp(join(scratchRoot(), 'pi-held-batch-claim-',),);
  /**
   The folder of held batches.
   */
  const waiting = join(path, 'waiting',);
  /**
   The folder a started batch's file moves to.
   */
  const started = join(path, 'started',);
  /**
   The folder a set-aside batch's file is written in.
   */
  const setAside = join(path, 'set-aside',);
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
  await Promise.all([
    waiting,
    started,
    runs,
    home,
    bins,
  ].map(async function make(folder,) {
    await mkdir(folder, { recursive: true, },);
  },));
  await Promise.all(Object.entries(held,)
    .map(async function writeOne([name, content,],) {
      await writeFile(join(waiting, name,), content,);
    },));
  /**
   What the stand-in launcher does with each batch.
   */
  const modesFile = join(path, 'modes.json',);
  await writeFile(modesFile, `${JSON.stringify(modes,)}\n`,);
  /**
   The log every launch is written to.
   */
  const launches = join(path, 'launches.log',);
  /**
   The stand-in gate.
   */
  const gate = join(path, 'gate.ts',);
  await writeGate({ file: gate, },);
  /**
   The stand-in launcher.
   */
  const launcher = join(path, 'launcher.ts',);
  await writeLauncher({
    file: launcher,
    folder: path,
  },);
  await writeSystemctl({
    file: join(bins, 'systemctl',),
    units: roundsGoing,
  },);
  return {
    path,
    waiting,
    started,
    setAside,
    runs,
    home,
    bins,
    gate,
    launcher,
    launches,
    async [Symbol.asyncDispose]() {
      await rm(path, { recursive: true, force: true, },);
    },
  };
}

/**
 The words every run of the starter in this file is given.

 @param request - the folder, and how many failed starts make a pass set an entry aside

 @returns the words
 */
function wordsOfAStarterRun({
  folder,
  failedStartsBeforeSetAside,
}: {
  readonly folder: TestFolder;
  readonly failedStartsBeforeSetAside: number;
},): readonly string[] {
  return [
    `--waiting-folder=${folder.waiting}`,
    `--started-folder=${folder.started}`,
    `--set-aside-folder=${folder.setAside}`,
    `--failed-starts-before-set-aside=${String(failedStartsBeforeSetAside,)}`,
    `--gate=${folder.gate}`,
    `--launcher=${folder.launcher}`,
    `--runs-folder=${folder.runs}`,
    `--checkout-folder=${folder.path}`,
  ];
}

/**
 The environment every run of the starter in this file is given: this test's stand-in `systemctl` ahead of the machine's programs, a
 home of the test's own, and no session bus of this machine.
 
 @param folder - the folder of the control
 */
function environmentOf({ folder, }: { readonly folder: TestFolder },): Readonly<Record<string, string>> {
  return {
    PATH: [
      folder.bins,
      dirname(process.execPath,),
      '/usr/bin',
    ].join(delimiter,),
    HOME: folder.home,
    DBUS_SESSION_BUS_ADDRESS: '',
  };
}

/**
 Runs the starter as a program, to its own end.

 @param request - the folder, the bound, and how many passes to make

 @returns the status and both streams
 */
async function runTheStarter({
  folder,
  failedStartsBeforeSetAside,
  passes = 1,
}: {
  readonly folder: TestFolder;
  readonly failedStartsBeforeSetAside: number;
  readonly passes?: number;
},): Promise<{
  readonly status: number;
  readonly stdout: string;
  readonly stderr: string;
}> {
  try {
    /**
     What the starter printed.
     */
    const done = await execFileAsync(process.execPath, [
      STARTER,
      ...wordsOfAStarterRun({
        folder,
        failedStartsBeforeSetAside,
      },),
      `--passes=${String(passes,)}`,
      '--pass-seconds=1',
      '--deadline-seconds=60',
    ], {
      cwd: folder.path,
      env: environmentOf({ folder, },),
      encoding: 'utf8',
      timeout: 180_000,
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
 Starts the starter as a program and hands the test its own process, so the test can read what it printed and, in the control of a
 pass ended in the middle, end the process it started.

 @param request - the folder and the bound

 @returns the process, and what it has printed so far
 */
function startTheStarter({
  folder,
  failedStartsBeforeSetAside,
}: {
  readonly folder: TestFolder;
  readonly failedStartsBeforeSetAside: number;
},): {
  readonly child: ChildProcess;
  readonly printed: () => string;
} {
  /**
   What the starter has printed so far, held in a record because the reader follows the process's own output as it comes.
   */
  const printed: { text: string } = { text: '', };
  /**
   The starter's own process.
   */
  const child = spawn(process.execPath, [
    STARTER,
    ...wordsOfAStarterRun({
      folder,
      failedStartsBeforeSetAside,
    },),
    '--passes=1',
    '--pass-seconds=1',
    '--deadline-seconds=60',
  ], {
    cwd: folder.path,
    env: environmentOf({ folder, },),
    stdio: [
      'ignore',
      'pipe',
      'pipe',
    ],
  },);
  child.stdout?.on('data', function took(chunk: Buffer,) {
    printed.text += String(chunk,);
  },);
  return {
    child,
    printed: function so(): string {
      return printed.text;
    },
  };
}

/**
 Waits until a file holds a line, or gives up.

 @param request - the file and how long to wait

 @returns whether the file came to hold a line in time
 */
async function waitForALineIn({
  path,
  milliseconds,
}: {
  readonly path: string;
  readonly milliseconds: number;
},): Promise<boolean> {
  /**
   When the wait gives up.
   */
  const deadline = Date.now() + milliseconds;
  /* oxlint-disable eslint/no-await-in-loop -- a wait for one line of a file this test's own stand-in writes, which is one look after
     another and never a set of looks at once. */
  for (;;) {
    try {
      if ((await readFile(path, 'utf8',)).trim() !== '') {
        return true;
      }
    }
    catch (error) {
      // A file that is not there yet is one the stand-in launcher has not written, which is what this wait is for, and any other
      // refusal is a fixture the test should see rather than a wait it goes on with.
      if (errorCodeOf(error,) !== MISSING_PATH_CODE) {
        throw error;
      }
    }
    if (Date.now() > deadline) {
      return false;
    }
    await pause({ milliseconds: LOOK_AGAIN_MILLISECONDS, },);
  }
  /* oxlint-enable eslint/no-await-in-loop */
}

/**
 Waits for a process the test started to end, and answers the code it ended with.

 @param child - the process

 @returns the code it ended with, or whether a signal ended it
 */
async function endedWith(child: ChildProcess,): Promise<{ readonly code: number } | { readonly byASignal: true }> {
  return await new Promise(function settle(resolve,) {
    // `close` and not `exit`: a process's last line of output is read after it has exited, and a test that read its lines at `exit`
    // would lose the line the last pass printed.
    child.on('close', function ended(code,) {
      resolve((code === null) ? { byASignal: true, } : { code, },);
    },);
  },);
}

await describe({
  name: '',
  children: [
    describe({
      name: 'the claim and the set-aside of a held batch',
      children: [
        it({
          name: 'a held file whose start fails every time is set aside once with the reason and the count, and the file behind it is started in the same pass',
          fn: async () => {
            await using folder = await makeFolder({
              held: {
                '98-a-round': 'a-round\n',
                '99-b-round': 'b-round\n',
              },
              modes: {
                'a-round': 'fails',
                'b-round': 'succeeds',
              },
              roundsGoing: 25,
            },);
            /**
             What the starter printed over the passes the bound takes, the last of which sets the first entry aside.
             */
            const ran = await runTheStarter({
              folder,
              failedStartsBeforeSetAside: 3,
              passes: 3,
            },);
            // The bound is reached on the third pass, so that pass sets the entry aside and reaches the file behind it.
            expect(ran.stdout,).toContain('SET ASIDE: a-round (Error: the batch list could not be read); 3 failed start(s)');
            expect(ran.stdout,).toContain('starting the held batch b-round',);
            expect(ran.stdout,).toContain('started the held batch b-round; its file 99-b-round moved to the folder of started batches',);
            // One set-aside file, holding the held file's name, the batch's name, the reason and the count.
            expect(await readdir(folder.setAside,),).toEqual(['98-a-round',],);
            /**
             What the set-aside file holds.
             */
            const setAside = JSON.parse(await readFile(join(folder.setAside, '98-a-round',), 'utf8',),) as {
              readonly file: string;
              readonly batch: string;
              readonly failedStarts: number;
              readonly reason: string;
            };
            expect(setAside,).toEqual({
              file: '98-a-round',
              batch: 'a-round',
              failedStarts: 3,
              reason: 'Error: the batch list could not be read',
            },);
            // The failing entry left the queue with its count, and the batch behind it started: no file of the queue is left.
            expect(await readdir(folder.waiting,),).toEqual([],);
            expect(await readdir(folder.started,),).toEqual(['99-b-round',],);
            // Its launcher ran three times and never once after the set-aside.
            expect((await readFile(folder.launches, 'utf8',)).split('\n',)
              .filter(function isALaunch(line,) {
                return line !== '';
              },),).toEqual(['a-round', 'a-round', 'a-round', 'b-round',],);
          },
        },),
        it({
          name: 'a held file whose start fails once and then succeeds is started, moved to the started folder, and never set aside',
          fn: async () => {
            await using folder = await makeFolder({
              held: { '98-a-round': 'a-round\n', },
              modes: { 'a-round': 'fails', },
              roundsGoing: 25,
            },);
            // The first pass's launcher fails; the second pass's launcher is replaced by one that succeeds, which is the start that
            // works after one that did not.
            /**
             What the starter printed on its first pass.
             */
            const first = await runTheStarter({
              folder,
              failedStartsBeforeSetAside: 2,
            },);
            expect(first.stdout,).toContain('NOT STARTED: a-round (Error: the batch list could not be read)',);
            // The count of the failed start is beside the held file, and the entry is still in the queue.
            expect(await readdir(folder.waiting,),).toEqual(['.98-a-round.failed-starts', '98-a-round',],);
            /**
             What the count beside the held file holds.
             */
            const counted = JSON.parse(await readFile(
              join(folder.waiting, '.98-a-round.failed-starts',),
              'utf8',
            ),) as unknown;
            expect(counted,).toMatchObject({
              file: '98-a-round',
              batch: 'a-round',
              failedStarts: 1,
              reason: 'Error: the batch list could not be read',
            },);
            await writeFile(join(folder.path, 'modes.json',), `${JSON.stringify({ 'a-round': 'succeeds', },)}\n`,);
            /**
             What the starter printed on its second pass.
             */
            const second = await runTheStarter({
              folder,
              failedStartsBeforeSetAside: 2,
            },);
            expect(second.stdout,).toContain('started the held batch a-round; its file 98-a-round moved to the folder of started batches',);
            // The count went with the file, and nothing was set aside.
            expect(await readdir(folder.waiting,),).toEqual([],);
            expect(await readdir(folder.started,),).toEqual(['98-a-round',],);
            expect(await readdir(folder.setAside,),).toEqual([],);
          },
        },),
        it({
          name: 'two passes given one waiting folder start one held file once, and the pass that loses the claim says so and starts nothing for it',
          fn: async () => {
            await using folder = await makeFolder({
              held: { '98-a-round': 'a-round\n', },
              modes: { 'a-round': 'succeeds-slowly', },
              roundsGoing: 25,
            },);
            // The stand-in launcher takes three seconds, and the second pass is started a third of one second after the first, so the
            // first pass holds its claim for the whole of the second pass's attempt. Which of the two is second does not matter: the
            // second one meets the first one's claim, and exactly one of them starts the batch.
            /**
             The two passes of one folder.
             */
            const one = startTheStarter({
              folder,
              failedStartsBeforeSetAside: A_BOUND_NO_CONTROL_MEANS_TO_REACH,
            },);
            await pause({ milliseconds: SECOND_PASS_STAGGER_MILLISECONDS, },);
            /**
             The second pass, started inside the first pass's launcher.
             */
            const other = startTheStarter({
              folder,
              failedStartsBeforeSetAside: A_BOUND_NO_CONTROL_MEANS_TO_REACH,
            },);
            const [oneEnding, otherEnding,] = await Promise.all([endedWith(one.child,), endedWith(other.child,),],);
            expect(oneEnding,).toEqual({ code: 0, },);
            expect(otherEnding,).toEqual({ code: 0, },);
            /**
             What the two passes printed.
             */
            const printed = [one.printed(), other.printed(),];
            /**
             The lines that name a claim another pass holds.
             */
            const claimed = printed.flatMap(function linesOf(text,) {
              return text.split('\n',);
            },)
              .filter(function isAClaim(line,) {
                return line.includes('is claimed by the process',);
              },);
            // Both passes' whole output is the subject of the first assertion, so a failure shows what each of them printed.
            /**
             The whole of what the two passes printed.
             */
            const both = printed.join('\n',);
            expect(both,).toContain('which is still running, so nothing is started for it this pass',);
            expect(claimed,).toHaveLength(1,);
            // One launch of the launcher, and one file moved: the batch started once, which is what the claim is for.
            expect((await readFile(folder.launches, 'utf8',)).split('\n',)
              .filter(function isALaunch(line,) {
                return line !== '';
              },),).toEqual(['a-round',],);
            expect(await readdir(folder.started,),).toEqual(['98-a-round',],);
            expect(await readdir(folder.waiting,),).toEqual([],);
          },
        },),
        it({
          name: 'a claim whose holder is gone is taken again, and one line says so',
          fn: async () => {
            await using folder = await makeFolder({
              held: { '98-a-round': 'a-round\n', },
              modes: { 'a-round': 'succeeds', },
              roundsGoing: 25,
            },);
            // A process this test starts and reaps, which is a holder that is gone by the time the pass reads the claim. The claim
            // names it by its process number and its start tick, as a pass that was killed leaves it.
            /**
             The process whose number the claim names.
             */
            const ended = spawn(process.execPath, [
              '--eval',
              '',
            ],);
            const goneNumber = ended.pid;
            await endedWith(ended,);
            expect(goneNumber,).toBeDefined();
            await writeFile(join(folder.waiting, '.98-a-round.claim',), `${String(goneNumber,)} 0\n`,);
            /**
             What the starter printed.
             */
            const ran = await runTheStarter({
              folder,
              failedStartsBeforeSetAside: A_BOUND_NO_CONTROL_MEANS_TO_REACH,
            },);
            expect(ran.stdout,).toContain(`the claim on the held file 98-a-round named the process ${String(goneNumber,)}, which is gone, so this pass took it again`,);
            expect(ran.stdout,).toContain('started the held batch a-round',);
            expect(await readdir(folder.waiting,),).toEqual([],);
            expect(await readdir(folder.started,),).toEqual(['98-a-round',],);
          },
        },),
        it({
          name: 'a pass ended between the claim and the launcher\'s return leaves the file startable by the next pass',
          fn: async () => {
            await using folder = await makeFolder({
              held: { '98-a-round': 'a-round\n', },
              modes: { 'a-round': 'succeeds-slowly', },
              roundsGoing: 25,
            },);
            /**
             The pass the test ends itself, which it started, so the number it ends is the one its own call returned.
             */
            const killed = startTheStarter({
              folder,
              failedStartsBeforeSetAside: A_BOUND_NO_CONTROL_MEANS_TO_REACH,
            },);
            expect(await waitForALineIn({
              path: folder.launches,
              milliseconds: 30_000,
            },),).toBe(true,);
            killed.child.kill('SIGKILL',);
            await endedWith(killed.child,);
            // The claim the killed pass took names a process that is gone, so the next pass takes it again and starts the batch.
            expect(await readdir(folder.waiting,),).toEqual(['.98-a-round.claim', '98-a-round',],);
            /**
             What the next pass printed.
             */
            const ran = await runTheStarter({
              folder,
              failedStartsBeforeSetAside: A_BOUND_NO_CONTROL_MEANS_TO_REACH,
            },);
            expect(ran.stdout,).toContain('which is gone, so this pass took it again',);
            expect(ran.stdout,).toContain('started the held batch a-round',);
            expect(await readdir(folder.waiting,),).toEqual([],);
            expect(await readdir(folder.started,),).toEqual(['98-a-round',],);
          },
        },),
        it({
          name: 'a claim a pass cannot read is not one it takes, and the line names the file and why',
          fn: async () => {
            await using folder = await makeFolder({
              held: { '98-a-round': 'a-round\n', },
              modes: { 'a-round': 'succeeds', },
              roundsGoing: 25,
            },);
            await writeFile(join(folder.waiting, '.98-a-round.claim',), 'a holder this package never wrote\n',);
            /**
             What the starter printed.
             */
            const ran = await runTheStarter({
              folder,
              failedStartsBeforeSetAside: A_BOUND_NO_CONTROL_MEANS_TO_REACH,
            },);
            expect(ran.stdout,).toContain('the claim on the held file 98-a-round (',);
            expect(ran.stdout,).toContain('could not be read (its content names no process number and start tick), so nothing is started for it',);
            expect(ran.stdout,).not.toContain('starting the held batch',);
            // The entry waits in the queue rather than being started on a claim no pass could read, and its claim is left as it was.
            expect(await readdir(folder.waiting,),).toEqual(['.98-a-round.claim', '98-a-round',],);
            expect(await readFile(join(folder.waiting, '.98-a-round.claim',), 'utf8',),).toBe('a holder this package never wrote\n',);
            expect(await readdir(folder.started,),).toEqual([],);
          },
        },),
        it({
          name: 'a held file a person put back into the waiting folder starts its batch again and counts its failed starts from nothing',
          fn: async () => {
            await using folder = await makeFolder({
              held: {},
              modes: { 'a-round': 'fails', },
              roundsGoing: 25,
            },);
            // A set-aside record moved back by hand, which is what the round leaves a person able to do.
            await writeFile(join(folder.waiting, '98-a-round',), `${JSON.stringify({
              file: '98-a-round',
              batch: 'a-round',
              failedStarts: 7,
              reason: 'Error: the batch list could not be read',
            },)}\n`,);
            /**
             What the starter printed.
             */
            const ran = await runTheStarter({
              folder,
              failedStartsBeforeSetAside: A_BOUND_NO_CONTROL_MEANS_TO_REACH,
            },);
            expect(ran.stdout,).toContain('the held file 98-a-round holds a set-aside record, so this pass starts its batch a-round again and counts its failed starts from nothing',);
            // The batch's name reached the launcher, not the record's JSON, and its first failed start counts from one.
            expect((await readFile(folder.launches, 'utf8',)).split('\n',)
              .filter(function isALaunch(line,) {
                return line !== '';
              },),).toEqual(['a-round',],);
            expect(ran.stdout,).toContain('NOT STARTED: a-round (Error: the batch list could not be read)',);
            expect(ran.stdout,).toContain(`(1 of ${String(A_BOUND_NO_CONTROL_MEANS_TO_REACH,)} failed starts)`,);
            /**
             What the count of the entry put back holds.
             */
            const counted = JSON.parse(await readFile(
              join(folder.waiting, '.98-a-round.failed-starts',),
              'utf8',
            ),) as unknown;
            expect(counted,).toMatchObject({ failedStarts: 1, },);
          },
        },),
        //region A pass whose start of an entry fails

        it({
          name: 'a pass whose first entry fails to start starts the entry behind it in the same pass',
          fn: async () => {
            await using folder = await makeFolder({
              held: {
                '98-a-round': 'a-round\n',
                '99-b-round': 'b-round\n',
              },
              modes: {
                'a-round': 'fails',
                'b-round': 'succeeds',
              },
              roundsGoing: 25,
            },);
            // One pass at the pace of one batch, which 25 rounds going name: a start that failed is no batch of that pace, so this
            // pass reaches the entry behind the one that failed.
            /**
             What the one pass printed.
             */
            const ran = await runTheStarter({
              folder,
              failedStartsBeforeSetAside: A_BOUND_NO_CONTROL_MEANS_TO_REACH,
            },);
            expect(ran.stdout,).toContain('NOT STARTED: a-round (Error: the batch list could not be read)',);
            expect(ran.stdout,).toContain('started the held batch b-round; its file 99-b-round moved to the folder of started batches',);
            expect(await readdir(folder.started,),).toEqual(['99-b-round',],);
            // The entry that failed kept its file and its count, and never left the queue.
            expect((await readdir(folder.waiting,)).toSorted(),).toEqual(['.98-a-round.failed-starts', '98-a-round',],);
          },
        },),
        it({
          name: 'the entry whose start failed keeps its file, its place and its count, and the next pass names the launcher\'s reason for it again',
          fn: async () => {
            await using folder = await makeFolder({
              held: {
                '98-a-round': 'a-round\n',
                '99-b-round': 'b-round\n',
              },
              modes: {
                'a-round': 'fails',
                'b-round': 'succeeds',
              },
              roundsGoing: 25,
            },);
            /**
             What the first pass printed.
             */
            const first = await runTheStarter({
              folder,
              failedStartsBeforeSetAside: A_BOUND_NO_CONTROL_MEANS_TO_REACH,
            },);
            expect(first.stdout,).toContain('NOT STARTED: a-round (Error: the batch list could not be read); its file 98-a-round stays in the waiting folder (1 failed start)',);
            expect((await readdir(folder.waiting,)).toSorted(),).toEqual(['.98-a-round.failed-starts', '98-a-round',],);
            /**
             What the count beside the held file holds, which is the launcher's own reason and the count.
             */
            const counted = JSON.parse(await readFile(
              join(folder.waiting, '.98-a-round.failed-starts',),
              'utf8',
            ),) as unknown;
            expect(counted,).toMatchObject({
              file: '98-a-round',
              batch: 'a-round',
              failedStarts: 1,
              reason: 'Error: the batch list could not be read',
            },);
            // The second pass tries that entry again at the head of the queue, counts its failed start and names it with the same
            // reason the launcher gave.
            /**
             What the second pass printed.
             */
            const second = await runTheStarter({
              folder,
              failedStartsBeforeSetAside: A_BOUND_NO_CONTROL_MEANS_TO_REACH,
            },);
            expect(second.stdout,).toContain('NOT STARTED: a-round (Error: the batch list could not be read); its file 98-a-round stays in the waiting folder (2 failed starts)',);
            expect(await readdir(folder.started,),).toEqual(['99-b-round',],);
            // One launch of the launcher for that entry in each pass, and one for the entry behind it in the first.
            expect((await readFile(folder.launches, 'utf8',)).split('\n',)
              .filter(function isALaunch(line,) {
                return line !== '';
              },),).toEqual(['a-round', 'b-round', 'a-round',],);
          },
        },),
        it({
          name: 'every entry stays in the queue with its count and nothing is set aside when the launcher itself is gone, over more passes than the count',
          fn: async () => {
            await using folder = await makeFolder({
              held: {
                '98-a-round': 'a-round\n',
                '99-b-round': 'b-round\n',
                '100-c-round': 'c-round\n',
              },
              modes: {},
              roundsGoing: 25,
            },);
            // The launcher the day-old cleaner had removed on 2026-12-02: the path the starter is given holds nothing, so every start
            // of every entry fails in the launcher itself.
            await rm(folder.launcher,);
            /**
             What the whole run printed, over more passes than the count the merge shipped.
             */
            const ran = await runTheStarter({
              folder,
              failedStartsBeforeSetAside: THE_COUNT_THE_MERGE_SHIPPED,
              passes: PASSES_OVER_THE_COUNT_THE_MERGE_SHIPPED,
            },);
            expect(ran.status,).toBe(0,);
            // Every entry is still there, with its count beside it, and no file has left the queue.
            expect((await readdir(folder.waiting,)).toSorted(),).toEqual([
              '.100-c-round.failed-starts',
              '.98-a-round.failed-starts',
              '.99-b-round.failed-starts',
              '100-c-round',
              '98-a-round',
              '99-b-round',
            ],);
            expect(await readdir(folder.started,),).toEqual([],);
            // Each pass named the launcher's own reason and counted the failed start, so the count of one entry is the passes made.
            // The reason is the one `node /home/a/launcher.ts` printed for a path nothing is at, taken from a real invocation.
            expect(ran.stdout,).toContain(`its file 98-a-round stays in the waiting folder (${String(PASSES_OVER_THE_COUNT_THE_MERGE_SHIPPED,)} failed starts)`,);
            expect(ran.stdout,).toContain('Error: Cannot find module',);
          },
        },),
        it({
          name: 'a failed start costs the pass none of the batches its pace allows',
          fn: async () => {
            await using folder = await makeFolder({
              held: {
                '98-a-round': 'a-round\n',
                '99-b-round': 'b-round\n',
                '100-c-round': 'c-round\n',
                '101-d-round': 'd-round\n',
                '102-e-round': 'e-round\n',
              },
              modes: { 'a-round': 'fails', },
              roundsGoing: FEWER_ROUNDS_THAN_KEEP_A_PASS_TO_ONE_BATCH,
            },);
            // Fewer rounds going than the 25 that keep a pass to one batch, so this pass may take four: the entry whose start failed
            // is no batch of that pace, and the four entries behind it are started by this same pass.
            /**
             What the one pass printed.
             */
            const ran = await runTheStarter({
              folder,
              failedStartsBeforeSetAside: A_BOUND_NO_CONTROL_MEANS_TO_REACH,
            },);
            expect(ran.stdout,).toContain('NOT STARTED: a-round (Error: the batch list could not be read)',);
            expect((await readdir(folder.started,)).toSorted(),).toEqual([
              '100-c-round',
              '101-d-round',
              '102-e-round',
              '99-b-round',
            ],);
            expect((await readdir(folder.waiting,)).toSorted(),).toEqual(['.98-a-round.failed-starts', '98-a-round',],);
          },
        }),

        //endregion A pass whose start of an entry fails
      ],
    },),
  ],
},);
