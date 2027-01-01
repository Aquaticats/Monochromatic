/**
 What the steps that trim a cargo target directory before it is cached share: a directory test and the artifact name
 patterns.

 Imports only `node:` modules, because a step runs on the runner's own Node before any workspace dependency is installed.

 @module
 */

import { stat, } from 'node:fs/promises';

/**
 Whether a path is a directory, following links as `[ -d ]` does.

 @param path - Path to look at

 @returns True when it is a directory or a link to one

 @example
 ```ts
 const there = await isDirectory('package',);
 ```
 */
export async function isDirectory(path: string,): Promise<boolean> {
  try {
    return (await stat(path,)).isDirectory();
  }
  catch (error) {
    if (((typeof error) === 'object') && (error !== null)
      && ('code' in error)
      && (error.code === 'ENOENT'))
      return false;
    throw error;
  }
}

/**
 Whether a name matches one of the shell glob patterns a trim step removes: a literal name, or a prefix ending in `*`.

 @param name - Entry name

 @param pattern - Pattern such as `music_player*`

 @returns True when the name matches the pattern

 @example
 ```ts
 matchesPattern({ name: 'music_player-abc', pattern: 'music_player*', },); // true
 ```
 */
export function matchesPattern(
  {
    name,
    pattern,
  }: {
    readonly name: string;
    readonly pattern: string;
  },
): boolean {
  if (pattern.endsWith('*',))
    return name.startsWith(pattern.slice(
      0,
      -1,
    ),);
  return name === pattern;
}
