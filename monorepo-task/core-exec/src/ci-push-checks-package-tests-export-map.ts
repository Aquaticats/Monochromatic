/**
 Reading one workspace package manifest's `exports` and `imports` map for a subpath: exact keys, wildcard keys,
 condition objects and arrays of fallback targets.

 Imports only `node:` builtins and sibling modules that do, because the check chooser runs with the runner's own Node.

 @module
 */

import type { WorkspacePackage, } from './ci-push-checks-package-tests-import-paths.ts';

//region Reading condition targets

/**
 Whether a parsed JSON value is an object with named fields.

 @param value - the parsed value

 @returns whether fields can be read from it by name

 @example
 ```ts
 isRecord({}); // true
 ```
 */
function isRecord(value: unknown,): value is Readonly<Record<string, unknown>> {
  return ((typeof value) === 'object') && (value !== null)
    && (!Array.isArray(value,));
}

/**
 The string targets one `exports` or `imports` entry names, across its condition objects and arrays.

 @param value - one entry's value

 @returns each target string in manifest order

 @example
 ```ts
 targetStringsOf({ default: './src/index.ts' }); // ['./src/index.ts']
 ```
 */
export function targetStringsOf(value: unknown,): readonly string[] {
  if ((typeof value) === 'string') return [value,];
  if (Array.isArray(value,)) {
    return value.flatMap(function targetsOfArrayItem(item: unknown,): readonly string[] {
      return targetStringsOf(item,);
    },);
  }
  if (!isRecord(value,)) return [];
  return Object.values(value,)
    .flatMap(function targetsOfCondition(condition: unknown,): readonly string[] {
      return targetStringsOf(condition,);
    },);
}

//endregion Reading condition targets

//region Reading an export or import map

/**
 The target strings an export map publishes for one subpath, exact key first and wildcard key next.

 @param exportsField - the manifest's `exports` field

 @param subpath - `.` for the package root or `./...`

 @returns each target string the subpath names

 @example
 ```ts
 exportTargetsForSubpath({ exportsField: { '.': './index.ts' }, subpath: '.' }); // ['./index.ts']
 ```
 */
export function exportTargetsForSubpath({
  exportsField,
  subpath,
}: {
  readonly exportsField: unknown;
  readonly subpath: string;
},): readonly string[] {
  if ((typeof exportsField) === 'string') return subpath === '.' ? [exportsField,] : [];
  if (Array.isArray(exportsField,)) return subpath === '.' ? targetStringsOf(exportsField,) : [];
  if (!isRecord(exportsField,)) return [];
  /**
   The map's keys.
   */
  const keys = Object.keys(exportsField,);
  /**
   Whether the map names subpaths rather than conditions of the root.
   */
  const isSubpathMap = keys.some(function isSubpath(key: string,): boolean {
    return key.startsWith('.',);
  },);
  if (!isSubpathMap) return subpath === '.' ? targetStringsOf(exportsField,) : [];
  if (subpath in exportsField) return targetStringsOf(exportsField[subpath],);
  for (const key of keys) {
    /**
     Where the wildcard stands in the key.
     */
    const starAt = key.indexOf('*',);
    if (starAt === (-1)) continue;
    /**
     The key's prefix and suffix around its wildcard.
     */
    const prefix = key.slice(
      0,
      starAt,
    );
    /**
     The key's suffix after its wildcard.
     */
    const suffix = key.slice(starAt + 1,);
    if ((!subpath.startsWith(prefix,)) || (!subpath.endsWith(suffix,))) continue;
    /**
     The text the wildcard captures.
     */
    const captured = subpath.slice(
      prefix.length,
      subpath.length - suffix.length,
    );
    return targetStringsOf(exportsField[key],)
      .map(function substituteWildcard(target: string,): string {
        // Node puts the captured text at every star of the target, and as it is, with no meaning given to a `$` in it.
        return target.split('*',)
          .join(captured,);
      },);
  }
  return [];
}

/**
 The target strings a manifest publishes for a specifier, including the legacy entry fields when it has no `exports`.

 @param workspacePackage - the package the specifier names

 @param subpath - `.` for the package root or `./...`

 @returns each target string to try

 @example
 ```ts
 packageTargetsOf({ workspacePackage, subpath: './ts' });
 ```
 */
export function packageTargetsOf({
  workspacePackage,
  subpath,
}: {
  readonly workspacePackage: WorkspacePackage;
  readonly subpath: string;
},): readonly string[] {
  if (workspacePackage.manifest
    .exports
    !== undefined) {
    return exportTargetsForSubpath({
      exportsField: workspacePackage.manifest
        .exports,
      subpath,
    },);
  }
  if (subpath !== '.') return [];
  for (const field of [
    'types',
    'main',
    'module',
  ]) {
    /**
     The manifest's field value.
     */
    const value = workspacePackage.manifest[field];
    if ((typeof value) === 'string') return [value,];
  }
  return [];
}

//endregion Reading an export or import map
