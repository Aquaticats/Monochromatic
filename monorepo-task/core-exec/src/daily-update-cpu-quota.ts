/**
 CPU quota of the daily update service, rendered into its systemd unit from the installing machine's thread count.

 @module
 */

import { availableParallelism, } from 'node:os';

/**
 Threads left free by the daily update's CPU quota so the desktop and other jobs keep running beside it.
 Issue 7117 measured the 2026-12-20 run at `CPUQuota=200%` throttled in 17,935 of 18,313 periods while the host was
 90% idle of 30 threads, and no period throttled after its cap was raised to the machine's threads less four.
 */
export const CPU_QUOTA_SPARE_THREADS = 4;

/**
 Fewest threads a systemd `CPUQuota` can grant; systemd refuses a quota of zero or less.
 */
export const MINIMUM_CPU_QUOTA_THREADS = 1;

/**
 Systemd CPU quota percentage of one whole thread.
 */
export const CPU_QUOTA_PERCENT_PER_THREAD = 100;

/**
 CPU quota of the daily update service as a systemd `CPUQuota` value, from the machine's thread count less
 {@link CPU_QUOTA_SPARE_THREADS}.

 @param threads - threads the machine offers; defaults to `os.availableParallelism()`, which follows the CPU affinity
 mask

 @returns percentage value, one hundred per granted thread

 @example
 ```ts
 cpuQuota({ threads: 30 }); // '2600%'
 ```
 */
export function cpuQuota({
  threads = availableParallelism(),
}: {
  readonly threads?: number;
} = {},): string {
  /**
   Threads the quota grants, never fewer than the minimum systemd accepts.
   */
  const quotaThreads = Math.max(
    MINIMUM_CPU_QUOTA_THREADS,
    threads - CPU_QUOTA_SPARE_THREADS,
  );
  return `${String(quotaThreads * CPU_QUOTA_PERCENT_PER_THREAD,)}%`;
}
