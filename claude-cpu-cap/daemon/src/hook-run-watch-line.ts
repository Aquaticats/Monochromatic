/**
 The one line the journal gets of a hook run that made no progress, and the line of a run the watcher cannot tell anything
 about.

 A line names the session, the process and its program, the watcher's own intervals during which nothing moved, every member of
 the set, and what was sent or would have been. It is written here and not where the signals are sent, so the two modes' lines
 cannot drift apart: the same builder answers `HOOK-RUN-ENDED` and `HOOK-RUN-WOULD-END`, and the two differ in the event name
 and in one word.

 Each signal a line claims is one the kernel took, and a signal the kernel refused is named in the same line with the
 system's own words, so no line ever says `sent` of a signal that was refused.

 @module
 */

import {
  type HookRunMember,
  memberText,
  membersText,
  quietText,
} from './hook-run-counters.ts';

/**
 One member whose signal the kernel refused, and the system's own words for it.
 */
export type RefusedSignal = Readonly<{
  /**
   The process the signal was for.
   */
  member: HookRunMember;
  /**
   Why the kernel refused it.
   */
  reason: string;
}>;

/**
 Builds the one line a run that made no progress gets, so a person reading the journal learns which session, which process and
 why.

 @param kind - whether the run was ended or would be, and which of the two signals the line is about
 
 @param sessionPid - the Claude Code session the run belongs to
 
 @param run - the run as a member: its process id and its program
 
 @param intervals - how many of the watcher's intervals in a row nothing moved
 
 @param intervalMs - milliseconds between two passes
 
 @param members - the processes that were signalled, or would be
 
 @param signal - the signal, as node names it

 @param refused - the signals the kernel refused, with its own reason

 @param unjudgedDeadlineMs - the bound a deciding run stood past before it was ended, when its claim named one

 @returns the line

 @example
 ```ts
 endingLine({ kind: 'would-end', sessionPid: 4000, run: node, intervals: 2, intervalMs: 2_000, members: [node], signal: 'SIGTERM', },);
 // 'HOOK-RUN-WOULD-END session 4000 run 4010 (node) made no progress for 2 intervals of 2000 ms; would send SIGTERM to 1 process: 4010 (node)'
 ```
 */
export function endingLine({
  kind,
  sessionPid,
  run,
  intervals,
  intervalMs,
  members,
  signal,
  refused = [],
  unjudgedDeadlineMs,
}: Readonly<{
  kind: 'ended' | 'would-end' | 'killed' | 'would-kill';
  sessionPid: number;
  run: HookRunMember;
  intervals: number;
  intervalMs: number;
  members: readonly HookRunMember[];
  signal: NodeJS.Signals;
  refused?: readonly RefusedSignal[];
  unjudgedDeadlineMs?: number;
}>,): string {
  /**
   The event name the line starts with, which is the mode's own word.
   */
  const event = `HOOK-RUN-${kind.toUpperCase()}`;
  /**
   What the run did or would do with the signal.
   */
  const action = (kind === 'ended') || (kind === 'killed') ? 'sent' : 'would send';
  /**
   How many processes the signal went to, in the words the count needs.
   */
  const counted = `${String(members.length,)} ${members.length === 1 ? 'process' : 'processes'}`;
  /**
   The why: a run that moved nothing across the intervals, or one that stood through the end signal.
   */
  const why = (kind === 'ended') || (kind === 'would-end')
    ? `made no progress for ${quietText({
      intervals,
      intervalMs,
    },)}`
    : 'was still the same process one interval after SIGTERM';
  /**
   The clause a refused signal adds, so the line never claims a signal the kernel would not take.
   */
  const refusedClause = refused.length === 0 ? '' : `; ${action === 'sent' ? 'refused' : 'would be refused'} for ${
    refused.map(function named(one,): string {
      return `${memberText(one.member,)} (${one.reason})`;
    },)
      .join(', ',)
  }`;
  /**
   The clause a deciding run that stood past its own bound adds, so a reader learns a call went through unjudged.
   */
  const unjudgedClause = unjudgedDeadlineMs === undefined ? '' : `; the run stood past its own ${
    String(unjudgedDeadlineMs,)
  } ms bound, so ${action === 'sent' ? 'a call went through unjudged by it' : 'a call would go through unjudged by it'}`;
  return `${event} session ${String(sessionPid,)} run ${String(run.pid,)} (${run.program}) ${why}; `
    + `${action} ${signal} to ${counted}: ${membersText(members,)}${refusedClause}${unjudgedClause}`;
}

/**
 Builds the line of a run the watcher cannot tell anything about, which it never ends.

 @param sessionPid - the Claude Code session the run belongs to
 
 @param run - the run as a member: its process id and its program
 
 @param reason - the file that refused and the system error it gave

 @returns the line

 @example
 ```ts
 cannotTellLine({ sessionPid: 4000, run: node, reason: 'process 4012: EACCES', },);
 // 'HOOK-RUN-CANNOT-TELL session 4000 run 4010 (node): process 4012: EACCES; its progress cannot be told, so it is not ended'
 ```
 */
export function cannotTellLine({
  sessionPid,
  run,
  reason,
}: Readonly<{
  sessionPid: number;
  run: HookRunMember;
  reason: string;
}>,): string {
  return `HOOK-RUN-CANNOT-TELL session ${String(sessionPid,)} run ${String(run.pid,)} (${run.program}): ${reason}; `
    + 'its progress cannot be told, so it is not ended';
}
