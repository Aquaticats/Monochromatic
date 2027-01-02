/**
 OVHcloud listing failures that leave readable machine rows behind.

 A machine row the backend cannot read, and a region whose flavor list cannot be
 read, must not discard unrelated machines. Display callers receive the verified
 rows through IncompleteListingError, while name checks, creates, cleanup and
 destructive commands keep refusing because a missing row can change a decision
 about a name. The cases run through inert stand-ins in a disposable fixture and
 never reach a cloud API.

 @module
 */

import { mkdir, } from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import {
  assertNameIsFree,
  findMvmInstance,
  IncompleteListingError,
  listMvmInstances,
  mvmInstances,
  ovhCreate,
  ovhDestroy,
  ovhDestroyAll,
  ovhList,
  waitUntilDeleted,
  type OvhInstance,
} from '../../../dist/final/node/index.mjs';
import {
  cloudPath,
  errorFrom,
  failureAnswer,
  flavorAnswer,
  installEnv,
  installStandIn,
  instanceAnswer,
  jsonAnswer,
  matching,
  type RecordedCall,
} from './fixture.ovh-api-stand-in.ts';
import {
  createSandbox,
  fakeVirshEnv,
  runCli,
} from '../../fixture.cli-harness.ts';
import {
  cloudCalls,
  entriesUnder,
  ovhEnv,
  prepareCloud,
} from '../../fixture.cloud-cli-harness.ts';
import { it, } from '../../fixture.test-limits.ts';

//region Fixtures

/**
 Two readable mvm-owned machines in different regions, in listing order.
 */
const READABLE_MACHINES = [
  instanceAnswer({
    flavorId: 'flavor-bhs',
    id: 'instance-dev',
    name: 'mvm-dev',
    region: 'bhs5',
    status: 'ACTIVE',
  },),
  instanceAnswer({
    flavorId: 'flavor-par',
    id: 'instance-build',
    name: 'mvm-build',
    region: 'eu-west-par',
    status: 'SHUTOFF',
  },),
] as const satisfies readonly OvhInstance[];

/**
 Raw rows that cannot be read as instances, carrying values a summary must not
 disclose.
 */
const UNREADABLE_ROWS: readonly unknown[] = [
  null,
  {
    id: 'invalid-missing-name',
    status: 'ACTIVE',
  },
  {
    flavorId: 'flavor-hidden',
    id: 'invalid-name-type',
    name: 42,
    region: 'bhs5',
    status: 'ACTIVE',
  },
  {
    flavorId: 'flavor-hidden',
    id: 'invalid-secret-id',
    name: 'mvm-invalid-secret-name',
    region: 'secret-region',
    status: 'NOT_A_STATUS',
  },
];

/**
 Favorite and secret strings a summary must never carry.
 */
const SUMMARY_FORBIDDEN = [
  'mvm-dev',
  'instance-dev',
  'mvm-build',
  'instance-build',
  'mvm-invalid-secret-name',
  'invalid-secret-id',
  'mvm-good',
  'i-good',
  'mvm-unreadable',
  'i-unreadable',
  'provider-secret-raw-text',
  'standin-ak-not-a-real-key',
  'standin-as-not-a-real-secret',
  'standin-ck-not-a-real-key',
] as const;

/**
 Reads an IncompleteListingError from a call.

 @param run - call expected to reject with IncompleteListingError

 @returns the error, proven to be that class

 @example
 ```ts
 const error = await incompleteFrom({ run: () => ovhList() });
 ```
 */
async function incompleteFrom({
  run,
}: {
  readonly run: () => Promise<unknown>;
},): Promise<IncompleteListingError> {
  /**
   Caught value, narrowed below.
   */
  const error = await errorFrom({ run, },);
  expect(error,).toBeInstanceOf(IncompleteListingError,);
  if (!(error instanceof IncompleteListingError)) {
    throw new Error('the call did not reject with IncompleteListingError',);
  }
  return error;
}

