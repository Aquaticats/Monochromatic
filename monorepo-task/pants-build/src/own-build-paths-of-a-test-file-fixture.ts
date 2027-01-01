/**
 Reads the built paths of one package that one test file's imported specifiers point at, through its manifest exports
 or a relative `dist/` path. Test support of the suite beside it.

 @module
 */

import { readFile, } from 'node:fs/promises';
import {
  join,
  posix,
} from 'node:path';

//region Manifest reading

/**
 Name and export map of one package manifest.
 */
type PackageManifest = {
  /**
   Package name the manifest declares.
   */
  readonly name: string;
  /**
   Package export map the manifest declares.
   */
  readonly exports: Readonly<Record<string, unknown>>;
};

/**
 Whether a parsed JSON value is an object with named fields.

 @param value - parsed JSON value

 @returns whether fields can be read from the value by name
 */
function isRecord(value: unknown,): value is Readonly<Record<string, unknown>> {
  return ((typeof value) === 'object') && (value !== null);
}

/**
 Every string value a manifest export entry names, with wildcard leaves left as written.

 @param entry - an `exports` map value

 @returns the target strings
 */
function exportTargetsOf(entry: unknown,): readonly string[] {
  if ((typeof entry) === 'string') return [entry,];
  if ((entry === null) || ((typeof entry) !== 'object')) return [];
  return Object.values(entry,)
    .flatMap(function targetsOf(value,) {
      return exportTargetsOf(value,);
    },);
}

/**
 Built paths a package's export for one specifier points at in its built `dist` folder.

 @param exports - the manifest's `exports` map

 @param packageName - the package's manifest name

 @param specifier - the bare import specifier

 @returns the built paths the specifier names, empty when it names no built file
 */
function builtPathsOfImport({
  exports,
  packageName,
  specifier,
}: {
  readonly exports: Readonly<Record<string, unknown>>;
  readonly packageName: string;
  readonly specifier: string;
}): readonly string[] {
  if ((specifier !== packageName) && (!specifier.startsWith(`${packageName}/`,))) return [];
  /**
   Export key of the specifier.
   */
  const subpath = specifier === packageName ? '.' : `./${specifier.slice(
    packageName.length + '/'.length,
  )}`;
  /**
   Matching export key, exact first and then a wildcard key.
   */
  const wildcard = Object.keys(exports,)
    .find(function matchesWildcard(key,) {
      return key.endsWith('/*',) && subpath.startsWith(key.slice(
        0,
        -'*'.length,
      ),);
    },);
  /**
   Export entry of the matching key.
   */
  const entry = exports[subpath] ?? (wildcard === undefined ? undefined : exports[wildcard]);
  if (entry === undefined) return [];
  /**
   Built target string, when the entry names one.
   */
  const target = exportTargetsOf(entry,)
    .find(function isBuilt(candidate,) {
      return candidate.includes('/dist/',);
    },);
  if (target === undefined) return [];
  if ((wildcard === undefined) || (!target.includes('*',))) return [target,];
  return [target.replace(
    '*',
    subpath.slice(wildcard.length - '*'.length,),
  ),];
}

/**
 Reads the package manifest's name and exports, empty when the package has no readable manifest with both.

 @param root - checkout's folder

 @param folder - package folder, relative to the repository root

 @returns the manifest, or an empty list when absent or without an object export map
 */
async function packageManifestOf({
  root,
  folder,
}: {
  readonly root: string;
  readonly folder: string;
},): Promise<readonly PackageManifest[]> {
  /**
   Path of the package manifest.
   */
  const manifestPath = join(
    root,
    folder,
    'package.json',
  );
  /**
   Result of reading the manifest, rejected when the package has none.
   */
  const [manifestFile,] = await Promise.allSettled([readFile(
    manifestPath,
    'utf8',
  ),]);
  if (manifestFile.status !== 'fulfilled') return [];
  /**
   Parsed manifest value.
   */
  const parsed: unknown = JSON.parse(manifestFile.value,);
  if (!isRecord(parsed,)) return [];
  /**
   The manifest's name and exports fields.
   */
  const {
    name,
    exports: exportsField,
  } = parsed;
  if (((typeof name) !== 'string') || (!isRecord(exportsField,))) return [];
  return [{
    name,
    exports: exportsField,
  },];
}

//endregion Manifest reading

//region Built paths

/**
 Built paths of this package one imported specifier names, empty when it names none.

 @param folder - package folder, relative to the repository root

 @param manifest - the package manifest, empty when the package has none

 @param specifier - imported specifier

 @param testFile - test file, relative to the repository root

 @returns built paths relative to the repository root
 */
function ownBuiltPathsOfSpecifier({
  folder,
  manifest,
  specifier,
  testFile,
}: {
  readonly folder: string;
  readonly manifest: readonly PackageManifest[];
  readonly specifier: string;
  readonly testFile: string;
},): readonly string[] {
  if (specifier.startsWith('.',)) {
    /**
     The path resolved against the test file's folder.
     */
    const resolved = posix.normalize(posix.join(
      posix.dirname(testFile,),
      specifier,
    ),);
    return resolved.startsWith(`${folder}/dist/`,) ? [resolved,] : [];
  }
  /**
   The package manifest, when the package has one.
   */
  const [packageManifest,] = manifest;
  if (packageManifest === undefined) return [];
  /**
   Exported paths relative to the repository root that stay in this package's own build.
   */
  return builtPathsOfImport({
    exports: packageManifest.exports,
    packageName: packageManifest.name,
    specifier,
  },)
    .map(function relativeToRoot(target,) {
      return posix.normalize(posix.join(
        folder,
        target,
      ),);
    },)
    .filter(function inOwnDist(exported,) {
      return exported.startsWith(`${folder}/dist/`,);
    },);
}

/**
 Built paths of one package that one test file's imported specifiers point at.

 @param root - checkout's folder

 @param folder - package folder, relative to the repository root

 @param specifiers - imported specifiers

 @param testFile - test file, relative to the repository root

 @returns built paths relative to the repository root, in specifier order

 @example
 ```ts
 const builtPaths = await ownBuildPathsOfSpecifiers({
   root: process.cwd(),
   folder: 'package/a/b',
   specifiers: ['../dist/final/node/index.mjs',],
   testFile: 'package/a/b/src/probe.unit.test.ts',
 });
 ```
 */
export async function ownBuildPathsOfSpecifiers({
  root,
  folder,
  specifiers,
  testFile,
}: {
  readonly root: string;
  readonly folder: string;
  readonly specifiers: readonly string[];
  readonly testFile: string;
},): Promise<readonly string[]> {
  /**
   The package manifest, when the package has one.
   */
  const manifest = await packageManifestOf({
    root,
    folder,
  },);
  /**
   Built paths found so far.
   */
  const paths: string[] = [];
  for (const specifier of specifiers) {
    for (const builtPath of ownBuiltPathsOfSpecifier({
      folder,
      manifest,
      specifier,
      testFile,
    },)) {
      paths.push(builtPath,);
    }
  }
  return paths;
}

//endregion Built paths
