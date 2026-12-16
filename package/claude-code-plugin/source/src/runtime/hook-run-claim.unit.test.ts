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
  hookRunClaimFolder,
  removeHookRunClaim,
  writeHookRunClaim,
} from './hook-run-claim.ts';

/**
 Milliseconds of the bound a claim control writes.
 */
const CLAIM_DEADLINE_MS = 45_000;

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
          name: 'reads the folder from its override variable',
          fn: async () => {
            expect(hookRunClaimFolder({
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
  ],
},);
