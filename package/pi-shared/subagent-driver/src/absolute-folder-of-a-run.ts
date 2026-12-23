/**
 The rule that a folder named in a run's unit path properties is absolute, shared by the start check and the one check of a
 run's values.

 @module
 */

import {
  isAbsolute,
} from 'node:path';

/**
 Says what stops a folder from being named in a unit's path properties, if anything does.

 @param folder - the folder a start would name

 @param what - what the folder is, for the message

 @returns the problem in words, or nothing when the folder is absolute

 @example
 ```ts
 const problem = absoluteFolderProblemIn({ folder: 'sub/repo', what: 'checkout folder', });
 ```
 */
export function absoluteFolderProblemIn({
  folder,
  what,
}: {
  readonly folder: string;
  readonly what: string;
}): { readonly problem?: string } {
  if (isAbsolute(folder,)) {
    return {};
  }
  return { problem: `the ${what} '${folder}' is not an absolute path, so the run's unit cannot name it: systemd's ReadOnlyPaths= and ReadWritePaths= are lists of paths under the host's root, and a relative one refuses the whole unit with "Invalid ReadOnlyPaths". Name it as an absolute path, starting with /.`, };
}
