/**
 Finds the global package locations cli-fy searches when neither the working directory nor the
 monorepo root holds a package: the npm and Bun global roots carrying a package-lock marker, and
 pnpm's global roots.
 */
import { stat, } from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { findPnpmGlobalLocations, } from './pnpm-global-locations.ts';
import { NOT_FOUND, } from './resolve-from.ts';

/**
 Logger root for cli-fy after removing the package log shim.
 
 @example
 ```ts
 const rl = tagged({ tag: someFunction.name, l, },);
 ```
 */
const l = tagged({ tag: 'cli-fy', },);

/**
 One global install location Node resolves packages from, together with the directories its
 packages can be resolved against.
 */
export type GlobalResolutionLocation = {
  /**
   Location named in the refusal when a specifier is found nowhere.
   */
  readonly label: string;
  /**
   Directories whose `node_modules` folder Node examines for the package.
   */
  readonly baseDirectories: readonly string[];
};

/**
 Extracts the package name a bare specifier names, dropping any subpath.
 
 @param specifier - Specifier the global lookup is trying
 
 @returns Package name, or {@link NOT_FOUND} when the specifier is not a bare package name
 */
function packageNameOf(
  { specifier, }: { readonly specifier: string; },
): string | typeof NOT_FOUND {
  if (specifier.startsWith('.',)
    || specifier.startsWith('/',)
    || specifier.startsWith('#',))
    return NOT_FOUND;
  if (specifier.startsWith('@',)) {
    /**
     First two path segments of a scoped package name.
     */
    const [scope, name,] = specifier.split('/',);
    if ((scope === undefined) || (name === undefined)
      || (name === ''))
      return NOT_FOUND;
    return `${scope}/${name}`;
  }
  /**
   First path segment of an unscoped package specifier.
   */
  const [name,] = specifier.split('/',);
  return (name === undefined) || (name === '') ? NOT_FOUND : name;
}

/**
 Reports whether a resolution base holds a `node_modules` entry for the package a specifier
 names, so a global scan tries only directories that can hold it.
 
 @param baseDir - Directory Node resolves from
 
 @param specifier - Specifier the global lookup is trying
 
 @returns Whether the package's directory exists under `baseDir/node_modules`
 */
async function packageDirectoryInBase(
  {
    baseDir,
    specifier,
  }: {
    readonly baseDir: string;
    readonly specifier: string;
  },
): Promise<boolean> {
  /**
   Package name the specifier's first path segments name.
   */
  const packageName = packageNameOf({ specifier, },);
  if (packageName === NOT_FOUND)
    return false;
  try {
    return (await stat(join(
      baseDir,
      'node_modules',
      packageName,
    ),))
      .isDirectory();
  }
  catch (statError: unknown) {
    /**
     Logger scoped to this probe so a rejected candidate names its path at debug level.
     */
    const rl = tagged({
      tag: packageDirectoryInBase.name,
      l,
    },);
    rl.debug(`package ${packageName} not under ${baseDir}: ${String(statError,)}`,);
    return false;
  }
}

/**
 Finds the global package locations the resolver searches: the existing npm and Bun global
 roots that carry a package-lock marker, then pnpm's global roots.
 
 @returns Global resolution locations in priority order
 
 @example
 ```ts
 await findGlobalResolutionLocations();
 // => [{ label: '/home/user/.local/share/pnpm/global', baseDirectories: [...] }]
 ```
 */
export async function findGlobalResolutionLocations(): Promise<readonly GlobalResolutionLocation[]> {
  /**
   Tagged logger scoped to this function so log lines identify the call site.
   */
  const rl = tagged({
    tag: findGlobalResolutionLocations.name,
    l,
  },);
  /**
   User's home directory; drives the per-user candidates below and is required for them to be meaningful.
   */
  const home = process.env
    .HOME
    ?? process
      .env
      .USERPROFILE;
  if (home === undefined) {
    rl.info('no HOME or USERPROFILE set',);
    return [];
  }
  /**
   Candidate global node_modules paths, ordered by priority
   */
  const candidates = [
    join(
      home,
      '.bun',
      'install',
      'global',
      'node_modules',
    ),
    join(
      home,
      '.local',
      'lib',
      'node_modules',
    ),
    '/usr/local/lib/node_modules',
    '/usr/lib/node_modules',
  ];
  /**
   Candidate check results in the same order as {@link candidates}; all stats run concurrently while preserving priority for the final match.
   */
  const candidateResults = await Promise.all(
    candidates.map(async function inspectCandidate(candidate: string,): Promise<string | typeof NOT_FOUND> {
      try {
        /**
         Size of the candidate's `.package-lock.json`; a non-zero size confirms a real global install lives at this path.
         */
        const lockFileSize = (await stat(join(
          candidate,
          '.package-lock.json',
        ),))
          .size;
        if (lockFileSize
          > 0)
          return candidate;
      }
      catch (statError: unknown) {
        rl.debug(`global node_modules candidate rejected: ${candidate}: ${String(statError,)}`,);
      }
      return NOT_FOUND;
    },),
  );
  /**
   Global locations collected in priority order.
   */
  const locations: GlobalResolutionLocation[] = [];
  /**
   First candidate that had a non-empty package-lock marker, the priority npm or Bun root.
   */
  const globalNodeModules = candidateResults.find(function isFound(candidateResult,) {
    return candidateResult !== NOT_FOUND;
  },);
  if (globalNodeModules !== undefined) {
    rl.info(`found global node_modules at ${globalNodeModules}`,);
    locations.push({
      label: globalNodeModules,
      baseDirectories: [dirname(globalNodeModules,),],
    },);
  }
  /**
   pnpm global roots and their package resolution bases, each root scanned once.
   */
  for (const pnpmLocation of await findPnpmGlobalLocations({ home, },)) {
    rl.info(`found pnpm global packages under ${pnpmLocation.globalDirectory}`,);
    locations.push({
      label: pnpmLocation.globalDirectory,
      baseDirectories: pnpmLocation.baseDirectories,
    },);
  }
  if (locations.length === 0)
    rl.info('no global node_modules found',);
  return locations;
}

/**
 Finds the base directories among the global locations that hold the package a specifier names.
 
 @param locations - Global locations to search
 
 @param specifier - Specifier the global lookup is trying
 
 @returns Resolution bases that hold the package directory, in location order
 
 @example
 ```ts
 await globalBasesHoldingPackage({ locations, specifier: 'lodash' });
 ```
 */
export async function globalBasesHoldingPackage(
  {
    locations,
    specifier,
  }: {
    readonly locations: readonly GlobalResolutionLocation[];
    readonly specifier: string;
  },
): Promise<readonly string[]> {
  /**
   Presence check of every base directory in location order.
   */
  const checks = await Promise.all(
    locations.flatMap(function basesOfLocation(location,) {
      return location.baseDirectories
        .map(async function checkBase(
          baseDir: string,
        ): Promise<{
          readonly baseDir: string;
          readonly present: boolean;
        }> {
          return {
            baseDir,
            present: await packageDirectoryInBase({
              baseDir,
              specifier,
            },),
          };
        },);
    },),
  );
  return checks
    .filter(function holdsPackage(check,): boolean {
      return check.present;
    },)
    .map(function baseOf(check,): string {
      return check.baseDir;
    },);
}
