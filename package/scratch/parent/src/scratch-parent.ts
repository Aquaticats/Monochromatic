/**
 Directory that holds one monochromatic tool's scratch files.

 The directory sits under the nearest ancestor `node_modules/.monochromatic`
 when the working directory is inside a project and that directory can be
 written,
 and under the user cache directory when it is outside any project,
 when the project's `node_modules` lies in the system temporary directory,
 or when the project's scratch directory cannot be created or written.
 Never the system temporary directory,
 whose backing device is unknowable: it can be a small tmpfs with a per-user
 quota, and when leaked fixtures filled one, every command in every session
 that wrote there failed.

 @module
 */

import { constants, } from 'node:fs';
import {
  access,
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
 Error codes from creating or checking a directory that mean this process
 cannot write it, so another candidate may still work.
 */
const UNWRITABLE_DIRECTORY_CODES: ReadonlySet<string> = new Set([
  'EACCES',
  'EPERM',
  'EROFS',
],);

/**
 Whether a directory failure means this process cannot write the candidate,
 so another candidate may work.

 @param error - caught value from creating or checking a directory

 @returns true for permission denied or read-only filesystem errors

 @example
 ```ts
 isUnwritableDirectoryError(projectError); // true for EROFS, EACCES or EPERM
 ```
 */
function isUnwritableDirectoryError(error: unknown,): boolean {
  if (!Error.isError(error,)) return false;
  if (!('code' in error)) return false;
  return ((typeof error.code) === 'string')
    && UNWRITABLE_DIRECTORY_CODES.has(error.code,);
}

/**
 Creates a directory when needed and checks that this process can create
 entries in it.

 Recursive `mkdir` succeeds on an existing directory even when its filesystem
 is mounted read-only, so `mkdir` alone does not prove writability. `access`
 checks the final directory without writing a probe file; the check is
 point-in-time, so a later mount or permission change can still make the
 caller's next write fail.

 @param directory - absolute directory path to create and check

 @throws Error when creation or the writability check fails

 @example
 ```ts
 await ensureWritableDirectory('/home/user/.cache/monochromatic-dev/mytool');
 ```
 */
async function ensureWritableDirectory(directory: string,): Promise<void> {
  await mkdir(
    directory,
    { recursive: true, },
  );
  await access(
    directory,
    constants.W_OK | constants.X_OK,
  );
}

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
 userCacheDirectory({ home: '~', environment: {} });
 // '~/.cache'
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
 `node_modules/.monochromatic` when that directory can be written, or under
 the user cache directory when the working directory is outside any project,
 when that `node_modules` lies inside the system temporary directory, or when
 the project directory cannot be created or written (for example on a
 read-only project).
 Never the system temporary directory,
 whose backing device is unknowable.

 Creates the directory on demand,
 so a caller can pass it straight to
 `mkdtemp(join(await scratchParent({ name: 'mytool' }), 'work-'))`.
 Existing files are never removed or moved when it falls back.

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
   This tool's own scratch parent under the user cache directory, which is
   the fallback when the project candidate cannot be written.
   */
  const cacheParent = join(
    cacheHome,
    'monochromatic-dev',
    name,
  );
  if ((nodeModules !== NO_NODE_MODULES_FOUND) && (!projectLiesInSystemTemporary)) {
    /**
     This tool's own scratch parent under the nearest project's `node_modules`.
     */
    const projectParent = join(
      nodeModules,
      '.monochromatic',
      name,
    );
    try {
      await ensureWritableDirectory(projectParent,);
      return projectParent;
    }
    catch (projectError: unknown) {
      if (!isUnwritableDirectoryError(projectError,))
        throw projectError;
      try {
        await ensureWritableDirectory(cacheParent,);
      }
      catch (cacheError: unknown) {
        throw new Error(
          `cannot create scratch directory "${name}": project path ${projectParent} failed (${String(projectError,)}); user cache path ${cacheParent} failed (${String(cacheError,)}). Make one of those directories writable or set XDG_CACHE_HOME to a writable absolute directory`,
          { cause: cacheError, },
        );
      }
      return cacheParent;
    }
  }
  await ensureWritableDirectory(cacheParent,);
  return cacheParent;
}

//endregion Scratch parent
