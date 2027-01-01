/**
 The command that names a held batch the pool refuses past one pass, and the two lines it prints.

 A waiting folder and a gate of the test's own are read, and the gate is a stand-in program: no run is started, no manager is asked,
 and no folder under `${HOME}/temp/agent` is read.

 @module
 */

import { execFile, } from 'node:child_process';
import {
  chmod,
  mkdir,
  mkdtemp,
  rm,
  utimes,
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
  HELD_SECONDS,
  noCandidateLineOf,
  overflowCandidateLineOf,
} from '../dist/final/node/index.mjs';

/**
 Specialized promisified `execFile`, typed through Node's own adapter contract.
 */
const promisifyExecFile: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;
const execFileAsync = promisifyExecFile(execFile,);

/**
 A waiting folder with the held files a test describes, and a gate that answers the way it says.

 @param request - how long each held file has waited, and what the gate answers

 @returns the folder and how to remove it

 @example
 ```ts
 await using folder = await makeFolder({ waited: { '98-a-round': 620 }, gateSays: 'no' },);
 ```
 */
async function makeFolder({
  waited,
  gateSays,
}: {
  readonly waited: Readonly<Record<string, number>>;
  readonly gateSays: 'yes' | 'no';
}): Promise<{
  readonly path: string;
  readonly waiting: string;
  readonly gate: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>
}> {
  /**
   The folder.
   */
  const path = await mkdtemp(join(scratchRoot(), 'pi-overflow-',),);
  /**
   The folder of held batches.
   */
  const waiting = join(path, 'waiting',);
  await mkdir(waiting, { recursive: true, },);
  await Promise.all(Object.entries(waited,)
    .map(async function writeOne([file, seconds,],) {
      /**
       The held file's path.
       */
      const held = join(waiting, file,);
      await writeFile(held, `${file.slice(file.indexOf('-') + 1,)}\n`,);
      /**
       When it was last written, which is what its wait is read from.
       */
      const written = new Date(Date.now() - (seconds * 1_000),);
      await utimes(held, written, written,);
    },));
  /**
   The stand-in gate.
   */
  const gate = join(path, 'gate.ts',);
  await writeFile(gate, `console.log(${JSON.stringify(gateSays,)});\nconsole.log('the pool cut 2 run(s) in the last 15 minutes; the resume loop is active');\n`,);
  await chmod(gate, 0o700,);
  return {
    path,
    waiting,
    gate,
    async [Symbol.asyncDispose]() {
      await rm(path, { recursive: true, force: true, },);
    },
  };
}

/**
 Runs the command as a program.

 @param request - the folder it reads, and how long it may wait

 @returns the status and both streams

 @example
 ```ts
 const ran = await runTheCommand({ folder, boundSeconds: 3 },);
 ```
 */
