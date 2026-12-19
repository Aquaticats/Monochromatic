/**
 Directory that holds one monochromatic tool's scratch files.

 The directory sits under the nearest ancestor `node_modules/.monochromatic`
 when the working directory is inside a project,
 and under the user cache directory when it is outside any project.
 Never the system temporary directory,
 whose backing device is unknowable: it can be a small tmpfs with a per-user
 quota, and when leaked fixtures filled one, every command in every session
 that wrote there failed.

 @module
 */

import {
  mkdir,
  realpath,
  stat,
} from 'node:fs/promises';
import {
  homedir,
  // oxlint-disable-next-line no-restricted-syntax/no-system-tmpdir -- this package reads the system temporary directory only to keep the scratch parent outside it; see README.md.
  tmpdir,
} from 'node:os';
import {
  dirname,
  isAbsolute,
  join,
  relative,
} from 'node:path';

import {
  findNodeModulesUp,
  NO_NODE_MODULES_FOUND,
} from '@monochromatic-dev/logger-core/ts/sink/file-project.ts';

//region Scratch parent

/**
 The user cache directory: an absolute `XDG_CACHE_HOME`,
 else `.cache` in the home directory.
 The XDG Base Directory Specification says a relative value is invalid,
 and an empty value names no directory either.

 @param home - home directory the fallback is built from

 @param environment - runtime path overrides

 @returns absolute path of the user cache directory, which may not exist yet

 @example
 ```ts
 userCacheDirectory({ home: '/home/somebody', environment: {} });
 // '/home/somebody/.cache'
 ```
 */
function userCacheDirectory({
  home,
  environment,
}: {
  readonly home: string;
  readonly environment: Readonly<NodeJS.ProcessEnv>;
},): string {
  /**
   Configured `XDG_CACHE_HOME`, absent when unset.
   */
  const configuredCacheHome = environment
    .XDG_CACHE_HOME;
  if ((configuredCacheHome !== undefined) && isAbsolute(configuredCacheHome,))
    return configuredCacheHome;
  return join(
    home,
    '.cache',
  );
}

/**
 Whether a directory lies inside the system temporary directory.

 Reads the system temporary directory only to keep scratch out of it; see
 README.md for why the import carries a lint disable comment.

 @param path - absolute directory path to test

 @returns true when `path` equals or lies below the system temporary directory

 @example
 ```ts
 await liesInSystemTemporaryDirectory('/tmp/pants-sandbox-a'); // true
 ```
 */
async function liesInSystemTemporaryDirectory(path: string,): Promise<boolean> {
  /**
   Canonical paths of the system temporary directory and the candidate.
   */
  const [temporary, candidate] = await Promise.all([
    realpath(tmpdir(),),
    realpath(path,),
  ],);
  /**
   Candidate relative to the system temporary directory.
   */
  const rest = relative(
    temporary,
    candidate,
  );
  return (rest === '') || ((!rest.startsWith('..')) && (!isAbsolute(rest,)));
}

/**
 Directory that holds one tool's scratch: `name` under the nearest ancestor
 `node_modules/.monochromatic`, or under the user cache directory when the
 working directory is outside any project or that `node_modules` lies inside
 the system temporary directory.
 Never the system temporary directory,
 whose backing device is unknowable.

 Creates the directory on demand,
 so a caller can pass it straight to
 `mkdtemp(join(await scratchParent({ name: 'mytool' }), 'work-'))`.

 @param name - this tool's own folder name, so two tools never share a scratch parent

 @returns absolute path of the existing scratch parent directory

 @throws Error when the directory cannot be created

 @example
 ```ts
 const directory = await mkdtemp(join(await scratchParent({ name: 'mytool' }), 'work-',),);
 ```
 */
export async function scratchParent({
  name,
}: {
  readonly name: string;
},): Promise<string> {
  /**
   Nearest ancestor `node_modules`, or the not-found sentinel outside a project.
   */
  const nodeModules = await findNodeModulesUp({
    cwd: process.cwd(),
    stat,
    dirname,
    join,
  },);
  /**
   User cache directory, the fallback when no enclosing project names a
   usable `node_modules`.
   */
  const cacheHome = userCacheDirectory({
    home: homedir(),
    environment: process.env,
  },);
  /**
   Whether the project's `node_modules` is itself inside the system temporary
   directory, as in a Pants sandbox rooted there.
   */
  const projectLiesInSystemTemporary = (nodeModules !== NO_NODE_MODULES_FOUND)
    && await liesInSystemTemporaryDirectory(nodeModules,);
  /**
   Directory under which every monochromatic tool keeps its scratch.
   */
  const base = (nodeModules === NO_NODE_MODULES_FOUND) || projectLiesInSystemTemporary
    ? join(
      cacheHome,
      'monochromatic-dev',
    )
    : join(
      nodeModules,
      '.monochromatic',
    );
  /**
   This tool's own scratch parent.
   */
  const parent = join(
    base,
    name,
  );
  await mkdir(
    parent,
    { recursive: true, },
  );
  return parent;
}

//endregion Scratch parent
