/**
 The workspace package manifests the Oxlint build-needs check reads: each package's name, folder and export map targets.

 It runs inside the push-checks quick job, so it imports `node:` builtins and sibling modules only.

 @module
 */

import type { Dirent, } from 'node:fs';
import {
  readdir,
  readFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  NOTHING_FOUND,
  present,
  type Absence,
} from './ci-push-checks-types.ts';

//region Reading workspace package manifests

/**
 What one workspace package's manifest exposes to an importer.
 */
export type WorkspacePackage = {
  /**
   Declared package name.
   */
  readonly name: string;
  /**
   Repository-relative package folder with forward slashes.
   */
  readonly folder: string;
  /**
   The manifest as a parsed value.
   */
  readonly manifest: Readonly<Record<string, unknown>>;
};

/**
 Cached workspace packages by checkout root, so one check run reads each manifest once.

 A test or a check creates its fixture under a folder of its own, so the cache never sees a manifest change.
 */
const workspaceCache = new Map<string, readonly WorkspacePackage[]>();

/**
 Whether a parsed JSON value is an object with named fields.

 @param value - the parsed value

 @returns true when the value is an object whose fields can be read by name
 */
function isRecord(value: unknown,): value is Readonly<Record<string, unknown>> {
  return ((typeof value) === 'object') && (value !== null);
}

/**
 Reads one folder's entries, treating a folder that does not exist as empty.

 @param path - the folder to list

 @returns its entries, empty when it cannot be read

 @example
 ```ts
 const entries = await folderEntriesOf({ path: 'package/array-at/core/src', });
 ```
 */
export async function folderEntriesOf({ path, }: { readonly path: string; },): Promise<readonly Dirent[]> {
  try {
    return await readdir(
      path,
      { withFileTypes: true, },
    );
  }
  catch (error) {
    if (!Error.isError(error,)) throw error;
    return [];
  }
}

/**
 Reads one file's text, treating a missing file as empty.

 @param path - the file to read

 @returns the text, empty when it cannot be read

 @example
 ```ts
 const text = await textIfPresent({ path: 'package.json', });
 ```
 */
export async function textIfPresent({ path, }: { readonly path: string; },): Promise<string> {
  try {
    return await readFile(
      path,
      'utf8',
    );
  }
  catch (error) {
    if (!Error.isError(error,)) throw error;
    return '';
  }
}

/**
 Reads one manifest's parsed object, or nothing when it is not JSON or not an object.

 @param text - the manifest's text

 @returns the parsed manifest object, or nothing when it cannot be read as one
 */
function parsedManifestOf(text: string,): Absence<Readonly<Record<string, unknown>>> {
  try {
    /**
     The parsed JSON value.
     */
    const parsed: unknown = JSON.parse(text,);
    return isRecord(parsed,) ? present(parsed,) : NOTHING_FOUND;
  }
  catch (error) {
    if (!Error.isError(error,)) throw error;
    return NOTHING_FOUND;
  }
}

/**
 The workspace packages of one checkout, read from `package/<category>/<name>/package.json`.

 @param cwd - the checkout root

 @returns the packages, in folder order

 @example
 ```ts
 const packages = await workspacePackagesOf({ cwd: process.cwd(), });
 ```
 */
export async function workspacePackagesOf({ cwd, }: { readonly cwd: string; },): Promise<readonly WorkspacePackage[]> {
  /**
   The packages already read for this checkout root.
   */
  const cached = workspaceCache.get(cwd,);
  if (cached !== undefined) return cached;
  /**
   The categories under `package/`.
   */
  const categories = await folderEntriesOf({ path: join(
    cwd,
    'package',
  ), },);
  /**
   Every package folder found in one category.
   */
  const perCategory = await Promise.all(categories.filter(function isCategory(category,) {
    return category.isDirectory();
  },)
    .map(async function packagesInCategory(category,): Promise<readonly WorkspacePackage[]> {
      /**
       The packages under this category.
       */
      const entries = await folderEntriesOf({ path: join(
        cwd,
        'package',
        category.name,
      ), },);
      /**
       Each entry's package, when its manifest names one.
       */
      const perEntry = await Promise.all(entries.filter(function isPackageFolder(entry,) {
        return entry.isDirectory();
      },)
        .map(async function packageOfEntry(entry,): Promise<readonly WorkspacePackage[]> {
          /**
           The package folder relative to the checkout, with forward slashes.
           */
          const folder = `package/${category.name}/${entry.name}`;
          /**
           The manifest text, empty when the folder is not a package.
           */
          const text = await textIfPresent({ path: join(
            cwd,
            folder,
            'package.json',
          ), },);
          if (text === '') return [];
          /**
           The parsed manifest, when it is a JSON object.
           */
          const manifest = parsedManifestOf(text,);
          if (!manifest.present) return [];
          /**
           The name the manifest declares, when it declares one.
           */
          const { name, } = manifest.value;
          if ((typeof name) !== 'string') return [];
          return [{
            name,
            folder,
            manifest: manifest.value,
          },];
        },),);
      return perEntry.flat();
    },),);
  /**
   Every package folder found so far.
   */
  const packages = perCategory.flat();
  packages.sort(function byFolder(
    left,
    right
  ) {
    return left.folder
      .localeCompare(right.folder,);
  },);
  workspaceCache.set(
    cwd,
    packages,
  );
  return packages;
}

