/**
 The claim a deciding hook run writes about itself for the watcher.

 A hook entry that decides whether something may run passes `deadlineAnswer`, so
 its silence would let an action run unjudged. The runtime writes one small file
 naming the run's process id, start time and own deadline before the handler
 works, and removes it when the run ends. The watcher reads that file and does
 not end the run before its own bound is over.

 The file is `<folder>/<pid>.json` and holds a JSON object with `pid`,
 `startTicks` and `deadlineMs`.
 The folder is `~/.local/state/monochromatic/hook-run-claims`, or the folder
 named by `MONOCHROMATIC_HOOK_RUN_CLAIMS_DIR`. The watcher's default folder is
 the same one.

 @module
 */

import {
  mkdir,
  readFile,
  rename,
  rm,
  writeFile,
} from 'node:fs/promises';
import { homedir, } from 'node:os';
import { join, } from 'node:path';
import {
  type Logger,
  tagged,
} from '@monochromatic-dev/logger-core/ts';

//region Constants

/**
 Environment variable naming the folder the runtime writes claim files to.
 */
export const HOOK_RUN_CLAIM_FOLDER_VARIABLE = 'MONOCHROMATIC_HOOK_RUN_CLAIMS_DIR';

/**
 Suffix of one claim file.
 */
export const HOOK_RUN_CLAIM_SUFFIX = '.json';

/**
 Folder segments under the home folder that hold the claims, one per run.
 */
export const HOOK_RUN_CLAIM_FOLDER_SEGMENTS: readonly string[] = [
  '.local',
  'state',
  'monochromatic',
  'hook-run-claims',
];

/**
 Index of the start time in the fields after a `stat` line's program name:
 `stat` field 22, with the state first at index 0.
 */
const START_TICKS_FIELD = 19;

/**
 Permissions of the claim folder, so only the account may read or replace it.
 */
const CLAIM_FOLDER_MODE = 0o700;

/**
 Permissions of one claim file, so only the account may read it.
 */
const CLAIM_FILE_MODE = 0o600;

/**
 Module logger, so a claim that cannot be written leaves one line on stderr.
 */
const claimLogger: Logger = tagged({ tag: 'hook-run-claim', },);

//endregion Constants

//region Types

/**
 What a deciding hook run writes about itself: its process, its start time and
 the deadline it enforces.
 */
export type HookRunClaimFile = Readonly<{
  /**
   Process id of the hook run.
   */
  pid: number;
  /**
   Start time of the hook run in clock ticks since boot, `stat` field 22, which
   tells the run from a later process the same number is given to.
   */
  startTicks: number;
  /**
   Milliseconds from the start of the run after which it refuses the call.
   */
  deadlineMs: number;
}>;

/**
 What writing a claim answered: the file path the runtime keeps so it can remove
 it, or that no claim was written.
 */
export type HookRunClaimWritten =
  | Readonly<{
    /**
     The claim was written at this path.
     */
    state: 'claimed';
    /**
     Path of the claim file.
     */
    path: string;
  }>
    | Readonly<{
      /**
       No claim was written: the hook does not decide, or the claim file could not
       be written and the run goes on without one.
       */
      state: 'unclaimed';
    }>;

//endregion Types

//region Reading the run's own identity

/**
 Reads the start time of this process from `/proc/self/stat`.

 @returns the start time in clock ticks since boot

 @throws Error when the stat line is absent or names no start time

 @example
 ```ts
 await ownStartTicks(); // 918273
 ```
 */
