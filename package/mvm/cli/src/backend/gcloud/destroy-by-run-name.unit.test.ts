/**
 Destroying every Google Cloud machine one run-commit name made: machines of
 that name by their run label, never a longer name, a cut name, a create whose
 insert operation Google accepted but whose machine is not listed yet, none,
 and a machine that could not be ended.

 Every case runs the built `mvm` against the `gcloud` stand-in in a disposable
 home. No provider is reached and no machine exists anywhere.

 @module
 */

import {
  mkdir,
  readdir,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  createSandbox,
  runCli,
  type Sandbox,
} from '../../fixture.cli-harness.ts';
import { it, } from '../../fixture.test-limits.ts';
import {
  gcloudCalls,
  gcloudEnv,
  prepareGcloudWorld,
  readGcloudWorld,
  type GcloudWorld,
  type WorldInstance,
} from './fixture.gcloud-world.ts';

//region Constants

/**
 The zone every machine of these cases stands in.
 */
const ZONE = 'northamerica-northeast1-a';

/**
 The second zone a machine of two zones stands in.
 */
const OTHER_ZONE = 'northamerica-northeast1-b';

/**
 Mark of this case's data folder, carried by every run-commit machine.
 */
const HOST_MARK = '0123456789abcdef';

/**
 The run name `byname-1-of-1`, which a longer name begins with.
 */
const RUN_NAME = 'byname-1-of-1';

/**
 The longer run name beside {@link RUN_NAME}.
 */
const LONGER_RUN_NAME = 'byname-1-of-10';

/**
 A run name whose machine name is cut to the provider's character budget before its random digits.
 */
const CUT_RUN_NAME = `bynamecut${'a'.repeat(43,)}-1-of-1`;

/**
 A different run name whose name is cut to the same first characters as {@link CUT_RUN_NAME}.
 */
const CUT_OTHER_RUN = `bynamecut${'a'.repeat(43,)}-1-of-2`;

/**
 Deadline of the operations list in the case where it hangs once.
 */
const LATE_OPERATIONS_TIMEOUT_MS = 1_000;

/**
 Longest the retry of an unanswered operations list waits.
 */
const LATE_OPERATIONS_ANSWER_WAIT_MS = 8_000;

/**
 Pause between the two tries of that operations list.
 */
const LATE_OPERATIONS_ANSWER_PAUSE_MS = 1;

//endregion Constants

//region Fixtures

/**
 One run-commit machine carrying its run name in the label a `run-commit` puts on it.

 @param input - machine name, run name and zone

 @returns the stand-in machine record

 @example
 ```ts
 runMachine({ name: 'mvm-byname-e1234abcd', runName: 'byname-1-of-1' });
 ```
 */
function runMachine({
  name,
  runName,
  zone = ZONE,
}: {
  readonly name: string;
  readonly runName: string;
  readonly zone?: string;
},): WorldInstance {
  return {
    labels: {
      'mvm-run-commit': runName,
      'mvm-run-host': HOST_MARK,
      mvm: 'true',
    },
    machineType: 'n4-highcpu-4',
    name,
    zone,
  };
}

/**
 Writes the world with the two standard zones and the scenario's own machines.

 @param input - sandbox and world fields

 @returns state directory of the stand-in

 @example
 ```ts
 const state = await prepareZonedWorld({ sandbox, world: { instances: [] } });
 ```
 */
async function prepareZonedWorld({
  sandbox,
  world,
}: {
  readonly sandbox: Sandbox;
  readonly world: GcloudWorld;
},): Promise<string> {
  return await prepareGcloudWorld({
    sandbox,
    world: {
      zones: [
        {
          name: ZONE,
          region: 'northamerica-northeast1',
        },
        {
          name: OTHER_ZONE,
          region: 'northamerica-northeast1',
        },
      ],
      ...world,
    },
  },);
}

/**
 Writes a folder this host kept under one machine's name, holding one file.

 @param input - sandbox and machine name without mvm's prefix

 @returns the folder's path

 @example
 ```ts
 const folder = await machineFolder({ name: 'byname-1-of-1-e01a2b3c4', sandbox });
 ```
 */
async function machineFolder({
  name,
  sandbox,
}: {
  readonly name: string;
  readonly sandbox: Sandbox;
},): Promise<string> {
  /**
   Folder this host keeps under that machine's name.
   */
  const folder = join(
    sandbox.vms,
    name,
  );
  await mkdir(
    folder,
    { recursive: true, },
  );
  await writeFile(
    join(
      folder,
      'kept.txt',
    ),
    'kept\n',
  );
  return folder;
}

/**
 Writes a ready Google Cloud provider record for one machine name.

 @param input - sandbox and machine name without mvm's prefix

 @returns the records folder

 @example
 ```ts
 const records = await plantRecord({ name: 'byname-1-of-1-e01a2b3c4', sandbox });
 ```
 */