/**
 Whether a call path names one flavor read for one region.

 @param calls - every request the stand-in recorded

 @param region - region in the query

 @returns matching flavor reads

 @example
 ```ts
 flavorReads({ calls: standIn.calls, region: 'bhs5' });
 ```
 */
function flavorReads({
  calls,
  region,
}: {
  readonly calls: readonly RecordedCall[];
  readonly region: string;
},): readonly RecordedCall[] {
  return matching({
    calls,
    method: 'GET',
    path: `${cloudPath('/flavor',)}?region=${region}`,
  },);
}

/**
 A clock that reports each value once, the last value repeating.

 @param values - values in order

 @returns clock function

 @example
 ```ts
 const now = scriptedClock([0, 0, 25]);
 ```
 */
function scriptedClock(values: readonly number[],): () => number {
  /**
   Values not yet reported.
   */
  const pending = [...values,];
  return function nextRead(): number {
    /**
     Current value, holding the last one once the list is spent.
     */
    const [next,] = pending;
    if (next === undefined) {
      throw new Error('the clock has no value to report',);
    }
    if (pending.length > 1) {
      pending.shift();
    }
    return next;
  };
}

/**
 A pause that resolves at once for wait tests driven by a scripted clock.

 @returns resolved promise

 @example
 ```ts
 await waitFor();
 ```
 */
function noPause(): Promise<void> {
  return Promise.resolve();
}

//endregion Fixtures

