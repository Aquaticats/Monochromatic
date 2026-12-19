/**
 Reads the repository environment declarations from a checkout and checks that
 each file belongs to the current user and is not group or other writable.

 @module
 */

import type {
  Stats,
} from 'node:fs';
import {
  readFile,
  stat,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  caughtValueText,
} from '@monochromatic-dev/caught-value-core/ts';
import {
  findRoot,
  GIT_REPOSITORY,
} from '@monochromatic-dev/fs-path-core/ts';

import {
  isFilesystemError,
  isRecord,
  parseDeclarationJson,
  readPathEntries,
  readVariables,
} from './declaration-parsing.ts';
import {
  EnvironmentDeclarationError,
  PACKAGE_BIN_DIRS_RELATIVE,
  REPOSITORY_DECLARATION_RELATIVE,
  type RepositoryDeclaration,
  TOOL_ENVIRONMENT_RELATIVE,
} from './declaration-types.ts';

export {
  EnvironmentDeclarationError,
  PACKAGE_BIN_DIRS_RELATIVE,
  REPOSITORY_DECLARATION_RELATIVE,
  type RepositoryDeclaration,
  TOOL_ENVIRONMENT_RELATIVE,
} from './declaration-types.ts';

//region Constants

/**
 Permission bits that let a group or another user write the declaration.
 */
const GROUP_OR_OTHER_WRITE_BITS = 0o022;

/**
 Permission bits shown in a declaration diagnostic.
 */
const PERMISSION_MASK = 0o777;

/**
 Radix of an octal permission mode in a diagnostic.
 */
const PERMISSION_RADIX = 8;

/**
 Sentinel for an absent optional declaration file.
 */
const ABSENT_FILE: unique symbol = Symbol(
  'optional environment declaration file is absent from disk',
);

//endregion Constants

//region Reading files

/**
 Stats a declaration file, treating a missing path as absent.

 @param path - absolute path of the declaration file

 @returns file stats or {@link ABSENT_FILE}

 @throws EnvironmentDeclarationError when the path cannot be inspected

 @example
 ```ts
 const stats = await statDeclaration({ path });
 ```
 */
async function statDeclaration(
  { path, }: { readonly path: string; },
): Promise<Stats | typeof ABSENT_FILE> {
  try {
    return await stat(path,);
  }
  catch (error) {
    if (isFilesystemError({
      error,
      code: 'ENOENT',
    },))
      return ABSENT_FILE;
    throw new EnvironmentDeclarationError({
      message: `cannot inspect environment declaration ${path}: ${caughtValueText(error,)}`,
    },);
  }
}

/**
 Reads a declaration file after checking its owner and mode.

 @param path - absolute path of the declaration file

 @returns the file text, or {@link ABSENT_FILE} when the file does not exist

 @throws EnvironmentDeclarationError when the path is not owned by the current user, is writable by group or others, or cannot be read

 @example
 ```ts
 const text = await readDeclarationText({ path });
 ```
 */
async function readDeclarationText(
  { path, }: { readonly path: string; },
): Promise<string | typeof ABSENT_FILE> {
  /**
   Stats of the declaration path, when it exists.
   */
  const stats = await statDeclaration({ path, },);
  if (stats === ABSENT_FILE)
    return ABSENT_FILE;
  if (!stats.isFile()) {
    throw new EnvironmentDeclarationError({
      message: `environment declaration ${path} is not a regular file`,
    },);
  }
  /**
   Effective user id compared with the file owner.
   */
  const effectiveUser = process.geteuid?.() ?? (-1);
  if (stats.uid !== effectiveUser) {
    throw new EnvironmentDeclarationError({
      message: `environment declaration ${path} is owned by user ${String(stats.uid,)}, not the current user ${String(effectiveUser,)}`,
    },);
  }
  if ((stats.mode & GROUP_OR_OTHER_WRITE_BITS) !== 0) {
    throw new EnvironmentDeclarationError({
      message: `environment declaration ${path} is writable by group or others (mode ${(stats.mode & PERMISSION_MASK).toString(PERMISSION_RADIX,)}), so the launcher refuses it`,
    },);
  }
  try {
    return await readFile(
      path,
      'utf8',
    );
  }
  catch (error) {
    throw new EnvironmentDeclarationError({
      message: `cannot read environment declaration ${path}: ${caughtValueText(error,)}`,
    },);
  }
}