async function plantRecord({
  name,
  sandbox,
}: {
  readonly name: string;
  readonly sandbox: Sandbox;
},): Promise<string> {
  /**
   Folder holding the records of this case.
   */
  const records = join(
    sandbox.home,
    'provider-records',
  );
  await mkdir(
    records,
    { recursive: true, },
  );
  await writeFile(
    join(
      records,
      `${name}.json`,
    ),
    `${JSON.stringify({
      attempt: 'a',
      createdAt: '2026-12-26T12:00:00+00:00',
      name,
      pid: 1,
      processStart: '1',
      provider: 'gcloud',
      state: 'ready',
      version: 1,
    }, null, 2,)}\n`,
  );
  return records;
}

/**
 Runs one `mvm --backend gcloud destroy --by run-name` command in a case.

 @param input - run name, sandbox and stand-in state

 @returns the command's result

 @example
 ```ts
 const result = await destroyRunName({ name: RUN_NAME, sandbox, state });
 ```
 */
async function destroyRunName({
  env = {},
  name,
  sandbox,
  state,
}: {
  readonly env?: Readonly<Record<string, string>>;
  readonly name: string;
  readonly sandbox: Sandbox;
  readonly state: string;
},) {
  return await runCli({
    args: [
      'destroy',
      '--by',
      'run-name',
      name,
    ],
    backendWords: ['--backend', 'gcloud',],
    env: {
      ...gcloudEnv({ state, },),
      MVM_PROVIDER_RECORDS_DIR: join(
        sandbox.home,
        'provider-records',
      ),
      ...env,
    },
    sandbox,
  },);
}

/**
 Names of the machines the stand-in still lists.

 @param state - state directory of the stand-in

 @returns machine names in listing order

 @example
 ```ts
 const left = await machineNames(state);
 ```
 */
async function machineNames(state: string,): Promise<readonly string[]> {
  return ((await readGcloudWorld({ state, },)).instances ?? []).map(function nameOf(instance,) {
    return instance.name;
  },);
}

//endregion Fixtures

