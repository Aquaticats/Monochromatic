import type {
  Level,
  LogRecord,
  Sink,
} from '../types.ts';
import {
  detectVerbose,
  formatRecord,
  hasProcessStderr,
  isWarnSuppressed,
  writeRunToProcessStderr,
} from './console.ts';

/**
 Levels silenced unless verbose mode is active, matching the console sink.
 */
const SILENT_LEVELS: ReadonlySet<Level> = new Set([
  'debug',
  'trace',
]);

/**
 Builds a sink that writes every record to process stderr in the console
 sink's `[level] [iso] message` shape, so a CLI that prints its result on
 stdout can hand its logger a logger-core-owned stderr destination instead of
 hand-rolling level prefixes. Control characters are neutralized and the
 console sink's verbose and warn-suppression rules apply.
 
 @returns Sink writing formatted lines to `process.stderr` when it accepts
 writes.
 
 @example
 ```ts
 const { logger } = createLogger({ sinks: [sinks.createStderrSink()] });
 logger.info('reasoning goes to stderr');
 ```
 */
export function createStderrSink(): Sink {
  /**
   Shared fulfilled completion so synchronous writes allocate no promise per
   record.
   */
  const completedWrite = Promise.resolve();

  /**
   Writes one record to stderr after applying the console sink's level gates.
   
   @param record - Record to render and write to `process.stderr`.
   */
  function write(record: LogRecord,): Promise<void> {
    if ((!detectVerbose()) && SILENT_LEVELS
      .has(record.level,))
      return completedWrite;

    if ((record.level === 'warn') && isWarnSuppressed())
      return completedWrite;

    writeRunToProcessStderr(formatRecord(record,),);
    return completedWrite;
  }

  return {
    name: 'stderr',
    verify: verifyStderr,
    write,
  };
}

/**
 Verifies that the process exposes a writable stderr stream.
 
 @returns Whether `process.stderr.write` is callable.
 */
function verifyStderr(): Promise<boolean> {
  return Promise.resolve(hasProcessStderr(),);
}
