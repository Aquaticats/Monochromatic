// What the watcher does with one piece of evidence, and what one counter pass does.
//
// Both paths end in the same two acts: append the finding to the matches log and put it on the screen. A
// lookalike ends earlier: it is counted, never written as a finding and never shown, because the point of
// telling them apart is that the screen must not carry a test container's abort as if it were a CPU fault.

import {
  classifyRecord,
  keptLine,
} from './classify.ts';
import { readBootTime, } from './clock.ts';
import {
  KERNEL_BUFFER_COMMAND_DEADLINE_MS,
} from './constants.ts';
import {
  countersThatFell,
  counterFindings,
  readCounters,
} from './counters.ts';
import {
  found,
  NOT_FOUND,
  type Found,
} from './found.ts';
import { healthPass, } from './health.ts';
import { kernelBufferPass, } from './kernel-buffer.ts';
import type { TreeReader, } from './read-tree.ts';
import type {
  CounterSnapshot,
  Finding,
  JournalRecord,
  Paths,
} from './types.ts';

/**
 Everything both paths need to record and show a finding.
 */
export type PassContext = {
  /**
   The host being read.
   */
  readonly tree: TreeReader;
  /**
   Every location the watcher reads or writes.
   */
  readonly paths: Paths;
  /**
   Appends the finding to the matches log and shows it, or drops it as a repeat.
   
   @returns whether this finding is news: false when an earlier pass or another source already recorded the
   same line
   */
  readonly record: (
    finding: Finding,
    options?: Readonly<{ notify?: boolean }>
  ) => Promise<boolean>;
  /**
   The lookalikes counted so far, per kind.
   */
  readonly lookalikes: Record<string, number>;
  /**
   Counts a line that only looks like a sign.
   */
  readonly countLookalike: (key: string) => void;
  /**
   Says, at the level a person reads, what happened.
   */
  readonly say: (finding: Finding) => void;
  /**
   Says a warning on the watcher's own log, such as a health source that could not be read once.
   */
  readonly warn?: (line: string) => void;
};

/**
 Keys one record by the fields that make it the same record, so neither a restart's lookback nor a second
 source of the kernel's own lines counts one line twice.
 
 The kernel's own stamp, when the source gave one, is the time this keys on: the journal's
 `_SOURCE_MONOTONIC_TIMESTAMP` and a ring-buffer line's `[ seconds.microseconds ]` stamp are the same number
 for the same record, and the two sources' wall-clock stamps are not (one is journald's receive time, the
 other the kernel's own). The time-and-text key is returned beside it, because a record this watcher wrote
 before it keyed lines by the kernel's stamp carries only that pair, and an upgrade must not record the
 journal's last two days again.
 
 @param record - the journal entry, or the finding built from one
 
 @returns every key the record answers to, most specific first

 @example
 ```ts
 findingKeys({ at: '2026-11-29T05:28:58-05:00', message: 'mce: ...', },); // ['2026-11-29T05:28:58-05:00|mce: ...']
 ```
 */
export function findingKeys(record: Readonly<{
  at: string;
  message: string;
  kernelStampUsec?: number;
}>): readonly string[] {
  /**
   The key a record answers to by its time and its text, which is the only one a source without a kernel
   stamp has, and the one every record written before the stamp was read carries.
   */
  const byTime = `${record.at}|${record.message}`;
  if (record.kernelStampUsec === undefined) return [byTime,];
  /**
   The key a record with a kernel stamp answers to.
   */
  const byStamp = `kernel@${String(record.kernelStampUsec,)}|${record.message}`;
  return [
    byStamp,
    byTime,
  ];
}

/**
 Turns one journal record into a finding, or counts it as a lookalike, or does nothing.
 
 @param record - the journal entry
 
 @param context - where to record and how to count
 
 @returns the finding when there was one, and the absence otherwise

 @example
 ```ts
 await handleJournalRecord({ record, context, },);
 ```
 */
export async function handleJournalRecord({
  record,
  context,
  lookback = false,
}: Readonly<{
  record: JournalRecord;
  context: PassContext;
  /**
   Whether this record comes from a start's read of what the journal already held, rather than from the
   live follower. A lookback's symptoms are recorded and shown in the log, and never reach the screen: a
   first start on this machine finds over a hundred container aborts, and none of them is news.
   */
  lookback?: boolean;
}>): Promise<Found<Finding>> {
  /**
   What the classifier made of the line.
   */
  const classification = classifyRecord(record,);
  if (!classification.found) return NOT_A_FINDING;
  if (classification.value
    .verdict
    === 'lookalike') {
    context.countLookalike(classification.value
      .kind,);
    return NOT_A_FINDING;
  }
  /**
   The kind of sign the classifier read from this entry.
   */
  const { kind, } = classification.value;
  /**
   The pstore file contents the entry carried, when it carried any.
   */
  const pstoreFile = record.file ?? '';
  /**
   The text the finding carries: a systemd-pstore entry's own FILE contents too, so a reader sees the record
   the kernel saved and not only its file name.
   */
  const message = (kind === 'pstore-record') && (pstoreFile.trim() !== '')
    ? `${record.message}\n${pstoreFile}`
    : record.message;
  /**
   The finding, with everything a reader needs to find the line again.
   */
  const finding: Finding = {
    ...classification.value,
    at: record.at,
    message: keptLine(message,),
    source: 'journal',
    ...(record.kernelStampUsec === undefined ? {} : { kernelStampUsec: record.kernelStampUsec, }),
    ...(record.unit === undefined ? {} : { unit: record.unit, }),
    ...(record.comm === undefined ? {} : { comm: record.comm, }),
    ...(record.pid === undefined ? {} : { pid: record.pid, }),
    ...(record.container === undefined ? {} : { container: record.container, }),
  };
  /**
   Whether this finding is news to this run, which a second source's copy of it is not.
   */
  const news = await context.record(
    finding,
    {
      notify: !(lookback && (finding.verdict === 'observed')),
    },
  );
  if (news) context.say(finding,);
  return found(finding,);
}

