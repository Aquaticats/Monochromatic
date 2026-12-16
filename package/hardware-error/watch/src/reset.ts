// Says what the journal shows about how the previous boot ended, and about when the machine was last alive.
//
// Two files answer it. The heartbeat is written once every half minute while the watcher runs, so its last
// write dates the last moment this machine was alive with the watcher watching. The journal's previous boot
// is the other: a boot that ended cleanly ends with systemd's shutdown writer, which logs
// `systemd-shutdown[1]: ...` and finally `Journal stopped`.
//
// A tail that holds no such line does not say the machine went down without that path. journald can return a
// short tail of a boot that ended in order. On 2026-12-15 it did: the evidence that the machine rebooted in
// order was in that boot's journal at 10:18 and not at 07:02, and between those two reads journald stored no
// system entry until the journal was rotated at 09:20:56
// (`doc/troubleshooting/journald-stores-no-system-journal-entry-after-an-unclean-shutdown-until-rotated.md`).
// Why the read at 07:02 came back short is not traced: the rotation is the one change on record between the
// two reads, and nothing has shown that it is the cause. So a tail without the marker is answered as an
// ending this start could not judge, never as a reset: a reset record is hard evidence, and a shortened read
// is not evidence of anything.
//
// The boot's ending is judged again later by the start's second tail read and by the since-boot answer,
// because on 2026-12-15 a later read returned what the first one had not.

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
    | 'previous-boot-undetermined'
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
    verdict: 'previous-boot-undetermined',
    detail: `whether the previous boot ended cleanly could not be judged: the last ${String(bootTail.length,)} records the journal returned for it hold no line of systemd's shutdown writer, and journald can return a short tail of a boot that ended in order, as it did on this machine on 2026-12-15 for a cause nobody has traced; the last heartbeat was ${heartbeat.at} and this boot began ${bootStart || 'at an unknown time'}, and the last line the tail holds is: ${lastWords || '(nothing)'}`,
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
