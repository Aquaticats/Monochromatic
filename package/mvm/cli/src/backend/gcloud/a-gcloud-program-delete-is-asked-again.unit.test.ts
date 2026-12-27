/**
 The Google Cloud deletes sent through the `gcloud` program, against the
 package's stand-in for Google: an image, a temporary snapshot, a Cloud Router
 and its Cloud NAT. The first answer is lost and the thing is gone afterwards;
 an answer lost every time ends at the bound and names the thing that may still
 stand; and not found on the second try is success.

 Every project, account and token here is made up for the test.

 @module
 */

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  deleteGcloudStoredImage,
  deleteSnapshotQuietly,
  gcloudRemoveNetwork,
  GCLOUD_ANSWER_PAUSE_ENV,
  GCLOUD_ANSWER_WAIT_ENV,
} from '../../../dist/final/node/index.mjs';
import {
  createSandbox,
  type Sandbox,
} from '../../fixture.cli-harness.ts';
import { it, } from '../../fixture.test-limits.ts';
import {
  gcloudCalls,
  gcloudEnv,
  prepareGcloudWorld,
  readGcloudWorld,
  type GcloudWorld,
} from './fixture.gcloud-world.ts';

//region Constants

/**
 Project id every case uses.
 */
const PROJECT = 'blue-example-project';

/**
 Image every image case deletes.
 */
const IMAGE_NAME = 'mvm-devtools-delete-asked-again';

/**
 Snapshot every snapshot case deletes.
 */
const SNAPSHOT_NAME = 'mvm-clone-delete-asked-again';

/**
 Router name every network case removes.
 */
const ROUTER_NAME = 'mvm-iap-router-us-east1';

/**
 NAT name the network case removes with its router.
 */
const NAT_NAME = 'mvm-iap-nat-us-east1';

/**
 Region the network case uses.
 */
const REGION = 'us-east1';

/**
 Milliseconds one delete try may take before the stand-in's lost answer ends it.
 */
const SHORT_DEADLINE_MS = 150;

/**
 Milliseconds the tries of one lost-answer case are given together.
 */
const WAIT_MS = 900;

/**
 Pause between two tries in milliseconds.
 */
const PAUSE_MS = 10;

//endregion Constants

//region Helpers

/**
 A project record for direct calls.

 @returns project record
 */
function projectOf() {
  return {
    id: PROJECT,
    projectArgs: [],
    shortForm: 'bl...',
  } as const;
}

/**
 Runs work with the stand-in environment set, restoring every variable after.

 @param env - variables the stand-in needs

 @param work - work that calls the backend directly

 @returns what the work answered

 @example
 ```ts
 await withStandIn({ env, work: async () => await deleteGcloudStoredImage({ imageName, project, deadlineMs }) });
 ```
 */
async function withStandIn<Result>({
  env,
  work,
}: {
  readonly env: Readonly<Record<string, string>>;
  readonly work: () => Promise<Result>;
},): Promise<Result> {
  /**
   Previous values of the variables this scope touches.
   */
  const previous = new Map<string, string | undefined>();
  for (const [name, value] of Object.entries(env,)) {
    previous.set(name, process.env[name],);
    process.env[name] = value;
  }
  try {
    return await work();
  }
  finally {
    for (const [name, value] of previous) {
      if (value === undefined)
        Reflect.deleteProperty(process.env, name,);
      else
        process.env[name] = value;
    }
  }
}

/**
 The stand-in environment for one case's state directory.

 @param state - stand-in state directory

 @returns environment variables

 @example
 ```ts
 standInEnvOf(state);
 ```
 */
function standInEnvOf(state: string,): Record<string, string> {
  return {
    ...gcloudEnv({ state, },),
    [GCLOUD_ANSWER_PAUSE_ENV]: String(PAUSE_MS,),
    [GCLOUD_ANSWER_WAIT_ENV]: String(WAIT_MS,),
    MVM_GCLOUD_PROJECT: PROJECT,
  };
}

