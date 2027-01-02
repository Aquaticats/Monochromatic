/**
 The repository landing lock against a lock file in a throwaway folder: who came first goes first, and a waiter ends
 at its deadline.

 @module
 */

import { mkdir, mkdtempDisposable } from 'node:fs/promises';
import { join } from 'node:path';
import { setTimeout as wait } from 'node:timers/promises';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { environmentACheckChildIsGiven } from '@monochromatic-dev/test-harness-core/ts/git-fixture-environment-for-tests.ts';
import { scratchRoot } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import { takeLandingLock } from '../dist/final/node/land-a-branch-testing.mjs';

/**
 How long the test waits after starting one waiter so its flock is queued before the next starts, and after a waiter
 got the lock so it stands before its disposal.
 */
const QUEUE_SETTLE_MILLISECONDS = 300;

/**
 How long a waiter waits before its deadline ends its wait.
 */
const WAITER_TIMEOUT_SECONDS = 0.5;

/**
 A throwaway lock file and the environment the holder gets.

 @param path - disposable folder holding the lock file

 @returns the lock file's path and environment
 */
async function lockIn(path: string,): Promise<{ readonly lockPath: string; readonly environment: NodeJS.ProcessEnv; }> {
  const environment = environmentACheckChildIsGiven({
    folder: path,
    home: join(path, 'home',),
    runtime: join(path, 'runtime',),
    temporary: join(path, 'tmp',),
  },);
  await Promise.all([join(path, 'home',), join(path, 'runtime',), join(path, 'tmp',),].map(async (folder,) => {
    await mkdir(folder, { recursive: true, },);
  },),);
  return { lockPath: join(path, 'landing.lock',), environment, };
}

await describe({
  name: takeLandingLock.name,
  children: [
    it({
      name: 'lets the waiter that came first take the lock before the one that came second',
      fn: async () => {
        await using folder = await mkdtempDisposable(join(scratchRoot(), 'landing-lock-order-',),);
        const { lockPath, environment } = await lockIn(folder.path,);
        const order: string[] = [];
        const held = await takeLandingLock({ lockPath, environment, },);
        await using _first = held;
        const second = takeLandingLock({ lockPath, environment, },).then((lock,) => {
          order.push('second',);
          return lock;
        },);
        await wait(QUEUE_SETTLE_MILLISECONDS,);
        const third = takeLandingLock({ lockPath, environment, },).then((lock,) => {
          order.push('third',);
          return lock;
        },);
        await wait(QUEUE_SETTLE_MILLISECONDS,);
        await held[Symbol.asyncDispose]();
        const secondLock = await second;
        await wait(QUEUE_SETTLE_MILLISECONDS,);
        await secondLock[Symbol.asyncDispose]();
        const thirdLock = await third;
        await thirdLock[Symbol.asyncDispose]();
        expect(order,).toEqual(['second', 'third',],);
      },
    },),
    it({
      name: 'ends a waiter at its deadline while another holds the lock, and lets it take the lock when released before',
      fn: async () => {
        await using folder = await mkdtempDisposable(join(scratchRoot(), 'landing-lock-deadline-',),);
        const { lockPath, environment } = await lockIn(folder.path,);
        const held = await takeLandingLock({ lockPath, environment, },);
        await using _first = held;
        let refused: unknown;
        try {
          await takeLandingLock({ lockPath, environment, timeoutSeconds: WAITER_TIMEOUT_SECONDS, },);
        }
        catch (error) {
          refused = error;
        }
        expect(refused,).toBeInstanceOf(Error,);
        expect((refused as Error).message,).toContain(`another landing held the lock for ${String(WAITER_TIMEOUT_SECONDS,)} seconds`,);
        const waiter = takeLandingLock({ lockPath, environment, timeoutSeconds: WAITER_TIMEOUT_SECONDS * 20, },);
        await wait(QUEUE_SETTLE_MILLISECONDS,);
        await held[Symbol.asyncDispose]();
        await using _second = await waiter;
      },
    },),
  ],
},);