/**
 The target paths one export map value finally resolves to, preferring a `types` condition when one is declared.

 @param value - an `exports` entry or its condition object

 @returns each target path the value names
 */
function preferredTargetsOf(value: unknown,): readonly string[] {
  if ((typeof value) === 'string') return [value,];
  if (Array.isArray(value,)) {
    return value.flatMap(function targetsOfArrayItem(item,) {
      return preferredTargetsOf(item,);
    },);
  }
  if (!isRecord(value,)) return [];
  if ('types' in value) return preferredTargetsOf(value.types,);
  if ('default' in value) return preferredTargetsOf(value.default,);
  return Object.values(value,)
    .flatMap(function targetsOfCondition(condition,) {
      return preferredTargetsOf(condition,);
    },);
}

/**
 The export targets a manifest publishes for one import subpath, preferring its type targets.

 @param manifest - the dependency's parsed manifest
 
 @param subpath - `.` for the package root, or `./...`

 @returns each target path, empty when the manifest publishes nothing for the subpath

 @example
 ```ts
 exportTargetsOf({ manifest, subpath: '.', });
 ```
 */
export function exportTargetsOf({
  manifest,
  subpath,
}: {
  readonly manifest: Readonly<Record<string, unknown>>;
  readonly subpath: string;
},): readonly string[] {
  /**
   The manifest's `exports` field, absent on packages that publish with `main` or `types` only.
   */
  const exportsField = manifest.exports;
  if ((typeof exportsField) === 'string') {
    return subpath === '.' ? [exportsField,] : [];
  }
  if (Array.isArray(exportsField,)) {
    return subpath === '.' ? preferredTargetsOf(exportsField,) : [];
  }
  if (isRecord(exportsField,)) {
    /**
     Whether the export map is a subpath map rather than a root condition object.
     */
    const hasSubpathKeys = Object.keys(exportsField,)
      .some(function isSubpathKey(key,) {
        return key.startsWith('.',);
      },);
    if (hasSubpathKeys) {
      /**
       The entry this subpath names, or nothing.
       */
      const entry = exportsField[subpath];
      return entry === undefined ? [] : preferredTargetsOf(entry,);
    }
    return subpath === '.' ? preferredTargetsOf(exportsField,) : [];
  }
  if (subpath !== '.') return [];
  if (manifest.types !== undefined) return preferredTargetsOf(manifest.types,);
  if (manifest.main !== undefined) return preferredTargetsOf(manifest.main,);
  if (manifest.module !== undefined) return preferredTargetsOf(manifest.module,);
  return [];
}

/**
 Whether one published target path names built output rather than source.

 @param target - a target path from an export map

 @returns true when the target path names built output

 @example
 ```ts
 isBuiltTarget({ target: './dist/final/node/index.mjs', }); // true
 ```
 */
export function isBuiltTarget({ target, }: { readonly target: string; },): boolean {
  /**
   The target with separators normalized for the test.
   */
  const normalized = target.replaceAll(
    '\\',
    '/',
  );
  return normalized.startsWith('./dist/',)
    || normalized.startsWith('dist/',)
    || normalized.includes('/dist/',);
}

//endregion Reading workspace package manifests

//region Resolving one import specifier

//endregion Reading workspace package manifests
