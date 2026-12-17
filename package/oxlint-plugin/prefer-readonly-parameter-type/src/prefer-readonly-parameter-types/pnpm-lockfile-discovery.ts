/**
 Nearest governing pnpm lockfile above a configured TypeScript project.
 
 Project fingerprinting and package-eligibility both need the same synchronous
 ancestor walk. One helper owns the walk and the absence sentinel, so the two
 consumers cannot disagree about which lockfile governs a project.
 
 @module
 */

import { existsSync, } from 'node:fs';
import {
  dirname,
  join,
} from 'node:path';

import { ancestorDirectories, } from './ancestor-directories.ts';

//region Governing lockfile
// The absence marker and the synchronous ancestor walk locating one lockfile.

/**
 Sentinel when configured project has no governing pnpm lockfile.
 */
export const PNPM_LOCKFILE_UNAVAILABLE: unique symbol = Symbol(
  'configured project governing pnpm lockfile was unavailable',
);

/**
 Finds nearest pnpm lockfile governing one configured project.
 
 @param configFileName - Configured TypeScript project path.
 
 @returns lockfile path or unavailable sentinel.
 
 @example
 ```ts
 nearestPnpmLockfile('/repo/package/tsconfig.json');
 ```
 */
export function nearestPnpmLockfile(
  configFileName: string,
): string | typeof PNPM_LOCKFILE_UNAVAILABLE {
  for (const directory of ancestorDirectories(dirname(configFileName,),)) {
    /**
     Candidate pnpm lockfile at current ancestor.
     */
    const candidate = join(
      directory,
      'pnpm-lock.yaml',
    );
    // oxlint-disable-next-line no-restricted-syntax/no-sync -- Synchronous semantic visitor resolves cache identity and package eligibility before analysis.
    if (existsSync(candidate,))
      return candidate;
  }
  return PNPM_LOCKFILE_UNAVAILABLE;
}

//endregion Governing lockfile
