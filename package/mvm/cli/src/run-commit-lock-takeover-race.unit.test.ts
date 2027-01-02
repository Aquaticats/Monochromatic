/**
 Two callers start at the same moment beside the link of a dead owner.
 The first takes the link over and holds the name.
 The second has already read the dead owner's text and decided to take
 over when the first makes its own link.
 The second must not remove the first's link: it asks again and is refused.

 The gate is the pause `acquireRunCommitLock` waits at between deciding
 and taking over, so the first caller's link lands in that pause on
 purpose instead of by timing.

 @module
 */

import {
  mkdir,
  readlink,
  symlink,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { setTimeout as delay, } from 'node:timers/promises';

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  RunCommitMachineBusyError,
  acquireRunCommitLock,
} from '../dist/final/node/index.mjs';
import { createSandbox, } from './fixture.cli-harness.ts';
import { it, } from './fixture.test-limits.ts';

//region Constants

/**
 Process number no caller can hold, as the kill cases of
 `a-killed-run-commit-leaves-no-machine-of-any-worktree` use it.
 */
const DEAD_PID = 2_147_483_647;

/**
 How long a test waits for the pause before deciding no pause is offered.
 */
const GATE_WAIT_MS = 5_000;

//endregion Constants

await describe({
  name: '',
  children: [
    it({
      name: 'a caller that decided on a dead link does not remove the link a caller made in its pause',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         Folder holding the one lock link.
         */
        const lockDirectory = join(
          sandbox.home,
          'locks',
        );
        await mkdir(
          lockDirectory,
          { recursive: true, },
        );
        /**
         Path of the lock link.
         */
        const path = join(
          lockDirectory,
          'raced.lock',
        );
        await symlink(
          `mvm-run-commit-lock pid=${String(DEAD_PID,)} start= token=deadtoken`,
          path,
        );
        /**
         The paused caller reached its pause.
         */
        let reachedDecision = (): void => {
          // Replaced by the gate's promise below.
        };
        /**
         Ends the pause.
         */
        let releasePause = (): void => {
          // Replaced by the gate's promise below.
        };
        /**
         Whether the caller reached the pause at all.
         */
        let gateReached = false;
        /**
         Whether the caller was refused as busy.
         */
        let refusedBusy = false;
        /**
         The caller that pauses after reading the dead owner.
         */
        const paused = acquireRunCommitLock({
          lockDirectory,
          name: 'raced',
          /**
           Gate asked for at the pause between deciding and taking over.
           */
          beforeTakingOverALink: async (): Promise<void> => {
            gateReached = true;
            reachedDecision();
            await new Promise<void>(function held(resolve,): void {
              releasePause = resolve;
            },);
          },
        },)
          .then(
            async function held(lock,): Promise<string> {
              await lock[Symbol.asyncDispose]();
              return 'held';
            },
            function refused(error: unknown,): string {
              refusedBusy = error instanceof RunCommitMachineBusyError;
              return 'refused';
            },
          );
        /**
         Wait until the paused caller has made its decision or finished.
         */
        await Promise.race([
          new Promise<void>(function decided(resolve,): void {
            reachedDecision = resolve;
          },),
          delay(GATE_WAIT_MS,),
        ],);
        expect(gateReached,).toBe(true,);
        /**
         The other caller that starts beside the dead link while the pause holds.
         */
        const first = await acquireRunCommitLock({
          lockDirectory,
          name: 'raced',
        },);
        /**
         The link the first caller made.
         */
        const firstText = await readlink(path,);
        releasePause();
        /**
         What the paused caller answers after the first caller holds the name.
         */
        const outcome = await paused;
        expect(outcome,).toBe('refused',);
        expect(refusedBusy,).toBe(true,);
        expect(await readlink(path,),).toBe(firstText,);
        await first[Symbol.asyncDispose]();
      },
    },),
  ],
},);
