/**
 POSIX path operations delegating to `node:path/posix`, selected by
 `package.json` `imports` under the `node` condition of `#posix-path`
 (Node and Bun, and every bundler building for the `node` platform).
 Exports the same names with the same signatures as `posix-path.neutral.ts`,
 so the public entry is identical across both builds and the neutral
 declarations describe both.

 @module
 */

import { posix, } from 'node:path';

/**
 POSIX path separator.
 */
export const sep = '/';

/**
 Whether a path starts with `/`, per `node:path/posix`.

 @param filePath - Path to check

 @returns True when the path is absolute

 @example
 ```ts
 isAbsolute('/foo/bar'); // true
 ```
 */
export function isAbsolute(filePath: string,): boolean {
  return posix.isAbsolute(filePath,);
}

/**
 Splits a path into its non-empty segments without resolving dot segments.

 Callers decide whether to resolve first: the host paths resolve so `..`
 never reaches a handle walk, while a caller that already normalized its
 path shares the same splitting and drop-empty rule.

 @param filePath - POSIX path text

 @returns non-empty segments in path order

 @example
 ```ts
 splitSegments('/repo//pkg/'); // ['repo', 'pkg']
 splitSegments('/repo/pkg/../mise.toml'); // ['repo', 'pkg', '..', 'mise.toml']
 ```
 */
export function splitSegments(filePath: string,): readonly string[] {
  return filePath.split(posix.sep,)
    .filter(function nonEmpty(segment,): boolean {
      return segment !== '';
    },);
}

/**
 Normalizes a path per `node:path/posix`.

 @param filePath - Raw path to normalize

 @returns Normalized path

 @example
 ```ts
 normalize('/foo/bar//baz/./qux/../quux'); // '/foo/bar/baz/quux'
 ```
 */
export function normalize(filePath: string,): string {
  return posix.normalize(filePath,);
}

/**
 Returns the directory portion of a POSIX path per `node:path/posix`.

 @param filePath - POSIX path

 @returns Parent directory path

 @example
 ```ts
 dirname('/foo/bar/baz.ts'); // '/foo/bar'
 ```
 */
export function dirname(filePath: string,): string {
  return posix.dirname(filePath,);
}

/**
 Joins path segments per `node:path/posix`.

 @param segments - Path segments to join

 @returns Joined and normalized path

 @example
 ```ts
 join(['/foo', 'bar', 'baz']); // '/foo/bar/baz'
 ```
 */
export function join(segments: readonly string[],): string {
  return posix.join(...segments,);
}

/**
 Resolves a sequence of paths to an absolute path per `node:path/posix`.

 @param segments - Path segments to resolve

 @returns Absolute, normalized path

 @example
 ```ts
 resolve(['/foo', 'bar', 'baz']); // '/foo/bar/baz'
 ```
 */
export function resolve(segments: readonly string[],): string {
  return posix.resolve(...segments,);
}
