/**
 Shared concurrency gate for AVIF searches and their widening candidates, keeping peak scorer memory and CPU within
 what the host has available without batch barriers.

 @example
 ```ts
 import { createConcurrencyGate, } from './avif-concurrency-limit.ts';

 const runLimited = createConcurrencyGate(4,);
 await Promise.all([runLimited(async () => 1,), runLimited(async () => 2,),],);
 ```

 @packageDocumentation
 */

import { readFile, } from 'node:fs/promises';
import {
  availableParallelism,
  freemem,
} from 'node:os';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import {
  logger,
  tagged,
} from '@monochromatic-dev/logger-core/ts';

/**
 Bytes per kibibyte, used to convert `/proc/meminfo` and budget memory per slot.
 */
const BYTES_PER_KIB = 1_024;

/**
 Memory budgeted per active candidate slot.
 A single portrait `ssimulacra2_rs` scorer peaked at 883,296 KiB on 2026-12-18 (`avif-run.ts`); rounding up to 1 GiB
 keeps headroom for `avifenc`, `avifdec` and Node.
 */
export const MEMORY_PER_SLOT_BYTES: number = BYTES_PER_KIB
  * BYTES_PER_KIB
  * BYTES_PER_KIB;

/**
 Runs an async task through a shared slot cap.
 */
export type ConcurrencyRunner = <const Result>(task: () => Promise<Result>,) => Promise<Result>;

/**
 Returned when `/proc/meminfo` text holds no readable `MemAvailable` line in kibibytes.
 */
export const MEM_AVAILABLE_MISSING: unique symbol = Symbol('MemAvailable line missing or unreadable in /proc/meminfo',);

/**
 Extracts `MemAvailable` in bytes from Linux `/proc/meminfo` text, or returns `MEM_AVAILABLE_MISSING` when absent or
 unreadable.

 @param text - full contents of `/proc/meminfo`

 @returns available bytes, or `MEM_AVAILABLE_MISSING` when no valid `MemAvailable` line exists

 @example
 ```ts
 parseMemAvailableBytes('MemAvailable:   123456 kB\n',); // 126418944
 ```
 */
export function parseMemAvailableBytes(text: string,): number | typeof MEM_AVAILABLE_MISSING {
  /**
   The `MemAvailable:` line, scanned linearly without regex.
   */
  const line = text
    .split('\n',)
    .find(function isMemAvailable(candidate,): boolean {
      return candidate.startsWith('MemAvailable:',);
    },);
  if (line === undefined)
    return MEM_AVAILABLE_MISSING;
  /**
   Remainder of the `MemAvailable` line after its label, trimmed.
   */
  const remainder = line
    .slice('MemAvailable:'.length,)
    .trim();
  /**
   Remainder with tabs normalized to spaces.
   */
  const spaced = remainder.replaceAll(
    '\t',
    ' ',
  );
  /**
   Whitespace-separated tokens after the colon label, expecting `<kib> kB`.
   */
  const parts = spaced
    .split(' ',)
    .filter(function nonEmpty(part,): boolean {
      return part.length > 0;
    },);
  /**
   The numeric value and its unit token.
   */
  const [valueText, unit,] = parts;
  if ((unit !== 'kB') || (valueText === undefined))
    return MEM_AVAILABLE_MISSING;
  /**
   Parsed kibibyte count.
   */
  const kib = Number(valueText,);
  return Number.isFinite(kib,) && (kib >= 0) ? kib * BYTES_PER_KIB : MEM_AVAILABLE_MISSING;
}

/**
 Reads the host's reclaimable-aware available memory on Linux (`/proc/meminfo` `MemAvailable`), falling back to
 `os.freemem()` elsewhere.

 @returns available memory in bytes

 @example
 ```ts
 const bytes = await readAvailableMemoryBytes();
 ```
 */
export async function readAvailableMemoryBytes(): Promise<number> {
  /**
   Tagged logger for memory fallback diagnostics.
   */
  const rl = tagged({
    tag: readAvailableMemoryBytes.name,
    l: logger,
  },);
  try {
    /**
     Contents of `/proc/meminfo`, where `MemAvailable` counts reclaimable page cache unlike `os.freemem()`.
     */
    const text = await readFile(
      '/proc/meminfo',
      'utf8',
    );
    /**
     Parsed `MemAvailable` byte count when present.
     */
    const parsed = parseMemAvailableBytes(text,);
    if ((typeof parsed) !== 'symbol')
      return parsed;
  }
  catch (error: unknown) {
    rl.debug(`could not read /proc/meminfo, falling back to os.freemem(): ${caughtValueText(error,)}`,);
  }
  return freemem();
}

