/**
 Which repository paths a check reads, and which package or crate folder a changed path belongs to.

 This is bootstrapping code: it sits beside the plan it serves, imports `node:` builtins only, and runs on the runner's
 Node right after checkout, before any dependency is installed. The pattern matcher is an index scan rather than a
 regular expression, so a pattern from a configuration file can never become a backtracking cost.

 @module
 */

import {
  NOTHING_FOUND,
  type Absence,
  present,
} from './ci-push-checks-types.ts';

//region The bytes a pattern gives a meaning to

/**
 The folder separator, which a trailing separator in a pattern turns into "everything under this folder".
 */
export const PATH_SEPARATOR = '/';
/**
 How many pattern bytes a crossing star pair and the separator after it take, as two stars and one separator write
 them.
 */
const STAR_PAIR_AND_SEPARATOR_LENGTH = 3;
/**
 How many pattern bytes a crossing star pair takes, as `**` writes them.
 */
const STAR_PAIR_LENGTH = 2;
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

 @param path - the repository-relative path or the API path read

 @param pattern - the pattern to match against the path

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
  /**
   Where the pattern's first wildcard stands, or -1 when it holds none.
   */
  const wildcardAt = firstWildcardAt(pattern,);
  if (wildcardAt === (-1)) return path === pattern;
  /**
   The literal text before the first wildcard, which every match must start with.
   */
  const literalPrefix = pattern.slice(
    0,
    wildcardAt,
  );
  if (!path.startsWith(literalPrefix,)) return false;
  if ((wildcardAt === (pattern.length - STAR_PAIR_LENGTH))
    && pattern.startsWith(
      '**',
      wildcardAt,
    )
    && ((wildcardAt === 0) || (pattern.charAt(wildcardAt - 1,) === PATH_SEPARATOR))) return true;
  if ((wildcardAt === 0) && pattern.startsWith('**/',)) {
    /**
     The rest of a pattern that starts with a star pair and holds no other wildcard.
     */
    const rest = pattern.slice(
      '**/'.length,
    );
    if (firstWildcardAt(rest,) === (-1)) return (path === rest) || path.endsWith(`/${rest}`,);
  }
  return matchesFrom({
    path,
    pattern,
    pathAt: 0,
    patternAt: 0,
  },);
}

/**
 Where the first `*` or `?` of a pattern stands.

 @param pattern - the pattern to scan

 @returns its index, or -1 when it holds neither character
 */
function firstWildcardAt(pattern: string,): number {
  /**
   Where the star stands, or -1.
   */
  const star = pattern.indexOf(SHALLOW_WILDCARD,);
  /**
   Where the question mark stands, or -1.
   */
  const question = pattern.indexOf(ONE_CHARACTER_WILDCARD,);
  if (star === (-1)) return question;
  if (question === (-1)) return star;
  return Math.min(
    star,
    question,
  );
}

/**
 Whether the star pair at one pattern position is two stars, which crosses folders, or one star, which stops at one.

 @param pattern - the pattern being read

 @param at - where the star stands in it

 @returns whether the pair is two stars

 @example
 ```ts
 starPairCrossesFolders({ pattern: 'a/x/b', at: 2 }); // the star pair at 2 is one star
 ```
 */
function starPairCrossesFolders({
  pattern,
  at,
}: {
  readonly pattern: string;
  readonly at: number;
},): boolean {
  return pattern.charAt(at + 1,) === SHALLOW_WILDCARD;
}

/**
 One star a walk has passed: where the pattern resumes when it takes another byte, how much of the path it had taken,
 and whether it may cross folders.

 The walk keeps them in a stack, because a pattern may hold two stars and the second one's failure has to fall back to
 the first: that is what makes a pattern naming the star pair and then a folder read a path three folders deep.
 */
type StarStop = {
  /**
   Where the pattern resumes when this star takes one more byte.
   */
  readonly resumeAt: number;
  /**
   How much of the path this star has taken.
   */
  taken: number;
  /**
   Whether this star may take a folder separator.
   */
  readonly crossesFolders: boolean;
};

