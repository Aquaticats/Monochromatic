/**
 Reading runtime dependency names from an installed package's manifest.
 */

import {
  readFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import { RecordingEnvironmentError, } from './errors.ts';
import { isUnknownRecord, } from './unknown-record.ts';

/**
 Reads the manifest text of an installed package.

 @param packageDirectory - installed package folder

 @returns manifest file text
 */
async function readPackageManifestText(
  packageDirectory: string,
): Promise<string> {
  try {
    return await readFile(
      join(
        packageDirectory,
        'package.json',
      ),
      'utf8',
    );
  }
  catch (error) {
    throw new RecordingEnvironmentError(
      `cannot read package.json of ${packageDirectory}: ${caughtValueText(error,)}`,
    );
  }
}

/**
 Parses JSON text of an installed package manifest.

 @param text - manifest file text

 @param packageDirectory - installed package folder for the error

 @returns parsed JSON value
 */
function parseManifestJson({
  text,
  packageDirectory,
}: {
  readonly text: string;
  readonly packageDirectory: string;
},): unknown {
  try {
    return JSON.parse(text,);
  }
  catch (error) {
    throw new RecordingEnvironmentError(
      `package.json of ${packageDirectory} is not JSON: ${caughtValueText(error,)}`,
    );
  }
}

/**
 Reads an installed package's manifest object.

 @param packageDirectory - installed package folder

 @returns parsed manifest object

 @throws RecordingEnvironmentError when the manifest cannot be read, is not
   JSON or is not an object
 */
async function packageManifestOf(packageDirectory: string,): Promise<Record<string, unknown>> {
  /**
   Manifest text of the installed package.
   */
  const text = await readPackageManifestText(packageDirectory,);
  /**
   Parsed manifest object before checking fields.
   */
  const manifest = parseManifestJson({
    text,
    packageDirectory,
  },);
  if (!isUnknownRecord(manifest,)) {
    throw new RecordingEnvironmentError(
      `package.json of ${packageDirectory} is not an object`,
    );
  }
  return manifest;
}

/**
 Reads an installed package's name from its manifest.

 @param packageDirectory - installed package folder

 @returns package name from the manifest

 @throws RecordingEnvironmentError when the manifest has no non-empty name

 @example
 ```ts
 const name = await packageNameOf(packageDirectory);
 ```
 */
export async function packageNameOf(packageDirectory: string,): Promise<string> {
  /**
   Parsed manifest of the installed package.
   */
  const manifest = await packageManifestOf(packageDirectory,);
  /**
   Raw package name field from the manifest.
   */
  const { name, } = manifest;
  if (((typeof name) !== 'string') || (name.length === 0)) {
    throw new RecordingEnvironmentError(
      `package.json of ${packageDirectory} has no package name`,
    );
  }
  return name;
}

/**
 Reads runtime dependency names of an installed package.

 @param packageDirectory - installed package folder

 @returns dependency names from `dependencies` and `optionalDependencies`

 @example
 ```ts
 const dependencies = await runtimeDependencyNames(packageDirectory);
 ```
 */
export async function runtimeDependencyNames(
  packageDirectory: string,
): Promise<readonly string[]> {
  /**
   Parsed manifest object before checking fields.
   */
  const manifest = await packageManifestOf(packageDirectory,);
  /**
   Names collected from both dependency tables.
   */
  const names: string[] = [];
  for (const field of [
    'dependencies',
    'optionalDependencies',
  ]) {
    /**
     Dependency table value from the manifest.
     */
    const table: unknown = manifest[field];
    if (!isUnknownRecord(table,))
      continue;
    for (const name of Object.keys(table,))
      names.push(name,);
  }
  return names;
}
