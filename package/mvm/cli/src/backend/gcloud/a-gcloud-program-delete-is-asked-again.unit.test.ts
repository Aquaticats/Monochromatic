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
import { createSandbox, } from '../../fixture.cli-harness.ts';
import { boundLongEnough, it, } from '../../fixture.test-limits.ts';
import { STAND_IN_PAUSE_ENV, } from '../../fixture.stand-in-pause.ts';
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
const SHORT_DEADLINE_MS = 400;

/**
 Fewest delete calls that show a delete was asked again. A busy computer may need
 more than `SHORT_DEADLINE_MS` to start the stand-in, and then a further try rightly
 follows, so no test holds the exact number.
 */
const ASKED_AGAIN = 2;

/**
 Pause between two tries in milliseconds.
 */
const PAUSE_MS = 20;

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
   Previous values of the variables this scope touches, and those it found absent.
   */
  const previous = new Map<string, string>();
  const absent = new Set<string>();
  for (const [name, value] of Object.entries(env,)) {
    const prior = process.env[name];
    if (prior === undefined)
      absent.add(name,);
    else
      previous.set(name, prior,);
    process.env[name] = value;
  }
  using _restore = {
    [Symbol.dispose](): void {
      for (const [name, prior] of previous)
        process.env[name] = prior;
      for (const name of absent)
        Reflect.deleteProperty(process.env, name,);
    },
  };
  return await work();
}

/**
 Milliseconds every stand-in waits before it answers, zero when every stand-in
 is not slowed.

 @returns configured pause in milliseconds
 */
function standInPauseMs(): number {
  /**
   Value of the stand-in pause variable, NaN when unset or unreadable.
   */
  const paused = Number(process.env[STAND_IN_PAUSE_ENV] ?? '',);
  return (Number.isFinite(paused,) && (paused > 0)) ? paused : 0;
}

/**
 First deadline one delete try is given: the short deadline plus the pause a
 slowed stand-in takes before it can record or answer the call.

 @returns per-try deadline in milliseconds
 */
function firstDeleteDeadlineMs(): number {
  return SHORT_DEADLINE_MS + standInPauseMs();
}

/**
 Bound all tries of one lost-answer case are given together, enough for two
 tries each to reach their own deadline and the pause between them.

 @param deadlineMs - deadline one try is given

 @returns total wait bound in milliseconds
 */
function answerWaitMsOf(deadlineMs: number,): number {
  return (2 * deadlineMs) + (2 * PAUSE_MS);
}

/**
 The stand-in environment for one case's state directory.

 @param state - stand-in state directory

 @param waitMs - milliseconds all tries of one call are given together

 @returns environment variables

 @example
 ```ts
 standInEnvOf(state, 840);
 ```
 */
function standInEnvOf(state: string, waitMs: number,): Record<string, string> {
  return {
    ...gcloudEnv({ state, },),
    [GCLOUD_ANSWER_PAUSE_ENV]: String(PAUSE_MS,),
    [GCLOUD_ANSWER_WAIT_ENV]: String(waitMs,),
    MVM_GCLOUD_PROJECT: PROJECT,
  };
}

/**
 Runs work against a stand-in world in a disposable sandbox.

 @param world - scenario the stand-in answers from

 @param work - work given the state directory

 @returns what the work answered

 @example
 ```ts
 await withCase({ images: [] }, async state => await readGcloudWorld({ state }));
 ```
 */
async function withCase<Result>(
  world: GcloudWorld,
  work: (state: string,) => Promise<Result>,
): Promise<Result> {
  await using sandbox = await createSandbox({},);
  const state = await prepareGcloudWorld({
    sandbox,
    world: {
      project: PROJECT,
      ...world,
    },
  },);
  return await work(state);
}

/**
 Argument vectors recorded for calls containing every given word.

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

/**
 Runs work and returns the error it threw, or undefined when it threw none.

 @param work - work that may throw

 @returns the caught value
 */
async function caughtErrorOf(work: () => Promise<unknown>,): Promise<unknown> {
  /**
   Holder the caught value lands in.
   */
  const caught: { value?: unknown; } = {};
  try {
    await work();
  }
  catch (error: unknown) {
    caught.value = error;
  }
  return caught.value;
}

/**
 The logger record that keeps what the snapshot cleanup prints.

 @param messages - list the messages go into

 @returns logger
 */
