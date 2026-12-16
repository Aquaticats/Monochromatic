/**
 Reading the built launcher modules and parsing the installed manifest.

 @module
 */

import type { Dirent, } from 'node:fs';
import {
  readdir,
  readFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import {
  BUILT_FILE_SUFFIX,
  ENTRY_POINT_NAME,
  EXECUTABLE_FILE_MODE,
  InstallLauncherError,
  MODULE_FILE_MODE,
} from './account-installation-constants.ts';
import { sha256Of, } from './account-installation-files.ts';
import type {
  BuiltFile,
  InstalledManifest,
} from './account-installation-types.ts';

/**
 Lists one directory, reporting a failure as a named install error.

 @param builtDirectory - folder a build wrote

 @returns entries of the built output folder

 @throws when the folder cannot be read
 */
async function readBuiltEntries(builtDirectory: string,): Promise<readonly Dirent[]> {
  try {
    return await readdir(
      builtDirectory,
      { withFileTypes: true, },
    );
  }
  catch (error) {
    throw new InstallLauncherError(
      `built launcher folder '${builtDirectory}' cannot be read: ${caughtValueText(error,)}; build the package first`,
      { cause: error, },
    );
  }
}

/**
 Reads every built module from the built output directory.

 @param builtDirectory - folder a build wrote, holding `index.mjs` and its modules

 @returns one descriptor per `*.mjs` file, sorted by name

 @throws when the folder cannot be read or holds no `index.mjs`

 @example
 ```ts
 await readBuiltFiles({ builtDirectory: 'dist/final/node' });
 ```
 */
export async function readBuiltFiles({
  builtDirectory,
}: {
  readonly builtDirectory: string;
},): Promise<readonly BuiltFile[]> {
  /**
   Entries of the built output folder.
   */
  const entries = await readBuiltEntries(builtDirectory,);
  /**
   Names of the built modules, sorted so every run writes the same manifest.
   */
  const names = entries
    .filter(function isBuiltFile(entry,) {
      return entry.isFile()
        && entry.name
          .endsWith(BUILT_FILE_SUFFIX,);
    },)
    .map(function nameOf(entry,) {
      return entry.name;
    },)
    .toSorted();

  if (!names.includes(ENTRY_POINT_NAME,)) {
    throw new InstallLauncherError(
      `built launcher folder '${builtDirectory}' has no ${ENTRY_POINT_NAME}; build the package first`,
    );
  }

  return await Promise.all(names.map(async function readBuilt(name,): Promise<BuiltFile> {
    /**
     Bytes of one built module.
     */
    const bytes = await readFile(join(
      builtDirectory,
      name,
    ),);
    return {
      name,
      bytes,
      sha256: sha256Of(bytes,),
      mode: name === ENTRY_POINT_NAME
        ? EXECUTABLE_FILE_MODE
        : MODULE_FILE_MODE,
    };
  },),);
}

/**
 Reports whether a parsed value is a plain string record.

 @param value - value read from JSON

 @returns whether every own value is a string

 @example
 ```ts
 isStringRecord({ 'index.mjs': 'digest' });
 ```
 */
export function isStringRecord(value: unknown,): value is Readonly<Record<string, string>> {
  if (((typeof value) !== 'object')
    || (value === null)
    || Array.isArray(value,))
    return false;
  return Object.values(value,)
    .every(function isString(entry,) {
      return (typeof entry) === 'string';
    },);
}

/**
 Parses JSON text, reporting parse errors as an install failure.

 @param text - JSON text to parse

 @param path - absolute path reported in a failure

 @returns parsed value

 @throws when the text is not JSON
 */
function parseJsonOrThrow({
  text,
  path,
}: {
  readonly text: string;
  readonly path: string;
},): unknown {
  try {
    return JSON.parse(text,);
  }
  catch (error) {
    throw new InstallLauncherError(
      `installed manifest '${path}' is not JSON: ${caughtValueText(error,)}; refusing to replace any file`,
      { cause: error, },
    );
  }
}

/**
 Parses an installed manifest.

 @param text - JSON text read from the manifest file

 @param path - absolute path reported in a failure

 @returns the manifest's recorded file digests

 @throws when the text is not a JSON object with a string `files` record

 @example
 ```ts
 parseManifest({ text: '{"files":{}}', path: '/bundle/manifest.json' });
 ```
 */
export function parseManifest({
  text,
  path,
}: {
  readonly text: string;
  readonly path: string;
},): InstalledManifest {
  /**
   Parsed manifest value.
   */
  const parsed: unknown = parseJsonOrThrow({
    text,
    path,
  },);
  if (((typeof parsed) !== 'object')
    || (parsed === null)
    || Array.isArray(parsed,)) {
    throw new InstallLauncherError(
      `installed manifest '${path}' is not an object; refusing to replace any file`,
    );
  }
  /**
   Value of the manifest's `files` field.
   */
  const files: unknown = Reflect.get(
    parsed,
    'files',
  );
  if (!isStringRecord(files,)) {
    throw new InstallLauncherError(
      `installed manifest '${path}' has no string file digest record; refusing to replace any file`,
    );
  }
  return { files, };
}
