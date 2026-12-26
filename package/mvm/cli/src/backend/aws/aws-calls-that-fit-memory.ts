/**
 How many `aws` calls one line may start at once without asking more memory than
 the unit this mvm runs in leaves.

 Measured on 2026-12-26, one `aws` call (one of `describe-regions`,
 `get-service-quota`, `describe-spot-price-history` and `describe-instance-types`)
 took 99 to 110 MiB of memory and 0.5 to 0.9 s of processor time, 2.3 to 4.1 s
 in all.

 @module
 */

//region Constants

/**
 Bytes one `aws` call needs: 128 MiB, the top of the measured 99 to 110 MiB
 rounded up to a power of two, measured on 2026-12-26 as the comment at the top
 of this module states.
 */
export const AWS_CALL_MEMORY_BYTES: number = 128 * 1_024 * 1_024;

/**
 Share of the memory left that one line may hand to its calls: half, because a
 second `mvm` in the same unit reads the same number at the same moment.
 */
const SHARE_OF_HEADROOM_FOR_ONE_LINE = 0.5;

/**
 Fewest calls one line starts, even when less than one call's memory is left.
 */
const MINIMUM_CALLS_AT_ONCE = 1;

//endregion Constants

//region Sizing

/**
 Calls one line may run at once: at most half of the memory left for their
 programs, at most one per processor, and at least one.

 @param availableBytes - bytes this process can still take before a memory limit is met

 @param processors - processors this process may use, at least one

 @returns calls that may run at once

 @example
 ```ts
 const places = awsCallsAtOnce({ availableBytes: 512 * 1024 * 1024, processors: 8 });
 ```
 */
export function awsCallsAtOnce({
  availableBytes,
  processors,
}: {
  readonly availableBytes: number;
  readonly processors: number;
},): number {
  /**
   Bytes one line may hand to its calls: half of the headroom.
   */
  const bytesForCalls = availableBytes * SHARE_OF_HEADROOM_FOR_ONE_LINE;
  /**
   Calls whose measured memory fits that share.
   */
  const callsByMemory = Math.floor(bytesForCalls / AWS_CALL_MEMORY_BYTES);
  return Math.max(
    MINIMUM_CALLS_AT_ONCE,
    Math.min(
      Math.floor(processors,),
      callsByMemory,
    ),
  );
}

//endregion Sizing
