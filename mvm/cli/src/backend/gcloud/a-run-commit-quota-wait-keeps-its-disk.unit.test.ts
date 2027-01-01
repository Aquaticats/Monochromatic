/**
 Controls for a Google Cloud `run-commit` that waits for room: the disk it made
 before waiting still stands for the next create, and every ending removes it.

 Every provider answer comes from the `gcloud` stand-in.

 @module
 */

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';

import { createSandbox, } from '../../fixture.cli-harness.ts';
import {
  disksOf,
  endedRunOffers,
  prepareEndedRun,
  startEndedRun,
  until,
} from './fixture.gcloud-ended-run.ts';
import {
  gcloudCalls,
  readGcloudWorld,
} from './fixture.gcloud-world.ts';
import { it, } from '../../fixture.test-limits.ts';

/**
 Refusals more than a case outlasts, so every create is refused.
 */
const ALWAYS_REFUSED = 100_000;

/**
 Seconds a case waits before its retry succeeds.
 */
const WAIT_SECONDS_FOR_RETRY = 5;

/**
 Seconds a case waits before its deadline ends the wait.
 */
const WAIT_SECONDS_TO_DEADLINE = 1;

/**
 Seconds a case waits while it is signalled.
 */
const WAIT_SECONDS_WHILE_SIGNALLED = 30;

/**
 Names of the stand-in calls whose joined line starts with a prefix.

 @param calls - joined command lines the stand-in recorded

 @param prefix - start of the command line

 @returns matching lines

 @example
 ```ts
 callsStartingWith(['compute disks create mvm-dev',], 'compute disks create');
 ```
 */
function callsStartingWith(
  calls: readonly string[],
  prefix: string,
): readonly string[] {
  return calls.filter(function starts(line,) {
    return line.startsWith(prefix,);
  },);
}

/**
 All command lines the stand-in recorded, joined with spaces.

 @param state - stand-in state directory

 @returns joined command lines

 @example
 ```ts
 const calls = await joinedCalls(state);
 ```
 */
async function joinedCalls(state: string,): Promise<readonly string[]> {
  return (await gcloudCalls({ state, },)).map(function lineOf(call,) {
    return call.join(' ',);
  },);
}

