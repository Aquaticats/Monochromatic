// How the stress runner answers SIGINT and SIGTERM.
// What: removes both containers, sets the shell's signal exit code, and throws an error naming the signal so the
//       process ends through the error channel and unwinds instead of calling process.exit.
// Why: process.exit skips unwinding and hides the failure; the cleanup still has to run when the run is stopped.
// Tested in stress-native-signals.test.ts.

/**
 The exit code the shell convention gives a process stopped by a signal.
 */
export type StopSignal = 'SIGINT' | 'SIGTERM';

/**
 Stop the run for a received signal.
 
 
 @throws always, naming the signal after cleanup ran
 
 @param signal - the signal and the cleanup that removes the containers
 *
 @param cleanUp - The cleanUp field of the options.
 
 @internal
 */
export function stopForSignal({
  signal,
  cleanUp
}: {
  readonly signal: StopSignal;
  readonly cleanUp: () => void
}): never {
  cleanUp();
  process.exitCode = signal === 'SIGINT' ? 130 : 143;
  throw new Error(`stopped by ${  signal
     }; the stress containers were removed`);
}

/**
 Register the SIGINT and SIGTERM handlers.
 
 @param cleanUp - removes the containers and is safe to call twice
 
 @internal
 */
export function registerStopHandlers(cleanUp: () => void): void {
  process.on(
    'SIGINT',
    function valueCallback() { return stopForSignal({
      signal: 'SIGINT',
      cleanUp
    }); }
  );
  process.on(
    'SIGTERM',
    function valueCallback() { return stopForSignal({
      signal: 'SIGTERM',
      cleanUp
    }); }
  );
}
