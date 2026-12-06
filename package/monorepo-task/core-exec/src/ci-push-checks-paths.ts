/**
 Which repository paths a check reads, and which package or crate folder a changed path belongs to.

 This is bootstrapping code: it sits beside the plan it serves, imports `node:` builtins only, and runs on the runner's
 Node right after checkout, before any dependency is installed. The pattern matcher is an index scan rather than a
 regular expression, so a pattern from a configuration file can never become a backtracking cost.

 @module
 */

import { NOTHING_FOUND, type Absence, present, } from './ci-push-checks-types.ts';

//region The bytes a pattern gives a meaning to

/**
 The folder separator, which a trailing separator in a pattern turns into "everything under this folder".
 */
export const PATH_SEPARATOR = '/';
/**
 The star that stands for any bytes inside one folder, written `*`.
 */
const SHALLOW_WILDCARD = '*';
/**
 The question mark that stands for exactly one character, written `?`.
 */
const ONE_CHARACTER_WILDCARD = '?';

//endregion The bytes a pattern gives a meaning to

//region Matching one path against one pattern

/**
 Whether one pattern reads one path, where a star pair crosses folders, a single star stops at a separator, a question
 mark is one byte, and a trailing separator reads everything under that folder.

 @param options - the repository-relative path and the pattern to match it against

 @returns whether this pattern reads this path

 @example
 ```ts
 pathMatches({ path: 'package/logger/core/src/wait.ts', pattern: 'package/logger/core/', }); // true
 pathMatches({ path: 'package/logger/core.fuzz/src/run.ts', pattern: 'package/logger/core/', }); // false
 ```
 */
export function pathMatches({
  path,
  pattern,
}: {
  readonly path: string;
  readonly pattern: string;
},): boolean {
  if (pattern.endsWith(PATH_SEPARATOR,)) return path.startsWith(pattern,);
  return matchesFrom({
    path,
    pattern,
    pathAt: 0,
    patternAt: 0,
  },);
}

/**
 Whether the rest of a pattern reads the rest of a path, walked one byte at a time.

 A star pair may stand for any run of bytes, so the walk remembers the star pair it last passed and the path position it
 stood at: a mismatch after that returns to the remembered positions with one more byte taken by the star pair, which is
 the whole of the backtracking this matcher does.

 @param options - the path, the pattern, and how far each has been read

 @returns whether the rest of the pattern reads the rest of the path

 @example
 ```ts
 matchesFrom({ path: 'a/b.ts', pattern: 'a/*.ts', pathAt: 0, patternAt: 0 }); // true
 ```
 */
function matchesFrom({
  path,
  pattern,
  pathAt,
  patternAt,
}: {
  readonly path: string;
  readonly pattern: string;
  readonly pathAt: number;
  readonly patternAt: number;
},): boolean {
  /**
   Where the walk has got to, which every step of the loop below advances or returns from.
   */
  let pathPosition = pathAt;
  /**
   Where the pattern has been read up to.
   */
  let patternPosition = patternAt;
  /**
   Where the last star pair stood in the pattern, or a negative number when none has been passed.
   */
  let starAt = -1;
  /**
   The path position that star pair had taken when it was passed.
   */
  let starPathAt = 0;
  while (pathPosition < path.length) {
    /**
     The pattern byte this step reads, or an empty string once the pattern is spent.
     */
     const patternByte = patternPosition < pattern.length ? pattern.charAt(patternPosition,) : '';
    /**
     The path byte this step reads.
     */
     const pathByte = path.charAt(pathPosition,);
    if (patternByte === SHALLOW_WILDCARD) {
      if (pattern.charAt(patternPosition + 1,) === SHALLOW_WILDCARD) {
        starAt = patternPosition;
        starPathAt = pathPosition;
        patternPosition += 2;
        continue;
      }
      starAt = patternPosition;
      starPathAt = pathPosition;
      patternPosition += 1;
      continue;
    }
    if ((patternByte === pathByte) || (patternByte === ONE_CHARACTER_WILDCARD)) {
      patternPosition += 1;
      pathPosition += 1;
      continue;
    }
    if (starAt >= 0) {
      starPathAt += 1;
      pathPosition = starPathAt;
      patternPosition = pattern.charAt(starAt,) === SHALLOW_WILDCARD
        && pattern.charAt(starAt + 1,) === SHALLOW_WILDCARD
        ? starAt + 2
        : starAt + 1;
      continue;
    }
    return false;
  }
  while (patternPosition < pattern.length && pattern.charAt(patternPosition,) === SHALLOW_WILDCARD) {
    patternPosition += 1;
  }
  return patternPosition === pattern.length;
}