await describe({
  name: 'destroy by run-name',
  concurrency: 1,
  children: [
    it({
      name: 'ends both machines of one run name, and takes their folders and records',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         First machine of the run, in the first zone.
         */
        const first = 'byname-1-of-1-e01a2b3c4';
        /**
         Second machine of the run, in the second zone after a spot machine was taken away.
         */
        const second = 'byname-1-of-1-e05f6a7b8';
        const state = await prepareZonedWorld({
          sandbox,
          world: {
            instances: [
              runMachine({
                name: `mvm-${first}`,
                runName: RUN_NAME,
              },),
              runMachine({
                name: `mvm-${second}`,
                runName: RUN_NAME,
                zone: OTHER_ZONE,
              },),
            ],
          },
        },);
        await machineFolder({
          name: first,
          sandbox,
        },);
        await machineFolder({
          name: second,
          sandbox,
        },);
        const records = await plantRecord({
          name: first,
          sandbox,
        },);
        await plantRecord({
          name: second,
          sandbox,
        },);
        const result = await destroyRunName({
          name: RUN_NAME,
          sandbox,
          state,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(await machineNames(state,),).toEqual([],);
        expect(await readdir(sandbox.vms,),).toEqual([],);
        expect(await readdir(records,),).toEqual([],);
        /**
         Deletes the stand-in recorded for both machines.
         */
        const deletes = (await gcloudCalls({ state, },)).filter(function isDelete(call,) {
          return (call[0] === 'compute') && (call[1] === 'instances') && (call[2] === 'delete');
        },);
        expect(deletes,).toHaveLength(2,);
      },
    },),
    it({
      name: 'never takes a longer run name along: byname-1-of-1 is not byname-1-of-10',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         Machine of the run name asked for.
         */
        const mine = 'byname-1-of-1-e01a2b3c4';
        /**
         Machine of the longer run name beside it.
         */
        const longer = 'byname-1-of-10-e05f6a7b8';
        const state = await prepareZonedWorld({
          sandbox,
          world: {
            instances: [
              runMachine({
                name: `mvm-${mine}`,
                runName: RUN_NAME,
              },),
              runMachine({
                name: `mvm-${longer}`,
                runName: LONGER_RUN_NAME,
              },),
            ],
          },
        },);
        const longerFolder = await machineFolder({
          name: longer,
          sandbox,
        },);
        const records = await plantRecord({
          name: longer,
          sandbox,
        },);
        const result = await destroyRunName({
          name: RUN_NAME,
          sandbox,
          state,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(await machineNames(state,),).toEqual([`mvm-${longer}`,],);
        expect(await readdir(sandbox.vms,),).toContain(longer,);
        expect((await readdir(longerFolder,)).length,).toBe(1,);
        expect((await readdir(records,)).length,).toBe(1,);
      },
    },),
    it({
      name: 'ends a machine whose name was cut to fit, by its run label, and leaves another run cut to the same characters',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         Machine name words cut to the provider's budget.
         */
        const head = CUT_RUN_NAME.slice(
          0,
          49,
        );
        /**
         Machine of the run name asked for, whose whole name lives in its label.
         */
        const mine = `${head}-e01a2b3c4`;
        /**
         Machine of another run, cut to the same head.
         */
        const other = `${head}-e05f6a7b8`;
        const state = await prepareZonedWorld({
          sandbox,
          world: {
            instances: [
              runMachine({
                name: `mvm-${mine}`,
                runName: CUT_RUN_NAME,
              },),
              runMachine({
                name: `mvm-${other}`,
                runName: CUT_OTHER_RUN,
              },),
            ],
          },
        },);
        const result = await destroyRunName({
          name: CUT_RUN_NAME,
          sandbox,
          state,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(await machineNames(state,),).toEqual([`mvm-${other}`,],);
      },
    },),
    it({
      name: 'finds a create Google accepted whose machine is not listed yet and ends it',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         Machine whose insert operation Google accepted and whose listing does not carry it yet.
         */
        const pending = 'byname-1-of-1-e01a2b3c4';
        const state = await prepareZonedWorld({
          sandbox,
          world: {
            instances: [],
            pendingCreates: [runMachine({
              name: `mvm-${pending}`,
              runName: RUN_NAME,
            },),],
          },
        },);
        const result = await destroyRunName({
          name: RUN_NAME,
          sandbox,
          state,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(await machineNames(state,),).toEqual([],);
        /**
         Calls the stand-in recorded.
         */
        const calls = await gcloudCalls({ state, },);
        /**
         The questions for operations.
         */
        const asked = calls.filter(function listsOperations(call,) {
          return (call[0] === 'compute') && (call[1] === 'operations') && (call[2] === 'list');
        },);
        expect(asked.length,).toBeGreaterThan(0,);
        // Without the filter Google answers every operation the project ever had.
        expect(asked.every(function asksForUnfinishedCreates(call,) {
          return call.includes('--filter=operationType=insert AND status!=DONE',);
        },),).toBe(true,);
        expect(calls.some(function deletesPending(call,) {
          return (call[0] === 'compute') && (call[1] === 'instances')
            && (call[2] === 'delete') && call.includes(`mvm-${pending}`,);
        },),).toBe(true,);
      },
    },),
    it({
      name: 'ends a machine whose create ends between the two lists it reads',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         Machine that stands in no list until the create list is read, whose create has then ended.
         */
        const pending = 'byname-1-of-1-e01a2b3c4';
        const state = await prepareZonedWorld({
          sandbox,
          world: {
            instances: [],
            pendingCreates: [runMachine({
              name: `mvm-${pending}`,
              runName: RUN_NAME,
            },),],
            pendingCreatesEndUnseen: true,
          },
        },);
        const result = await destroyRunName({
          name: RUN_NAME,
          sandbox,
          state,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(await machineNames(state,),).toEqual([],);
      },
    },),
    it({
      name: 'waits for a create that is still on its way, and ends its machine',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         Machine whose create is still on its way at the first two looks.
         */
        const pending = 'byname-1-of-1-e01a2b3c4';
        const state = await prepareZonedWorld({
          sandbox,
          world: {
            instances: [],
            operationListsBeforeListed: 2,
            pendingCreates: [runMachine({
              name: `mvm-${pending}`,
              runName: RUN_NAME,
            },),],
          },
        },);
        const result = await destroyRunName({
          name: RUN_NAME,
          sandbox,
          state,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(await machineNames(state,),).toEqual([],);
      },
    },),
    it({
      name: 'ends the machine it finds and fails when a zone did not answer',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         Machine of the run in the zone that answers.
         */
        const pending = 'byname-1-of-1-e01a2b3c4';
        const state = await prepareZonedWorld({
          sandbox,
          world: {
            instances: [runMachine({
              name: `mvm-${pending}`,
              runName: RUN_NAME,
            },),],
            zoneFailures: { [OTHER_ZONE]: 'the zone did not answer', },
          },
        },);
        const result = await destroyRunName({
          name: RUN_NAME,
          sandbox,
          state,
        },);
        expect(result.exitCode,).not.toBe(0,);
        expect(result.stderr,).toContain('not every Google Cloud zone answered',);
        expect(await machineNames(state,),).toEqual([],);
      },
    },),
    it({
      name: 'says in one line that no machine of the run name stands, and ends with status 0',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const state = await prepareZonedWorld({
          sandbox,
          world: { instances: [], },
        },);
        const result = await destroyRunName({
          name: RUN_NAME,
          sandbox,
          state,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stdout,).toContain(`no Google Cloud machine was made by run-commit ${RUN_NAME}`,);
        expect(result.stdout.trim()
          .split('\n',),).toHaveLength(1,);
      },
    },),
    it({
      name: 'ends a listed machine when the operations list cannot be read, and says so',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         Machine the instances list still shows.
         */
        const machine = 'byname-1-of-1-e01a2b3c4';
        const state = await prepareZonedWorld({
          sandbox,
          world: {
            instances: [runMachine({
              name: `mvm-${machine}`,
              runName: RUN_NAME,
            },),],
            operationsFails: 'the operations list refused',
          },
        },);
        const result = await destroyRunName({
          name: RUN_NAME,
          sandbox,
          state,
        },);
        expect(result.exitCode,).not.toBe(0,);
        expect(result.stderr,).toContain('operations list',);
        expect(result.stderr,).toContain('may still be on its way',);
        expect(await machineNames(state,),).toEqual([],);
      },
    },),
    it({
      name: 'ends a machine only the operations list knows when the instances list cannot be read, and says so',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         Machine whose create Google accepted and whose listing the instances list does not answer.
         */
        const pending = 'byname-1-of-1-e01a2b3c4';
        const state = await prepareZonedWorld({
          sandbox,
          world: {
            instances: [],
            listFails: 'the instances list refused',
            pendingCreates: [runMachine({
              name: `mvm-${pending}`,
              runName: RUN_NAME,
            },),],
          },
        },);
        const result = await destroyRunName({
          name: RUN_NAME,
          sandbox,
          state,
        },);
        expect(result.exitCode,).not.toBe(0,);
        expect(result.stderr,).toContain('instances list',);
        expect(result.stderr,).toContain('may still be on its way',);
        expect(await machineNames(state,),).toEqual([],);
      },
    },),
    it({
      name: 'ends nothing when both lists cannot be read and says so',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         Machine the instances list would show when it answered.
         */
        const machine = 'byname-1-of-1-e01a2b3c4';
        const state = await prepareZonedWorld({
          sandbox,
          world: {
            instances: [runMachine({
              name: `mvm-${machine}`,
              runName: RUN_NAME,
            },),],
            listFails: 'the instances list refused',
            operationsFails: 'the operations list refused',
          },
        },);
        const result = await destroyRunName({
          name: RUN_NAME,
          sandbox,
          state,
        },);
        expect(result.exitCode,).not.toBe(0,);
        expect(result.stderr,).toContain('nothing was ended',);
        expect(await machineNames(state,),).toEqual([`mvm-${machine}`,],);
      },
    },),
    it({
      name: 'asks the operations list again after it hangs past its deadline and ends the machine',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         Machine the instances list shows.
         */
        const machine = 'byname-1-of-1-e01a2b3c4';
        const state = await prepareZonedWorld({
          sandbox,
          world: {
            instances: [runMachine({
              name: `mvm-${machine}`,
              runName: RUN_NAME,
            },),],
            operationsListHangsTimes: 1,
          },
        },);
        const result = await destroyRunName({
          env: {
            MVM_GCLOUD_ANSWER_PAUSE_MS: String(LATE_OPERATIONS_ANSWER_PAUSE_MS,),
            MVM_GCLOUD_ANSWER_WAIT_MS: String(LATE_OPERATIONS_ANSWER_WAIT_MS,),
            MVM_GCLOUD_LIST_TIMEOUT_MS: String(LATE_OPERATIONS_TIMEOUT_MS,),
          },
          name: RUN_NAME,
          sandbox,
          state,
        },);
        expect(result.exitCode === 0 ? '' : result.stderr,).toBe('',);
        expect(result.exitCode,).toBe(0,);
        expect(await machineNames(state,),).toEqual([],);
        /**
         Calls the stand-in recorded.
         */
        const calls = await gcloudCalls({ state, },);
        expect(calls.filter(function listsOperations(call,) {
          return (call[0] === 'compute') && (call[1] === 'operations') && (call[2] === 'list');
        },).length,).toBeGreaterThanOrEqual(2,);
      },
    },),
    it({
      name: 'names the machine it could not end and ends with a failing status',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         Machine whose delete the stand-in refuses.
         */
        const machine = 'byname-1-of-1-e01a2b3c4';
        const state = await prepareZonedWorld({
          sandbox,
          world: {
            deleteFails: 'the stand-in refused the delete',
            instances: [runMachine({
              name: `mvm-${machine}`,
              runName: RUN_NAME,
            },),],
          },
        },);
        const result = await destroyRunName({
          name: RUN_NAME,
          sandbox,
          state,
        },);
        expect(result.exitCode,).not.toBe(0,);
        expect(result.stderr,).toContain(`mvm-${machine}`,);
        expect(await machineNames(state,),).toEqual([`mvm-${machine}`,],);
      },
    },),
  ],
},);