/**
 The answer for a line that is not a finding.
 
 @example
 ```ts
 NOT_A_FINDING.found; // false
 ```
 */
const NOT_A_FINDING: Found<Finding> = { found: false, };

/**
 Reads every counter, compares it with the previous pass, and records one finding per counter that rose.
 
 @param context - where to read and how to record
 
 @param previous - the snapshot the last pass took
 
 @param at - ISO 8601 time of this pass
 
 @returns everything this pass read, for the next pass to compare with

 @example
 ```ts
 const next = await counterPass({ context, previous, at, },);
 ```
 */
export async function counterPass({
  context,
  previous,
  at,
  signal,
  poolDeadlineMs,
  kernelBufferDeadlineMs,
}: Readonly<{
  context: PassContext;
  previous: CounterSnapshot;
  at: string;
  /**
   Aborts the health reads when the watch ends; absent in a single direct pass.
   */
  signal?: AbortSignal;
  /**
   How long the pool command may run; absent means the shipped constant, which a test may shorten.
   */
  poolDeadlineMs?: number;
  /**
   How long the kernel-buffer command may run; absent means the shipped constant, which a test may shorten.
   */
  kernelBufferDeadlineMs?: number;
}>): Promise<CounterSnapshot> {
  /**
   The raw counters, read now.
   */
  const counters = await readCounters({
    tree: context.tree,
    paths: context.paths,
  },);
  // The counter findings are recorded before the health reads run: a health read that waits cannot delay the
  // kernel counters the watcher exists to see.
  for (const finding of counterFindings({
    before: previous,
    after: counters,
    at,
  },)) {
    /* oxlint-disable eslint/no-await-in-loop -- one append per finding keeps the log in the order the counters were read. */
    /**
     Whether this finding is news, which a counter that rose twice is not.
     */
    const news = await context.record(finding,);
    /* oxlint-enable eslint/no-await-in-loop */
    if (news) context.say(finding,);
  }
  for (const [name, from, to,] of countersThatFell({
    before: previous,
    after: counters,
  },)) {
    context.say({
      verdict: 'observed',
      kind: 'counter-went-backwards',
      at,
      message: `${name}: ${String(from,)} -> ${String(to,)}`,
      reason: 'A counter that goes backwards means the kernel or the machine restarted it, so the readings before this pass cannot be compared with the ones after it.',
      source: 'counter',
    },);
  }
  /**
   This boot's start, which turns a ring-buffer line's stamp into a wall-clock time.
   */
  const statPath = context.paths
    .stat;
  /**
   `/proc/stat`'s text, read from this host.
   */
  const stat = await context.tree
    .read(statPath,);
  /**
   The boot time in seconds, or the absence when `/proc/stat` did not answer.
   */
  const bootTime = stat.found ? readBootTime(stat.value,) : NOT_FOUND;
  /**
   The command the unit named for the kernel's ring buffer, when it named one.
   */
  const kernelBufferCommand = context.paths
    .optional
    .kernelBuffer;
  /**
   The kernel buffer snapshot the last pass left, when there is one.
   */
  const previousBuffer = previous.kernelBuffer;
  /**
   The kernel's ring buffer, read at this pass so a line the journal never stored is recorded within one
   pass; its command is bounded by a deadline, so a buffer command that never returns cannot hold the pass.
   */
  const buffer = await kernelBufferPass({
    ...(kernelBufferCommand === undefined ? {} : { words: kernelBufferCommand, }),
    ...(previousBuffer === undefined ? {} : { previous: previousBuffer, }),
    at,
    bootTimeSeconds: bootTime.found ? bootTime.value : 0,
    signal: signal ?? new AbortController().signal,
    deadlineMs: kernelBufferDeadlineMs ?? KERNEL_BUFFER_COMMAND_DEADLINE_MS,
  },);
  if (buffer.notice !== undefined) context.warn?.(buffer.notice,);
  for (const finding of buffer.findings) {
    /* oxlint-disable eslint/no-await-in-loop -- one append per finding keeps the log in the order the buffer printed them. */
    /**
     Whether this finding is news, which a line the journal or an earlier pass recorded is not.
     */
    const news = await context.record(finding,);
    /* oxlint-enable eslint/no-await-in-loop */
    if (news) context.say(finding,);
  }
  /**
   The pool health and Btrfs error counts, read now and compared with the last pass's.
   */
  const health = await healthPass({
    tree: context.tree,
    paths: context.paths,
    previous,
    at,
    signal: signal ?? new AbortController().signal,
    ...(poolDeadlineMs === undefined ? {} : { poolDeadlineMs, }),
  },);
  /**
   Every counter and health reading, for the next pass to compare with.
   */
  const now: CounterSnapshot = {
    ...counters,
    poolHealth: health.poolHealth,
    btrfsErrorStats: health.btrfsErrorStats,
    kernelBuffer: buffer.snapshot,
  };
  for (const notice of health.notices) context.warn?.(notice,);
  for (const finding of health.findings) {
    /* oxlint-disable eslint/no-await-in-loop -- one append per finding keeps the log in the order the health sources were read. */
    /**
     Whether this finding is news, which a reading that changed twice is not.
     */
    const news = await context.record(finding,);
    /* oxlint-enable eslint/no-await-in-loop */
    if (news) context.say(finding,);
  }
  return now;
}