/**
 Whether any of a check's patterns reads this path.

 @param options - the changed path and every pattern the check reads

 @returns whether this path selects the check

 @example
 ```ts
 anyPathMatches({ path: 'task.ts', patterns: ['task.ts', 'package/logger/core/',], }); // true
 ```
 */
export function anyPathMatches({
  path,
  patterns,
}: {
  readonly path: string;
  readonly patterns: readonly string[];
},): boolean {
  for (const pattern of patterns) {
    if (pathMatches({
      path,
      pattern,
    },)) return true;
  }
  return false;
}

//endregion Matching one path against one pattern

//region The folder a changed path belongs to

/**
 The number of leading path parts that name one package or crate folder.

 `package/<category>/<name>` is the layout every workspace package uses, so the folder a manifest describes is what the
 first three parts name.
 */
const FOLDER_PART_COUNT = 3;
/**
 The first path part of every workspace package folder.
 */
const PACKAGE_PREFIX = 'package';

/**
 The parts one repository path is made of, or none for an empty path.

 @param path - one repository-relative path

 @returns each part between separators

 @example
 ```ts
 partsOfPath('package/logger/core'); // ['package', 'logger', 'core']
 ```
 */
function partsOfPath(path: string,): readonly string[] {
  /**
   The parts read so far, which an empty part ends.
   */
  const parts: string[] = [];
  /**
   The part being read.
   */
  let part = '';
  for (const byte of path) {
    if (byte === PATH_SEPARATOR) {
      parts.push(part,);
      part = '';
      continue;
    }
    part += byte;
  }
  parts.push(part,);
  return parts;
}

/**
 The leading parts of a path that name the package or crate folder holding it.

 @param path - one repository-relative path

 @returns the folder as `package/<category>/<name>`, or {@link NOTHING_FOUND} for a path outside `package/`

 @example
 ```ts
 folderOfPath('package/logger/core/src/wait.ts').value; // 'package/logger/core'
 ```
 */
export function folderOfPath(path: string,): Absence<string> {
  /**
   The path's own parts, of which the folder name is the first three.
   */
  const parts = partsOfPath(path,);
  if (parts.length < FOLDER_PART_COUNT) return NOTHING_FOUND;
  if (parts[0] !== PACKAGE_PREFIX) return NOTHING_FOUND;
  return present(parts.slice(0, FOLDER_PART_COUNT,)
    .join(PATH_SEPARATOR,),);
}

/**
 Whether a path is itself a package or crate folder, which is what the dependency graph's nodes are.

 @param path - one repository-relative path

 @returns whether the path names a `package/<category>/<name>` folder and nothing under it

 @example
 ```ts
 isFolderPath('package/logger/core'); // true
 isFolderPath('package/logger/core/src/wait.ts'); // false
 ```
 */
export function isFolderPath(path: string,): boolean {
  /**
   The path's own parts, of which a folder name is exactly three.
   */
  const parts = partsOfPath(path,);
  return parts.length === FOLDER_PART_COUNT && parts[0] === PACKAGE_PREFIX;
}

/**
 The package or crate folder one pattern names, when it names one.

 @param pattern - one pattern a check reads

 @returns the folder, or {@link NOTHING_FOUND} for a pattern that names no folder

 @example
 ```ts
 folderOfPattern('package/logger/core/').value; // 'package/logger/core'
 folderOfPattern('**').present; // false
 ```
 */
export function folderOfPattern(pattern: string,): Absence<string> {
  if (pattern.endsWith(PATH_SEPARATOR,)) {
    /**
     The pattern without its trailing separator, which names the folder itself.
     */
    const folder = pattern.slice(0, -1,);
    return isFolderPath(folder,) ? present(folder,) : NOTHING_FOUND;
  }
  return isFolderPath(pattern,) ? present(pattern,) : NOTHING_FOUND;
}

//endregion The folder a changed path belongs to
