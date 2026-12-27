/**
 The commands of the daily update's Cargo lock step.

 @module
 */

import {
  INSTALL_TIMEOUT_MS,
  pantsTask,
  programCommand,
  type UpdateCommand,
  UPDATE_CATALOG_BRANCH_REVISIONS_PROGRAM,
} from './daily-update-plan-shapes.ts';

/**
 The commands that move branch catalog revisions, render manifests from the catalog and update the Cargo locks.

 @returns the commands in order

 @example
 ```ts
 cargoUpdateCommands();
 ```
 */
export function cargoUpdateCommands(): readonly UpdateCommand[] {
  return [
    programCommand({
      words: [
        'node',
        UPDATE_CATALOG_BRANCH_REVISIONS_PROGRAM,
      ],
      timeoutMs: INSTALL_TIMEOUT_MS,
    },),
    pantsTask({
      task: 'sync:files',
      timeoutMs: INSTALL_TIMEOUT_MS,
    },),
    programCommand({
      words: [
        'cargo-shadow',
        'update',
      ],
      timeoutMs: INSTALL_TIMEOUT_MS,
    },),
  ];
}
