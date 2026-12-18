
/**
 The no-op cleanup used after a signal handler has already removed containers.
 */
function cleanedUp(): void {
  // The containers were already removed above.
}

/**
 The SIGINT_EXIT_CODE value used by this script.
 */
const SIGINT_EXIT_CODE = 130;
/**
 The SIGTERM_EXIT_CODE value used by this script.
 */
const SIGTERM_EXIT_CODE = 143;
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
  process.exitCode = signal === 'SIGINT' ? SIGINT_EXIT_CODE : SIGTERM_EXIT_CODE;
  throw new Error(`stopped by ${  signal
     }; the stress containers were removed`);
}

/**
 Register the SIGINT and SIGTERM handlers.
 
 @param cleanUp - removes the containers and is safe to call twice
 
 @internal
 */
export function registerStopHandlers(cleanUp: () => unknown): void {
  /**
   The stopAfterCleanup function.
  
   @param signal - The signal argument.
   */
  async function stopAfterCleanup(signal: StopSignal): Promise<void> {
    await cleanUp();
    stopForSignal({
      signal,
      cleanUp: cleanedUp
    });
  }
  process.on(
    'SIGINT',
    function onInterrupt() { void stopAfterCleanup('SIGINT'); }
  );
  process.on(
    'SIGTERM',
    function onTerminate() { void stopAfterCleanup('SIGTERM'); }
  );
}
