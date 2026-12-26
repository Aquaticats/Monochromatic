/**
 Reading the closure check job logs of one run: the job prints `Checking N Rust package(s) with the closure rule:` and
 then one `Passed <folder>:` or `::error::<folder> failed` line per package, and the runner time stamps each line.

 One package's time is the interval from the previous package's completion line, or from the Checking line for the first
 package, to its own completion line. A red package contributes nothing, though its completion line still ends the
 interval before the next package so its time is not charged to the package after it.

 @module
 */

import {
  errorTextOf,
  type LogEntry,
} from './ci-push-checks-measured-times-log-lines.ts';

/**
 The job display-name prefix of the closure rule check.
 */
const CLOSURE_JOB_PREFIX = 'closure rule check ';

/**
 One job's progress through its package lines.
 */
type ClosureJobReading = {
  /**
   The moment the previous package or the job's Checking line was written.
   */
  previousTimestampMilliseconds?: number;
  /**
   Whether the Checking line has been seen.
   */
  reading: boolean;
};

/**
 The folder and verdict an error line names, when it names a package.

 @param message - the line's message

 @returns the folder and whether it passed, or nothing

 @example
 ```ts
 closureCompletionOf('Passed package/a/core: the closure rule reported 0 warning(s) and no error');
 ```
 */
function closureCompletionOf(message: string,): {
  readonly folder: string;
  readonly passed: boolean;
} | undefined {
  if (message.startsWith('Passed ',)) {
    /**
     Where the folder ends before its explanation.
     */
    const colonAt = message.indexOf(':',);
    if (colonAt <= 'Passed '.length) return undefined;
    /**
     The folder the line names.
     */
    const folder = message.slice(
      'Passed '.length,
      colonAt,
    );
    return folder.startsWith('package/',) ? {
      folder,
      passed: true,
    } : undefined;
  }
  /**
   What follows an error annotation's mark, when this line is one.
   */
  const errorText = errorTextOf(message,);
  if (errorText === undefined) return undefined;
  /**
   What follows the error command.
   */
  const rest = errorText;
  /**
   Where the folder's first word ends.
   */
  const space = rest.indexOf(' ',);
  if (space <= 0) return undefined;
  /**
   The folder the error names.
   */
  const folder = rest.slice(
    0,
    space,
  );
  if (!folder.startsWith('package/',)) return undefined;
  if (!rest.includes(' failed the closure rule check:',) && !rest.includes('could not fetch its Cargo dependencies',)) return undefined;
  return {
    folder,
    passed: false,
  };
}

/**
 The measured closure check times of one run's closure jobs.

 @param entries - the run log's entries

 @returns milliseconds by Rust package folder

 @example
 ```ts
 closurePackageMeasurementsOfLog({ entries: [] });
 ```
 */
export function closurePackageMeasurementsOfLog({ entries, }: {
  readonly entries: readonly LogEntry[];
},): ReadonlyMap<string, number> {
  /**
   One reading for each closure job of the run.
   */
  const jobs = new Map<string, ClosureJobReading>();
  /**
   Times of packages whose completion line said they passed.
   */
  const measured = new Map<string, number>();
  for (const entry of entries) {
    if (!entry.job.startsWith(CLOSURE_JOB_PREFIX,)) continue;
    /**
     The reading of this job.
     */
    const reading = jobs.get(entry.job,)
      ?? {
        reading: false,
      };
    jobs.set(
      entry.job,
      reading,
    );
    /**
     This line's message.
     */
    const message = entry.message;
    if (message.startsWith('Checking ',) && message.includes(' Rust package(s) with the closure rule:',)) {
      reading.reading = true;
      reading.previousTimestampMilliseconds = entry.timestampMilliseconds;
      continue;
    }
    if (!reading.reading) continue;
    /**
     The package and verdict this line prints, when it is a completion line.
     */
    const completion = closureCompletionOf(message,);
    if (completion === undefined) continue;
    if ((reading.previousTimestampMilliseconds !== undefined)
      && (entry.timestampMilliseconds !== undefined)) {
      /**
       How long this package took.
       */
      const milliseconds = entry.timestampMilliseconds - reading.previousTimestampMilliseconds;
      if (completion.passed && (milliseconds >= 0)) measured.set(
        completion.folder,
        milliseconds,
      );
    }
    if (entry.timestampMilliseconds !== undefined) reading.previousTimestampMilliseconds = entry.timestampMilliseconds;
  }
  return measured;
}
