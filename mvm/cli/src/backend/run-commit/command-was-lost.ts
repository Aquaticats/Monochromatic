/**
 Which `run-commit` exit statuses mean the command did not finish cleanly
 because its machine or its connection was lost, so nothing is left to pull
 or save.

 @module
 */

import {
  RUN_COMMIT_CONNECTION_LOST_EXIT_STATUS,
  RUN_COMMIT_NO_RECORD_EXIT_STATUS,
} from './connection-gave-up.ts';
import { RUN_COMMIT_MACHINE_GONE_EXIT_STATUS, } from './machine-gone.ts';

//region Statuses

/**
 Whether a command status means the machine or connection was lost.

 @param exitCode - status the guest command stream answered

 @returns whether the command did not finish cleanly

 @example
 ```ts
 runCommitCommandWasLost(0); // false
 ```
 */
export function runCommitCommandWasLost(exitCode: number,): boolean {
  return (exitCode === RUN_COMMIT_MACHINE_GONE_EXIT_STATUS)
    || (exitCode === RUN_COMMIT_NO_RECORD_EXIT_STATUS)
    || (exitCode === RUN_COMMIT_CONNECTION_LOST_EXIT_STATUS);
}

//endregion Statuses
