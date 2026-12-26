/**
 Reading one measured time per task or suite from a job log that prints `<line name> <key> <milliseconds>` and then
 `Passed <key> in ... s` or an error line for a red one.

 The browser tests, container tests and fuzz jobs all print this shape. A red key is dropped even when its time line was
 printed before the error.

 @module
 */

import {
  errorTextOf,
  wholeNumberTextOf,
  type LogEntry,
} from './ci-push-checks-measured-times-log-lines.ts';

/**
 The keys of red items, which might also have printed a time line earlier.
 */
function redKeyOf(message: string,): string | undefined {
  /**
   What follows an error annotation's mark.
   */
  const rest = errorTextOf(message,);
  if (rest === undefined) return undefined;
  /**
   The labels an error line can begin with before its explanation.
   */
  const marks = [
    ' is red:',
    ' was not run:',
    ' was not looked at:',
  ];
  for (const mark of marks) {
    /**
     Where the mark stands.
     */
    const at = rest.indexOf(mark,);
    if (at > 0) return rest.slice(
      0,
      at,
    );
  }
  return undefined;
}

/**
 The measured times of items that passed in one run's matching jobs.

 @param entries - the run log's entries

 @param jobPrefix - the display-name prefix of the job whose lines to read

 @param timeLineName - the first word of its measured-time lines

 @returns milliseconds by item key

 @example
 ```ts
 taskTimesOfLog({ entries: [], jobPrefix: 'container tests ', timeLineName: 'container-test-time' });
 ```
 */
export function taskTimesOfLog({
  entries,
  jobPrefix,
  timeLineName,
}: {
  readonly entries: readonly LogEntry[];
  readonly jobPrefix: string;
  readonly timeLineName: string;
},): ReadonlyMap<string, number> {
  /**
   The times found so far.
   */
  const times = new Map<string, number>();
  /**
   The last time line of each key, awaiting its verdict.
   */
  const pending = new Map<string, number>();
  /**
   Keys a veredict reported red.
   */
  const redKeys = new Set<string>();
  for (const entry of entries) {
    if (!entry.job.startsWith(jobPrefix,)) continue;
    /**
     This line's message.
     */
    const message = entry.message;
    if (message.startsWith(`${timeLineName} `,)) {
      /**
       The line's words.
       */
      const words = message.split(' ',);
      /**
       The item's key.
       */
      const key = words[1] ?? '';
      /**
       The time in milliseconds.
       */
      const milliseconds = wholeNumberTextOf(words[2] ?? '',);
      if ((key === '') || (milliseconds === undefined)) continue;
      pending.set(
        key,
        milliseconds,
      );
      continue;
    }
    if (message.startsWith('Passed ',)) {
      /**
       Where the item's label ends and its seconds begin.
       */
      const inAt = message.indexOf(' in ',);
      if (inAt === (-1)) continue;
      /**
       The item's key.
       */
      const key = message.slice(
        'Passed '.length,
        inAt,
      );
      /**
       Its pending time.
       */
      const milliseconds = pending.get(key,);
      if (milliseconds === undefined) continue;
      times.set(
        key,
        milliseconds,
      );
      pending.delete(key,);
      continue;
    }
    /**
     The key an error line names red, when it is one.
     */
    const redKey = redKeyOf(message,);
    if (redKey === undefined) continue;
    redKeys.add(redKey,);
    pending.delete(redKey,);
  }
  for (const key of redKeys) times.delete(key,);
  return times;
}
