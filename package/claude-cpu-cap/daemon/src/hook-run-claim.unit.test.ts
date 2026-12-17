/**
 Controls for reading the claim a deciding hook run writes about itself. Every
 control uses a disposable folder under the suite scratch root.

 @module
 */

import {
  mkdir,
  mkdtempDisposable,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  hookRunClaimPath,
  NO_HOOK_RUN_CLAIM,
  readHookRunClaim,
} from '../dist/final/node/index.mjs';

/**
 Process id the controls claim a run for.
 */
const RUN_PID = 4_010;

/**
 Start time the controls claim a run for, in clock ticks since boot.
 */
const RUN_START_TICKS = 918_273;

/**
 Bound the controls claim a run enforces.
 */
const RUN_DEADLINE_MS = 45_000;

/**
 A disposable claims folder for one control.

 @returns the folder and its disposer
 */
async function makeClaimsDir(): Promise<Readonly<{
  claimsDir: string;
  [Symbol.asyncDispose]: () => Promise<void>;
}>> {
  /**
   Disposable directory under the suite scratch root.
   */
  const directory = await mkdtempDisposable(join(
    scratchRoot(),
    'hook-run-claim-read-',
  ),);
  return {
    claimsDir: directory.path,
    [Symbol.asyncDispose]: async function removeClaimsDir(): Promise<void> {
      await directory.remove();
    },
  };
}

/**
 Writes one claim file into a folder.

 @param claimsDir - folder the claim lives in

 @param text - the file's text
 */
async function writeClaimText({
  claimsDir,
  text,
}: Readonly<{
  claimsDir: string;
  text: string;
}>): Promise<void> {
  await mkdir(
    claimsDir,
    { recursive: true, },
  );
  await writeFile(
    hookRunClaimPath({
      claimsDir,
      pid: RUN_PID,
    },),
    text,
  );
}