/**
 Computes a safe default concurrency cap from the host's CPU count and available memory.

 @param availableMemoryBytes - memory currently available to new processes, in bytes

 @param cpuCount - logical CPU threads available to this process

 @returns slot count, always at least 1

 @example
 ```ts
 defaultAvifConcurrency({ availableMemoryBytes: 12 * 1024 ** 3, cpuCount: 8, },); // 8
 ```
 */
export function defaultAvifConcurrency(
  {
    availableMemoryBytes,
    cpuCount,
  }: {
    readonly availableMemoryBytes: number;
    readonly cpuCount: number;
  },
): number {
  /**
   Slots allowed by the memory budget.
   */
  const memorySlots = Math.floor(availableMemoryBytes / MEMORY_PER_SLOT_BYTES,);
  return Math.max(
    1,
    Math.min(
      cpuCount,
      memorySlots,
    ),
  );
}

/**
 Measures the current host and returns its default AVIF concurrency cap.

 @returns slot count, always at least 1

 @example
 ```ts
 const limit = await hostAvifConcurrency();
 ```
 */
export async function hostAvifConcurrency(): Promise<number> {
  return defaultAvifConcurrency({
    availableMemoryBytes: await readAvailableMemoryBytes(),
    cpuCount: availableParallelism(),
  },);
}

/**
 Creates a FIFO concurrency gate that lets at most `limit` async tasks run at once.

 When a running task finishes or throws, the next queued task starts immediately with no batch barrier.

 @param limit - maximum number of tasks running at the same time; must be a positive integer

 @returns runner that queues a task until a slot is free

 @throws RangeError when `limit` is not a positive integer

 @example
 ```ts
 const runLimited = createConcurrencyGate(3,);
 const value = await runLimited(async () => 'done',);
 ```
 */
export function createConcurrencyGate(limit: number,): ConcurrencyRunner {
  if ((!Number.isInteger(limit,)) || (limit < 1))
    throw new RangeError(`concurrency limit must be a positive integer, got ${String(limit,)}`,);
  /**
   Mutable gate state: number of active slots and FIFO callbacks waiting to claim a released slot.
   */
  const state: {
    active: number;
    readonly waiters: (() => void)[];
  } = {
    active: 0,
    waiters: [],
  };

  /**
   Releases the caller's slot and wakes the oldest waiting task, if any.
   */
  function release(): void {
    /**
     The next waiter in FIFO order.
     */
    const next = state
      .waiters
      .shift();
    if (next !== undefined) {
      next();
      return;
    }
    state.active -= 1;
  }

  return async function runLimited<const Result>(task: () => Promise<Result>,): Promise<Result> {
    if (state.active >= limit) {
      /**
       Deferred waiter resolved by the next slot release.
       */
      const {
        promise,
        resolve,
      } = Promise.withResolvers<void>();
      state
        .waiters
        .push(resolve,);
      await promise;
    }
    else {
      state.active += 1;
    }
    /**
     Disposable lease guaranteeing the slot is returned whether `task` succeeds or throws.
     */
    using _slot = {
      [Symbol.dispose](): void {
        release();
      },
    };
    return await task();
  };
}

/**
 Orders inputs largest pixel area first so large captures start early instead of tailing the run alone.

 @param items - entries carrying their capture dimensions

 @returns a new array sorted from largest to smallest pixel area

 @example
 ```ts
 sortByPixelAreaDesc([{ pixelWidth: 10, pixelHeight: 10, }, { pixelWidth: 20, pixelHeight: 20, },],);
 ```
 */
export function sortByPixelAreaDesc<
  const Item extends {
    readonly pixelHeight: number;
    readonly pixelWidth: number;
  },
  >(items: readonly Item[],): readonly Item[] {
  return [...items,].toSorted(function largerFirst(
    first,
    second,
  ): number {
    return (second.pixelWidth * second.pixelHeight) - (first.pixelWidth * first.pixelHeight);
  },);
}
