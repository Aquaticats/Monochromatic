/**
 Unit tests for what removing a failed step's machine or snapshot does when the
 provider is failing: a create whose delete also fails names the instance, the
 bill and the command that removes it, and a clone whose snapshot cannot be
 deleted names the snapshot and the command that sweeps it.

 The two arms of each pair are the control: the same call against a provider that
 answers the delete has to say that nothing of the caller's is left billed.

 Every body here is a stand-in written by hand from OVHcloud's schema of the
 cloud API, never a recording, so nothing in this file claims what OVHcloud
 really answers.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import type { Logger, } from '@monochromatic-dev/logger-core/ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  failedProvisionError,
  safeDeleteSnapshot,
  waitForSnapshotReady,
  waitUntilRunning,
} from '../../../dist/final/node/index.mjs';
import {
  cloudPath,
  errorFrom,
  failureAnswer,
  imageAnswer,
  installEnv,
  installStandIn,
  instanceAnswer,
  matching,
  serverErrorAnswer,
  type Handler,
} from './fixture.ovh-api-stand-in.ts';

//region Recording logger

/**
 A logger that keeps every message it is given, so a test can read what a removal
 said.
 
 @param said - list the messages are appended to, in order
 
 @returns a {@link Logger} whose level methods append and whose flush resolves
 
 @example
 ```ts
 await failedProvisionError({ failure, instance, name: 'dev', rl: recordingLogger(said) });
 ```
 */
function recordingLogger(said: string[],): Logger {
  return {
    debug: function record(message: string,): void {
      said.push(message,);
    },
    error: function record(message: string,): void {
      said.push(message,);
    },
    fatal: function record(message: string,): void {
      said.push(message,);
    },
    flush: function flushed(): Promise<void> {
      return Promise.resolve();
    },
    info: function record(message: string,): void {
      said.push(message,);
    },
    trace: function record(message: string,): void {
      said.push(message,);
    },
    warn: function record(message: string,): void {
      said.push(message,);
    },
  };
}

//endregion Recording logger

//region Fixtures

/**
 The machine a failed create made, as the create's own answer carries it.
 */
const CREATED_INSTANCE = instanceAnswer({
  id: 'instance-1',
  name: 'mvm-dev',
},);

/**
 A bound short enough that a wait against a provider that never answers ends
 inside a test.
 */
const SHORT_BOUND_MS = 25;

//endregion Fixtures

/**
 Answers every delete with the refusal a provider failing under a lock sends, and
 every other request the way a clone's reads and a create's reads need.

 @returns a handler for {@link installStandIn}

 @example
 ```ts
 using standIn = installStandIn(routedDeleteFailure());
 ```
 */
function routedDeleteFailure(): Handler {
  return function answer(call,) {
    if (call.method !== 'DELETE') {
      return call.path.startsWith(cloudPath('/image',),)
        ? Response.json(imageAnswer({
          id: 'snapshot-1',
          status: 'queued',
        },),)
        : Response.json(CREATED_INSTANCE,);
    }
    return failureAnswer({
      message: 'the instance is locked by a pending operation',
      status: 409,
    },);
  };
}

