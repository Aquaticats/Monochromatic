/**
 Human-readable diagnostic text for a child process that could not be started.
 
 Kept apart from the child manager so that module stays within the line cap;
 this module reads only the command name, the emitted error, and whether the
 process had already spawned.
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import type { Logger, } from '@monochromatic-dev/logger-core/ts';
import { stat, } from 'node:fs/promises';
import { isErrnoException, } from '@monochromatic-dev/type-guard-core/ts';

/**
 Errno code Node reports when the command does not exist on disk or PATH.
 */
const NOT_FOUND_CODE = 'ENOENT';

/**
 Errno code Node reports when the command exists but may not be executed.
 */
const PERMISSION_DENIED_CODE = 'EACCES';

/**
 Errno code Node reports when a permission rule refuses the execution.
 */
const OPERATION_NOT_PERMITTED_CODE = 'EPERM';

/**
 Checks whether a command path names a directory, logging a failed probe at
 debug level and treating it as "not a directory".
 
 @param command - command text to inspect
 
 @param logger - logger receiving failed-probe detail
 
 @returns whether the path exists and is a directory
 
 @example
 ```ts
 const isDir = await pointsToDirectory({ command: '/tmp', logger, },);
 ```
 */
async function pointsToDirectory({
  command,
  logger,
}: {
  readonly command: string;
  readonly logger: Logger;
},): Promise<boolean> {
  try {
    /**
     Filesystem metadata for the command path.
     */
    const stats = await stat(command,);
    return stats.isDirectory();
  }
  catch (error) {
    logger.debug(
      `could not inspect command path ${command}: ${caughtValueText(error,)}`,
    );
    return false;
  }
}

/**
 Explains why the command could not be started or ran into an error after
 spawn, naming the command and the reason in plain language.
 
 @param command - command text the user asked to run
 
 @param error - error the child handle emitted
 
 @param started - whether spawn had already succeeded before the error
 
 @param logger - logger receiving failed-probe detail
 
 @returns one user-facing diagnostic line
 
 @example
 ```ts
 const line = await describeSpawnFailure({
   command: 'no-such-program',
   error: Object.assign(new Error('spawn no-such-program ENOENT'), { code: 'ENOENT', }),
   started: false,
   logger,
 },);
 // cannot start command "no-such-program": not found; check its spelling, or that it is installed and on PATH
 ```
 */
export async function describeSpawnFailure({
  command,
  error,
  started,
  logger,
}: {
  readonly command: string;
  readonly error: Error;
  readonly started: boolean;
  readonly logger: Logger;
},): Promise<string> {
  /**
   Reason clause derived from the emitted error.
   */
  const reason = await describeSpawnErrorReason({
    command,
    error,
    logger,
  },);
  /**
   Opener naming the command and whether it ever started.
   */
  const head = started
    ? `command "${command}" failed`
    : `cannot start command "${command}"`;
  return `${head}: ${reason}`;
}

/**
 Turns the emitted error into the reason clause of the diagnostic.
 
 @param command - command text to inspect for a folder written in its place
 
 @param error - error the child handle emitted
 
 @param logger - logger receiving failed-probe detail
 
 @returns plain-language reason clause
 
 @example
 ```ts
 const reason = await describeSpawnErrorReason({
   command: 'tool',
   error: Object.assign(new Error('spawn tool EACCES'), { code: 'EACCES', }),
   logger,
 },);
 // not allowed to run; make it executable or check its permissions
 ```
 */
async function describeSpawnErrorReason({
  command,
  error,
  logger,
}: {
  readonly command: string;
  readonly error: Error;
  readonly logger: Logger;
},): Promise<string> {
  if (isErrnoException(error,)) {
    /**
     Whether no program of that name was found.
     */
    const notFound = error.code === NOT_FOUND_CODE;
    /**
     Whether something of that name exists and may not be started.
     */
    const refused = (error.code === PERMISSION_DENIED_CODE)
      || (error.code === OPERATION_NOT_PERMITTED_CODE);
    // A folder written as a path is refused; by its bare name it is looked up on PATH and not found.
    if (
      (notFound || refused)
        && await pointsToDirectory({
          command,
          logger,
        },)
    ) {
      return 'is a directory, not a program; pass it with --watch (-w) before --';
    }
    if (notFound)
      return 'not found; check its spelling, or that it is installed and on PATH';
    if (refused)
      return 'not allowed to run; make it executable or check its permissions';
  }
  return caughtValueText(error,);
}
