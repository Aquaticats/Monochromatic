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
 Compiles one basename glob to a regular expression.

 @param pattern - Pattern where `*` matches any run of characters

 @returns Anchored regular expression for the pattern

 @example
 ```ts
 expect(globPatternToRegExp('*.local.*').test('a.local.md')).toBe(true);
 ```
 */
export function globPatternToRegExp(pattern: string,): RegExp {
  /**
   Pattern pieces escaped for use inside a regular expression.
   */
  const escaped = pattern.split('*',)
    .map(function escapePart(part: string,): string {
      return part.replace(
        /[.+?^${}()|[\]\\]/g,
        '\\$&',
      );
    },)
    .join('.*',);
  return new RegExp(`^${escaped}$`,);
}

/**
 Reports whether a name matches any compiled exclude pattern.

 @param name - Basename or path segment

 @param patterns - Compiled exclude patterns

 @returns True when the name is excluded

 @example
 ```ts
 expect(matchesAnyPattern('node_modules', [globPatternToRegExp('node_modules')])).toBe(true);
 ```
 */
export function matchesAnyPattern(name: string, patterns: readonly RegExp[],): boolean {
  for (const pattern of patterns) {
    if (pattern.test(name,))
      return true;
  }
  return false;
}

/**
 Reports whether any segment of a repository-relative path is excluded.

 @param relativePath - Path relative to the repository root

 @param patterns - Compiled exclude patterns

 @returns True when the path sits under an excluded name

 @example
 ```ts
 expect(isExcludedPath('package/a/dist/x.js', [globPatternToRegExp('dist')])).toBe(true);
 ```
 */
export function isExcludedPath(relativePath: string, patterns: readonly RegExp[],): boolean {
  for (const segment of relativePath.split('/',)) {
    if (matchesAnyPattern(segment, patterns,))
      return true;
  }
  return false;
}

//endregion Exclude patterns