await describe({
  name: 'ovh discard',
  concurrency: 1,
  children: [
    //region A create's instance

    it({
      name: 'a failed create whose delete also fails names the instance, the bill and the command that removes it',
      fn: async () => {
        await using _env = await installEnv();
        using _standIn = installStandIn(routedDeleteFailure(),);
        /**
         What the discard said, which a person reads beside the thrown message.
         */
        const said: string[] = [];
        const error = await failedProvisionError({
          failure: new Error('the wait gave up',),
          instance: CREATED_INSTANCE,
          name: 'dev',
          rl: recordingLogger(said,),
        },);
        // The message is the error the caller throws, so it is read from the value.
        const message = caughtValueText(error,);
        expect(message,).toContain('creating dev failed: the wait gave up',);
        expect(message,).toContain('Deleting the instance also failed',);
        expect(message,).toContain('the instance is locked by a pending operation',);
        expect(message,).toContain('The instance keeps being billed until it is deleted',);
        expect(message,).toContain('mvm --backend ovh destroy dev',);
        expect(said,).toHaveLength(1,);
        expect(said[0],).toContain('could not delete mvm-dev',);
      },
    },),
    it({
      name: 'a failed create whose delete works says nothing is left billed',
      fn: async () => {
        await using _env = await installEnv();
        using standIn = installStandIn(() => new Response(null, { status: 204, },),);
        const error = await failedProvisionError({
          failure: new Error('the wait gave up',),
          instance: CREATED_INSTANCE,
          name: 'dev',
          rl: recordingLogger([],),
        },);
        /**
         The message the caller throws.
         */
        const message = caughtValueText(error,);
        expect(message,).toContain('The instance was deleted, so nothing is left billed.',);
        expect(message,).not.toContain('destroy',);
        expect(
          matching({
            calls: standIn.calls,
            method: 'DELETE',
            path: cloudPath('/instance/instance-1',),
          },),
        ).toHaveLength(1,);
      },
    },),
    it({
      name: 'the discard carries the words a wait ended at its bound with, beside the command that removes the instance',
      fn: async () => {
        await using _env = await installEnv();
        using standIn = installStandIn(() => serverErrorAnswer(),);
        /**
         What the wait threw at its bound, after every read it made failed.
         */
        const waitFailure = await errorFrom({
          run: () => waitUntilRunning({
            instanceId: 'instance-1',
            name: 'dev',
            pollIntervalMs: 1,
            timeoutMs: SHORT_BOUND_MS,
          },),
        },);
        /**
         How many reads the wait made, which a short bound decides: the sentence
         counting them says one read in one wording and several in another.
         */
        const reads = standIn.calls.filter(function instanceRead(call,) {
          return call.path === cloudPath('/instance/instance-1',);
        },).length;
        const error = await failedProvisionError({
          failure: waitFailure,
          instance: CREATED_INSTANCE,
          name: 'dev',
          rl: recordingLogger([],),
        },);
        /**
         The message a caller of the create reads.
         */
        const message = caughtValueText(error,);
        expect(message,).toContain(`did not reach ACTIVE within ${String(SHORT_BOUND_MS,)}ms`,);
        expect(reads,).toBeGreaterThan(0,);
        expect(message,).toContain(
          (reads === 1)
            ? 'one read of the instance failed'
            : `${String(reads,)} reads of the instance failed`,
        );
        expect(message,).toContain('keeps being billed',);
        expect(message,).toContain('mvm --backend ovh destroy dev',);
      },
    },),

    //endregion A create's instance

    //region A clone's snapshot

    it({
      name: 'a snapshot whose delete fails names the snapshot, the bill and the command that sweeps it',
      fn: async () => {
        await using _env = await installEnv();
        using _standIn = installStandIn(routedDeleteFailure(),);
        /**
         What the cleanup said, in order.
         */
        const said: string[] = [];
        await safeDeleteSnapshot({
          imageId: 'snapshot-1',
          rl: recordingLogger(said,),
        },);
        const last = said.at(-1,) ?? '';
        expect(last,).toContain('snapshot snapshot-1 cleanup failed',);
        expect(last,).toContain('the instance is locked by a pending operation',);
        expect(last,).toContain('bills a snapshot by its size every month until it is deleted',);
        expect(last,).toContain('mvm --backend ovh destroy --all',);
      },
    },),
    it({
      name: 'a snapshot whose delete works is said to be deleted, with nothing left billed',
      fn: async () => {
        await using _env = await installEnv();
        using standIn = installStandIn(() => new Response(null, { status: 204, },),);
        /**
         What the cleanup said, in order.
         */
        const said: string[] = [];
        await safeDeleteSnapshot({
          imageId: 'snapshot-1',
          rl: recordingLogger(said,),
        },);
        expect(said,).toEqual(['deleting intermediate snapshot snapshot-1',],);
        expect(
          matching({
            calls: standIn.calls,
            method: 'DELETE',
            path: cloudPath('/snapshot/snapshot-1',),
          },),
        ).toHaveLength(1,);
      },
    },),
    it({
      name: 'the clone\'s cleanup after a wait that ended at its bound names the snapshot and the command that sweeps it',
      fn: async () => {
        await using _env = await installEnv();
        using _standIn = installStandIn(() => serverErrorAnswer(),);
        /**
         What the wait and the cleanup said, in order.
         */
        const said: string[] = [];
        await waitForSnapshotReady({
          imageId: 'snapshot-1',
          pollIntervalMs: 1,
          rl: recordingLogger(said,),
          timeoutMs: SHORT_BOUND_MS,
        },);
        await safeDeleteSnapshot({
          imageId: 'snapshot-1',
          rl: recordingLogger(said,),
        },);
        const last = said.at(-1,) ?? '';
        expect(last,).toContain('snapshot snapshot-1 cleanup failed',);
        expect(last,).toContain('mvm --backend ovh destroy --all',);
        expect(
          said.some(function gaveUp(line,) {
            return line.includes(`did not report the status "active" within ${String(SHORT_BOUND_MS,)}ms`);
          },),
        ).toBe(true,);
      },
    },),

    //endregion A clone's snapshot
  ],
},);
