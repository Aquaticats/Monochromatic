/**
 Controls for the claim a deciding hook run writes about itself and removes when
 it ends. Each control uses a disposable folder under the suite scratch root.

 @module
 */

import {
  mkdtempDisposable,
  readFile,
  stat,
  writeFile,
} from 'node:fs/promises';
import { homedir, } from 'node:os';
import { join, } from 'node:path';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  HOOK_RUN_CLAIM_FOLDER_SEGMENTS,
  HOOK_RUN_CLAIM_FOLDER_VARIABLE,
  HOOK_RUN_CLAIM_RUNTIME_SEGMENTS,
  RUNTIME_DIRECTORY_VARIABLE,
  type HookRunClaimWritten,
  hookRunClaimFolder,
  removeHookRunClaim,
  startHookRunClaim,
  waitForClaimRemoval,
  writeHookRunClaim,
} from './hook-run-claim.ts';

/**
 Milliseconds of the bound a claim control writes.
 */
const CLAIM_DEADLINE_MS = 45_000;

/**
 Grace a removal control gives a claim that never settles.
 */
const SHORT_REMOVAL_GRACE_MS = 20;

/**
 Sentinel a claim-removal control keeps until its remover is called.
 */
const REMOVAL_NOT_SEEN: unique symbol = Symbol('hook-run-claim-test/remover-not-called',);

/**
 Permissions of the claim folder the runtime creates.
 */
const CLAIM_FOLDER_MODE = 0o700;

/**
 Mask of the permission bits of a file mode.
 */
const PERMISSION_BITS = 0o777;

/**
 Makes a disposable claims folder for one control.

 @returns the folder and its disposer
 */
async function makeClaimsFolder(): Promise<Readonly<{
  folder: string;
  [Symbol.asyncDispose]: () => Promise<void>;
}>> {
  /**
   Disposable directory under the suite scratch root.
   */
  const directory = await mkdtempDisposable(join(
    scratchRoot(),
    'hook-run-claim-',
  ),);
  return {
    folder: directory.path,
    [Symbol.asyncDispose]: async function removeClaimsFolder(): Promise<void> {
      await directory.remove();
    },
  };
}

