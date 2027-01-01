/**
 Converting a guest's `/proc/stat` ticks into processor seconds from the total
 ticks the kernel reports for the wall time of the guest script.

 @module
 */

//region Conversion

/**
 Processor seconds represented by the `/proc/stat` ticks the guest read,
 derived from the total ticks the kernel reports for the wall time of the guest
 script, so no clock-tick rate is written here.

 @param busyEnd - busy ticks at the guest read after the command

 @param busyStart - busy ticks at the guest read before the command

 @param guestCpuCount - processors the guest kernel counted

 @param guestSeconds - seconds the guest script ran

 @param totalEnd - all ticks at the guest read after the command

 @param totalStart - all ticks at the guest read before the command

 @returns processor seconds the guest's work used

 @example
 ```ts
 busyTickSecondsOf({ busyEnd: 61000, busyStart: 1000, guestCpuCount: 4, guestSeconds: 35, totalEnd: 122000, totalStart: 2000 });
 ```
 */
export function busyTickSecondsOf({
  busyEnd,
  busyStart,
  guestCpuCount,
  guestSeconds,
  totalEnd,
  totalStart,
}: {
  readonly busyEnd: number;
  readonly busyStart: number;
  readonly guestCpuCount: number;
  readonly guestSeconds: number;
  readonly totalEnd: number;
  readonly totalStart: number;
},): number {
  /**
   Processor seconds represented by one `/proc/stat` tick.
   */
  const tickSeconds = guestSeconds > 0
    ? (guestSeconds * guestCpuCount)
      / Math.max(
        1,
        totalEnd - totalStart,
      )
    : 0;
  return Math.max(
    0,
    busyEnd - busyStart,
  ) * tickSeconds;
}

//endregion Conversion
