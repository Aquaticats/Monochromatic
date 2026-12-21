/**
 The claim a deciding or waiting hook run writes about itself for the watcher.

 A hook entry that decides whether something may run passes `deadlineAnswer`, so
 its silence would let an action run unjudged. An entry that by design waits on
 something outside its own processes (a daemon's answer over a socket, a service
 manager) passes `waitsOutsideItsProcesses`, so the watcher would otherwise end
 it while it waits. For either, the runtime writes one small file
 naming the run's process id, start time and own deadline before the handler
 works, and removes it when the run ends. The watcher reads that file and does
 not end the run before its own bound is over.

 The file is `<folder>/<pid>.json` and holds a JSON object with `pid`,
 `startTicks` and `deadlineMs`.
 The folder is `<XDG_RUNTIME_DIR>/monochromatic/hook-run-claims` when
 `XDG_RUNTIME_DIR` names a folder, which keeps it in memory and empty after a
 restart, and `~/.local/state/monochromatic/hook-run-claims` only when that
 variable is unset or empty. `MONOCHROMATIC_HOOK_RUN_CLAIMS_DIR` overrides both.
 The watcher's default folder follows the same rule.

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
 Environment variable naming the runtime folder the claim files live under.
 */
export const RUNTIME_DIRECTORY_VARIABLE = 'XDG_RUNTIME_DIR';

/**
 Environment variable naming the folder the runtime writes claim files to.
 */
export const HOOK_RUN_CLAIM_FOLDER_VARIABLE = 'MONOCHROMATIC_HOOK_RUN_CLAIMS_DIR';

/**
 Suffix of one claim file.
 */
export const HOOK_RUN_CLAIM_SUFFIX = '.json';

/**
 Folder segments under the runtime folder that hold the claims, one per run.
 */
export const HOOK_RUN_CLAIM_RUNTIME_SEGMENTS: readonly string[] = [
  'monochromatic',
  'hook-run-claims',
];

/**
 Longest the hook waits for its claim's removal before ending anyway. Measured
 removals in the tmpfs runtime folder took at most 0.26 ms over 20 samples; this
 leaves room for a loaded host while a stalled removal cannot hold the hook.
 */
export const CLAIM_REMOVAL_GRACE_MS = 250;

/**
 Folder segments under the home folder that hold the claims, one per run, used
 only when `XDG_RUNTIME_DIR` is unset or empty.
 */
