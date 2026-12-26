/**
 Splitting one guest reading into command, after-command and flush spans.

 @module
 */

//region Spans

/**
 Milliseconds in one second.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 Command, after-command and flush seconds a guest reading marks.

 @param commandEndUptimeSeconds - guest uptime right after the command ended, when marked

 @param endUptimeSeconds - guest uptime when the wrapper finished

 @param markUptimeSeconds - guest uptime when the command started

 @param syncEndUptimeSeconds - guest uptime right after a flush before a template save, when marked

 @returns command seconds and the optional after-command and flush spans

 @example
 ```ts
 const spans = commandSpansOf({ commandEndUptimeSeconds: 135, endUptimeSeconds: 137, markUptimeSeconds: 105 });
 ```
 */
export function commandSpansOf({
  commandEndUptimeSeconds,
  endUptimeSeconds,
  markUptimeSeconds,
  syncEndUptimeSeconds,
}: {
  readonly commandEndUptimeSeconds?: number;
  readonly endUptimeSeconds: number;
  readonly markUptimeSeconds: number;
  readonly syncEndUptimeSeconds?: number;
},): {
  readonly afterCommandSeconds?: number;
  readonly commandSeconds: number;
  readonly syncSeconds?: number;
} {
  /**
   Guest uptime the command ended at: its own end mark when written, else the
   wrapper's end.
   */
  const commandEnd = commandEndUptimeSeconds ?? endUptimeSeconds;
  /**
   Command seconds after the mark and up to the command's own end mark.
   */
  const commandSeconds = Math.max(
    0,
    commandEnd - markUptimeSeconds,
  );
  /**
   Seconds after the command ended and before the wrapper finished, when the
   guest wrote a command-end mark.
   */
  const afterCommandSeconds = (commandEndUptimeSeconds === undefined)
    ? undefined
    : Math.max(
      0,
      endUptimeSeconds - Math.max(
        markUptimeSeconds,
        commandEndUptimeSeconds,
      ),
    );
  /**
   Seconds from the command's end to the flush's end, when the guest flushed.
   */
  const syncSeconds = (syncEndUptimeSeconds === undefined)
    ? undefined
    : Math.max(
      0,
      syncEndUptimeSeconds - Math.max(
        markUptimeSeconds,
        commandEnd,
      ),
    );
  return {
    ...(afterCommandSeconds === undefined ? {} : { afterCommandSeconds, }),
    commandSeconds,
    ...(syncSeconds === undefined ? {} : { syncSeconds, }),
  };
}


/**
 Converts a host millisecond duration to seconds, never below zero.

 @param milliseconds - host duration in milliseconds

 @returns duration in seconds

 @example
 ```ts
 secondsFromMilliseconds(1500); // 1.5
 ```
 */
export function secondsFromMilliseconds(milliseconds: number,): number {
  return Math.max(
    0,
    milliseconds,
  ) / MILLISECONDS_PER_SECOND;
}

//endregion Spans
