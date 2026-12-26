/**
 Reading the Rust lint job logs of one run: the closing summary prints `Seconds each crate took:` followed by one
 `  <folder> <seconds>` line per crate, then either that all crates passed or the crate count and the red crates by
 folder.

 A crate named red, including one the shard had no time to start, contributes nothing. The summary prints whole seconds,
 so each time is that number of milliseconds.

 @module
 */

import {
  wholeNumberTextOf,
  type LogEntry,
} from './ci-push-checks-measured-times-log-lines.ts';

/**
 The job display-name prefix of the Rust lint check.
 */
const RUST_LINT_JOB_PREFIX = 'Rust Clippy and rustfmt ';

/**
 The heading whose following indented lines hold one time each.
 */
const TIMES_HEADING = 'Seconds each crate took:';

/**
 One job block's times and red crates.
 */
type LintJobReading = {
  /**
   Times by crate folder, in whole seconds.
   */
  readonly seconds: Map<string, number>;
  /**
   Crate folders the summary named red.
   */
  readonly red: Set<string>;
  /**
   Whether the lines being read are the time lines.
   */
  readingTimes: boolean;
  /**
   Whether the lines being read are the red-crate lines.
   */
  readingRed: boolean;
};

/**
 The measured crate lint times of one run's Rust lint jobs.

 @param entries - the run log's entries

 @returns milliseconds by crate folder

 @example
 ```ts
 rustLintMeasurementsOfLog({ entries: [] });
 ```
 */
export function rustLintMeasurementsOfLog({ entries, }: {
  readonly entries: readonly LogEntry[];
},): ReadonlyMap<string, number> {
  /**
   One reading for each job of the run.
   */
  const jobs = new Map<string, LintJobReading>();
  for (const entry of entries) {
    if (!entry.job.startsWith(RUST_LINT_JOB_PREFIX,)) continue;
    /**
     The reading of this job.
     */
    const reading = jobs.get(entry.job,)
      ?? {
        seconds: new Map(),
        red: new Set(),
        readingTimes: false,
        readingRed: false,
      };
    jobs.set(
      entry.job,
      reading,
    );
    /**
     This line's message.
     */
    const message = entry.message;
    if (message === TIMES_HEADING) {
      reading.readingTimes = true;
      reading.readingRed = false;
      continue;
    }
    if (reading.readingTimes
      && (message.startsWith('All ',) || message.includes(' of '))) {
      reading.readingTimes = false;
      if (message.includes('are red:',)) reading.readingRed = true;
      continue;
    }
    if (!message.startsWith('  package/',)) continue;
    /**
     The indented text.
     */
     const trimmed = message.trim();
    if (reading.readingTimes) {
      /**
       The line's words: folder and whole seconds.
       */
      const words = trimmed.split(' ',);
      /**
       The crate folder.
       */
      const folder = words[0] ?? '';
      /**
       The whole seconds.
       */
      const seconds = wholeNumberTextOf(words[1] ?? '',);
      if ((seconds !== undefined) && (words.length === 2)) reading.seconds.set(
        folder,
        seconds,
      );
      continue;
    }
    if (reading.readingRed) {
      /**
       Where the crate folder ends before its explanation.
       */
      const colonAt = trimmed.indexOf(':',);
      if (colonAt <= 0) continue;
      reading.red.add(trimmed.slice(
        0,
        colonAt,
      ),);
    }
  }
  /**
   Passed crates' times.
   */
  const measured = new Map<string, number>();
  for (const reading of jobs.values()) {
    for (const [folder, seconds,] of reading.seconds) {
      if (reading.red.has(folder,)) continue;
      measured.set(
        folder,
        seconds * 1_000,
      );
    }
  }
  return measured;
}
