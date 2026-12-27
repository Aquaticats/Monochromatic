/**
 Where a `run-commit` command phase leaves the caller's command exit status for
 a provider whose stream ends before it can report that status.

 The file sits beside the per-run Git configuration in `/root/.mvm`, so a
 provider whose client refuses an answer larger than its message ceiling can
 read the status with one short exec on the still-running machine.

 @module
 */

import { join, } from 'node:path';

//region Constants

/**
 File name of the per-run command status file inside the marker folder.
 */
export const RUN_COMMIT_COMMAND_STATUS_FILE_NAME: string = 'command-status';

/**
 Guest path of the command status file under root's home, where the marker
 folder and per-run Git configuration live.
 */
export const RUN_COMMIT_COMMAND_STATUS_PATH: string = join(
  '/root/.mvm',
  RUN_COMMIT_COMMAND_STATUS_FILE_NAME,
);

//endregion Constants

//region Paths

/**
 The command status file beside one run's Git configuration file, so a test
 using a sandbox folder keeps the status file there too.

 @param directory - folder holding the run's Git configuration file

 @returns path of the command status file in that folder

 @example
 ```ts
 commandStatusPathIn('/root/.mvm'); // '/root/.mvm/command-status'
 ```
 */
export function commandStatusPathIn(directory: string,): string {
  return join(
    directory,
    RUN_COMMIT_COMMAND_STATUS_FILE_NAME,
  );
}

//endregion Paths
