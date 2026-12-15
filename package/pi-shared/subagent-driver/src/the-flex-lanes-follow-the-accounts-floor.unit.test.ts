/**
 The pool gate as a program against a stand-in Neuralwatt endpoint: the two flex lanes' limits are the account's floors less the
 owner's margin, a failed read closes the lane for that start, and no output of the gate carries the key.

 The gate is the command it is, with a stand-in `systemctl` on a `PATH` of the test's own, so what this reaches is the wiring a
 coordinator's start goes through. The endpoint is a server this file starts, so no test reaches Neuralwatt, and no test reads this
 account's own key: the key is one this file makes up, and its absence from the gate's output is what is asserted.

 @module
 */

import { execFile, } from 'node:child_process';
import {
  chmod,
  mkdir,
  mkdtemp,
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
import { plainFlexIdOf, } from '@monochromatic-dev/pi-shared-model-pool/ts';
import {
  BYTES_IN_A_GIBIBYTE,
  FLEX_FLOOR_ENDPOINT_VARIABLE,
  FLEX_FLOOR_READ_MILLISECONDS_VARIABLE,
  FLEX_LANE_MARGIN,
  FREE_SPACE_FLOOR_BYTES,
  NEURALWATT_DEEPSEEK_FLEX,
  NEURALWATT_KEY_VARIABLE,
  NEURALWATT_KIMI_FLEX,
  POOL_LIMITS_VARIABLE,
  PROVIDER_POOLS,
  roomIn,
} from '../dist/final/node/index.mjs';
import { startAFlexFloorStandIn, } from './flex-floor-endpoint-standing-in-fixture.ts';

/**
 The gate's entry, run from source so the test exercises the same file the task runs.
 */
const GATE = new URL('start-pi-run-when-a-pool-has-room.ts', import.meta.url,).pathname;

/**
 Specialized promisified `execFile`, typed through Node's own adapter contract.
 */
const promisifyExecFile: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;
const execFileAsync = promisifyExecFile(execFile,);

/**
 The bound this file gives a read, in milliseconds: long enough that a stall of a loaded machine is no failed read.
 */
const THE_BOUND_THIS_FILE_GIVES = 60_000;

/**
 The stand-in key the gate reads with, which no real account holds and which nothing may print.
 */
const A_STAND_IN_KEY = 'sk-stand-in-of-this-test-do-not-print';

/**
 A folder a test throws away, holding the stand-in programs the gate walks past and the folder it reads processes from.

 @returns the folder

 @example
 ```ts
 await using folder = await makeABareFolder();
 ```
 */
async function makeABareFolder(): Promise<{
  readonly path: string;
  readonly bins: string;
  readonly processes: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>
}> {
  /**
   The folder this test owns.
   */
  const path = await mkdtemp(join(scratchRoot(), 'pi-flex-floor-',),);
  /**
   Where the stand-in programs live.
   */
  const bins = join(path, 'bin',);
  /**
   The process folder, holding no process at all.
   */
  const processes = join(path, 'proc',);
  await mkdir(bins,);
  await mkdir(processes,);
  /**
   The stand-in for `systemctl`, which lists no unit and answers nothing else.
   */
  const systemctl = join(bins, 'systemctl',);
  await writeFile(systemctl, '#!/usr/bin/env bash\nexit 0\n',);
  await chmod(systemctl, 0o700,);
  return {
    path,
    bins,
    processes,
    async [Symbol.asyncDispose]() {
      await rm(
        path,
        { recursive: true, force: true, },
      );
    },
  };
}

/**
 Runs the pool gate with the endpoint and key a test names.

 @param request - the folder the gate runs in, its own words, the endpoint it reads, and the hand limits it is given

 @returns the status and both streams

 @example
 ```ts
 const ran = await runTheGate({ folder, words: ['--counts-only'], endpoint: standIn.url, key: A_STAND_IN_KEY });
 ```
 */
async function runTheGate({
  folder,
  words,
  endpoint,
  key,
  poolLimits,
}: {
  readonly folder: { readonly path: string; readonly bins: string; readonly processes: string };
  readonly words: readonly string[];
  readonly endpoint: string;
  readonly key?: string;
  readonly poolLimits?: string;
}): Promise<{
  readonly status: number;
  readonly stdout: string;
  readonly stderr: string;
}> {
  /**
   The programs the gate may run, then the node that runs it.
   */
  const path = [
    folder.bins,
    dirname(process.execPath,),
    '/usr/bin',
  ].join(delimiter,);
  try {
    /**
     What the gate printed.
     */
    const done = await execFileAsync(process.execPath, [
      GATE,
      ...words,
    ], {
      cwd: folder.path,
      env: {
        PATH: path,
        HOME: folder.path,
        PI_RUNS_PROCESS_FOLDER: folder.processes,
        PI_RUNS_FREE_SPACE_BYTES: String(FREE_SPACE_FLOOR_BYTES + BYTES_IN_A_GIBIBYTE,),
        [FLEX_FLOOR_ENDPOINT_VARIABLE]: endpoint,
        // The bound of the read is widened for this file: what it checks is the wiring, and a scheduler stall of a loaded machine
        // is the machine's and not the wiring's. The shipped bound is asserted in `flex-floor-of-a-lane.unit.test.ts`.
        [FLEX_FLOOR_READ_MILLISECONDS_VARIABLE]: String(THE_BOUND_THIS_FILE_GIVES,),
        ...((key === undefined) ? {} : { [NEURALWATT_KEY_VARIABLE]: key, }),
        ...((poolLimits === undefined) ? {} : { [POOL_LIMITS_VARIABLE]: poolLimits, }),
      },
      encoding: 'utf8',
      timeout: 60_000,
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
 Reads the room the counts line prints for one pool.

 @param stdout - what the gate printed

 @param name - the pool's name

 @returns the room, as the line prints it

 @example
 ```ts
 const room = roomOnTheCountsLine({ stdout: ran.stdout, name: 'neuralwatt-flex' });
 ```
 */
function roomOnTheCountsLine({ stdout, name, }: {
  readonly stdout: string;
  readonly name: string;
},): string {
  /**
   The pool's own entry of the line, which is `<name> <count>/<room>`.
   */
  const entry = stdout.trim()
    .split('; ',)[0]
    ?.split(', ',)
    .find(function isThisPool(one,) {
      return one.startsWith(`${name} `,);
    },);
  if (entry === undefined) {
    throw new Error(`the counts line names no pool called ${name}`,);
  }
  return entry.split('/',)[1] ?? '';
}

/**
 The code the operating system gives a path that is not there, which is what a log nobody wrote answers.

 @param error - what the read threw

 @returns whether the log is simply not there
 */
function isMissing(error: unknown,): boolean {
  return ((typeof error) === 'object') && (error !== null) && ('code' in error) && (error.code === 'ENOENT');
}

/**
 Reads what the gate's stand-in programs logged, which is empty when none ran.

 @param folder - the folder the log is in

 @returns the lines the stand-ins wrote

 @example
 ```ts
 const asked = await programsAsked(folder);
 ```
 */
async function programsAsked(folder: { readonly path: string },): Promise<readonly string[]> {
  try {
    return (await readFile(join(folder.path, 'commands.log',), 'utf8',)).split('\n',)
      .filter(function isLine(line,) {
        return line !== '';
      },);
  }
  catch (error) {
    if (isMissing(error,)) {
      return [];
    }
    throw error;
  }
}

await describe({
  name: 'the two flex lanes follow the account\'s floor',
  children: [
    it({
      name: 'counts the DeepSeek flex lane at a floor of 22 as 20 runs, which is the owner\'s 22-2',
      fn: async () => {
        await using standIn = await startAFlexFloorStandIn({ floor: 22, },);
        await using folder = await makeABareFolder();
        /**
         What the gate answered.
         */
        const ran = await runTheGate({
          folder,
          words: ['--counts-only', '--runs-folder=/nowhere',],
          endpoint: standIn.url,
          key: A_STAND_IN_KEY,
        },);
        expect(ran.status,).toBe(0,);
        expect(roomOnTheCountsLine({
          stdout: ran.stdout,
          name: NEURALWATT_DEEPSEEK_FLEX.name,
        },),).toBe(String(22 - FLEX_LANE_MARGIN,),);
        expect(standIn.asked,).toEqual([plainFlexIdOf(NEURALWATT_DEEPSEEK_FLEX.model,),],);
        expect(await programsAsked(folder,),).toEqual([],);
      },
    },),
    it({
      name: 'counts it as 12 runs at a floor of 14, and names no other lane\'s model',
      fn: async () => {
        await using standIn = await startAFlexFloorStandIn({ floor: 14, },);
        await using folder = await makeABareFolder();
        /**
         What the gate answered.
         */
        const ran = await runTheGate({
          folder,
          words: ['--counts-only', '--runs-folder=/nowhere',],
          endpoint: standIn.url,
          key: A_STAND_IN_KEY,
        },);
        expect(ran.status,).toBe(0,);
        expect(roomOnTheCountsLine({
          stdout: ran.stdout,
          name: NEURALWATT_DEEPSEEK_FLEX.name,
        },),).toBe(String(14 - FLEX_LANE_MARGIN,),);
        expect(standIn.asked,).toHaveLength(1,);
      },
    },),
    it({
      name: 'gives every other pool the room the table gives it, so only the flex lane moves',
      fn: async () => {
        await using standIn = await startAFlexFloorStandIn({ floor: 14, },);
        await using folder = await makeABareFolder();
        /**
         What the gate answered.
         */
        const ran = await runTheGate({
          folder,
          words: ['--counts-only', '--runs-folder=/nowhere',],
          endpoint: standIn.url,
          key: A_STAND_IN_KEY,
        },);
        for (const pool of PROVIDER_POOLS) {
          // The flex lanes are the ones the account answers for; every other row is the caller's own number.
          if (pool.name === NEURALWATT_DEEPSEEK_FLEX.name) {
            continue;
          }
          expect(roomOnTheCountsLine({
            stdout: ran.stdout,
            name: pool.name,
          },),).toBe(String(roomIn(pool,),),);
        }
      },
    },),
    it({
      name: 'closes the lane for that start when the read failed, and says so in one line naming the lane and the failure',
      fn: async () => {
        await using standIn = await startAFlexFloorStandIn({ status: 500, },);
        await using folder = await makeABareFolder();
        /**
         What the gate answered.
         */
        const ran = await runTheGate({
          folder,
          words: ['--counts-only', '--runs-folder=/nowhere',],
          endpoint: standIn.url,
          key: A_STAND_IN_KEY,
        },);
        expect(ran.status,).toBe(0,);
        expect(roomOnTheCountsLine({
          stdout: ran.stdout,
          name: NEURALWATT_DEEPSEEK_FLEX.name,
        },),).toBe('0',);
        expect(ran.stderr,).toContain(
          `${NEURALWATT_DEEPSEEK_FLEX.name}: the account's flex_floor could not be read at this start (the endpoint answered HTTP 500), so this lane takes no new run at this start`,
        );
      },
    },),
    it({
      name: 'closes the lane and says why when no key answers at all',
      fn: async () => {
        await using standIn = await startAFlexFloorStandIn({ floor: 22, },);
        await using folder = await makeABareFolder();
        /**
         What the gate answered, with no key in any home it reads.
         */
        const ran = await runTheGate({
          folder,
          words: ['--counts-only', '--runs-folder=/nowhere',],
          endpoint: standIn.url,
        },);
        expect(roomOnTheCountsLine({
          stdout: ran.stdout,
          name: NEURALWATT_DEEPSEEK_FLEX.name,
        },),).toBe('0',);
        expect(ran.stderr,).toContain(`no key to read it with: no Pi credential for neuralwatt`,);
        expect(standIn.asked,).toEqual([],);
      },
    },),
    it({
      name: 'keeps the caller\'s number and spends no request when the caller set that lane by hand',
      fn: async () => {
        await using standIn = await startAFlexFloorStandIn({ floor: 22, },);
        await using folder = await makeABareFolder();
        /**
         The room the caller gives the lane, which is no number of the account's.
         */
        const byHand = 3;
        /**
         What the gate answered.
         */
        const ran = await runTheGate({
          folder,
          words: ['--counts-only', '--runs-folder=/nowhere',],
          endpoint: standIn.url,
          key: A_STAND_IN_KEY,
          poolLimits: `${NEURALWATT_DEEPSEEK_FLEX.name}=${String(byHand,)}`,
        },);
        expect(roomOnTheCountsLine({
          stdout: ran.stdout,
          name: NEURALWATT_DEEPSEEK_FLEX.name,
        },),).toBe(String(byHand,),);
        expect(standIn.asked,).toEqual([],);
        expect(ran.stderr,).toBe('',);
      },
    },),
    it({
      name: 'sends the key to the endpoint and prints it in neither stream, nor in the bearer form it is sent in',
      fn: async () => {
        await using standIn = await startAFlexFloorStandIn({ floor: 14, },);
        await using folder = await makeABareFolder();
        /**
         What the gate answered.
         */
        const ran = await runTheGate({
          folder,
          words: ['--counts-only', '--runs-folder=/nowhere',],
          endpoint: standIn.url,
          key: A_STAND_IN_KEY,
        },);
        // The request the read made is what proves the key reached the right place; its value is what no output may hold.
        expect(standIn.asked,).toHaveLength(1,);
        expect(ran.stdout,).not.toContain(A_STAND_IN_KEY,);
        expect(ran.stderr,).not.toContain(A_STAND_IN_KEY,);
        expect(ran.stdout,).not.toContain(`Bearer ${A_STAND_IN_KEY}`,);
        expect(ran.stderr,).not.toContain(`Bearer ${A_STAND_IN_KEY}`,);
      },
    },),
    it({
      name: 'reads the Kimi lane only for a start that names its model, and only while the owner has the lane open',
      fn: async () => {
        await using standIn = await startAFlexFloorStandIn({ floor: 22, },);
        await using folder = await makeABareFolder();
        /**
         What the gate answered about a run naming the Kimi model while the owner's closure stands.
         */
        const closed = await runTheGate({
          folder,
          words: [
            '--counts-only',
            '--runs-folder=/nowhere',
            `--provider=${NEURALWATT_KIMI_FLEX.provider}`,
            `--model=${NEURALWATT_KIMI_FLEX.model}`,
          ],
          endpoint: standIn.url,
          key: A_STAND_IN_KEY,
        },);
        expect(closed.status,).toBe(0,);
        expect(standIn.asked,).toEqual([],);
        /**
         The gate's line with the lane reopened by hand, which is the caller's number and no reading.
         */
        const reopened = await runTheGate({
          folder,
          words: ['--counts-only', '--runs-folder=/nowhere',],
          endpoint: standIn.url,
          key: A_STAND_IN_KEY,
          poolLimits: `${NEURALWATT_KIMI_FLEX.name}=${String(NEURALWATT_DEEPSEEK_FLEX.limit,)}`,
        },);
        expect(roomOnTheCountsLine({
          stdout: reopened.stdout,
          name: NEURALWATT_KIMI_FLEX.name,
        },),).toBe(String(NEURALWATT_DEEPSEEK_FLEX.limit,),);
        // The reopened lane is no lane a start that names no model may take, so the hand's number spends no request either.
        expect(standIn.asked,).toEqual([plainFlexIdOf(NEURALWATT_DEEPSEEK_FLEX.model,),],);
      },
    },),
  ],
},);
