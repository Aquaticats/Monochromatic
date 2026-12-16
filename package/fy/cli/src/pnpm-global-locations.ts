/**
 Finds the resolution bases inside pnpm's global roots, where every globally installed package
 keeps a `node_modules` folder of its own beside its lockfile and manifest.
 */
import {
  readdir,
  stat,
} from 'node:fs/promises';
import {
  isAbsolute,
  join,
} from 'node:path';

import { tagged, } from '@monochromatic-dev/logger-core/ts';

/**
 Logger root for cli-fy after removing the package log shim.
 
 @example
 ```ts
 const rl = tagged({ tag: someFunction.name, l, },);
 ```
 */
const l = tagged({ tag: 'cli-fy', },);

/**
 A pnpm global root together with the resolution bases found under it.
 */
export type PnpmGlobalLocation = {
  /**
   The pnpm global root itself, named in logs.
   */
  readonly globalDirectory: string;
  /**
   Directories under the root that hold a `node_modules` folder.
   */
  readonly baseDirectories: readonly string[];
};

/**
 Whether one candidate base directory holds a `node_modules` folder.
 */
type DirectoryPresence = {
  /**
   Candidate base directory.
   */
  readonly directory: string;
  /**
   Whether the candidate has a `node_modules` folder.
   */
  readonly present: boolean;
};

/**
 Reports whether a directory holds a `node_modules` folder to resolve against.
 
 @param directory - Candidate resolution base
 
 @returns Whether `directory/node_modules` is a directory
 */
async function hasNodeModulesDirectory(directory: string,): Promise<boolean> {
  try {
    return (await stat(join(
      directory,
      'node_modules',
    ),))
      .isDirectory();
  }
  catch (statError: unknown) {
    /**
     Logger scoped to this probe so a missing `node_modules` is visible at debug level.
     */
    const rl = tagged({
      tag: hasNodeModulesDirectory.name,
      l,
    },);
    rl.debug(`no node_modules under ${directory}: ${String(statError,)}`,);
    return false;
  }
}

/**
 Lists the non-hidden subdirectories of one directory, returning none when it is absent.
 
 @param parent - Directory whose child folders are listed
 
 @returns Names of non-hidden subdirectories
 */
async function listSubdirectories(parent: string,): Promise<readonly string[]> {
  try {
    return (await readdir(
      parent,
      { withFileTypes: true, },
    ))
      .filter(function isDirectory(entry,) {
        return entry.isDirectory() && (!entry.name
          .startsWith('.',));
      },)
      .map(function nameOf(entry,) {
        return entry.name;
      },);
  }
  catch (readError: unknown) {
    /**
     Logger scoped to this probe so an absent version folder is visible at debug level.
     */
    const rl = tagged({
      tag: listSubdirectories.name,
      l,
    },);
    rl.debug(`no subdirectories under ${parent}: ${String(readError,)}`,);
    return [];
  }
}

/**
 Lists the pnpm global directories the resolver checks for globally installed packages.
 
 @param home - Account's home directory
 
 @returns Existing and prospective pnpm global roots, deduplicated in priority order
 */
function pnpmGlobalDirectories({ home, }: { readonly home: string; },): readonly string[] {
  /**
   Candidate pnpm global roots collected without duplicates.
   */
  const directories = new Set<string>();
  /**
   Configured pnpm home, whose `global` folder pnpm writes.
   */
  const pnpmHome = process.env
    .PNPM_HOME;
  if ((pnpmHome !== undefined) && (pnpmHome !== ''))
    directories.add(join(
      pnpmHome,
      'global',
    ),);
  /**
   Configured XDG data home, which pnpm uses when `PNPM_HOME` is unset.
   */
  const dataHome = process.env
    .XDG_DATA_HOME;
  if ((dataHome !== undefined) && (dataHome !== '')
    && isAbsolute(dataHome,))
    directories.add(join(
      dataHome,
      'pnpm',
      'global',
    ),);
  directories.add(join(
    home,
    '.local',
    'share',
    'pnpm',
    'global',
  ),);
  directories.add(join(
    home,
    '.pnpm-global',
  ),);
  return [...directories,];
}

/**
 Lists the package directories under one pnpm global root that hold a `node_modules` folder.
 
 pnpm keeps a version folder under its global root, and each global package in a directory
 of its own with `node_modules` beside it. A version folder that holds `node_modules`
 directly is included too, for layouts that place packages there.
 
 @param globalDirectory - pnpm global root such as `~/.local/share/pnpm/global`
 
 @returns Directories Node can resolve from, each holding a `node_modules` folder
 */
async function pnpmGlobalResolutionDirectories(
  { globalDirectory, }: { readonly globalDirectory: string; },
): Promise<readonly string[]> {
  /**
   Version folders under the pnpm global root, such as `v11` or `5`.
   */
  const versions = await listSubdirectories(globalDirectory,);
  /**
   Possible resolution bases under every version folder: the version folder itself and one
   directory per global package entry.
   */
  const versionBases = await Promise.all(
    versions.map(async function basesOfVersion(version: string,): Promise<readonly string[]> {
      /**
       Path of one pnpm version folder.
       */
      const versionDirectory = join(
        globalDirectory,
        version,
      );
      /**
       Entry folders beside the version folder's own `node_modules`.
       */
      const entries = await listSubdirectories(versionDirectory,);
      return [
        versionDirectory,
        ...entries.map(function joinEntry(entry: string,): string {
          return join(
            versionDirectory,
            entry,
          );
        },),
      ];
    },),
  );
  /**
   Every directory that could hold a `node_modules` folder, including the global root itself.
   */
  const candidates = [...new Set([
    globalDirectory,
    ...versionBases.flat(),
  ],),];
  /**
   Which candidates actually hold a `node_modules` folder, checked concurrently.
   */
  const presence = await Promise.all(
    candidates.map(async function checkCandidate(directory: string,): Promise<DirectoryPresence> {
      return {
        directory,
        present: await hasNodeModulesDirectory(directory,),
      };
    },),
  );
  return presence
    .filter(function holdsNodeModules(candidate: DirectoryPresence,): boolean {
      return candidate.present;
    },)
    .map(function directoryOf(candidate: DirectoryPresence,): string {
      return candidate.directory;
    },);
}

/**
 Lists pnpm's global roots and the resolution bases found under each one.
 
 @param home - Account's home directory
 
 @returns pnpm global locations that hold at least one `node_modules` folder
 
 @example
 ```ts
 await findPnpmGlobalLocations({ home: '/home/user' });
 ```
 */
export async function findPnpmGlobalLocations(
  { home, }: { readonly home: string; },
): Promise<readonly PnpmGlobalLocation[]> {
  /**
   Every pnpm global root discovered, with its resolution bases.
   */
  const pnpmLocations = await Promise.all(
    pnpmGlobalDirectories({ home, },)
      .map(async function inspectPnpmRoot(globalDirectory: string,): Promise<PnpmGlobalLocation> {
        return {
          globalDirectory,
          baseDirectories: await pnpmGlobalResolutionDirectories({ globalDirectory, },),
        };
      },),
  );
  return pnpmLocations
    .filter(function holdsPackages(location: PnpmGlobalLocation,): boolean {
      return location.baseDirectories
        .length
        > 0;
    },);
}
