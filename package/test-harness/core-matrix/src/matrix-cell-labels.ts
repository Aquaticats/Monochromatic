/**
 Formats the labels matrix cells carry in test names and log output.

 @module
 */

import type { Combination, } from './types.ts';

/**
 Formats a human-readable label for a combination.
 Used in test names and log output.

 @param combination - Combination to format

 @returns label like `'container:ubuntu / root / bun'`

 @example
 ```ts
 formatLabel({ file: '/repo/test.ts', os: 'container:ubuntu', user: 'root', runtime: 'bun' });
 // 'container:ubuntu / root / bun'
 ```
 */
export function formatLabel(combination: Combination,): string {
  return `${combination.os} / ${combination.user} / ${combination.runtime}`;
}

/**
 Extracts a short filename from an absolute path for display.

 @param filePath - Absolute path

 @returns filename without directory

 @example
 ```ts
 shortFileName('/repo/packages/foo/test.ts');
 // 'test.ts'
 ```
 */
export function shortFileName(filePath: string,): string {
  /**
   Captured to reuse in both the absent-separator guard and the slice offset.
   */
  const lastSlash = filePath.lastIndexOf('/',);
  if (lastSlash === (-1))
    return filePath;
  return filePath.slice(lastSlash + 1,);
}