export const HOOK_RUN_CLAIM_FOLDER_SEGMENTS: readonly string[] = [
  '.local',
  'state',
  ...HOOK_RUN_CLAIM_RUNTIME_SEGMENTS,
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

/**
 Writer that places a deciding run's claim.
 */
export type HookRunClaimWriter = (request: Readonly<{
  deadlineMs: number;
  env: Readonly<NodeJS.ProcessEnv>;
}>) => Promise<HookRunClaimWritten>;

/**
 Remover that takes a deciding run's claim away.
 */
export type HookRunClaimRemover = (request: Readonly<{
  claim: HookRunClaimWritten;
}>) => Promise<void>;

/**
 Handle on one deciding run's claim, written and removed in the background so
 no file-system wait stands in front of the hook's input, verdict or limit.
 */
export type HookRunClaimLifetime = Readonly<{
  /**
   Asks for the claim to be removed without waiting for the removal to return.
   */
  withdraw: () => void;
  /**
   Settles once the write and, when withdrawal was asked, the removal have
   finished or failed; may never settle when a drive stalls.
   */
  settled: Promise<void>;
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
 hookRunClaimFolder({}); // '~/.local/state/monochromatic/hook-run-claims'
 hookRunClaimFolder({ XDG_RUNTIME_DIR: '/run/user/1000' }); // '/run/user/1000/monochromatic/hook-run-claims'
 ```
 */
export function hookRunClaimFolder(env: Readonly<NodeJS.ProcessEnv>,): string {
  /**
   Folder the environment names, when it names one.
   */
  const configured = env[HOOK_RUN_CLAIM_FOLDER_VARIABLE];
  if ((configured !== undefined) && (configured !== '')) return configured;
  /**
   Per-session runtime folder, kept in memory and empty after a restart.
   */
  const runtimeDirectory = env[RUNTIME_DIRECTORY_VARIABLE];
  if ((runtimeDirectory !== undefined) && (runtimeDirectory !== '')) {
    return join(
      runtimeDirectory,
      ...HOOK_RUN_CLAIM_RUNTIME_SEGMENTS,
    );
  }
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

/**
 Attempts one claim write, answering an unclaimed result when the writer fails
 or refuses.

 @param writeClaim - writer to place the claim

 @param deadlineMs - the bound this run enforces, in milliseconds

 @param env - environment the claim folder is read from

 @returns the writer's answer, or an unclaimed result

 @example
 ```ts
 await writeClaimOrUnclaimed({ writeClaim, deadlineMs: 45_000, env: process.env, });
 ```
 */
async function writeClaimOrUnclaimed({
  writeClaim,
  deadlineMs,
  env,
}: Readonly<{
  writeClaim: HookRunClaimWriter;
  deadlineMs: number;
  env: Readonly<NodeJS.ProcessEnv>;
}>): Promise<HookRunClaimWritten> {
  try {
    return await writeClaim({
      deadlineMs,
      env,
    },);
  } catch (error) {
    claimLogger.debug(`no hook-run claim written: ${String(error,)}`,);
    return { state: 'unclaimed', };
  }
}

/**
 Waits for a claim lifetime to settle without chain callbacks.

 @param lifetime - the run's claim handle

 @returns true once the claim write and removal have settled

 @example
 ```ts
 await claimSettledOrNever({ lifetime });
 ```
 */
async function claimSettledOrNever({ lifetime, }: Readonly<{ lifetime: HookRunClaimLifetime; }>,): Promise<true> {
  await lifetime.settled;
  return true;
}

/**
 Starts the claim of one run that decides or waits outside its own processes in the background: writes it without awaiting,
 and removes it without awaiting once {@link HookRunClaimLifetime.withdraw} is
 called. A write or removal that fails or never returns changes nothing on the
 hook's path; its failure leaves one debug line on standard error.

 @param deadlineMs - the bound this run enforces, in milliseconds

 @param env - environment the claim folder is read from

 @param writeClaim - writer to place the claim; tests hand in one that never returns

 @param removeClaim - remover to take the claim away; tests hand in one that never returns

 @returns the handle whose `withdraw` asks for removal

 @example
 ```ts
 const claim = startHookRunClaim({ deadlineMs: 45_000, env: process.env, });
 claim.withdraw();
 ```
 */
export function startHookRunClaim({
  deadlineMs,
  env,
  decides = true,
  writeClaim = writeHookRunClaim,
  removeClaim = removeHookRunClaim,
}: Readonly<{
  deadlineMs: number;
  env: Readonly<NodeJS.ProcessEnv>;
  decides?: boolean;
  writeClaim?: HookRunClaimWriter;
  removeClaim?: HookRunClaimRemover;
}>): HookRunClaimLifetime {
  /**
   Whether the run has asked for its claim to go.
   */
  const withdrawal = { asked: false, };
  /**
   Wakeup for a write still pending when withdrawal was asked.
   */
  const withdrawalSignal = Promise.withResolvers<void>();
  /**
   Write then, if asked, removal, each in the background; a failure or a stall
   leaves a debug line and changes nothing on the hook's path.
   */
  const settled = (async function placeAndMaybeRemove(): Promise<void> {
    if (!decides) return;
    /**
     The claim the writer answered, or none when the write failed.
     */
    const written: HookRunClaimWritten = await writeClaimOrUnclaimed({
      writeClaim,
      deadlineMs,
      env,
    },);
    if (written.state !== 'claimed') return;
    if (!withdrawal.asked) await withdrawalSignal.promise;
    try {
      await removeClaim({ claim: written, },);
    } catch (error) {
      claimLogger.debug(`hook-run claim left behind: ${String(error,)}`,);
    }
  })();
  return {
    withdraw: function withdraw(): void {
      withdrawal.asked = true;
      withdrawalSignal.resolve();
    },
    settled,
  };
}

/**
 Waits a bounded time for a claim's write and removal to settle, so a stalled
 drive cannot hold the hook open after its answer is out.

 @param lifetime - the run's claim handle

 @param graceMs - longest wait before giving up on the removal

 @returns whether the claim settled within the grace

 @example
 ```ts
 if (!(await waitForClaimRemoval({ lifetime, graceMs: 250, }))) exitHookProcess();
 ```
 */
export async function waitForClaimRemoval({
  lifetime,
  graceMs = CLAIM_REMOVAL_GRACE_MS,
}: Readonly<{
  lifetime: HookRunClaimLifetime;
  graceMs?: number;
}>): Promise<boolean> {
  /**
   Wakeup when the grace runs out, cleared when the claim settles first.
   */
  const grace = Promise.withResolvers<false>();
  /**
   Timer ending the wait at the grace.
   */
  const timer = setTimeout(
    function graceRanOut(): void {
      grace.resolve(false,);
    },
    graceMs,
  );
  /**
   Clears the grace timer when this function leaves, whether the claim settled
   in time or not.
   */
  using timerCleanup = {
    [Symbol.dispose]: function clearGraceTimer(): void {
      clearTimeout(timer,);
    },
  };
  return await Promise.race([
    claimSettledOrNever({ lifetime, },),
    grace.promise,
  ],);
}

//endregion Writing and removing a claim
