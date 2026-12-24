/**
 Keeping a `run-commit` alive while it removes what it made: an interrupt, a
 termination or a closed terminal is heard once and acted on, every later one
 only says that the removal is still going, and a standard stream whose reader
 has gone does not end the process.

 Without the listeners a second signal ends the process between two removals,
 and without the stream listeners the first progress line written after a
 `tee` or a terminal ended does.

 @module
 */

//region Watching

/**
 Signals that ask a run to end: the terminal's interrupt, a service manager's
 termination and a closed terminal.
 */
const ENDING_SIGNALS = [
  'SIGINT',
  'SIGTERM',
  'SIGHUP',
] as const;

/**
 Error codes a write meets once the reader of a standard stream has gone: a
 closed pipe and a closed terminal.
 */
const GONE_READER_CODES: ReadonlySet<string> = new Set([
  'EPIPE',
  'EIO',
],);

/**
 Lets a write to a standard stream fail quietly when its reader has gone.

 @param error - what the stream reported

 @throws the error itself when it is anything but a gone reader
 */
function overlookGoneReader(error: Error,): void {
  if (('code' in error) && ((typeof error.code) === 'string')
    && GONE_READER_CODES.has(error.code,))
    return;
  throw error;
}

/**
 Listens for the signals that end a run until disposed.

 @param onFirst - called with the first signal that arrives

 @param onLater - called with every signal after the first

 @returns the listening, which disposal ends

 @example
 ```ts
 using watching = keepCleaningUpThroughSignals({ onFirst: stop, onLater: sayStillRemoving });
 ```
 */
export function keepCleaningUpThroughSignals({
  onFirst,
  onLater,
}: {
  readonly onFirst: (signal: NodeJS.Signals,) => void;
  readonly onLater: (signal: NodeJS.Signals,) => void;
},): Disposable {
  /**
   Whether a signal has arrived already.
   */
  const heard = { any: false, };
  /**
   Sends one signal to the first or the later handler.

   @param signal - signal that arrived
   */
  function onSignal(signal: NodeJS.Signals,): void {
    if (heard.any) {
      onLater(signal,);
      return;
    }
    heard.any = true;
    onFirst(signal,);
  }
  for (const signal of ENDING_SIGNALS) {
    process.on(
      signal,
      onSignal,
    );
  }
  process.stdout
    .on(
      'error',
      overlookGoneReader,
    );
  process.stderr
    .on(
      'error',
      overlookGoneReader,
    );
  return {
    [Symbol.dispose](): void {
      // The stream listeners stay: a line written just before may still report its gone reader.
      for (const signal of ENDING_SIGNALS) {
        process.removeListener(
          signal,
          onSignal,
        );
      }
    },
  };
}

//endregion Watching