await describe({
  name: 'ovh incomplete listings',
  concurrency: 1,
  children: [
    //region Controls that must keep working

    it({
      name: 'a complete listing keeps its order, regions, sizes and missing-flavor fallback',
      fn: async () => {
        await using _env = await installEnv();
        using standIn = installStandIn(function answer(call,) {
          if (call.path === cloudPath('/instance',)) {
            return jsonAnswer([
              READABLE_MACHINES[0],
              instanceAnswer({
                flavorId: 'flavor-gone',
                id: 'instance-gone',
                name: 'mvm-gone',
                region: 'bhs5',
              },),
              READABLE_MACHINES[1],
            ],);
          }
          if (call.path === `${cloudPath('/flavor',)}?region=bhs5`) {
            return jsonAnswer([
              flavorAnswer({
                id: 'flavor-bhs',
                ram: 4,
                vcpus: 2,
              },),
            ],);
          }
          if (call.path === `${cloudPath('/flavor',)}?region=eu-west-par`) {
            return jsonAnswer([
              flavorAnswer({
                id: 'flavor-par',
                ram: 8,
                region: 'eu-west-par',
                vcpus: 4,
              },),
            ],);
          }
          return failureAnswer({
            message: 'the stand-in planned no answer',
            status: 500,
          },);
        },);
        expect(await ovhList(),).toEqual([
          {
            identifier: 'instance-dev',
            memoryGiB: 4,
            name: 'dev',
            region: 'bhs5',
            state: 'active',
            vcpus: 2,
          },
          {
            identifier: 'instance-gone',
            name: 'gone',
            region: 'bhs5',
            state: 'active',
          },
          {
            identifier: 'instance-build',
            memoryGiB: 8,
            name: 'build',
            region: 'eu-west-par',
            state: 'shutoff',
            vcpus: 4,
          },
        ],);
        expect(flavorReads({
          calls: standIn.calls,
          region: 'bhs5',
        },),).toHaveLength(1,);
        expect(flavorReads({
          calls: standIn.calls,
          region: 'eu-west-par',
        },),).toHaveLength(1,);
      },
    },),
    it({
      name: 'a listing every read refuses keeps the existing failure instead of an incomplete listing',
      fn: async () => {
        await using _env = await installEnv();
        using _standIn = installStandIn(() => failureAnswer({
          message: 'You are not allowed to read this project',
          status: 403,
        },),);
        /**
         The existing refusal, narrowed below.
         */
        const error = await errorFrom({
          run: () => ovhList(),
        },);
        expect(error,).not.toBeInstanceOf(IncompleteListingError,);
        expect(caughtValueText(error,),).toContain('answered 403',);
        expect(caughtValueText(error,),).toContain('You are not allowed',);
      },
    },),
    it({
      name: 'mvmInstances drops an unreadable row and keeps every readable machine',
      fn: async () => {
        expect(mvmInstances({
          instances: [
            READABLE_MACHINES[0],
            ...UNREADABLE_ROWS as readonly OvhInstance[],
            READABLE_MACHINES[1],
          ],
        },).map(function nameOf(instance,) {
          return instance.name;
        },),).toEqual(['mvm-dev', 'mvm-build',],);
      },
    },),

    //endregion Controls that must keep working

    //region Display rows survive one broken row or region

    it({
      name: 'an unreadable row is isolated and readable machines keep their order and sizes',
      fn: async () => {
        await using _env = await installEnv();
        using standIn = installStandIn(function answer(call,) {
          if (call.path === cloudPath('/instance',)) {
            return jsonAnswer([
              READABLE_MACHINES[0],
              UNREADABLE_ROWS[1],
              UNREADABLE_ROWS[2],
              READABLE_MACHINES[1],
              UNREADABLE_ROWS[3],
              UNREADABLE_ROWS[0],
            ],);
          }
          if (call.path === `${cloudPath('/flavor',)}?region=bhs5`) {
            return jsonAnswer([
              flavorAnswer({
                id: 'flavor-bhs',
                ram: 4,
                vcpus: 2,
              },),
            ],);
          }
          if (call.path === `${cloudPath('/flavor',)}?region=eu-west-par`) {
            return jsonAnswer([
              flavorAnswer({
                id: 'flavor-par',
                ram: 8,
                region: 'eu-west-par',
                vcpus: 4,
              },),
            ],);
          }
          return failureAnswer({
            message: 'the stand-in planned no answer',
            status: 500,
          },);
        },);
        /**
         The incomplete listing refusal carrying the verified rows.
         */
        const error = await incompleteFrom({
          run: () => ovhList(),
        },);
        expect(error.machines,).toEqual([
          {
            identifier: 'instance-dev',
            memoryGiB: 4,
            name: 'dev',
            region: 'bhs5',
            state: 'active',
            vcpus: 2,
          },
          {
            identifier: 'instance-build',
            memoryGiB: 8,
            name: 'build',
            region: 'eu-west-par',
            state: 'shutoff',
            vcpus: 4,
          },
        ],);
        for (const secret of SUMMARY_FORBIDDEN) {
          expect(error.summary,).not.toContain(secret,);
        }
        expect(error.summary,).toContain('VM listing incomplete.',);
        expect(flavorReads({
          calls: standIn.calls,
          region: 'bhs5',
        },),).toHaveLength(1,);
        expect(flavorReads({
          calls: standIn.calls,
          region: 'eu-west-par',
        },),).toHaveLength(1,);
        expect(flavorReads({
          calls: standIn.calls,
          region: 'secret-region',
        },),).toHaveLength(0,);
      },
    },),
    it({
      name: 'a rejected flavor read keeps its region rows without a size and other regions with theirs',
      fn: async () => {
        await using _env = await installEnv();
        using standIn = installStandIn(function answer(call,) {
          if (call.path === cloudPath('/instance',)) {
            return jsonAnswer(READABLE_MACHINES,);
          }
          if (call.path === `${cloudPath('/flavor',)}?region=bhs5`) {
            return failureAnswer({
              message: 'provider-secret-raw-text',
              status: 500,
            },);
          }
          if (call.path === `${cloudPath('/flavor',)}?region=eu-west-par`) {
            return jsonAnswer([
              flavorAnswer({
                id: 'flavor-par',
                ram: 8,
                region: 'eu-west-par',
                vcpus: 4,
              },),
            ],);
          }
          return failureAnswer({
            message: 'the stand-in planned no answer',
            status: 500,
          },);
        },);
        /**
         The incomplete listing refusal carrying rows with the sizes available.
         */
        const error = await incompleteFrom({
          run: () => ovhList(),
        },);
        expect(error.machines,).toEqual([
          {
            identifier: 'instance-dev',
            name: 'dev',
            region: 'bhs5',
            state: 'active',
          },
          {
            identifier: 'instance-build',
            memoryGiB: 8,
            name: 'build',
            region: 'eu-west-par',
            state: 'shutoff',
            vcpus: 4,
          },
        ],);
        for (const secret of SUMMARY_FORBIDDEN) {
          expect(error.summary,).not.toContain(secret,);
        }
        expect(caughtValueText(error,),).not.toContain('provider-secret-raw-text',);
        expect(flavorReads({
          calls: standIn.calls,
          region: 'bhs5',
        },),).toHaveLength(1,);
        expect(flavorReads({
          calls: standIn.calls,
          region: 'eu-west-par',
        },),).toHaveLength(1,);
      },
    },),

    //endregion Display rows survive one broken row or region

    //region Evidence callers keep refusing a partial listing

    it({
      name: 'lookup, create, cleanup and destroy refuse a partial listing without writing anything',
      fn: async () => {
        await using _env = await installEnv();
        using standIn = installStandIn(function answer(call,) {
          if (call.path === cloudPath('/instance',)) {
            return jsonAnswer([
              READABLE_MACHINES[0],
              UNREADABLE_ROWS[3],
            ],);
          }
          return failureAnswer({
            message: 'the stand-in planned no answer',
            status: 500,
          },);
        },);
        expect(await errorFrom({
          run: () => listMvmInstances(),
        },),).toBeInstanceOf(IncompleteListingError,);
        expect(await errorFrom({
          run: () => assertNameIsFree({ name: 'fresh', },),
        },),).toBeInstanceOf(IncompleteListingError,);
        expect(await errorFrom({
          run: () => findMvmInstance({ name: 'dev', },),
        },),).toBeInstanceOf(IncompleteListingError,);
        expect(await errorFrom({
          run: () => ovhCreate({ name: 'fresh', },),
        },),).toBeInstanceOf(IncompleteListingError,);
        expect(await errorFrom({
          run: () => ovhDestroy({ word: 'dev', },),
        },),).toBeInstanceOf(IncompleteListingError,);
        expect(await errorFrom({
          run: () => ovhDestroyAll(),
        },),).toBeInstanceOf(IncompleteListingError,);
        expect(standIn.calls.filter(function notRead(call,) {
          return call.method !== 'GET';
        },),).toStrictEqual([],);
        expect(standIn.calls.filter(function notTheListing(call,) {
          return call.path !== cloudPath('/instance',);
        },),).toStrictEqual([],);
      },
    },),
    it({
      name: 'waitUntilDeleted keeps reading a readable row while an unreadable row blocks proof of absence',
      fn: async () => {
        await using _env = await installEnv();
        using _standIn = installStandIn(() => jsonAnswer([
          instanceAnswer({
            id: 'instance-1',
            name: 'mvm-dev',
            status: 'DELETING',
          },),
          ...UNREADABLE_ROWS,
        ],),);
        /**
         Deadline refusal from the wait.
         */
        const error = await errorFrom({
          run: () => waitUntilDeleted({
            instances: [{ id: 'instance-1', name: 'dev', },],
            now: scriptedClock([
              0,
              0,
              25,
            ],),
            pollIntervalMs: 1,
            timeoutMs: 25,
            waitFor: noPause,
          },),
        },);
        /**
         What the bound said.
         */
        const message = caughtValueText(error,);
        expect(message,).toContain('dev still stands at OVHcloud as DELETING',);
        expect(message,).toContain('unreadable',);
      },
    },),
    it({
      name: 'waitUntilDeleted does not settle a gone machine while the listing is incomplete',
      fn: async () => {
        await using _env = await installEnv();
        using standIn = installStandIn(function answer(call,) {
          if (call.path === cloudPath('/instance',)) {
            return jsonAnswer([null,],);
          }
          return failureAnswer({
            errorCode: 'NOT_FOUND',
            message: 'The requested object does not exist',
            status: 404,
          },);
        },);
        /**
         Deadline refusal from the wait instead of a false completion.
         */
        const error = await errorFrom({
          run: () => waitUntilDeleted({
            instances: [{ id: 'instance-1', name: 'dev', },],
            now: scriptedClock([
              0,
              0,
              25,
            ],),
            pollIntervalMs: 1,
            timeoutMs: 25,
            waitFor: noPause,
          },),
        },);
        expect(caughtValueText(error,),).toContain('dev still stands at OVHcloud',);
        expect(matching({
          calls: standIn.calls,
          method: 'GET',
          path: cloudPath('/instance',),
        },).length,).toBeGreaterThan(0,);
      },
    },),

    //endregion Evidence callers keep refusing a partial listing

    //region The real CLI boundary

    it({
      name: 'the built CLI create refuses a partial OVH listing with a summary and no write or region read',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         The cloud stand-in's state directory.
         */
        const state = await prepareCloud({
          machines: { instances: [
            {
              id: 'i-good',
              name: 'mvm-good',
            },
            {
              id: 'i-unreadable',
              name: 'mvm-unreadable',
              status: 'NOT_A_STATUS',
            },
          ], },
          sandbox,
        },);
        /**
         Result of the built command.
         */
        const result = await runCli({
          args: ['create', 'fresh',],
          backendWords: ['--backend', 'ovh',],
          env: {
            ...fakeVirshEnv(sandbox,),
            ...ovhEnv({ state, },),
          },
          sandbox,
        },);
        expect(result.exitCode,).not.toBe(0,);
        expect(result.stderr,).toContain('VM listing incomplete.',);
        for (const secret of SUMMARY_FORBIDDEN) {
          expect(result.stderr,).not.toContain(secret,);
        }
        /**
         Every request the child sent through its stand-in transport.
         */
        const calls = await cloudCalls({ state, },);
        expect(calls.filter(function writes(line,) {
          return line.startsWith('POST ',);
        },),).toStrictEqual([],);
        expect(calls.filter(function readsARegion(line,) {
          return line.includes('/region');
        },),).toStrictEqual([],);
      },
    },),
    it({
      name: 'the built CLI destroy --all leaves the folder and sends no delete when the listing is partial',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         The cloud stand-in's state directory.
         */
        const state = await prepareCloud({
          machines: { instances: [
            {
              id: 'i-good',
              name: 'mvm-good',
            },
            {
              id: 'i-unreadable',
              name: 'mvm-unreadable',
              status: 'NOT_A_STATUS',
            },
          ], },
          sandbox,
        },);
        /**
         Folder the sweep must not remove while the listing is incomplete.
         */
        const folder = join(
          sandbox.vms,
          'good',
        );
        await mkdir(
          join(
            folder,
            'shared',
          ),
          { recursive: true, },
        );
        /**
         Result of the built command.
         */
        const result = await runCli({
          args: ['destroy', '--all', '--no-enforce-one-round',],
          backendWords: ['--backend', 'ovh',],
          env: {
            ...fakeVirshEnv(sandbox,),
            ...ovhEnv({ state, },),
          },
          sandbox,
        },);
        expect(result.exitCode,).not.toBe(0,);
        expect(result.stderr,).toContain('VM listing incomplete.',);
        for (const secret of SUMMARY_FORBIDDEN) {
          expect(result.stderr,).not.toContain(secret,);
        }
        /**
         Every request the child sent through its stand-in transport.
         */
        const calls = await cloudCalls({ state, },);
        expect(calls.filter(function deletes(line,) {
          return line.startsWith('DELETE ',);
        },),).toStrictEqual([],);
        expect(await entriesUnder({ path: folder, },),).toContain('shared',);
      },
    },),

    //endregion The real CLI boundary
  ],
},);