async function runTheCommand({
  folder,
  boundSeconds,
  runsFolder,
}: {
  readonly folder: {
    readonly path: string;
    readonly waiting: string;
    readonly gate: string;
  };
  readonly boundSeconds: number;
  readonly runsFolder: string;
}): Promise<{
  readonly status: number;
  readonly stdout: string;
  readonly stderr: string;
}> {
  try {
    /**
     What the command printed.
     */
    const done = await execFileAsync(process.execPath, [
      new URL('name-held-batches-the-pool-refuses-past-one-pass.ts', import.meta.url,).pathname,
      `--waiting-folder=${folder.waiting}`,
      `--gate=${folder.gate}`,
      `--runs-folder=${runsFolder}`,
      `--bound-seconds=${String(boundSeconds,)}`,
      '--period-seconds=1',
    ], {
      cwd: folder.path,
      env: {
        PATH: [dirname(process.execPath,), '/usr/bin',].join(delimiter,),
        HOME: folder.path,
        DBUS_SESSION_BUS_ADDRESS: '',
      },
      encoding: 'utf8',
      timeout: 120_000,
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

await describe({
  name: '',
  children: [
    describe({
      name: 'the two lines the command prints',
      children: [
        it({
          name: 'name the file, how long it waited and why the pool refuses it, cut to what a line carries',
          fn: async () => {
            expect(overflowCandidateLineOf({
              file: '98-a-round',
              waitedSeconds: 620,
              why: 'the pool cut 2 run(s) in the last 15 minutes; the resume loop is active',
            },),).toBe('OVERFLOW CANDIDATE: 98-a-round has waited 620 seconds, and the pool refuses it: the pool cut 2 run(s) in the last 15 minutes; the resume loop is active',);
            expect(overflowCandidateLineOf({ file: 'a', waitedSeconds: 1, why: 'x'.repeat(400,), },),).toHaveLength('OVERFLOW CANDIDATE: a has waited 1 seconds, and the pool refuses it: '.length + 200,);
          },
        },),
        it({
          name: 'say that no held batch was refused past one pass before the bound',
          fn: async () => {
            expect(noCandidateLineOf({ boundSeconds: 3_600.5, },),).toBe('no held batch was refused by the pool past one pass before the bound of 3600 seconds',);
          },
        },),
        it({
          name: 'wait for one pass of the starter and the time its longest pass took, which is the wait the owner set',
          fn: async () => {
            expect(HELD_SECONDS,).toBe(400,);
          },
        },),
      ],
    },),
    describe({
      name: 'name-held-batches-the-pool-refuses-past-one-pass',
      children: [
        it({
          name: 'names the held batch that waited past one pass and that the gate refuses, and names none that has waited less',
          fn: async () => {
            await using folder = await makeFolder({
              waited: {
                '98-a-round': 620,
                '99-b-round': 100,
              },
              gateSays: 'no',
            },);
            /**
             What the command printed.
             */
            const ran = await runTheCommand({
              folder,
              boundSeconds: 5,
              runsFolder: join(folder.path, 'runs',),
            },);
            expect(ran.status,).toBe(0,);
            expect(ran.stdout.split('\n',)
              .filter(function isACandidate(line,) {
                return line.startsWith('OVERFLOW CANDIDATE:',);
              },),).toHaveLength(1,);
            expect(ran.stdout,).toContain('OVERFLOW CANDIDATE: 98-a-round has waited');
            expect(ran.stdout,).not.toContain('99-b-round',);
          },
        },),
        it({
          name: 'names none when the gate allows the batch, however long it has waited',
          fn: async () => {
            await using folder = await makeFolder({
              waited: { '98-a-round': 620, },
              gateSays: 'yes',
            },);
            /**
             What the command printed.
             */
            const ran = await runTheCommand({
              folder,
              boundSeconds: 2,
              runsFolder: join(folder.path, 'runs',),
            },);
            expect(ran.status,).toBe(0,);
            expect(ran.stdout,).toContain('no held batch was refused by the pool past one pass before the bound of 2 seconds',);
            expect(ran.stdout,).not.toContain('OVERFLOW CANDIDATE',);
          },
        },),
        it({
          name: 'stops and says what the gate did when the gate cannot answer, rather than naming a batch on its silence',
          fn: async () => {
            await using folder = await makeFolder({
              waited: { '98-a-round': 620, },
              gateSays: 'no',
            },);
            /**
             A gate that fails, which is the shape the day-old cleaner left of a tool.
             */
            const gate = join(folder.path, 'gate-that-fails.ts',);
            await writeFile(gate, `console.error('Error: the gate is gone');\nprocess.exitCode = 1;\n`,);
            /**
             What the command answered.
             */
            const ran = await runTheCommand({
              folder: { ...folder, gate, },
              boundSeconds: 2,
              runsFolder: join(folder.path, 'runs',),
            },);
            expect(ran.status,).not.toBe(0,);
            expect(ran.stderr,).toContain('the gate could not answer (Error: the gate is gone), so no held batch is named.',);
            expect(ran.stdout,).not.toContain('OVERFLOW CANDIDATE',);
          },
        },),
      ],
    },),
  ],
},);
