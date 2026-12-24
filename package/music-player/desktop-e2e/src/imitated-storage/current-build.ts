/**
 Refuses a release binary that was not built from the sources beside it.

 On 2026-12-24 four runs of the bench measured a binary built three days earlier, which a new worktree held as a copy
 of another checkout's build folder, and their figures were read as the branch's.

 @packageDocumentation
 */

import {
  readFile,
  stat,
} from 'node:fs/promises';

/**
 Gives the paths of one line of Cargo's dep-info file, in which a space that belongs to a path follows a backslash.

 @param line - paths parted by spaces

 @returns the paths
 */
function pathsOf(line: string,): string[] {
  return line.replaceAll(
    String.raw`\ `,
    '\0',
  )
    .split(' ',)
    .filter(function written(path,): boolean {
      return path !== '';
    },)
    .map(function unescape(path,): string {
      return path.replaceAll(
        '\0',
        ' ',
      );
    },);
}

/**
 Gives when a source was last written, and fails when it is gone.

 @param source - file that went into the binary

 @returns milliseconds since 1970

 @throws Error when the file cannot be looked at
 */
async function writtenAt(source: string,): Promise<number> {
  try {
    return (await stat(source,)).mtimeMs;
  }
  catch (error: unknown) {
    throw new Error(
      `The release build is out of date: ${source} went into it and cannot be read now. Build the app again.`,
      { cause: error, },
    );
  }
}

/**
 Fails unless the binary was linked at this path, after every source Cargo lists for it was last written.

 Cargo writes that list beside the binary, as `<binary>.d`. A copy of another checkout's build folder names that
 checkout's binary in it.

 @param binary - absolute path of the release binary

 @throws Error when the list is missing, names another binary, or names a source that is gone or newer

 @example
 ```ts
 await requireCurrentBuild('/repo/package/music-player/desktop-app/target/release/music-player',);
 ```
 */
export async function requireCurrentBuild(binary: string,): Promise<void> {
  /**
   Cargo's list: the binary, a colon, and its sources.
   */
  const [line = '',] = (await readFile(
    `${binary}.d`,
    'utf8',
  )).split('\n',);
  /**
   Where the binary's name ends.
   */
  const colon = line.indexOf(': ',);
  /**
   The binary the list was written for.
   */
  const [builtAs = '',] = pathsOf(line.slice(
    0,
    Math.max(
      colon,
      0,
    ),
  ),);
  if (builtAs !== binary) {
    throw new Error(
      `The release build at ${binary} was made elsewhere (${builtAs}). Build the app in this checkout.`,
    );
  }
  /**
   When the binary was linked.
   */
  const built = (await stat(binary,)).mtimeMs;
  /**
   Sources written after that.
   */
  const newer = (await Promise.all(pathsOf(line.slice(colon + 2,),)
    .map(async function since(source,): Promise<string[]> {
      return (await writtenAt(source,)) > built ? [source,] : [];
    },))).flat();
  if (newer.length > 0) {
    throw new Error(
      `The release build is out of date: ${newer.join(', ',)} changed after it was made. Build the app again.`,
    );
  }
}
