/**
 The two interruption signals one Google Cloud create listens to, and the abort
 controller that stops its running command when one arrives.

 @module
 */

//region Signals

/**
 Starts listening for the two signals that interrupt a create.

 @param onSignal - called once with the signal that arrived

 @returns the abort controller the running command takes and the detach that removes both listeners

 @example
 ```ts
 const signals = watchGcloudCreateSignals({ onSignal: setInterrupted });
 ```
 */
export function watchGcloudCreateSignals({
  onSignal,
}: {
  readonly onSignal: (signal: NodeJS.Signals,) => void;
},): {
  readonly abort: AbortController;
  readonly detach: () => void;
} {
  /**
   Signal that aborts the running command.
   */
  const abort = new AbortController();
  /**
   Handler both signals arrive as.

   @param signal - signal that arrived
   */
  function handler(signal: NodeJS.Signals,): void {
    onSignal(signal,);
    abort.abort();
  }
  process.on(
    'SIGINT',
    handler,
  );
  process.on(
    'SIGTERM',
    handler,
  );
  return {
    abort,
    detach(): void {
      process.removeListener(
        'SIGINT',
        handler,
      );
      process.removeListener(
        'SIGTERM',
        handler,
      );
    },
  };
}

//endregion Signals