await describe({
  name: '',
  children: [
    describe({
      name: hookRunClaimPath.name,
      children: [
        it({
          name: 'names the claim file by process id inside the folder',
          fn: async () => {
            expect(hookRunClaimPath({
              claimsDir: '/state/claims',
              pid: RUN_PID,
            },),).toBe(`/state/claims/${String(RUN_PID,)}.json`,);
          },
        },),
      ],
    },),
    describe({
      name: readHookRunClaim.name,
      children: [
        it({
          name: 'reads a claim naming the run its process table entry names',
          fn: async () => {
            await using claims = await makeClaimsDir();
            await writeClaimText({
              claimsDir: claims.claimsDir,
              text: JSON.stringify({
                pid: RUN_PID,
                startTicks: RUN_START_TICKS,
                deadlineMs: RUN_DEADLINE_MS,
              },),
            },);
            expect(await readHookRunClaim({
              claimsDir: claims.claimsDir,
              pid: RUN_PID,
              startTicks: RUN_START_TICKS,
            },),).toEqual({
              pid: RUN_PID,
              startTicks: RUN_START_TICKS,
              deadlineMs: RUN_DEADLINE_MS,
            },);
          },
        },),
        it({
          name: 'answers no claim when the claim path refuses a read for a reason other than absence',
          fn: async () => {
            await using claims = await makeClaimsDir();
            await mkdir(join(
              claims.claimsDir,
              `${String(RUN_PID,)}.json`,
            ),);
            /**
             The read failure a directory in place of a claim file raises.
             */
            let caught: unknown;
            try {
              await readHookRunClaim({
                claimsDir: claims.claimsDir,
                pid: RUN_PID,
                startTicks: RUN_START_TICKS,
              },);
            } catch (error) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(Error,);
          },
        },),
        it({
          name: 'answers no claim when no file is there',
          fn: async () => {
            await using claims = await makeClaimsDir();
            expect(await readHookRunClaim({
              claimsDir: claims.claimsDir,
              pid: RUN_PID,
              startTicks: RUN_START_TICKS,
            },),).toBe(NO_HOOK_RUN_CLAIM,);
          },
        },),
        it({
          name: 'answers no claim for text that is not JSON or not an object with the three fields',
          fn: async () => {
            await using claims = await makeClaimsDir();
            await writeClaimText({
              claimsDir: claims.claimsDir,
              text: '{"pid":',
            },);
            expect(await readHookRunClaim({
              claimsDir: claims.claimsDir,
              pid: RUN_PID,
              startTicks: RUN_START_TICKS,
            },),).toBe(NO_HOOK_RUN_CLAIM,);
            await writeClaimText({
              claimsDir: claims.claimsDir,
              text: '[]',
            },);
            expect(await readHookRunClaim({
              claimsDir: claims.claimsDir,
              pid: RUN_PID,
              startTicks: RUN_START_TICKS,
            },),).toBe(NO_HOOK_RUN_CLAIM,);
            await writeClaimText({
              claimsDir: claims.claimsDir,
              text: JSON.stringify({ pid: RUN_PID, },),
            },);
            expect(await readHookRunClaim({
              claimsDir: claims.claimsDir,
              pid: RUN_PID,
              startTicks: RUN_START_TICKS,
            },),).toBe(NO_HOOK_RUN_CLAIM,);
          },
        },),
        it({
          name: 'answers no claim when the process id, start time or deadline is not the run\'s own',
          fn: async () => {
            await using claims = await makeClaimsDir();
            await writeClaimText({
              claimsDir: claims.claimsDir,
              text: JSON.stringify({
                pid: RUN_PID + 1,
                startTicks: RUN_START_TICKS,
                deadlineMs: RUN_DEADLINE_MS,
              },),
            },);
            expect(await readHookRunClaim({
              claimsDir: claims.claimsDir,
              pid: RUN_PID,
              startTicks: RUN_START_TICKS,
            },),).toBe(NO_HOOK_RUN_CLAIM,);
            await writeClaimText({
              claimsDir: claims.claimsDir,
              text: JSON.stringify({
                pid: RUN_PID,
                startTicks: RUN_START_TICKS + 1,
                deadlineMs: RUN_DEADLINE_MS,
              },),
            },);
            expect(await readHookRunClaim({
              claimsDir: claims.claimsDir,
              pid: RUN_PID,
              startTicks: RUN_START_TICKS,
            },),).toBe(NO_HOOK_RUN_CLAIM,);
            await writeClaimText({
              claimsDir: claims.claimsDir,
              text: JSON.stringify({
                pid: RUN_PID,
                startTicks: RUN_START_TICKS,
                deadlineMs: 0,
              },),
            },);
            expect(await readHookRunClaim({
              claimsDir: claims.claimsDir,
              pid: RUN_PID,
              startTicks: RUN_START_TICKS,
            },),).toBe(NO_HOOK_RUN_CLAIM,);
            await writeClaimText({
              claimsDir: claims.claimsDir,
              text: JSON.stringify({
                pid: String(RUN_PID,),
                startTicks: RUN_START_TICKS,
                deadlineMs: RUN_DEADLINE_MS,
              },),
            },);
            expect(await readHookRunClaim({
              claimsDir: claims.claimsDir,
              pid: RUN_PID,
              startTicks: RUN_START_TICKS,
            },),).toBe(NO_HOOK_RUN_CLAIM,);
            await writeClaimText({
              claimsDir: claims.claimsDir,
              text: JSON.stringify({
                pid: RUN_PID,
                startTicks: String(RUN_START_TICKS,),
                deadlineMs: RUN_DEADLINE_MS,
              },),
            },);
            expect(await readHookRunClaim({
              claimsDir: claims.claimsDir,
              pid: RUN_PID,
              startTicks: RUN_START_TICKS,
            },),).toBe(NO_HOOK_RUN_CLAIM,);
          },
        },),
      ],
    },),
  ],
},);
