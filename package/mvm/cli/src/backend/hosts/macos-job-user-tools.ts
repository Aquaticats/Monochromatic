/**
 Paths and script names of the Node and removal scripts a Mac keeps where only
 root can change them, below the marker folder on the internal disk.

 @module
 */

import { join, } from 'node:path';

//region Constants

/**
 Folder below the marker folder holding the installed Node and removal
 scripts.
 */
export const JOB_USER_TOOLS_FOLDER_NAME: string = '.tools';

/**
 Name of the installed command that removes the job user.
 */
export const JOB_USER_REMOVE_COMMAND_NAME: string = 'remove-the-job-user';

/**
 Scripts the installed command runs, copied beside the installed Node.
 */
export const JOB_USER_REMOVAL_SCRIPT_NAMES = [
  'remove-the-job-user.ts',
  'remove-macos-job-user.ts',
  'macos-job-user-tools.ts',
  'macos-job-user-directory-record.ts',
  'macos-job-user-marker.ts',
  'end-macos-job-user-processes.ts',
  'make-macos-job-user-folders.ts',
  'run-a-macos-job-user-command.ts',
] as const;

//endregion Constants

//region Paths

/**
 Folder holding the installed Node and removal scripts.

 @param markerDir - folder holding one marker per user

 @returns tools folder path

 @example
 ```ts
 jobUserToolsFolder('/var/db/macos-job-users');
 ```
 */
export function jobUserToolsFolder(markerDir: string,): string {
  return join(
    markerDir,
    JOB_USER_TOOLS_FOLDER_NAME,
  );
}

/**
 Path of the installed Node binary.

 @param markerDir - folder holding one marker per user

 @returns installed Node path

 @example
 ```ts
 jobUserInstalledNode('/var/db/macos-job-users');
 ```
 */
export function jobUserInstalledNode(markerDir: string,): string {
  return join(
    jobUserToolsFolder(markerDir,),
    'node',
  );
}

/**
 Path of the installed command that removes the job user.

 @param markerDir - folder holding one marker per user

 @returns installed remove command path

 @example
 ```ts
 jobUserRemoveCommandPath('/var/db/macos-job-users');
 ```
 */
export function jobUserRemoveCommandPath(markerDir: string,): string {
  return join(
    markerDir,
    JOB_USER_REMOVE_COMMAND_NAME,
  );
}

//endregion Paths