async function ownStartTicks(): Promise<number> {
  /**
   This process's `stat` line.
   */
  const stat = await readFile(
    '/proc/self/stat',
    'utf8',
  );
  /**
   Position of the program name's closing parenthesis.
   */
  const close = stat.lastIndexOf(')',);
  /**
   Position of its opening parenthesis.
   */
  const open = stat.indexOf('(',);
  if ((close === (-1)) || (open === (-1))
    || (close < open)) {
    throw new Error('/proc/self/stat holds no process name between parentheses',);
  }
  /**
   The fields after the program name, the state first.
   */
  const fields = stat.slice(close + 1,)
    .trim()
    .split(' ',);
  /**
   The start time field.
   */
  const startTicks = Number(fields[START_TICKS_FIELD],);
  if (!Number.isFinite(startTicks,)) {
    throw new Error(`/proc/self/stat holds no start time at field 22: ${JSON.stringify(fields,)}`,);
  }
  return startTicks;
}

//endregion Reading the run's own identity

//region Writing and removing a claim

/**
 Resolves the folder the claim files live in.

 @param env - environment to read the override from

 @returns the folder path

 @example
 ```ts
 hookRunClaimFolder({}); // '/home/user/.local/state/monochromatic/hook-run-claims'
 ```
 */
export function hookRunClaimFolder(env: Readonly<NodeJS.ProcessEnv>,): string {
  /**
   Folder the environment names, when it names one.
   */
  const configured = env[HOOK_RUN_CLAIM_FOLDER_VARIABLE];
  if ((configured !== undefined) && (configured !== '')) return configured;
  return join(
    homedir(),
    ...HOOK_RUN_CLAIM_FOLDER_SEGMENTS,
  );
}

/**
 Writes the claim of this deciding hook run before its handler works.

 A run whose claim cannot be written still works: the hook keeps its own
 deadline and only the watcher's early ending is not held back.

 @param deadlineMs - the bound this run enforces, in milliseconds

 @param env - environment the claim folder is read from

 @returns the written claim's path, or that no claim was written

 @example
 ```ts
 const claim = await writeHookRunClaim({ deadlineMs: 45_000, env: process.env, });
 ```
 */
export async function writeHookRunClaim({
  deadlineMs,
  env = process.env,
}: Readonly<{
  deadlineMs: number;
  env?: Readonly<NodeJS.ProcessEnv>;
}>,): Promise<HookRunClaimWritten> {
  try {
    /**
     The folder the claim file lives in.
     */
    const folder = hookRunClaimFolder(env,);
    await mkdir(
      folder,
      {
        recursive: true,
        mode: CLAIM_FOLDER_MODE,
      },
    );
    /**
     This process's start time, which names the exact run behind its process id.
     */
    const startTicks = await ownStartTicks();
    /**
     Path of this run's claim file.
     */
    const path = join(
      folder,
      `${String(process.pid,)}${HOOK_RUN_CLAIM_SUFFIX}`,
    );
    /**
     Temporary file this writer fills before the rename that publishes it.
     */
    const temporary = `${path}.${String(process.pid,)}.tmp`;
    /**
     The claim as the watcher reads it.
     */
    const claim: HookRunClaimFile = {
      pid: process.pid,
      startTicks,
      deadlineMs,
    };
    await writeFile(
      temporary,
      `${JSON.stringify(claim,)}\n`,
      {
        encoding: 'utf8',
        mode: CLAIM_FILE_MODE,
      },
    );
    await rename(
      temporary,
      path,
    );
    return {
      state: 'claimed',
      path,
    };
  } catch (error) {
    claimLogger.debug(`no hook-run claim written: ${String(error,)}`,);
    return { state: 'unclaimed', };
  }
}

/**
 Removes the claim file a run wrote, so the folder holds only runs still alive.

 @param claim - what writing the claim answered

 @example
 ```ts
 await removeHookRunClaim({ claim: { state: 'claimed', path }, });
 ```
 */
export async function removeHookRunClaim({ claim, }: Readonly<{
  claim: HookRunClaimWritten;
}>,): Promise<void> {
  if (claim.state !== 'claimed') return;
  try {
    await rm(
      claim.path,
      { force: true, },
    );
  } catch (error) {
    claimLogger.debug(`hook-run claim left behind: ${String(error,)}`,);
  }
}

//endregion Writing and removing a claim