function loggerInto(messages: string[],): {
  readonly debug: (message: string,) => void;
  readonly info: (message: string,) => void;
} {
  return {
    debug: function ignore(): void {},
    info: function record(message: string,): void {
      messages.push(message,);
    },
  };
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
        await boundLongEnough({
          firstBoundMs: firstDeleteDeadlineMs(),
          reached: async function reached(deadlineMs,) {
            return await withCase({
              images: [{ labels: { mvm: 'true', }, name: IMAGE_NAME, },],
              lostAnswerAfterOnce: 'images delete',
            }, async function deletesImage(state,) {
              const outcome = await caughtErrorOf(async () => await withStandIn({
                env: standInEnvOf(state, answerWaitMsOf(deadlineMs,),),
                work: async () => await deleteGcloudStoredImage({
                  deadlineMs,
                  imageName: IMAGE_NAME,
                  project: projectOf(),
                },),
              },),);
              const world = await readGcloudWorld({ state, },);
              const calls = await gcloudCalls({ state, },);
              /**
               Fewest delete calls recorded so far.
               */
              const deletes = callsWith(calls, ['compute', 'images', 'delete',],).length;
              if ((outcome !== undefined) || ((world.images ?? []).length > 0)
                || (deletes < ASKED_AGAIN))
                return false;
              expect(world.images ?? [],).toEqual([],);
              expect(deletes,).toBeGreaterThanOrEqual(ASKED_AGAIN,);
              return true;
            },);
          },
        },);
      },
    },),
    it({
      name: 'names an image that may still stand when its answer is lost every time',
      fn: async () => {
        await boundLongEnough({
          firstBoundMs: firstDeleteDeadlineMs(),
          reached: async function reached(deadlineMs,) {
            return await withCase({
              holdBefore: 'images delete',
              images: [{ labels: { mvm: 'true', }, name: IMAGE_NAME, },],
            }, async function losesImageAnswer(state,) {
              const caught = await caughtErrorOf(async () => await withStandIn({
                env: standInEnvOf(state, answerWaitMsOf(deadlineMs,),),
                work: async () => await deleteGcloudStoredImage({
                  deadlineMs,
                  imageName: IMAGE_NAME,
                  project: projectOf(),
                },),
              },),);
              const world = await readGcloudWorld({ state, },);
              const calls = await gcloudCalls({ state, },);
              /**
               Fewest delete calls recorded so far.
               */
              const deletes = callsWith(calls, ['compute', 'images', 'delete',],).length;
              if (deletes < ASKED_AGAIN)
                return false;
              expect(caught,).toBeInstanceOf(Error,);
              expect((caught as Error).message,).toContain(IMAGE_NAME,);
              expect((caught as Error).message,).toContain('may still stand',);
              expect(world.images ?? [],).toHaveLength(1,);
              expect(deletes,).toBeGreaterThanOrEqual(ASKED_AGAIN,);
              expect(callsWith(calls, ['compute', 'images', 'list',],).length,).toBe(1,);
              return true;
            },);
          },
        },);
      },
    },),
    //endregion Image

    //region Snapshot

    it({
      name: 'asks a snapshot delete again after its first answer is lost and the snapshot is gone afterwards',
      fn: async () => {
        await boundLongEnough({
          firstBoundMs: firstDeleteDeadlineMs(),
          reached: async function reached(deadlineMs,) {
            return await withCase({
              lostAnswerAfterOnce: 'snapshots delete',
              snapshots: [{ name: SNAPSHOT_NAME, },],
            }, async function deletesSnapshot(state,) {
              const messages: string[] = [];
              await withStandIn({
                env: standInEnvOf(state, answerWaitMsOf(deadlineMs,),),
                work: async () => await deleteSnapshotQuietly({
                  deadlineMs,
                  name: SNAPSHOT_NAME,
                  project: projectOf(),
                  rl: loggerInto(messages,),
                },),
              },);
              const world = await readGcloudWorld({ state, },);
              const calls = await gcloudCalls({ state, },);
              /**
               Fewest delete calls recorded so far.
               */
              const deletes = callsWith(calls, ['compute', 'snapshots', 'delete',],).length;
              if ((messages.length > 0) || ((world.snapshots ?? []).length > 0)
                || (deletes < ASKED_AGAIN))
                return false;
              expect(messages,).toEqual([],);
              expect(world.snapshots ?? [],).toEqual([],);
              expect(deletes,).toBeGreaterThanOrEqual(ASKED_AGAIN,);
              return true;
            },);
          },
        },);
      },
    },),
    it({
      name: 'treats not found on the second snapshot delete try as success',
      fn: async () => {
        await boundLongEnough({
          firstBoundMs: firstDeleteDeadlineMs(),
          reached: async function reached(deadlineMs,) {
            return await withCase({
              lostAnswerAfterOnce: 'snapshots delete',
              snapshotDeleteNotFoundWhenAbsent: true,
              snapshots: [{ name: SNAPSHOT_NAME, },],
            }, async function keepsSnapshotGone(state,) {
              const messages: string[] = [];
              await withStandIn({
                env: standInEnvOf(state, answerWaitMsOf(deadlineMs,),),
                work: async () => await deleteSnapshotQuietly({
                  deadlineMs,
                  name: SNAPSHOT_NAME,
                  project: projectOf(),
                  rl: loggerInto(messages,),
                },),
              },);
              const world = await readGcloudWorld({ state, },);
              if ((messages.length > 0) || ((world.snapshots ?? []).length > 0))
                return false;
              expect(messages,).toEqual([],);
              expect(world.snapshots ?? [],).toEqual([],);
              return true;
            },);
          },
        },);
      },
    },),
    it({
      name: 'names a snapshot that may still stand when its answer is lost every time',
      fn: async () => {
        await boundLongEnough({
          firstBoundMs: firstDeleteDeadlineMs(),
          reached: async function reached(deadlineMs,) {
            return await withCase({
              holdBefore: 'snapshots delete',
              snapshots: [{ name: SNAPSHOT_NAME, },],
            }, async function losesSnapshotAnswer(state,) {
              const messages: string[] = [];
              await withStandIn({
                env: standInEnvOf(state, answerWaitMsOf(deadlineMs,),),
                work: async () => await deleteSnapshotQuietly({
                  deadlineMs,
                  name: SNAPSHOT_NAME,
                  project: projectOf(),
                  rl: loggerInto(messages,),
                },),
              },);
              const text = messages.join('\n',);
              const world = await readGcloudWorld({ state, },);
              const calls = await gcloudCalls({ state, },);
              /**
               Fewest delete calls recorded so far.
               */
              const deletes = callsWith(calls, ['compute', 'snapshots', 'delete',],).length;
              if (deletes < ASKED_AGAIN)
                return false;
              expect(text,).toContain(SNAPSHOT_NAME,);
              expect(text,).toContain('may still stand',);
              expect(world.snapshots ?? [],).toHaveLength(1,);
              expect(deletes,).toBeGreaterThanOrEqual(ASKED_AGAIN,);
              expect(callsWith(calls, ['compute', 'snapshots', 'list',],).length,).toBe(1,);
              return true;
            },);
          },
        },);
      },
    },),
    //endregion Snapshot

    //region Router and NAT

    it({
      name: 'asks a NAT delete again after its first answer is lost and treats not found at the second try as success',
      fn: async () => {
        await boundLongEnough({
          firstBoundMs: firstDeleteDeadlineMs(),
          reached: async function reached(deadlineMs,) {
            return await withCase({
              lostAnswerAfterOnce: 'nats delete',
              routers: [{
                name: ROUTER_NAME,
                nats: [{ name: NAT_NAME, },],
                network: 'default',
                region: REGION,
              },],
            }, async function deletesNat(state,) {
              const outcome = await caughtErrorOf(async () => await withStandIn({
                env: standInEnvOf(state, answerWaitMsOf(deadlineMs,),),
                work: async () => await gcloudRemoveNetwork({
                  deadlineMs,
                  name: ROUTER_NAME,
                },),
              },),);
              const world = await readGcloudWorld({ state, },);
              const calls = await gcloudCalls({ state, },);
              /**
               Fewest NAT delete calls recorded so far.
               */
              const deletes = callsWith(calls, ['compute', 'routers', 'nats', 'delete',],).length;
              if ((outcome !== undefined) || ((world.routers ?? []).length > 0)
                || (deletes < ASKED_AGAIN))
                return false;
              expect(world.routers ?? [],).toEqual([],);
              expect(deletes,).toBeGreaterThanOrEqual(ASKED_AGAIN,);
              return true;
            },);
          },
        },);
      },
    },),
    it({
      name: 'names a NAT that may still stand when its answer is lost every time',
      fn: async () => {
        await boundLongEnough({
          firstBoundMs: firstDeleteDeadlineMs(),
          reached: async function reached(deadlineMs,) {
            return await withCase({
              holdBefore: 'nats delete',
              routers: [{
                name: ROUTER_NAME,
                nats: [{ name: NAT_NAME, },],
                network: 'default',
                region: REGION,
              },],
            }, async function losesNatAnswer(state,) {
              const caught = await caughtErrorOf(async () => await withStandIn({
                env: standInEnvOf(state, answerWaitMsOf(deadlineMs,),),
                work: async () => await gcloudRemoveNetwork({
                  deadlineMs,
                  name: ROUTER_NAME,
                },),
              },),);
              const world = await readGcloudWorld({ state, },);
              const calls = await gcloudCalls({ state, },);
              /**
               Fewest NAT delete calls recorded so far.
               */
              const deletes = callsWith(calls, ['compute', 'routers', 'nats', 'delete',],).length;
              if (deletes < ASKED_AGAIN)
                return false;
              expect(caught,).toBeInstanceOf(Error,);
              expect((caught as Error).message,).toContain(NAT_NAME,);
              expect((caught as Error).message,).toContain('may still stand',);
              expect(world.routers?.[0]?.nats ?? [],).toHaveLength(1,);
              expect(deletes,).toBeGreaterThanOrEqual(ASKED_AGAIN,);
              return true;
            },);
          },
        },);
      },
    },),
    it({
      name: 'asks a router delete again after its first answer is lost and treats not found at the second try as success',
      fn: async () => {
        await boundLongEnough({
          firstBoundMs: firstDeleteDeadlineMs(),
          reached: async function reached(deadlineMs,) {
            return await withCase({
              lostAnswerAfterOnce: 'routers delete',
              routers: [{
                name: ROUTER_NAME,
                nats: [],
                network: 'default',
                region: REGION,
              },],
            }, async function deletesRouter(state,) {
              const outcome = await caughtErrorOf(async () => await withStandIn({
                env: standInEnvOf(state, answerWaitMsOf(deadlineMs,),),
                work: async () => await gcloudRemoveNetwork({
                  deadlineMs,
                  name: ROUTER_NAME,
                },),
              },),);
              const world = await readGcloudWorld({ state, },);
              const calls = await gcloudCalls({ state, },);
              /**
               Fewest router delete calls recorded so far.
               */
              const deletes = callsWith(calls, ['compute', 'routers', 'delete',],).length;
              if ((outcome !== undefined) || ((world.routers ?? []).length > 0)
                || (deletes < ASKED_AGAIN))
                return false;
              expect(world.routers ?? [],).toEqual([],);
              expect(deletes,).toBeGreaterThanOrEqual(ASKED_AGAIN,);
              return true;
            },);
          },
        },);
      },
    },),
    it({
      name: 'names a router that may still stand when its answer is lost every time',
      fn: async () => {
        await boundLongEnough({
          firstBoundMs: firstDeleteDeadlineMs(),
          reached: async function reached(deadlineMs,) {
            return await withCase({
              holdBefore: 'routers delete',
              routers: [{
                name: ROUTER_NAME,
                nats: [],
                network: 'default',
                region: REGION,
              },],
            }, async function losesRouterAnswer(state,) {
              const caught = await caughtErrorOf(async () => await withStandIn({
                env: standInEnvOf(state, answerWaitMsOf(deadlineMs,),),
                work: async () => await gcloudRemoveNetwork({
                  deadlineMs,
                  name: ROUTER_NAME,
                },),
              },),);
              const world = await readGcloudWorld({ state, },);
              const calls = await gcloudCalls({ state, },);
              /**
               Fewest router delete calls recorded so far.
               */
              const deletes = callsWith(calls, ['compute', 'routers', 'delete',],).length;
              if (deletes < ASKED_AGAIN)
                return false;
              expect(caught,).toBeInstanceOf(Error,);
              expect((caught as Error).message,).toContain(ROUTER_NAME,);
              expect((caught as Error).message,).toContain('may still stand',);
              expect(world.routers ?? [],).toHaveLength(1,);
              expect(deletes,).toBeGreaterThanOrEqual(ASKED_AGAIN,);
              return true;
            },);
          },
        },);
      },
    },),
    //endregion Router and NAT
  ],
},);
