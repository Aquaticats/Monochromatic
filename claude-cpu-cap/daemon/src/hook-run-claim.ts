/**
 Reads the claim a deciding hook run writes about itself.

 A hook entry whose silence would let an action run unjudged, or one that by
 design waits on something outside its own processes, writes one small
 file before its handler works, at `<claimsDir>/<pid>.json`, holding its process
 id, start time and deadline. `<claimsDir>` is
 `<XDG_RUNTIME_DIR>/monochromatic/hook-run-claims` when that variable names a
 folder, or `~/.local/state/monochromatic/hook-run-claims` when it does not. The hook runtime
 (`package/claude-code-plugin/source/src/runtime/hook-run-claim.ts`) writes it,
 and the watcher reads it here. The file's absence, an unreadable file, a file
 this process did not write, or a claim naming another start time is no claim:
 the run is judged and ended as every other hook run is.

 The claim carries the bound because the hook already owns it; the watcher types
 no copy of that bound.

 @module
 */

import { readFile, } from 'node:fs/promises';
import { join, } from 'node:path';
import { isMissingFile, } from './files.ts';

/**
 Sentinel returned when no claim holds for the run being judged.
 */
export const NO_HOOK_RUN_CLAIM: unique symbol = Symbol('hook-run-claim/absent-or-not-this-run',);

/**
 Sentinel returned when a claim file cannot be read.
 */
const NO_CLAIM_TEXT: unique symbol = Symbol('hook-run-claim/file-cannot-be-read',);

/**
 What one deciding hook run says about itself.
 */
export type HookRunClaim = Readonly<{
  /**
   Process id of the hook run.
   */
  pid: number;
  /**
   Start time of the run in clock ticks since boot, `stat` field 22, which tells
   the run from a later process the same number is given to.
   */
  startTicks: number;
  /**
   Milliseconds after the start of the run at which it refuses the call.
   */
  deadlineMs: number;
}>;

/**
 Names the claim file of one process.

 @param claimsDir - folder claims are written to

 @param pid - process id of the run

 @returns the claim file path

 @example
 ```ts
 hookRunClaimPath({ claimsDir: '/state/hook-run-claims', pid: 4010, },); // '/state/hook-run-claims/4010.json'
 ```
 */
export function hookRunClaimPath({
  claimsDir,
  pid,
}: Readonly<{
  claimsDir: string;
  pid: number;
}>,): string {
  return join(
    claimsDir,
    `${String(pid,)}.json`,
  );
}

/**
 Reads one claim file's text.

 @param file - claim file path

 @returns its text, or {@link NO_CLAIM_TEXT} when the file is not there

 @throws Error when the file exists and refuses for another reason
 */
async function readClaimText(file: string,): Promise<string | typeof NO_CLAIM_TEXT> {
  try {
    return await readFile(
      file,
      'utf8',
    );
  } catch (error) {
    if (isMissingFile(error,)) return NO_CLAIM_TEXT;
    throw error;
  }
}

/**
 Parses one claim file's text and checks that it names the run being judged.

 @param text - the file's text

 @param pid - process id of the run

 @param startTicks - start time of the run the process table read

 @returns the claim, or {@link NO_HOOK_RUN_CLAIM} when the text is no claim for this run

 @throws Error when the text is not JSON
 */
function parsedClaimOf({
  text,
  pid,
  startTicks,
}: Readonly<{
  text: string;
  pid: number;
  startTicks: number;
}>): HookRunClaim | typeof NO_HOOK_RUN_CLAIM {
  /**
   Parsed claim value before its fields are checked.
   */
  const parsed: unknown = JSON.parse(text,);
  if (((typeof parsed) !== 'object') || (parsed === null)) return NO_HOOK_RUN_CLAIM;
  /**
   Whether the parsed object holds the three fields a claim names.
   */
  const hasPid = 'pid' in parsed;
  /**
   Whether the parsed object holds a start time field.
   */
  const hasStartTicks = 'startTicks' in parsed;
  /**
   Whether the parsed object holds a deadline field.
   */
  const hasDeadline = 'deadlineMs' in parsed;
  if (
    (!hasPid)
      || (!hasStartTicks)
      || (!hasDeadline)
  ) return NO_HOOK_RUN_CLAIM;
  /**
   Claimed process id.
   */
  const claimPid = parsed.pid;
  /**
   Claimed start time.
   */
  const claimStartTicks = parsed.startTicks;
  /**
   Claimed deadline in milliseconds.
   */
  const claimDeadlineMs = parsed.deadlineMs;
  if ((typeof claimPid) !== 'number') return NO_HOOK_RUN_CLAIM;
  if ((!Number.isSafeInteger(claimPid,)) || (claimPid !== pid)) return NO_HOOK_RUN_CLAIM;
  if ((typeof claimStartTicks) !== 'number') return NO_HOOK_RUN_CLAIM;
  if ((!Number.isSafeInteger(claimStartTicks,)) || (claimStartTicks !== startTicks)) {
    return NO_HOOK_RUN_CLAIM;
  }
  if ((typeof claimDeadlineMs) !== 'number') return NO_HOOK_RUN_CLAIM;
  if ((!Number.isFinite(claimDeadlineMs,)) || (claimDeadlineMs <= 0)) return NO_HOOK_RUN_CLAIM;
  return {
    pid: claimPid,
    startTicks: claimStartTicks,
    deadlineMs: claimDeadlineMs,
  };
}

/**
 Reads the claim of one run, only when it names that run's own process id and
 start time.

 @param claimsDir - folder claims are written to

 @param pid - process id of the run

 @param startTicks - start time of the run the process table read

 @returns the claim, or {@link NO_HOOK_RUN_CLAIM} when none holds for this run

 @throws Error when a claim file exists and refuses a read for a reason other than being missing

 @example
 ```ts
 await readHookRunClaim({ claimsDir, pid: 4010, startTicks: 918_273, },); // { pid: 4010, startTicks: 918273, deadlineMs: 45000 }
 ```
 */
export async function readHookRunClaim({
  claimsDir,
  pid,
  startTicks,
}: Readonly<{
  claimsDir: string;
  pid: number;
  startTicks: number;
}>,): Promise<HookRunClaim | typeof NO_HOOK_RUN_CLAIM> {
  /**
   The claim file's text, or that the file is not there.
   */
  const text = await readClaimText(hookRunClaimPath({
    claimsDir,
    pid,
  },),);
  if (text === NO_CLAIM_TEXT) return NO_HOOK_RUN_CLAIM;
  try {
    return parsedClaimOf({
      text,
      pid,
      startTicks,
    },);
  } catch (error) {
    // A truncated or foreign file is no claim, so the run is ended as today.
    if (error instanceof SyntaxError) return NO_HOOK_RUN_CLAIM;
    throw error;
  }
}
