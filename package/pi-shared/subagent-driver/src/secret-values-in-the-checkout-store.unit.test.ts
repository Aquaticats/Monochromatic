/**
 The checkout's sops store, read by a driver that has to wait for its secrets: a timeout is named and tried again after the
 start's own pause, a refusal that is no timeout is not tried again, and a store that still cannot be read after the retry stops
 the run rather than letting it start with no value masked.

 The store here is a stand-in file under the scratch folder the test harness names, and the reader seam is the one the driver's
 own store read uses, so no real secret, repository store or sops call is touched.

 @module
 */

import {
  chmod,
  mkdtemp,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { EnvLocalJsonDecryptError, } from '@monochromatic-dev/env-local-json-core/ts';
import {
  SecretEnvironmentUnreadableError,
  START_PAUSE_MILLISECONDS,
  valuesInTheCheckoutStore,
} from '../dist/final/node/index.mjs';

/**
 The name the stand-in store declares.
 */
const STORE_NAME = 'STAND_IN_STORE_KEY';

/**
 The stand-in value the store read returns after its timeout.
 */
const STORE_VALUE = 'stand-in-store-value-0123456789';

/**
 The store's file name.
 */
const STORE_FILE_NAME = '.env.local.json';

/**
 A folder this file makes, removed when it is done.

 @returns the folder's path and its disposer
 */
async function makeFolder(): Promise<{
  readonly path: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>
}> {
  /**
   The folder, under the scratch root the test harness names.
   */
  const path = await mkdtemp(join(
    scratchRoot(),
    'pi-store-read-',
  ),);
  await chmod(
    path,
    0o700,
  );
  return {
    path,
    async [Symbol.asyncDispose]() {
      await rm(
        path,
        { recursive: true, force: true, },
      );
    },
  };
}

/**
 Awaits a promise and answers the failure it threw, or nothing when it answered.

 @param promise - the call whose failure is caught

 @returns what it threw, or nothing when it did not throw
 */
async function failureOf(promise: Promise<unknown>,): Promise<unknown> {
  try {
    await promise;
    return undefined;
  }
  catch (error) {
    return error;
  }
}

/**
 Writes a stand-in store whose ciphertext names one variable.

 @param folder - the folder the store is written in

 @returns the store's path
 */
async function writeStore({ folder, }: { readonly folder: string },): Promise<string> {
  /**
   The store's path.
   */
  const path = join(
    folder,
    STORE_FILE_NAME,
  );
  await writeFile(
    path,
    JSON.stringify({
      sops: { version: '3.8.1', },
      [STORE_NAME]: 'stand-in-ciphertext',
    },),
  );
  return path;
}

await describe({
  name: 'the checkout store read of a driver starting a run',
  children: [
    it({
      name: 'names a sops timeout on standard error, waits the start pause, and reads the store again',
      fn: async ctx => {
        await using folder = await makeFolder();
        /**
         The store's path, which the timeout names.
         */
        const storePath = await writeStore({ folder: folder.path, },);
        /**
         The lines the driver printed about the timeout.
         */
        const printed = ctx.sinon.stub(console, 'error',);
        /**
         The pauses the retry was asked to wait.
         */
        const waits: number[] = [];
        /**
         How many times the reader was asked.
         */
        let reads = 0;
        /**
         What the read answered.
         */
        const read = await valuesInTheCheckoutStore({
          checkoutFolder: folder.path,
          environment: {
            PATH: process.env.PATH ?? '',
            ENV_LOCAL_JSON_PATH: storePath,
          },
          home: folder.path,
          readTheStoresValues: async function readTheStore() {
            reads += 1;
            if (reads === 1) {
              /**
               The timeout the reader raises when sops gives no answer inside its window.
               */
              const timeout = new EnvLocalJsonDecryptError({
                path: storePath,
                kind: 'timeout',
              },);
              return {
                cause: timeout.message,
                failure: timeout,
              };
            }
            return {
              values: [{ name: STORE_NAME, value: STORE_VALUE, },],
            };
          },
          waitForRetry: async function waitForRetry(milliseconds: number) {
            waits.push(milliseconds,);
          },
        },);
        expect(reads,).toBe(2,);
        expect(waits,).toEqual([START_PAUSE_MILLISECONDS,],);
        expect(printed.callCount,).toBe(1,);
        expect(String(printed.getCall(0)?.args[0],),).toContain('could not be read at attempt 1 of 2',);
        expect(String(printed.getCall(0)?.args[0],),).toContain(`tried again in ${String(START_PAUSE_MILLISECONDS,)} ms`,);
        expect('absent' in read ? false : read.values,).toEqual([{ name: STORE_NAME, value: STORE_VALUE, },],);
      },
    },),
    it({
      name: 'stops the run with the store unread when the retry also times out, and asks no third time',
      fn: async ctx => {
        await using folder = await makeFolder();
        /**
         The store's path, which the timeout names.
         */
        const storePath = await writeStore({ folder: folder.path, },);
        // The retry's own timeout line and the failure it throws are what this case asserts; the stub keeps the test log to
        // records of this run only.
        ctx.sinon.stub(console, 'error',);
        /**
         The pauses the retry was asked to wait.
         */
        const waits: number[] = [];
        /**
         How many times the reader was asked.
         */
        let reads = 0;
        /**
         The failure the read ended with.
         */
        const failure = await failureOf(valuesInTheCheckoutStore({
          checkoutFolder: folder.path,
          environment: {
            PATH: process.env.PATH ?? '',
            ENV_LOCAL_JSON_PATH: storePath,
          },
          home: folder.path,
          readTheStoresValues: async function readTheStore() {
            reads += 1;
            /**
             The timeout the reader raises when sops gives no answer inside its window.
             */
            const timeout = new EnvLocalJsonDecryptError({
              path: storePath,
              kind: 'timeout',
            },);
            return {
              cause: timeout.message,
              failure: timeout,
            };
          },
          waitForRetry: async function waitForRetry(milliseconds: number) {
            waits.push(milliseconds,);
          },
        },),);
        expect(reads,).toBe(2,);
        expect(waits,).toEqual([START_PAUSE_MILLISECONDS,],);
        expect(failure instanceof SecretEnvironmentUnreadableError,).toBe(true,);
        expect((failure as Error).message,).toContain('sops could not decrypt env store',);
        expect((failure as Error).message,).toContain('(timeout)',);
      },
    },),
    it({
      name: 'stops on a sops failure that is no timeout without waiting to try it again',
      fn: async ctx => {
        await using folder = await makeFolder();
        /**
         The store's path, which the failure names.
         */
        const storePath = await writeStore({ folder: folder.path, },);
        ctx.sinon.stub(console, 'error',);
        /**
         The pauses the retry was asked to wait.
         */
        const waits: number[] = [];
        /**
         How many times the reader was asked.
         */
        let reads = 0;
        /**
         The failure the read ended with.
         */
        const failure = await failureOf(valuesInTheCheckoutStore({
          checkoutFolder: folder.path,
          environment: {
            PATH: process.env.PATH ?? '',
            ENV_LOCAL_JSON_PATH: storePath,
          },
          home: folder.path,
          readTheStoresValues: async function readTheStore() {
            reads += 1;
            /**
             A refusal sops gave itself, which waiting cannot change.
             */
            const refusal = new EnvLocalJsonDecryptError({
              path: storePath,
              kind: 'exit',
              exitCode: 1,
            },);
            return {
              cause: refusal.message,
              failure: refusal,
            };
          },
          waitForRetry: async function waitForRetry(milliseconds: number) {
            waits.push(milliseconds,);
          },
        },),);
        expect(reads,).toBe(1,);
        expect(waits,).toEqual([],);
        expect(failure instanceof SecretEnvironmentUnreadableError,).toBe(true,);
        expect((failure as Error).message,).toContain('(exit 1)',);
      },
    },),
  ],
},);
