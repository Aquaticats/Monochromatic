/**
 Whether what a job asks for, added to what is in use, would pass the `LXO` line
 for a job: the case the line for what is in use does not see is an idle computer
 and one job larger than it.

 @module
 */

import {
  LXO_JOB_THRESHOLD_PERCENT,
  type ResourceReading,
} from './local-resources-types.ts';

//region Constants

/**
 Whole, the base of a percentage.
 */
const PERCENT = 100;

/**
 Kibibytes in a mebibyte: `/proc/meminfo` counts in kibibytes.
 */
const KIBIBYTES_PER_MEBIBYTE = 1_024;

/**
 Decimals of a number of processors in use.
 */
const PROCESSOR_DECIMALS = 2;

//endregion Constants

//region Job

/**
 What a job takes from this computer once it runs here.
 */
export type JobAsk = {
  readonly processors: number;
  readonly memoryMiB: number;
};

/**
 One sentence naming the first resource the job would push past the line, or
 empty text when it fits. A resource without a reading sends nothing away.

 @param ask - processors and memory the job asks for

 @param readings - the probe's readings

 @returns the sentence, or empty text

 @example
 ```ts
 jobPassingTheLine({ ask: { memoryMiB: 8_192, processors: 4 }, readings: probe.readings });
 ```
 */
export function jobPassingTheLine({
  ask,
  readings,
}: {
  readonly ask: JobAsk;
  readonly readings: readonly ResourceReading[];
},): string {
  for (const reading of readings) {
    /**
     What the reading says; a reading without a number decides nothing.
     */
    const {
      processors,
      resource,
      source,
      total,
      used,
    } = reading;
    if ((reading.status !== 'measured')
      || (total === undefined)
      || (used === undefined))
      continue;
    // Cross-multiplied, so that a job ending exactly on the line is not moved by rounding.
    if ((resource === 'cpu')
      && (processors !== undefined)
      && ((((used * processors)
        + (ask.processors * total))
        * PERCENT)
        > (LXO_JOB_THRESHOLD_PERCENT
          * total
          * processors))) {
      return `cpu: ${((used / total) * processors).toFixed(PROCESSOR_DECIMALS,)} of ${String(processors,)} processors are in use and this job asks for ${String(ask.processors,)} more, which would pass the ${String(LXO_JOB_THRESHOLD_PERCENT,)}% LXO line for a job, read from ${source}`;
    }
    if (resource === 'memory') {
      /**
       Memory the job asks for, in the reading's unit.
       */
      const asked = ask.memoryMiB * KIBIBYTES_PER_MEBIBYTE;
      if (((used + asked) * PERCENT) > (LXO_JOB_THRESHOLD_PERCENT * total)) {
        return `memory: ${String(used,)} of ${String(total,)} KiB are in use and this job asks for ${String(asked,)} KiB more, which would pass the ${String(LXO_JOB_THRESHOLD_PERCENT,)}% LXO line for a job, read from ${source}`;
      }
    }
  }
  return '';
}

//endregion Job
