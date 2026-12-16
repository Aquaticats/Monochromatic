// Reading the target release, the installed configuration, the build account and the local recipe folder.

import type {
  Stats,
} from 'node:fs';
import {
  readFile,
  stat,
} from 'node:fs/promises';

import {
  type Account,
  type InstalledConfig,
  isValidRelease,
  parseAccount,
  parseConfig,
  parseTargetReleases,
  RebuildError,
  recipePkgbuildPath,
} from './config.ts';
import {
  found,
  type Found,
} from './found.ts';
import type {
  Paths,
} from './report.ts';

/**
 Reads one text file, turning a missing or unreadable file into one stated rebuild failure.

 @param path - the file to read

 @param failure - the error message and plain sentence to report

 @returns the file's contents
 */
async function readsPath({
  path,
  failure,
}: Readonly<{
  path: string;
  failure: Readonly<{
    message: string;
    plain: string;
  }>;
}>): Promise<string> {
  try {
    return await readFile(
      path,
      'utf8',
    );
  }
  catch (_error) {
    throw new RebuildError(failure,);
  }
}

/**
 Reads one path's filesystem statistics, turning an unreadable folder into one stated rebuild failure.

 @param path - the path to inspect

 @param failure - the error message and plain sentence to report

 @returns the path's statistics
 */
async function statsPath({
  path,
  failure,
}: Readonly<{
  path: string;
  failure: Readonly<{
    message: string;
    plain: string;
  }>;
}>): Promise<Stats> {
  try {
    return await stat(path,);
  }
  catch (_error) {
    throw new RebuildError(failure,);
  }
}

/**
 The release a call names, either on the command line or on the hook's standard input.

 @param named - the explicit release, when one was named

 @param targets - the hook's standard input

 @returns the release, or the absence when the hook named none

 @throws when the release or a target path is unusable, or more than one default tree was named

 @example
 ```ts
 resolveRelease({ named: { found: false, }, targets: 'usr/lib/modules/7.3.9-1-cachyos/build/Makefile\n', },);
 ```
 */
export function resolveRelease({
  named,
  targets,
}: Readonly<{
  named: Found<string>;
  targets: string;
}>): Found<string> {
  if (named.found) {
    /**
     The release named on the command line.
     */
    const release = named.value;
    if (!isValidRelease({
      release,
    },)) {
      throw new RebuildError({
        message: `the release name is not usable: ${release}`,
        plain: 'The kernel name this rebuild was given cannot be used safely, so nothing was built.',
      },);
    }
    return found(release,);
  }
  /**
   The releases the hook's target paths named.
   */
  const releases = parseTargetReleases({
    text: targets,
  },);
  if (releases.length === 0) return {
    found: false,
  };
  if (releases.length > 1) {
    throw new RebuildError({
      message: `the hook named more than one default kernel headers tree: ${releases.join(', ')}`,
      plain: `The hook named more than one default kernel headers tree (${releases.join(', ')}), so nothing was built.`,
    },);
  }
  /**
   The one release the hook named.
   */
  const [only,] = releases;
  if (only === undefined) return {
    found: false,
  };
  return found(only,);
}

/**
 Reads and checks the configuration, the build account and the local recipe.

 @param paths - where the configuration and account file live

 @returns the configuration and the account

 @throws when the configuration is unreadable, names root or a missing account, or the recipe folder is not
 the build user's

 @example
 ```ts
 await readRecipeUser({ paths: DEFAULT_PATHS, },);
 ```
 */
export async function readRecipeUser({
  paths,
}: Readonly<{
  paths: Paths;
}>): Promise<Readonly<{
  config: InstalledConfig;
  account: Account;
}>> {
  /**
   The configuration parsed from the installed file.
   */
  const config = parseConfig({
    text: await readsPath({
      path: paths.configPath,
      failure: {
        message: `the configuration file ${paths.configPath} cannot be read`,
        plain: 'The rebuild configuration is not installed, so nothing was built.',
      },
    },),
  },);
  /**
   The ordinary account that owns the recipe.
   */
  const account = parseAccount({
    text: await readsPath({
      path: paths.passwdPath,
      failure: {
        message: `the account file ${paths.passwdPath} cannot be read`,
        plain: 'The machine\'s list of accounts cannot be read, so nothing was built.',
      },
    },),
    userName: config.buildUser,
  },);
  if (account.uid === 0) {
    throw new RebuildError({
      message: `the configured build user ${config.buildUser} is root`,
      plain: 'The configuration names root as the build user, and the build must run as the ordinary user that owns the recipe, so nothing was built.',
    },);
  }
  await readsPath({
    path: recipePkgbuildPath({
      recipeDir: config.recipeDir,
    },),
    failure: {
      message: `the recipe folder ${config.recipeDir} holds no readable PKGBUILD`,
      plain: 'The local recipe folder cannot be read, so nothing was built.',
    },
  },);
  /**
   The recipe folder's owner and mode.
   */
  const recipeStats = await statsPath({
    path: config.recipeDir,
    failure: {
      message: `the recipe folder ${config.recipeDir} cannot be stat'ed`,
      plain: 'The local recipe folder cannot be read, so nothing was built.',
    },
  },);
  if (recipeStats.uid !== account.uid) {
    throw new RebuildError({
      message: `the recipe folder ${config.recipeDir} is owned by uid ${String(recipeStats.uid,)}, not by build user ${config.buildUser} (uid ${String(account.uid,)})`,
      plain: `The local recipe folder is not owned by the configured build user ${config.buildUser}, so nothing was built.`,
    },);
  }
  return {
    config,
    account,
  };
}