await describe({
  name: '',
  children: [
    describe({
      name: hookRunClaimFolder.name,
      children: [
        it({
          name: 'derives the state folder from the home folder when no override names one',
          fn: async () => {
            expect(hookRunClaimFolder({},),).toBe(join(
              homedir(),
              ...HOOK_RUN_CLAIM_FOLDER_SEGMENTS,
            ),);
          },
        },),
        it({
          name: 'derives the folder from the runtime folder when that variable names one',
          fn: async () => {
            expect(hookRunClaimFolder({
              [RUNTIME_DIRECTORY_VARIABLE]: '/run/user/1000',
            },),).toBe(join(
              '/run/user/1000',
              ...HOOK_RUN_CLAIM_RUNTIME_SEGMENTS,
            ),);
          },
        },),
        it({
          name: 'falls back to the home folder when the runtime folder is empty',
          fn: async () => {
            expect(hookRunClaimFolder({
              [RUNTIME_DIRECTORY_VARIABLE]: '',
            },),).toBe(join(
              homedir(),
              ...HOOK_RUN_CLAIM_FOLDER_SEGMENTS,
            ),);
          },
        },),
        it({
          name: 'reads the folder from its override variable',
          fn: async () => {
            expect(hookRunClaimFolder({
              [RUNTIME_DIRECTORY_VARIABLE]: '/run/user/1000',
              [HOOK_RUN_CLAIM_FOLDER_VARIABLE]: '/state/claims',
            },),).toBe('/state/claims',);
          },
        },),
      ],
    },),
    describe({
      name: writeHookRunClaim.name,
      children: [
        it({
          name: 'writes one file naming the process, its start time and the bound, and removal removes it',
          fn: async () => {
            await using claims = await makeClaimsFolder();
            expect(hookRunClaimFolder({
              [HOOK_RUN_CLAIM_FOLDER_VARIABLE]: claims.folder,
            },),).toBe(claims.folder,);
            /**
             The claim this control wrote.
             */
            const claim = await writeHookRunClaim({
              deadlineMs: CLAIM_DEADLINE_MS,
              env: { [HOOK_RUN_CLAIM_FOLDER_VARIABLE]: claims.folder, },
            },);
            expect(claim.state,).toBe('claimed',);
            if (claim.state !== 'claimed') return;
            expect(claim.path,).toBe(join(
              claims.folder,
              `${String(process.pid,)}.json`,
            ),);
            /**
             The claim file's parsed contents.
             */
            const parsed = JSON.parse(await readFile(
              claim.path,
              'utf8',
            ),) as {
              readonly pid: number;
              readonly startTicks: number;
              readonly deadlineMs: number;
            };
            expect(parsed.pid,).toBe(process.pid,);
            expect(Number.isSafeInteger(parsed.startTicks,),).toBe(true,);
            expect(parsed.startTicks,).toBeGreaterThan(0,);
            expect(parsed.deadlineMs,).toBe(CLAIM_DEADLINE_MS,);
            expect((await stat(claims.folder,)).mode & PERMISSION_BITS,).toBe(CLAIM_FOLDER_MODE,);
            await removeHookRunClaim({ claim, },);
            /**
             Whether the claim file is still there after removal.
             */
            let exists = true;
            try {
              await stat(claim.path,);
            } catch (error) {
              if (((typeof error) === 'object') && (error !== null)
                && ('code' in error)
                && (error.code === 'ENOENT')) exists = false;
              else throw error;
            }
            expect(exists,).toBe(false,);
          },
        },),
        it({
          name: 'an unwritable folder leaves the run unclaimed without throwing',
          fn: async () => {
            await using claims = await makeClaimsFolder();
            /**
             File blocking the folder that names it as a parent.
             */
            const blocker = join(
              claims.folder,
              'not-a-folder',
            );
            await writeFile(blocker, 'x',);
            /**
             The claim attempt under a path whose parent is a file.
             */
            const claim = await writeHookRunClaim({
              deadlineMs: CLAIM_DEADLINE_MS,
              env: { [HOOK_RUN_CLAIM_FOLDER_VARIABLE]: join(blocker, 'claims',), },
            },);
            expect(claim.state,).toBe('unclaimed',);
            await removeHookRunClaim({ claim, },);
          },
        },),
        it({
          name: 'removing an unclaimed run does nothing',
          fn: async () => {
            await removeHookRunClaim({ claim: { state: 'unclaimed', }, },);
          },
        },),
      ],
    },),
    describe({
      name: startHookRunClaim.name,
      children: [
        it({
          name: 'writes the claim in the background and removes it when withdrawn',
          fn: async () => {
            await using claims = await makeClaimsFolder();
            /**
             Handle on the claim this control places and withdraws.
             */
            const lifetime = startHookRunClaim({
              deadlineMs: CLAIM_DEADLINE_MS,
              env: { [HOOK_RUN_CLAIM_FOLDER_VARIABLE]: claims.folder, },
            },);
            lifetime.withdraw();
            await lifetime.settled;
            expect(await waitForClaimRemoval({ lifetime, graceMs: SHORT_REMOVAL_GRACE_MS, },),).toBe(true,);
            const { readdir, } = await import('node:fs/promises');
            expect(await readdir(claims.folder,),).toEqual([],);
          },
        },),
        it({
          name: 'withdrawing before the write settles removes the claim once it is written',
          fn: async () => {
            /**
             Deferred answer of the writer this control hands in.
             */
            const written = Promise.withResolvers<HookRunClaimWritten>();
            /**
             The claim path the handed-in remover saw, when called.
             */
            const removed = { path: REMOVAL_NOT_SEEN as string | typeof REMOVAL_NOT_SEEN, };
            /**
             Handle whose write settles only after the withdrawal.
             */
            const lifetime = startHookRunClaim({
              deadlineMs: CLAIM_DEADLINE_MS,
              env: {},
              writeClaim: function writeClaim(): Promise<HookRunClaimWritten> {
                return written.promise;
              },
              removeClaim: async function removeClaim({ claim, }: Readonly<{ claim: HookRunClaimWritten; }>): Promise<void> {
                if (claim.state === 'claimed') removed.path = claim.path;
              },
            },);
            lifetime.withdraw();
            written.resolve({ state: 'claimed', path: '/claims/probe.json', },);
            await lifetime.settled;
            expect(removed.path,).toBe('/claims/probe.json',);
          },
        },),
        it({
          name: 'a writer that refuses settles without asking for removal',
          fn: async () => {
            /**
             Whether the handed-in remover was called after the write failed.
             */
            const removal = { called: false, };
            /**
             Handle whose writer rejects.
             */
            const lifetime = startHookRunClaim({
              deadlineMs: CLAIM_DEADLINE_MS,
              env: {},
              writeClaim: function writeClaim(): Promise<HookRunClaimWritten> {
                return Promise.reject(new Error('no claim folder',),);
              },
              removeClaim: async function removeClaim(): Promise<void> {
                removal.called = true;
              },
            },);
            lifetime.withdraw();
            await lifetime.settled;
            expect(removal.called,).toBe(false,);
          },
        },),
      ],
    },),
    describe({
      name: waitForClaimRemoval.name,
      children: [
        it({
          name: 'gives up when the handed-in writer never returns',
          fn: async () => {
            /**
             Handle whose writer never returns, standing for a stalled drive.
             */
            const lifetime = startHookRunClaim({
              deadlineMs: CLAIM_DEADLINE_MS,
              env: {},
              writeClaim: function writeClaim(): Promise<HookRunClaimWritten> {
                return new Promise(function neverReturns() {});
              },
            },);
            lifetime.withdraw();
            expect(await waitForClaimRemoval({ lifetime, graceMs: SHORT_REMOVAL_GRACE_MS, },),).toBe(false,);
          },
        },),
        it({
          name: 'gives up when the handed-in remover never returns',
          fn: async () => {
            /**
             Handle whose writer claims at once and whose remover never returns.
             */
            const lifetime = startHookRunClaim({
              deadlineMs: CLAIM_DEADLINE_MS,
              env: {},
              writeClaim: function writeClaim(): Promise<HookRunClaimWritten> {
                return Promise.resolve({ state: 'claimed', path: '/claims/probe.json', },);
              },
              removeClaim: function removeClaim(): Promise<void> {
                return new Promise(function neverReturns() {});
              },
            },);
            lifetime.withdraw();
            expect(await waitForClaimRemoval({ lifetime, graceMs: SHORT_REMOVAL_GRACE_MS, },),).toBe(false,);
          },
        },),
      ],
    },),
  ],
},);