/**
 Whether the rest of a pattern reads the rest of a path, walked one byte at a time.

 @param path - the path to read

 @param pattern - the pattern to read it with

 @param pathAt - how much of the path has been read

 @param patternAt - how much of the pattern has been read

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
   Where the walk stands, kept in one object so no binding is reassigned.
   */
  const walk = {
    pathPosition: pathAt,
    patternPosition: patternAt,
  };
  /**
   The stars the walk has passed, most recent last.
   */
  const stars: StarStop[] = [];
  while (walk.pathPosition < path.length) {
    /**
     The pattern byte this step reads, which is an empty string once the pattern is spent.
     */
    const patternHere = walk.patternPosition < pattern.length
      ? pattern.charAt(walk.patternPosition,)
      : '';
    /**
     The path byte this step reads.
     */
    const pathHere = path.charAt(walk.pathPosition,);
    if (patternHere === SHALLOW_WILDCARD) {
      /**
       Whether this star pair crosses folders, which decides how far the pattern moves past it.
       */
      const crossesFolders = starPairCrossesFolders({
        pattern,
        at: walk.patternPosition,
      },);
      /**
       Where the pattern resumes once this star has taken what it stands for, which is past the separator a crossing
       star pair may take with the folders it names.
       */
      const resumeAt = (crossesFolders && (pattern.charAt(walk.patternPosition + STAR_PAIR_LENGTH,) === PATH_SEPARATOR))
        ? walk.patternPosition + STAR_PAIR_AND_SEPARATOR_LENGTH
        : walk.patternPosition + (crossesFolders ? STAR_PAIR_LENGTH : 1);
      stars.push({
        resumeAt,
        taken: walk.pathPosition,
        crossesFolders,
      },);
      walk.patternPosition = resumeAt;
      continue;
    }
    if ((patternHere === pathHere) || (patternHere === ONE_CHARACTER_WILDCARD)) {
      walk.patternPosition += 1;
      walk.pathPosition += 1;
      continue;
    }
    /**
     Whether some star the walk passed could take one more byte, which is how the walk backs out of this mismatch.
     */
    const backedOut = backOutOf({
      stars,
      path,
    },);
    if (!backedOut.present) return false;
    /**
     Where the walk resumes, which is the star that took one more byte.
     */
    const resumed = backedOut.value;
    walk.pathPosition = resumed.pathPosition;
    walk.patternPosition = resumed.patternPosition;
  }
  while ((walk.patternPosition < pattern.length)
    && (pattern.charAt(walk.patternPosition,) === SHALLOW_WILDCARD)) {
    walk.patternPosition += 1;
  }
  return walk.patternPosition === pattern.length;
}

/**
 One step back out of a mismatch: the last star that can still take a byte takes one, and where the walk resumes.

 @param stars - the stars the walk has passed, most recent last; the one that takes a byte is updated in place

 @param path - the path being read, which decides where a single star must stop

 @returns where the walk resumes, or {@link NOTHING_FOUND} when no star can take another byte

 @example
 ```ts
 backOutOf({ stars, path }); // { pathPosition: 5, patternPosition: 2 }
 ```
 */
function backOutOf({
  stars,
  path,
}: {
  readonly stars: StarStop[];
  readonly path: string;
},): Absence<{
  readonly pathPosition: number;
  readonly patternPosition: number;
}> {
  while (stars.length > 0) {
    /**
     The most recent star, which every failure after it falls back to first.
     */
    const star = stars.at(-1);
    if (star === undefined) return NOTHING_FOUND;
    if ((!star.crossesFolders) && (path.charAt(star.taken,) === PATH_SEPARATOR)) {
      stars.pop();
      continue;
    }
    star.taken += 1;
    return present({
      pathPosition: star.taken,
      patternPosition: star.resumeAt,
    },);
  }
  return NOTHING_FOUND;
}

/**
 Whether any of a check's patterns reads this path.

 @param options - the changed path and every pattern the check reads

 @returns whether this path selects the check

 @example
 ```ts
 anyPathMatches({ path: 'logger.ts', patterns: ['logger.ts', 'package/logger/core/',], }); // true
 ```
 */
/**
 Whether any of a check's patterns reads this path.

 @param path - the repository-relative path or the API path read

 @param patterns - every pattern the check reads

 @returns whether this path selects the check

 @example
 ```ts
 anyPathMatches({ path: 'logger.ts', patterns: ['logger.ts', 'package/logger/core/',], }); // true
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
  return present(parts.slice(
    0,
    FOLDER_PART_COUNT,
  )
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
  return (parts.length === FOLDER_PART_COUNT) && (parts[0] === PACKAGE_PREFIX);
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
    const folder = pattern.slice(
      0,
      -1,
    );
    return isFolderPath(folder,) ? present(folder,) : NOTHING_FOUND;
  }
  return isFolderPath(pattern,) ? present(pattern,) : NOTHING_FOUND;
}

//endregion The folder a changed path belongs to
