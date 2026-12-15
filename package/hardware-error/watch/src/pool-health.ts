// The pool's own health line, read with `zpool status -x` at every counter pass: a first reading that is
// not clean is a finding, every later change is a finding, and a command that cannot be read is said once
// with its reason and never taken as a clean reading.

import { runCommand, } from './commands.ts';
import {
  MAX_SHOWN_LINE_CHARS,
  POOL_COMMAND_DEADLINE_MS,
  POOL_HEALTHY_LINE,
} from './constants.ts';
import {
  found,
  NOT_FOUND,
  type Found,
} from './found.ts';
import {
  healthFinding,
  type Attempt,
} from './health-reading.ts';
import type {
  Finding,
  PoolHealthSnapshot,
} from './types.ts';

/**
 The kind of finding a pool health reading makes.
 */
const KIND_POOL_HEALTH = 'zfs-pool-health';

/**
 Says why a command did not answer, with the first line it printed when it printed any.
 
 @param output - the failed command's result
 
 @returns the reason, carrying the command's own first line when there is one

 @example
 ```ts
 whyNoAnswer({ ok: false, why: 'it exited 1', text: 'permission denied\n' },);
 ```
 */
function whyNoAnswer(output: Extract<Awaited<ReturnType<typeof runCommand>>, { ok: false }>,): string {
  /**
   What the command printed, without surrounding blank lines.
   */
  const trimmed = output.text
    .trim();
  /**
   The first line it printed, cut to what a warning line holds.
   */
  const [first] = trimmed.split('\n',);
  /**
   The first line, as it is put beside the exit status.
   */
  const said = (first ?? '')
    .slice(
    0,
    MAX_SHOWN_LINE_CHARS,
    );
  return said === '' ? output.why : `${output.why}: ${said}`;
}

/**
 Reads the first line of `zpool status -x`.
 
 @param words - the command and its arguments
 
 @param signal - aborts the command when the watch ends
 
 @returns the first line, or why the command could not be read

 @example
 ```ts
 await readPoolLine({ words: ['zpool', 'status', '-x'], signal, },);
 ```
 */
async function readPoolLine({
  words,
  signal,
  deadlineMs,
}: Readonly<{
  words: readonly string[];
  signal: AbortSignal;
  deadlineMs: number;
}>): Promise<Attempt<string>> {
  /**
   What the command printed and whether it answered inside the bound.
   */
  const output = await runCommand({
    words,
    signal,
    deadlineMs,
  },);
  if (!output.ok) {
    return {
      ok: false,
      reason: whyNoAnswer(output,),
    };
  }
  /**
   The first line the command printed, without its trailing newline.
   */
  const [first = '',] = output.text
    .split('\n',);
  /**
   That line, without leading or trailing whitespace.
   */
  const line = first
    .trim();
  if (line === '') {
    return {
      ok: false,
      reason: 'it exited 0 and printed no line',
    };
  }
  return {
    ok: true,
    value: line,
  };
}

/**
 Compares one readable pool line with the snapshot the last pass left.
 
 @param previous - the snapshot the last pass left
 
 @param line - the first line the command printed now
 
 @param at - ISO 8601 time of the pass
 
 @returns the finding this reading makes, or the absence

 @example
 ```ts
 poolReading({ previous: {}, line: 'all pools are healthy', at, },);
 ```
 */
function poolReading({
  previous,
  line,
  at,
}: Readonly<{
  previous?: PoolHealthSnapshot;
  line: string;
  at: string;
}>): Found<Finding> {
  /**
   The reason a pool status line matters, shared by a first bad reading and a change.
   */
  const reason = 'The first line of zpool status -x is the pool\'s own status line; anything other than "all pools are healthy" names a pool that is degraded, faulted or unavailable, which wrong memory or a failing device can cause.';
  if (previous?.lastLine === undefined) {
    if (line === POOL_HEALTHY_LINE) return NOT_FOUND;
    return found(healthFinding({
      kind: KIND_POOL_HEALTH,
      source: 'pool-health',
      message: `zpool status -x not clean at its start: [${line}]`,
      reason,
      at,
    },),);
  }
  if (previous.lastLine === line) return NOT_FOUND;
  return found(healthFinding({
    kind: KIND_POOL_HEALTH,
    source: 'pool-health',
    message: `zpool status -x changed from [${previous.lastLine}] to [${line}]`,
    reason,
    at,
  },),);
}

/**
 Reads the pool health line and turns one attempt into the snapshot to keep, the finding it made and any
 first notice of a command that could not be read.
 
 @param words - the command and its arguments
 
 @param previous - the snapshot the last pass left
 
 @param at - ISO 8601 time of the pass
 
 @param signal - aborts the command when the watch ends
 
 @returns the snapshot, finding and notice

 @example
 ```ts
 await poolPass({ words: ['zpool', 'status', '-x'], previous: {}, at, signal, deadlineMs: 10_000, },);
 ```
 */
export async function poolPass({
  words,
  previous,
  at,
  signal,
  deadlineMs,
}: Readonly<{
  words: readonly string[];
  previous?: PoolHealthSnapshot;
  at: string;
  signal: AbortSignal;
  deadlineMs: number;
}>): Promise<Readonly<{
  snapshot: PoolHealthSnapshot;
  finding: Found<Finding>;
  notice?: string;
}>> {
  /**
   What this pass's pool read gave.
   */
  const attempt = await readPoolLine({
    words,
    signal,
    deadlineMs,
  },);
  if (!attempt.ok) {
    return {
      snapshot: {
        ...(previous?.lastLine === undefined ? {} : { lastLine: previous.lastLine, }),
        unreadable: attempt.reason,
      },
      finding: NOT_FOUND,
      ...(previous?.unreadable === attempt.reason
        ? {}
        : { notice: `SOURCES-FAILED zfs-pool-health: ${attempt.reason}; the pool health is not read as clean`, }),
    };
  }
  return {
    snapshot: { lastLine: attempt.value, },
    finding: poolReading({
      ...(previous === undefined ? {} : { previous, }),
      line: attempt.value,
      at,
    },),
  };
}
