import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  mkdir,
  mkdtempDisposable,
  rm,
  stat,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { withShadowLogLock, } from './shadow-log-lock.cjs';

await using scratchDirectory = await mkdtempDisposable(join(scratchRoot(), 'dsh-shadow-log-lock-',),);

/** Fixture root this suite shares; `scratchDirectory` owns its removal. */
const SCRATCH = scratchDirectory.path;

/**
 Waits for a short pause.

 @param ms - milliseconds to wait
 @returns {Promise<void>} resolved after the pause
 */
async function pause(ms: number,): Promise<void> {
  await new Promise(function settle(resolve,) {
    setTimeout(resolve, ms,);
  },);
}

await describe({
  name: withShadowLogLock.name,
  children: [
    it({
      name: 'does not reclaim a live holder whose section outlives the staleness bound',
      fn: async () => {
        const logPath = join(SCRATCH, 'live-holder.jsonl',);
        const bounds = {
          staleMs: 20,
          retryBudgetMs: 1_000,
          retryIntervalMs: 5,
        };
        let inside = 0;
        let peak = 0;
        const holderEntered = Promise.withResolvers<void>();
        const holder = withShadowLogLock(logPath, async function longHolder() {
          inside += 1;
          peak = Math.max(peak, inside,);
          holderEntered.resolve();
          await pause(80,);
          inside -= 1;
        }, bounds,);
        await holderEntered.promise;
        const waiter = withShadowLogLock(logPath, async function afterHolder() {
          inside += 1;
          peak = Math.max(peak, inside,);
          inside -= 1;
        }, bounds,);
        await Promise.all([holder, waiter,],);
        expect(peak,)
          .toBe(1,);
      },
    },),
    it({
      name: 'leaves a peer lock taken after this section lost its own lock',
      fn: async () => {
        const logPath = join(SCRATCH, 'replaced.jsonl',);
        const lockPath = `${logPath}.lock`;
        await withShadowLogLock(logPath, async function loseLock() {
          await rm(lockPath, { recursive: true, force: true, },);
          await mkdir(lockPath,);
        },);
        expect((await stat(lockPath,)).isDirectory(),)
          .toBe(true,);
        await rm(lockPath, { recursive: true, force: true, },);
      },
    },),
  ],
},);