/**
 Finds the checkout root above a working directory.

 @param cwd - directory to start the walk from

 @returns absolute path of the nearest Git repository root

 @throws EnvironmentDeclarationError when no Git repository root is above the directory

 @example
 ```ts
 const root = await findRepositoryRoot({ cwd: process.cwd() });
 ```
 */
export async function findRepositoryRoot(
  { cwd, }: { readonly cwd: string; },
): Promise<string> {
  try {
    return await findRoot({
      cwd,
      marker: GIT_REPOSITORY,
    },);
  }
  catch (error) {
    throw new EnvironmentDeclarationError({
      message: `cannot find the Git repository root above ${cwd}: ${caughtValueText(error,)}`,
    },);
  }
}

/**
 Reads the committed repository declaration.

 @param root - checkout root holding the committed declaration

 @returns validated repository declaration

 @throws EnvironmentDeclarationError when the file is absent, unsafe or malformed

 @example
 ```ts
 const declaration = await readRepositoryDeclaration({ root });
 ```
 */
export async function readRepositoryDeclaration(
  { root, }: { readonly root: string; },
): Promise<RepositoryDeclaration> {
  /**
   Absolute path of the committed repository declaration.
   */
  const path = join(
    root,
    REPOSITORY_DECLARATION_RELATIVE,
  );
  /**
   File text read from the declaration.
   */
  const text = await readDeclarationText({ path, },);
  if (text === ABSENT_FILE) {
    throw new EnvironmentDeclarationError({
      message: `repository environment declaration ${path} is missing`,
    },);
  }
  /**
   Parsed JSON value of the declaration.
   */
  const value = parseDeclarationJson({
    path,
    text,
  },);
  if (!isRecord(value,)) {
    throw new EnvironmentDeclarationError({
      message: `environment declaration ${path} must be a JSON object with pathEntries and variables`,
    },);
  }
  return {
    pathEntries: readPathEntries({
      path,
      field: 'pathEntries',
      value: value.pathEntries,
    },),
    variables: readVariables({
      path,
      field: 'variables',
      value: value.variables,
    },),
  };
}

/**
 Reads the tool environment declaration `chromapm install` writes.

 @param root - checkout root holding the generated declaration

 @returns variable map, empty when the declaration is absent

 @throws EnvironmentDeclarationError when the file is unsafe or malformed

 @example
 ```ts
 const variables = await readToolEnvironment({ root });
 ```
 */
export async function readToolEnvironment(
  { root, }: { readonly root: string; },
): Promise<Record<string, string>> {
  /**
   Absolute path of the generated tool environment declaration.
   */
  const path = join(
    root,
    TOOL_ENVIRONMENT_RELATIVE,
  );
  /**
   File text read from the declaration.
   */
  const text = await readDeclarationText({ path, },);
  if (text === ABSENT_FILE)
    return {};
  return readVariables({
    path,
    field: 'variables',
    value: parseDeclarationJson({
      path,
      text,
    },),
  },);
}

/**
 Reads the package bin directory list `file-enforcer` writes.

 @param root - checkout root holding the generated list

 @returns checkout-relative package bin directories, empty when the list is absent

 @throws EnvironmentDeclarationError when the file is unsafe or malformed

 @example
 ```ts
 const directories = await readPackageBinDirs({ root });
 ```
 */
export async function readPackageBinDirs(
  { root, }: { readonly root: string; },
): Promise<string[]> {
  /**
   Absolute path of the generated package bin directory list.
   */
  const path = join(
    root,
    PACKAGE_BIN_DIRS_RELATIVE,
  );
  /**
   File text read from the list.
   */
  const text = await readDeclarationText({ path, },);
  if (text === ABSENT_FILE)
    return [];
  return readPathEntries({
    path,
    field: 'directories',
    value: parseDeclarationJson({
      path,
      text,
    },),
  },);
}

//endregion Reading files
