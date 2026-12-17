/**
 Build-context recipe paths and the `containerignore` patterns that exclude paths
 from the staged image context.
 */

import { readFile, } from 'node:fs/promises';

//region Recipe paths

/**
 Containerfile path relative to the repository root.
 */
export const RUNTIME_IMAGE_CONTAINERFILE = 'package/mutation-test/cli/runtime/Containerfile';

/**
 Build-context ignore file path relative to the repository root.
 */
export const RUNTIME_IMAGE_CONTAINER_IGNOREFILE = 'package/mutation-test/cli/runtime/containerignore';

//endregion Recipe paths

//region Exclude patterns

/**
 Reads the context ignorefile and returns its patterns as basename globs.

 Every pattern in the file names a basename at any depth, so a leading `**\/`
 adds no condition to the match.

 @param ignorefilePath - Absolute path of `containerignore`

 @returns Patterns that keep the same paths out of the staged context

 @example
 ```ts
 const excludes = await contextExcludePatterns(join(repoRoot, RUNTIME_IMAGE_CONTAINER_IGNOREFILE));
 ```
 */
export async function contextExcludePatterns(ignorefilePath: string,): Promise<readonly string[]> {
  /**
   Text of the ignorefile.
   */
  const text = await readFile(
    ignorefilePath,
    'utf8',
  );
  return text.split('\n',)
    .map(function trimLine(line: string,): string {
      return line.trim();
    },)
    .filter(function isPatternLine(line: string,): boolean {
      return (line.length > 0) && (!line.startsWith('#',));
    },)
    .map(function toBasenamePattern(pattern: string,): string {
      return pattern.startsWith('**/',) ? pattern.slice('**/'.length,) : pattern;
    },);
}

/**
 Matches the remaining literal pieces of a glob against a name suffix.

 @param pieces - Literal pieces between wildcards

 @param name - Basename being matched

 @param pieceIndex - Index of the next literal piece

 @param offset - Offset in the name where matching continues

 @returns True when the remaining pieces match the name suffix

 @example
 ```ts
 expect(matchRemainingPieces({ pieces: ['', '.local.', ''], name: 'a.local.md', pieceIndex: 1, offset: 0 })).toBe(true);
 ```
 */
function matchRemainingPieces({
  pieces,
  name,
  pieceIndex,
  offset,
}: {
  readonly pieces: readonly string[];
  readonly name: string;
  readonly pieceIndex: number;
  readonly offset: number;
},): boolean {
  /**
   Current literal piece.
   */
  const piece = pieces[pieceIndex] ?? '';
  if (pieceIndex === (pieces.length - 1)) {
    if (piece === '')
      return true;
    if ((name.length - offset) < piece.length)
      return false;
    return name.endsWith(piece,);
  }
  if (piece === '')
    return matchRemainingPieces({
      pieces,
      name,
      pieceIndex: pieceIndex + 1,
      offset,
    },);
  /**
   Offset where the current piece appears.
   */
  const foundAt = name.indexOf(
    piece,
    offset,
  );
  if (foundAt === (-1))
    return false;
  return matchRemainingPieces({
    pieces,
    name,
    pieceIndex: pieceIndex + 1,
    offset: foundAt + piece.length,
  },);
}

/**
 Reports whether a name matches one basename glob where `*` matches any run of characters.

 The matcher scans the name once per pattern piece, with no regular expression.

 @param name - Basename to test

 @param pattern - Glob pattern with `*` wildcards

 @returns True when the whole name matches

 @example
 ```ts
 expect(matchesGlobPattern({ name: 'a.local.md', pattern: '*.local.*' })).toBe(true);
 ```
 */
export function matchesGlobPattern({
  name,
  pattern,
}: {
  readonly name: string;
  readonly pattern: string;
},): boolean {
  /**
   Literal pieces between wildcards.
   */
  const pieces = pattern.split('*',);
  if (pieces.length === 1)
    return name === pattern;
  /**
   First literal piece, which must start the name.
   */
  const first = pieces[0] ?? '';
  if (!name.startsWith(first,))
    return false;
  return matchRemainingPieces({
    pieces,
    name,
    pieceIndex: 1,
    offset: first.length,
  },);
}

/**
 Reports whether a name matches any exclude pattern.

 @param name - Basename or path segment

 @param patterns - Exclude patterns

 @returns True when the name is excluded

 @example
 ```ts
 expect(matchesAnyPattern({ name: 'node_modules', patterns: ['node_modules'] })).toBe(true);
 ```
 */
export function matchesAnyPattern({
  name,
  patterns,
}: {
  readonly name: string;
  readonly patterns: readonly string[];
},): boolean {
  for (const pattern of patterns) {
    if (matchesGlobPattern({
      name,
      pattern,
    },))
      return true;
  }
  return false;
}

/**
 Reports whether any segment of a repository-relative path is excluded.

 @param relativePath - Path relative to the repository root

 @param patterns - Exclude patterns

 @returns True when the path sits under an excluded name

 @example
 ```ts
 expect(isExcludedPath({ relativePath: 'package/a/dist/x.js', patterns: ['dist'] })).toBe(true);
 ```
 */
export function isExcludedPath({
  relativePath,
  patterns,
}: {
  readonly relativePath: string;
  readonly patterns: readonly string[];
},): boolean {
  for (const segment of relativePath.split('/',)) {
    if (matchesAnyPattern({
      name: segment,
      patterns,
    },))
      return true;
  }
  return false;
}

//endregion Exclude patterns
