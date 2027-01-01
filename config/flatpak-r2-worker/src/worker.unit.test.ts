/**
 Tests for the wrangler entry: routing through `fetch`, log flushing through
 `waitUntil`, and failure propagation.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import type {
  ExecutionContextLike,
  WorkerEnv,
} from '@monochromatic-dev/config-flatpak-r2-worker';
import worker from '@monochromatic-dev/config-flatpak-r2-worker/worker';
import { createMemoryObjectStore, } from '@monochromatic-dev/config-r2-bucket-worker-support/ts';

/**
 Path of the object seeded into the store.
 */
const OBJECT_PATH = 'repo/objects/ab/cdef.filez';

/**
 Bytes seeded under {@link OBJECT_PATH}.
 */
const OBJECT_BYTES = new TextEncoder().encode('object bytes',);

/**
 Origin every request targets.
 */
const ORIGIN = 'https://flatpak.test';

/**
 Execution context that records every promise handed to `waitUntil`.
 */
type RecordingContext = ExecutionContextLike & {
  /**
   Promises handed to `waitUntil`, in call order.
   */
  readonly pending: Promise<unknown>[];
};

/**
 Build a recording execution context.

 @returns context whose `pending` list grows with each `waitUntil` call
 */
function recordingContext(): RecordingContext {
  const pending: Promise<unknown>[] = [];
  return {
    pending,
    waitUntil(promise: Promise<unknown>,): void {
      pending.push(promise,);
    },
  };
}

/**
 Fresh env holding only the seeded object.

 @returns env for one case
 */
function freshEnv(): WorkerEnv {
  return { BUCKET: createMemoryObjectStore({ [OBJECT_PATH]: OBJECT_BYTES, },), FLATPAK_WRITE_TOKEN: 'secret', };
}

await describe({
  name: 'worker.fetch',
  children: [
    it({
      name: 'routes like handleRequest and serves the stored object',
      fn: async () => {
        const ctx = recordingContext();
        const response = await worker.fetch(
          new Request(`${ORIGIN}/${OBJECT_PATH}`,),
          freshEnv(),
          ctx,
        );
        expect(response.status,).toBe(200,);
        const answerBytes = new Uint8Array(await response.arrayBuffer(),);
        expect(answerBytes,).toEqual(OBJECT_BYTES,);
      },
    },),
    it({
      name: 'hands the log flush to waitUntil and the flush settles',
      fn: async () => {
        const ctx = recordingContext();
        await worker.fetch(new Request(`${ORIGIN}/${OBJECT_PATH}`,), freshEnv(), ctx,);
        expect(ctx.pending,).toHaveLength(1,);
        await Promise.all(ctx.pending,);
      },
    },),
    it({
      name: 'rethrows an unexpected store failure and still flushes',
      fn: async () => {
        const ctx = recordingContext();
        const failing: WorkerEnv = {
          BUCKET: {
            ...createMemoryObjectStore(),
            get: async function get(): Promise<never> {
              throw new Error('bucket unavailable',);
            },
          },
        };
        let caught: unknown;
        try {
          await worker.fetch(new Request(`${ORIGIN}/${OBJECT_PATH}`,), failing, ctx,);
        }
        catch (error) {
          caught = error;
        }
        expect((caught as Error).message,).toBe('bucket unavailable',);
        expect(ctx.pending,).toHaveLength(1,);
        await Promise.all(ctx.pending,);
      },
    },),
  ],
},);
