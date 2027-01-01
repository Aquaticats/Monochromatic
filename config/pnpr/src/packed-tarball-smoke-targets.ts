import {
  isAbsolute,
  relative,
  resolve,
} from 'node:path';

import { isJsonRecord, } from './json-shape.ts';
import { packedManifestOf, } from './packed-tarball.ts';

//region Packed tarball smoke targets

/**
 One packed tarball and the manifest facts the smoke test reads.
 */
export type PackedTarballEntry = {
  readonly tarball: string;
  readonly manifest: Readonly<Record<string, unknown>>;
  readonly name: string;
  readonly version: string;
  readonly segments: readonly string[];
};

/**
 Sentinel for an `exports` value that exposes no runtime target to Node's import conditions.
 */
const NO_RUNTIME_TARGET: unique symbol = Symbol('exports exposes no runtime target',);

/**
 Splits a package name into safe directory segments under `node_modules`.

 @param tarball - Tarball the name came from, named in the error.

 @param name - Package name from the packed manifest.

 @returns One segment for an unscoped name, two for a scoped name.

 @throws Error when the name is empty, deeper than a scope, or contains path traversal.
 */
function packageNameSegments(
  {
    tarball,
    name,
  }: {
    readonly tarball: string;
    readonly name: string;
  },
): readonly string[] {
  /**
   Slash-separated segments of the package name.
   */
  const segments = name.split('/',);
  /**
   Whether every segment is usable as one directory name without escaping `node_modules`.
   */
  const isSafe = (segments.length > 0) && (segments.length <= 2)
    && segments.every(function isSafeSegment(segment,) {
      return (segment !== '')
        && (segment !== '.')
        && (segment !== '..')
        && (!segment.includes('\\',))
        && (!segment.includes('\0',));
    },);
  if (!isSafe)
    throw new Error(`Packed tarball ${tarball} has an unusable package name ${JSON.stringify(name,)} in package/package.json`,);
  return segments;
}

/**
 Reads and validates the manifest of one packed tarball.

 @param tarball - Path of the tarball.

 @returns The manifest and name, version, and path segments the smoke test needs.

 @throws Error when the manifest lacks a string name or version or the name is unusable as a directory.

 @example
 ```ts
 await readPackedTarballEntry({ tarball: 'pack/package.tgz' });
 ```
 */
export async function readPackedTarballEntry({ tarball, }: { readonly tarball: string; },): Promise<PackedTarballEntry> {
  /**
   Packed manifest from the archive.
   */
  const manifest = await packedManifestOf({ tarball, },);
  if (((typeof manifest.name) !== 'string') || (manifest.name === ''))
    throw new Error(`Packed tarball ${tarball} has no string name in package/package.json`,);
  if (((typeof manifest.version) !== 'string') || (manifest.version === ''))
    throw new Error(`Packed tarball ${tarball} has no string version in package/package.json`,);
  return {
    tarball,
    manifest,
    name: manifest.name,
    version: manifest.version,
    segments: packageNameSegments({
      tarball,
      name: manifest.name,
    },),
  };
}

/**
 Finds the first runtime target under an `exports` value, ignoring `types` and inactive conditions.

 @param value - String, condition map, or fallback array under `exports`.

 @returns A runtime target string, or {@link NO_RUNTIME_TARGET} when Node's import conditions expose none.
 */
function runtimeTarget(value: unknown,): string | typeof NO_RUNTIME_TARGET {
  if ((typeof value) === 'string')
    return value === '' ? NO_RUNTIME_TARGET : value;
  if (Array.isArray(value,)) {
    for (const item of value) {
      /**
       Runtime target the fallback item exposes.
       */
      const found = runtimeTarget(item,);
      if ((typeof found) !== 'symbol')
        return found;
    }
    return NO_RUNTIME_TARGET;
  }
  if (!isJsonRecord(value,))
    return NO_RUNTIME_TARGET;
  for (const [
    condition,
    target,
  ] of Object.entries(value,)) {
    if (![
      'node',
      'import',
      'default',
    ].includes(condition,))
      continue;
    /**
     Runtime target the active condition exposes.
     */
    const found = runtimeTarget(target,);
    if ((typeof found) !== 'symbol')
      return found;
  }
  return NO_RUNTIME_TARGET;
}