/**
 Prepares a sandbox and world for one case.

 @param world - scenario the stand-in answers from

 @returns sandbox and state directory

 @example
 ```ts
 await using prepared = await prepareCase({ images: [] });
 ```
 */
async function prepareCase(world: GcloudWorld,): Promise<{
  readonly sandbox: Sandbox;
  readonly state: string;
}> {
  /**
   Disposable sandbox holding the stand-in state.
   */
  const sandbox = await createSandbox({},);
  /**
   Stand-in state directory.
   */
  const state = await prepareGcloudWorld({
    sandbox,
    world: {
      project: PROJECT,
      ...world,
    },
  },);
  return {
    sandbox,
    state,
  };
}

/**
 Deletes one call's argument vectors matching the given words.

 @param calls - recorded calls

 @param words - words a call must contain

 @returns matching argument vectors

 @example
 ```ts
 callsWith(calls, ['compute', 'images', 'delete']);
 ```
 */
function callsWith(
  calls: readonly (readonly string[])[],
  words: readonly string[],
): readonly (readonly string[])[] {
  return calls.filter(function matches(call,) {
    return words.every(function has(word,) {
      return call.includes(word,);
    },);
  },);
}

//endregion Helpers

await describe({
  name: '',
  concurrency: 1,
  children: [
    //region Image

    it({
      name: 'asks an image delete again after its first answer is lost and treats not found at the second try as success',
      fn: async () => {
        const prepared = await prepareCase({
          images: [{ labels: { mvm: 'true', }, name: IMAGE_NAME, },],
          lostAnswerAfterOnce: 'images delete',
        },);
        try {
          await withStandIn({
            env: standInEnvOf(prepared.state,),
            work: async () => await deleteGcloudStoredImage({
              deadlineMs: SHORT_DEADLINE_MS,
              imageName: IMAGE_NAME,
              project: projectOf(),
            },),
          },);
          const world = await readGcloudWorld({ state: prepared.state, },);
          expect(world.images ?? [],).toEqual([],);
          const calls = await gcloudCalls({ state: prepared.state, },);
          expect(callsWith(calls, ['compute', 'images', 'delete',],).length,).toBe(2,);
        }
        finally {
          await prepared.sandbox[Symbol.asyncDispose]();
        }
      },
    },),
    it({
      name: 'names an image that may still stand when its answer is lost every time',
      fn: async () => {
        const prepared = await prepareCase({
          holdBefore: 'images delete',
          images: [{ labels: { mvm: 'true', }, name: IMAGE_NAME, },],
        },);
        try {
          let caught: unknown;
          try {
            await withStandIn({
              env: standInEnvOf(prepared.state,),
              work: async () => await deleteGcloudStoredImage({
                deadlineMs: SHORT_DEADLINE_MS,
                imageName: IMAGE_NAME,
                project: projectOf(),
              },),
            },);
          }
          catch (error: unknown) {
            caught = error;
          }
          expect(caught,).toBeInstanceOf(Error,);
          expect((caught as Error).message,).toContain(IMAGE_NAME,);
          expect((caught as Error).message,).toContain('may still stand',);
          const world = await readGcloudWorld({ state: prepared.state, },);
          expect(world.images ?? [],).toHaveLength(1,);
          const calls = await gcloudCalls({ state: prepared.state, },);
          expect(callsWith(calls, ['compute', 'images', 'delete',],).length,)
            .toBeGreaterThanOrEqual(2,);
          expect(callsWith(calls, ['compute', 'images', 'list',],).length,).toBe(1,);
        }
        finally {
          await prepared.sandbox[Symbol.asyncDispose]();
        }
      },
    },),
    //endregion Image

    //region Snapshot

    it({
      name: 'asks a snapshot delete again after its first answer is lost and the snapshot is gone afterwards',
      fn: async () => {
        const prepared = await prepareCase({
          lostAnswerAfterOnce: 'snapshots delete',
          snapshots: [{ name: SNAPSHOT_NAME, },],
        },);
        try {
          const messages: string[] = [];
          await withStandIn({
            env: standInEnvOf(prepared.state,),
            work: async () => await deleteSnapshotQuietly({
              deadlineMs: SHORT_DEADLINE_MS,
              name: SNAPSHOT_NAME,
              project: projectOf(),
              rl: {
                debug: function ignore(): void {},
                info: function record(message: string,): void {
                  messages.push(message,);
                },
              },
            },),
          },);
          expect(messages,).toEqual([],);
          const world = await readGcloudWorld({ state: prepared.state, },);
          expect(world.snapshots ?? [],).toEqual([],);
          const calls = await gcloudCalls({ state: prepared.state, },);
          expect(callsWith(calls, ['compute', 'snapshots', 'delete',],).length,).toBe(2,);
        }
        finally {
          await prepared.sandbox[Symbol.asyncDispose]();
        }
      },
    },),
    it({
      name: 'treats not found on the second snapshot delete try as success',
      fn: async () => {
        const prepared = await prepareCase({
          lostAnswerAfterOnce: 'snapshots delete',
          snapshotDeleteNotFoundWhenAbsent: true,
          snapshots: [{ name: SNAPSHOT_NAME, },],
        },);
        try {
          const messages: string[] = [];
          await withStandIn({
            env: standInEnvOf(prepared.state,),
            work: async () => await deleteSnapshotQuietly({
              deadlineMs: SHORT_DEADLINE_MS,
              name: SNAPSHOT_NAME,
              project: projectOf(),
              rl: {
                debug: function ignore(): void {},
                info: function record(message: string,): void {
                  messages.push(message,);
                },
              },
            },),
          },);
          expect(messages,).toEqual([],);
          const world = await readGcloudWorld({ state: prepared.state, },);
          expect(world.snapshots ?? [],).toEqual([],);
        }
        finally {
          await prepared.sandbox[Symbol.asyncDispose]();
        }
      },
    },),
    it({
      name: 'names a snapshot that may still stand when its answer is lost every time',
      fn: async () => {
        const prepared = await prepareCase({
          holdBefore: 'snapshots delete',
          snapshots: [{ name: SNAPSHOT_NAME, },],
        },);
        try {
          const messages: string[] = [];
          await withStandIn({
            env: standInEnvOf(prepared.state,),
            work: async () => await deleteSnapshotQuietly({
              deadlineMs: SHORT_DEADLINE_MS,
              name: SNAPSHOT_NAME,
              project: projectOf(),
              rl: {
                debug: function ignore(): void {},
                info: function record(message: string,): void {
                  messages.push(message,);
                },
              },
            },),
          },);
          const text = messages.join('\n',);
          expect(text,).toContain(SNAPSHOT_NAME,);
          expect(text,).toContain('may still stand',);
          const world = await readGcloudWorld({ state: prepared.state, },);
          expect(world.snapshots ?? [],).toHaveLength(1,);
          const calls = await gcloudCalls({ state: prepared.state, },);
          expect(callsWith(calls, ['compute', 'snapshots', 'delete',],).length,)
            .toBeGreaterThanOrEqual(2,);
          expect(callsWith(calls, ['compute', 'snapshots', 'list',],).length,).toBe(1,);
        }
        finally {
          await prepared.sandbox[Symbol.asyncDispose]();
        }
      },
    },),
    //endregion Snapshot

    //region Router and NAT

    it({
      name: 'asks a NAT delete again after its first answer is lost and treats not found at the second try as success',
      fn: async () => {
        const prepared = await prepareCase({
          lostAnswerAfterOnce: 'nats delete',
          routers: [{
            name: ROUTER_NAME,
            nats: [{ name: NAT_NAME, },],
            network: 'default',
            region: REGION,
          },],
        },);
        try {
          await withStandIn({
            env: standInEnvOf(prepared.state,),
            work: async () => await gcloudRemoveNetwork({
              deadlineMs: SHORT_DEADLINE_MS,
              name: ROUTER_NAME,
            },),
          },);
          const world = await readGcloudWorld({ state: prepared.state, },);
          expect(world.routers ?? [],).toEqual([],);
          const calls = await gcloudCalls({ state: prepared.state, },);
          expect(callsWith(calls, ['compute', 'routers', 'nats', 'delete',],).length,).toBe(2,);
        }
        finally {
          await prepared.sandbox[Symbol.asyncDispose]();
        }
      },
    },),
    it({
      name: 'names a NAT that may still stand when its answer is lost every time',
      fn: async () => {
        const prepared = await prepareCase({
          holdBefore: 'nats delete',
          routers: [{
            name: ROUTER_NAME,
            nats: [{ name: NAT_NAME, },],
            network: 'default',
            region: REGION,
          },],
        },);
        try {
          let caught: unknown;
          try {
            await withStandIn({
              env: standInEnvOf(prepared.state,),
              work: async () => await gcloudRemoveNetwork({
                deadlineMs: SHORT_DEADLINE_MS,
                name: ROUTER_NAME,
              },),
            },);
          }
          catch (error: unknown) {
            caught = error;
          }
          expect(caught,).toBeInstanceOf(Error,);
          expect((caught as Error).message,).toContain(NAT_NAME,);
          expect((caught as Error).message,).toContain('may still stand',);
          const world = await readGcloudWorld({ state: prepared.state, },);
          expect(world.routers?.[0]?.nats ?? [],).toHaveLength(1,);
          const calls = await gcloudCalls({ state: prepared.state, },);
          expect(callsWith(calls, ['compute', 'routers', 'nats', 'delete',],).length,)
            .toBeGreaterThanOrEqual(2,);
        }
        finally {
          await prepared.sandbox[Symbol.asyncDispose]();
        }
      },
    },),
    it({
      name: 'asks a router delete again after its first answer is lost and treats not found at the second try as success',
      fn: async () => {
        const prepared = await prepareCase({
          lostAnswerAfterOnce: 'routers delete',
          routers: [{
            name: ROUTER_NAME,
            nats: [],
            network: 'default',
            region: REGION,
          },],
        },);
        try {
          await withStandIn({
            env: standInEnvOf(prepared.state,),
            work: async () => await gcloudRemoveNetwork({
              deadlineMs: SHORT_DEADLINE_MS,
              name: ROUTER_NAME,
            },),
          },);
          const world = await readGcloudWorld({ state: prepared.state, },);
          expect(world.routers ?? [],).toEqual([],);
          const calls = await gcloudCalls({ state: prepared.state, },);
          expect(callsWith(calls, ['compute', 'routers', 'delete',],).length,).toBe(2,);
        }
        finally {
          await prepared.sandbox[Symbol.asyncDispose]();
        }
      },
    },),
    it({
      name: 'names a router that may still stand when its answer is lost every time',
      fn: async () => {
        const prepared = await prepareCase({
          holdBefore: 'routers delete',
          routers: [{
            name: ROUTER_NAME,
            nats: [],
            network: 'default',
            region: REGION,
          },],
        },);
        try {
          let caught: unknown;
          try {
            await withStandIn({
              env: standInEnvOf(prepared.state,),
              work: async () => await gcloudRemoveNetwork({
                deadlineMs: SHORT_DEADLINE_MS,
                name: ROUTER_NAME,
              },),
            },);
          }
          catch (error: unknown) {
            caught = error;
          }
          expect(caught,).toBeInstanceOf(Error,);
          expect((caught as Error).message,).toContain(ROUTER_NAME,);
          expect((caught as Error).message,).toContain('may still stand',);
          const world = await readGcloudWorld({ state: prepared.state, },);
          expect(world.routers ?? [],).toHaveLength(1,);
          const calls = await gcloudCalls({ state: prepared.state, },);
          expect(callsWith(calls, ['compute', 'routers', 'delete',],).length,)
            .toBeGreaterThanOrEqual(2,);
        }
        finally {
          await prepared.sandbox[Symbol.asyncDispose]();
        }
      },
    },),
    //endregion Router and NAT
  ],
},);
