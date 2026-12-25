/**
 Reads what a running program's live threads have used of the processor, from the scheduler's own count, and samples it
 while the program runs so a process that ends right after its answer still has a reading.

 @module
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts';
import {
  readdir,
  readFile,
} from 'node:fs/promises';

/**
 How often a long-enough run's processor time is read while it runs.
 */
const PROCESSOR_SAMPLE_INTERVAL_MS = 1;

/**
 Nanoseconds in a millisecond, since the scheduler counts in nanoseconds.
 */
const NANOSECONDS_PER_MILLISECOND = 1_000_000;

/**
 Logger for reads that find no scheduler count.
 */
const loggerForProcessorTime = tagged({ tag: 'processor-time-of-a-program-run', },);

/**
 Last reading taken while a run was alive, opened as a disposable so the sampler ends with the run.

 @example
 ```ts
 using samples = processorTimeSamplesOf({ pid, enabled: true });
 ```
 */
export type ProcessorTimeSamples = {
  /**
   The newest processor time read so far, or an empty record before the first reading.

   @returns a record carrying the milliseconds of processor time, when one was read
   */
  readonly latest: () => { readonly processorMs?: number; };

  /**
   Stops the sampler.
   */
  readonly [Symbol.dispose]: () => void;
};

/**
 Reads what the live threads of a process have used of the processor, from the scheduler's own count.

 @param pid - process that is still running

 @returns the sum over its threads, or nothing where the system keeps no such count

 @example
 ```ts
 const { processorMs, } = await processorTimeOf(child.pid,);
 ```
 */
export async function processorTimeOf(pid: number,): Promise<{ readonly processorMs?: number; }> {
  try {
    /**
     Folder holding one folder per live thread.
     */
    const threads = `/proc/${String(pid,)}/task`;
    /**
     Nanoseconds on a processor of each thread, the first number of its `schedstat`.
     */
    const perThread = await Promise.all(
      (await readdir(threads,))
        .map(async function nanosecondsOf(thread,): Promise<number> {
          /**
           The three counts of one thread.
           */
          const counts = await readFile(
            `${threads}/${thread}/schedstat`,
            'utf8',
          );
          return Number(counts.slice(
            0,
            counts.indexOf(' ',),
          ),);
        },),
    );
    /**
     Sum over the threads.
     */
    const nanoseconds = perThread.reduce(
      function add(
        total: number,
        one: number,
      ): number {
        return total + one;
      },
      0,
    );
    return { processorMs: nanoseconds / NANOSECONDS_PER_MILLISECOND, };
  }
  catch (error: unknown) {
    // A system without this count still times a run by the clock; a caller that needs the count refuses.
    loggerForProcessorTime.debug(`no processor time for process ${String(pid,)}: ${String(error,)}`,);
    return {};
  }
}

/**
 Reads the processor time of one live process every millisecond until the returned disposable is disposed, keeping the
 newest reading.

 @param pid - process that is still running

 @param enabled - whether to sample at all

 @returns the sampler, with the newest reading

 @example
 ```ts
 using samples = processorTimeSamplesOf({ pid, enabled: true });
 ```
 */
export function processorTimeSamplesOf({
  pid,
  enabled,
}: {
  readonly pid: number;
  readonly enabled: boolean;
},): ProcessorTimeSamples {
  /**
   Newest reading and whether one read is in flight or the sampler has ended.
   */
  const sampled: {
    processorMs?: number;
    reading: boolean;
    done: boolean;
  } = {
    reading: false,
    done: false,
  };
  /**
   Timer that starts each read; absent when sampling is off.
   */
  const sampler = enabled
    ? setInterval(
      function sampleProcessorTime(): void {
        if (sampled.reading || sampled.done)
          return;
        sampled.reading = true;
        /**
         Reads the processor time once and records it.

         @returns nothing
         */
        async function readOnce(): Promise<void> {
          /**
           Processor time of the live process at this read.
           */
          const reading = await processorTimeOf(pid,);
          if (reading.processorMs !== undefined)
            sampled.processorMs = reading.processorMs;
          sampled.reading = false;
        }
        void readOnce();
      },
      PROCESSOR_SAMPLE_INTERVAL_MS,
    )
    : undefined;
  return {
    latest: function latest(): { readonly processorMs?: number; } {
      return (sampled.processorMs === undefined) ? {} : { processorMs: sampled.processorMs, };
    },
    [Symbol.dispose]: function stopSampling(): void {
      sampled.done = true;
      if (sampler !== undefined)
        clearInterval(sampler,);
    },
  };
}
