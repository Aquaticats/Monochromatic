// Says whether the machine went down without a clean shutdown, and about when.
//
// Two files answer it. The heartbeat is written once every half minute while the watcher runs, so its last
// write dates the last moment this machine was alive with the watcher watching. The journal's previous boot
// is the other: a boot that ended cleanly ends with systemd's shutdown writer, which logs
// `systemd-shutdown[1]: ...` and finally `Journal stopped`. A boot whose last records are anything else
// stopped without that path, which is what a reset, a power loss or a frozen machine looks like from here.
// A heartbeat from another boot therefore dates the gap, and the previous boot's tail says whether anything
// had a chance to say goodbye.

import {
  CLEAN_SHUTDOWN_MARKERS,
  SHUTDOWN_TAIL_LINES,
} from './constants.ts';
import {
  bootStartIso,
  type BootClock,
} from './clock.ts';
import type { JournalRecord, } from './types.ts';

/**
 What the start can say about the boot before it.
 */
export type ResetVerdict =
  | 'first-run'
    | 'same-boot'
    | 'previous-boot-clean'
    | 'previous-boot-unclean'
    | 'previous-boot-unknown';

/**
 The heartbeat file's contents: which boot wrote it, and when.
 */
export type Heartbeat = {
  /**
   Boot the watcher was running in.
   */
  readonly bootId: string;
  /**
   ISO 8601 time of the last write.
   */
  readonly at: string;
  /**
   Seconds since that boot, so a reader can tell how long before the end it was.
   */
  readonly uptimeSeconds: number;
};

/**
 The conclusion a start draws, with the sentence it logs.
 */
export type ResetConclusion = {
  /**
   Which of the five cases this start is.
   */
  readonly verdict: ResetVerdict;
  /**
   Plain words naming when the machine was last seen alive and when this boot began.
   */
  readonly detail: string;
  /**
   The last message the previous boot's journal holds, when it holds one.
   */
  readonly lastWords: string;
};

/**
 Whether a boot's last records hold the shutdown writer's own lines.
 
 @param records - the tail of that boot's journal, oldest first
 
 @returns true when systemd's shutdown path reached its last line

 @example
 ```ts
 endedCleanly([{ message: 'Journal stopped', transport: 'journal', at: '', },],); // true
 ```
 */
export function endedCleanly(records: readonly JournalRecord[],): boolean {
  return records.some(function holdsMarker(record,) {
    return CLEAN_SHUTDOWN_MARKERS.some(function matches(marker,) {
      return record.message
        .includes(marker,);
    },);
  },);
}

/**
 Draws the conclusion a start logs, and the sentence a reader needs to act on it.
 
 @param heartbeat - the heartbeat the last run left, when there is one
 
 @param boot - this boot's clock
 
 @param bootTail - the last records of this machine's previous boot, or an empty list when the journal
 does not reach that far
 
 @returns the verdict, the sentence and the previous boot's last words

 @example
 ```ts
 judgeReset({ boot, bootTail: [], },).verdict; // 'first-run'
 ```
 */
export function judgeReset({
  heartbeat,
  boot,
  bootTail,
}: Readonly<{
  heartbeat?: Heartbeat;
  boot: BootClock;
  bootTail: readonly JournalRecord[];
}>): ResetConclusion {
  /**
   The previous boot's last record, when the journal holds one.
   */
  const last = bootTail.at(-1,);
  /**
   The text of that record, or an empty string when the boot left nothing.
   */
  const lastWords = last === undefined ? '' : last.message;
  /**
   This boot's start, as a reader would say it.
   */
  const bootStart = bootStartIso(boot.bootTimeSeconds,);
  if (heartbeat === undefined) {
    return {
      verdict: 'first-run',
      detail: `no heartbeat yet, so this watcher has not run in an earlier boot; a reset before it was installed cannot be dated (this boot began ${bootStart || 'at an unknown time'}, ${String(bootTail.length,)} previous boot lines were read)`,
      lastWords,
    };
  }
  if (heartbeat.bootId === boot.bootId) {
    return {
      verdict: 'same-boot',
      detail: `the watcher restarted inside boot ${boot.bootId}: its last heartbeat was ${heartbeat.at}, ${String(Math.round(boot.uptimeSeconds,) - Math.round(heartbeat.uptimeSeconds,),)} s before the restart`,
      lastWords,
    };
  }
  if (bootTail.length === 0) {
    return {
      verdict: 'previous-boot-unknown',
      detail: `the last heartbeat is from boot ${heartbeat.bootId} at ${heartbeat.at} and this boot began ${bootStart || 'at an unknown time'}, but the journal no longer holds the previous boot, so whether it ended cleanly cannot be read`,
      lastWords,
    };
  }
  if (endedCleanly(bootTail,)) {
    return {
      verdict: 'previous-boot-clean',
      detail: `the previous boot ended with systemd's shutdown writer: this machine was last seen alive at ${heartbeat.at} and this boot began ${bootStart || 'at an unknown time'}`,
      lastWords,
    };
  }
  return {
    verdict: 'previous-boot-unclean',
    detail: `the previous boot ended without systemd's shutdown writer, so the machine went down without a clean shutdown between the last heartbeat at ${heartbeat.at} and this boot's start at ${bootStart || 'at an unknown time'}; its last journal line was: ${lastWords || '(nothing)'}`,
    lastWords,
  };
}

/**
 The most records a previous-boot tail read takes, so a start on a long journal stays cheap.
 
 @returns the line count a boot tail read uses

 @example
 ```ts
 bootTailLineCount(); // 40
 ```
 */
export function bootTailLineCount(): number {
  return SHUTDOWN_TAIL_LINES;
}