/**
 Lists every runtime import specifier a packed manifest exposes to an ESM consumer.

 @param name - Packed package name.

 @param manifest - Packed manifest.

 @returns Package-name specifiers in manifest order; wildcard and TypeScript-source subpaths are left out.

 @example
 ```ts
 importSpecifiersFor({ name: '@scope/pkg', manifest: { exports: { '.': './dist/index.mjs' } } });
 // => ['@scope/pkg']
 ```
 */
export function importSpecifiersFor(
  {
    name,
    manifest,
  }: {
    readonly name: string;
    readonly manifest: Readonly<Record<string, unknown>>;
  },
): readonly string[] {
  /**
   `exports` field of the packed manifest.
   */
  const exportsField = manifest.exports;
  if ((typeof exportsField) === 'string')
    return exportsField === '' ? [] : [name,];
  if (isJsonRecord(exportsField,)) {
    /**
     Export map keys, checked for subpath form.
     */
    const keys = Object.keys(exportsField,);
    /**
     Whether keys are subpaths rather than root export conditions.
     */
    const isSubpathMap = keys.some(function isSubpath(key,) {
      return key.startsWith('.',);
    },);
    if (!isSubpathMap)
      return (typeof runtimeTarget(exportsField,)) === 'symbol' ? [] : [name,];
    /**
     Runtime subpath specifiers in manifest order.
     */
    const specifiers: string[] = [];
    for (const key of keys) {
      if ((!key.startsWith('.',))
        || (key === './ts')
        || key.startsWith('./ts/',)
        || key.includes('*',))
        continue;
      if ((typeof runtimeTarget(exportsField[key],)) === 'symbol')
        continue;
      specifiers.push(key === '.' ? name : `${name}/${key.slice('./'.length,)}`,);
    }
    return specifiers;
  }
  if (((typeof manifest.main) === 'string') && (manifest.main !== ''))
    return [name,];
  if (((typeof manifest.module) === 'string') && (manifest.module !== ''))
    return [name,];
  return [];
}

/**
 Lists the unique bin targets a packed manifest declares.

 @param manifest - Packed manifest.

 @returns Unique non-empty bin target paths in manifest order.

 @example
 ```ts
 binTargetsFor({ bin: { tool: './dist/cli.mjs' } });
 // => ['./dist/cli.mjs']
 ```
 */
export function binTargetsFor(manifest: Readonly<Record<string, unknown>>,): readonly string[] {
  /**
   `bin` field of the packed manifest.
   */
  const { bin, } = manifest;
  if ((typeof bin) === 'string')
    return bin === '' ? [] : [bin,];
  if (!isJsonRecord(bin,))
    return [];
  /**
   Unique targets, so two bin names pointing at one file run once.
   */
  const targets: string[] = [];
  for (const target of Object.values(bin,)) {
    if (((typeof target) !== 'string')
      || (target === '')
      || targets.includes(target,))
      continue;
    targets.push(target,);
  }
  return targets;
}

/**
 Resolves a manifest bin target inside the installed package directory.

 @param packageRoot - Installed package root under the consumer's `node_modules`.

 @param target - Bin target as written in the packed manifest.

 @returns Absolute path that stays inside the installed package.

 @throws Error when the target is empty or resolves outside the package directory.

 @example
 ```ts
 binPathInside({ packageRoot: '/consumer/node_modules/pkg', target: './dist/cli.mjs' });
 ```
 */
export function binPathInside(
  {
    packageRoot,
    target,
  }: {
    readonly packageRoot: string;
    readonly target: string;
  },
): string {
  /**
   Resolved bin target path.
   */
  const resolved = resolve(
    packageRoot,
    target,
  );
  /**
   Path relative to the package directory.
   */
  const inside = relative(
    packageRoot,
    resolved,
  );
  if ((inside === '')
    || inside.startsWith('..',)
    || isAbsolute(inside,))
    throw new Error(`Bin target ${JSON.stringify(target,)} resolves outside ${packageRoot}`,);
  return resolved;
}

//endregion Packed tarball smoke targets
