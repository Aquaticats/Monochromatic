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
 One runtime dependency named by an installed package manifest.
 */
export type RuntimeDependency = {
  /**
   Package name from the dependency table.
   */
  readonly name: string;
  /**
   Whether the dependency is listed under `optionalDependencies`.
   */
  readonly optional: boolean;
};

/**
 Dependency tables read from an installed package manifest, in staging order.
 */
const RUNTIME_DEPENDENCY_TABLES = [
  {
    field: 'dependencies',
    optional: false,
  },
  {
    field: 'optionalDependencies',
    optional: true,
  },
] as const;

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
 Reads runtime dependencies of an installed package, keeping track of which
 table each came from so an absent optional dependency does not fail staging.

 @param packageDirectory - installed package folder

 @returns dependencies from `dependencies` and `optionalDependencies`

 @example
 ```ts
 const dependencies = await runtimeDependencies(packageDirectory);
 ```
 */
export async function runtimeDependencies(
  packageDirectory: string,
): Promise<readonly RuntimeDependency[]> {
  /**
   Parsed manifest object before checking fields.
   */
  const manifest = await packageManifestOf(packageDirectory,);
  /**
   Dependencies collected from both tables, each name once in first-seen order.
   */
  const dependencies: RuntimeDependency[] = [];
  /**
   Names already collected, so an optional table entry cannot repeat a required one.
   */
  const seen = new Set<string>();
  for (const {
    field,
    optional,
  } of RUNTIME_DEPENDENCY_TABLES) {
    /**
     Dependency table value from the manifest.
     */
    const table: unknown = manifest[field];
    if (!isUnknownRecord(table,))
      continue;
    for (const name of Object.keys(table,)) {
      if (seen.has(name,))
        continue;
      seen.add(name,);
      dependencies.push({
        name,
        optional,
      },);
    }
  }
  return dependencies;
}

/**
 Reads the workspace dependencies an installed package's manifest declares.

 A built package can ship source files that import a workspace package its
 bundle inlined, so staging the shipped source needs those workspace packages
 under the home's `node_modules`.

 @param packageDirectory - installed package folder

 @returns names from `dependencies` whose specifier starts with `workspace:`

 @example
 ```ts
 const names = await declaredWorkspaceDependencies('/repo/package/demo/cli');
 ```
 */
export async function declaredWorkspaceDependencies(
  packageDirectory: string,
): Promise<readonly string[]> {
  /**
   Parsed manifest of the installed package.
   */
  const manifest = await packageManifestOf(packageDirectory,);
  /**
   The manifest's dependency table, when it has one.
   */
  const table: unknown = manifest.dependencies;
  if (!isUnknownRecord(table,))
    return [];
  /**
   Names whose specifier names a workspace package.
   */
  const names: string[] = [];
  for (const [name, specifier,] of Object.entries(table,)) {
    if (((typeof specifier) === 'string') && specifier.startsWith('workspace:',))
      names.push(name,);
  }
  return names;
}