await describe({
  name: 'a gcloud run-commit that waits for room',
  children: [
    it({
      name: 'makes the machine on the next try with the disk that stands after a project quota wait',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         A world whose first instance create is refused by the project quota.
         */
        const prepared = await prepareEndedRun({
          sandbox,
          world: {
            ...endedRunOffers(),
            createQuotaRefusals: 1,
          },
        },);
        /**
         The run under test.
         */
        const run = startEndedRun({
          extraArgs: ['--keep-no-disk', '--quota-wait-seconds', String(WAIT_SECONDS_FOR_RETRY,),],
          prepared,
          sandbox,
        },);
        /**
         How the run ended.
         */
        const ended = await run.ended;
        expect(ended.code,).toBe(0,);
        expect(ended.stderr,).toContain('Google Cloud accepted',);
        expect(ended.stderr,).not.toContain('removing leftover disk',);
        /**
         Commands the stand-in recorded.
         */
        const calls = await joinedCalls(prepared.state,);
        expect(callsStartingWith(calls, 'compute disks create',),).toHaveLength(1,);
        expect(callsStartingWith(calls, 'compute disks delete',),).toEqual([],);
        expect(callsStartingWith(calls, 'compute instances create',),).toHaveLength(2,);
      },
    },),
    it({
      name: 'makes the machine on the next try with the disk that stands after a family quota wait',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         A world whose first instance create is refused by its family quota once.
         */
        const prepared = await prepareEndedRun({
          sandbox,
          world: {
            ...endedRunOffers(),
            familyQuotaRefusals: [{
              metric: 'N4_CPUS',
              region: 'northamerica-northeast1',
              times: 1,
            },],
          },
        },);
        /**
         The run under test.
         */
        const run = startEndedRun({
          extraArgs: ['--keep-no-disk', '--quota-wait-seconds', String(WAIT_SECONDS_FOR_RETRY,),],
          prepared,
          sandbox,
        },);
        /**
         How the run ended.
         */
        const ended = await run.ended;
        expect(ended.code,).toBe(0,);
        expect(ended.stderr,).toContain('Google Cloud accepted',);
        /**
         Commands the stand-in recorded.
         */
        const calls = await joinedCalls(prepared.state,);
        expect(callsStartingWith(calls, 'compute disks create',),).toHaveLength(1,);
        expect(callsStartingWith(calls, 'compute disks delete',),).toEqual([],);
        expect(callsStartingWith(calls, 'compute instances create',),).toHaveLength(2,);
      },
    },),
    it({
      name: 'names the quota and --backend auto, and removes its disk, when the wait ends without room',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         A world whose every instance create is refused by the project quota.
         */
        const prepared = await prepareEndedRun({
          sandbox,
          world: {
            ...endedRunOffers(),
            createQuotaRefusals: ALWAYS_REFUSED,
          },
        },);
        /**
         The run under test.
         */
        const run = startEndedRun({
          extraArgs: ['--keep-no-disk', '--quota-wait-seconds', String(WAIT_SECONDS_TO_DEADLINE,),],
          prepared,
          sandbox,
        },);
        /**
         How the run ended.
         */
        const ended = await run.ended;
        expect(ended.code,).not.toBe(0,);
        expect(ended.stderr,).toContain("Quota 'CPUS_ALL_REGIONS' exceeded",);
        expect(ended.stderr,).toContain('--backend auto would go on to another provider',);
        expect(ended.stderr,).toContain(
          `It waited ${String(WAIT_SECONDS_TO_DEADLINE,)} seconds for room before the deadline passed`,
        );
        expect(await disksOf(prepared.state,),).toEqual([],);
        expect((await readGcloudWorld({ state: prepared.state, },)).instances ?? [],).toEqual([],);
      },
    },),
    it({
      name: 'keeps its disk while waiting and removes it when a signal ends the run',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         A world whose every instance create is refused by the project quota.
         */
        const prepared = await prepareEndedRun({
          sandbox,
          world: {
            ...endedRunOffers(),
            createQuotaRefusals: ALWAYS_REFUSED,
          },
        },);
        /**
         The run under test.
         */
        const run = startEndedRun({
          extraArgs: ['--keep-no-disk', '--quota-wait-seconds', String(WAIT_SECONDS_WHILE_SIGNALLED,),],
          prepared,
          sandbox,
        },);
        await until({
          holds: function waiting(): boolean {
            return run.said
              .stderr
              .includes('waiting for room',);
          },
          what: 'the waiting line',
        },);
        expect(await disksOf(prepared.state,),).toHaveLength(1,);
        run.signalGroup('SIGINT',);
        /**
         How the run ended.
         */
        const ended = await run.ended;
        expect(ended.code,).not.toBe(0,);
        expect(ended.stderr,).toContain('received SIGINT',);
        expect(await disksOf(prepared.state,),).toEqual([],);
        expect((await readGcloudWorld({ state: prepared.state, },)).instances ?? [],).toEqual([],);
      },
    },),
    it({
      name: 'removes its disk when a refused create gives up',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         A world whose instance create is refused for another reason.
         */
        const prepared = await prepareEndedRun({
          sandbox,
          world: {
            ...endedRunOffers(),
            createFails: 'PERMISSION_DENIED stand-in refusal',
          },
        },);
        /**
         The run under test.
         */
        const run = startEndedRun({
          extraArgs: ['--keep-no-disk',],
          prepared,
          sandbox,
        },);
        /**
         How the run ended.
         */
        const ended = await run.ended;
        expect(ended.code,).not.toBe(0,);
        expect(await disksOf(prepared.state,),).toEqual([],);
        expect((await readGcloudWorld({ state: prepared.state, },)).instances ?? [],).toEqual([],);
      },
    },),
  ],
},);
