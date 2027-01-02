/**
 Cross-package workspace imports name a sibling's TypeScript source, never its built artifact.

 Rule ST3 and `doc/decision/workspace-ts-source-imports.md` make the `/ts` source
 subpath the cross-package channel, so type-check, lint, test, and bundle read
 sibling source with no build step. A bare workspace specifier instead resolves
 through the sibling's export map to its `dist/` output, mixing conventions in a
 file and binding the import to a possibly stale build.

 The two fuzz sidecars, `package/logger/core.fuzz` and
 `package/toml-edit/core.fuzz`, are the documented exception: their headers say
 they deliberately exercise the subject's built artifact. So do the adapters of
 `package/toml-edit/core.conformance`, through which an outside runner tests what
 the package ships. The suites of `kv-store/memoize` also import the built
 `kv-store-core` entry on purpose,
 so the test store returns the exact `ABSENT` symbol the built memoize artifact
 compares against; a `/ts` store carries a different symbol. Lint fixture packages
 and files under a `fixture` folder are incomplete samples and are left out.

 A relative import into another package is refused everywhere in package `src` except the one file per part that
 passes a helper package's exports on, as `doc/decision/core-exec-is-split-by-job-and-a-change-starts-only-the-tests-that-can-notice.md`
 describes.

 @module
 */

import { readFile, } from 'node:fs/promises';
import { posix, } from 'node:path';
import { fileURLToPath, } from 'node:url';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  importedSpecifiers,
  packageNameOfSpecifier,
  trackedPackageFileSets,
  type PackageManifest,
} from '../dist/final/node/testing.mjs';

//region Scan

/**
 Absolute path of the worktree root; this file sits four folders below it.
 */
const repositoryRoot = fileURLToPath(new URL('../../../../', import.meta.url,),);

/**
 Workspace package scope every sibling package name begins with.
 */
const workspacePackagePrefix = '@monochromatic-dev/';

/**
 Folders whose suites deliberately import the subject's built artifact.
 */
const builtArtifactSidecarDirectories = new Set([
  'package/logger/core.fuzz',
  'package/toml-edit/core.conformance',
  'package/toml-edit/core.fuzz',
],);

/**
 Test files whose sibling built-output import is required for one runtime symbol.
 */
const builtArtifactSiblingTestFiles = new Set([
  'package/kv-store/memoize/src/cache-eviction-time-grows-with-its-entries.unit.test.ts',
  'package/kv-store/memoize/src/memoize-async.unit.test.ts',
  'package/kv-store/memoize/src/memoize.unit.test.ts',
],);

/**
 Files whose one job is to pass on another package's exports by a path import.
 */
const relativeCrossPackageImportExceptions = new Set([
  'package/monorepo-task/core-exec/src/github-actions-step-fixture-fake-tools.ts',
  'package/monorepo-task/core-exec/src/github-actions-step-fixture-process.ts',
  'package/monorepo-task/core-exec/src/github-actions-step-fixture-types.ts',
  'package/monorepo-task/core-exec/src/github-actions-step-fixture.ts',
  'package/monorepo-task/core-exec/src/github-actions-step-support.ts',
  'package/monorepo-task/core-exec/src/load-download-retry.ts',
  'package/monorepo-task/core-exec/src/orca-release-of-the-dev-tools-recipe.ts',
  'package/monorepo-task/core-exec/src/pants-task-invocation.ts',
  'package/monorepo-task/core-exec/src/recording-stand-in-programs-fixture.ts',
],);

/**
 Source file suffixes whose imports this scan reads.
 */
const sourceSuffixes = [
  '.ts',
  '.tsx',
  '.mts',
  '.cts',
  '.js',
  '.jsx',
  '.mjs',
  '.cjs',
] as const;

/**
 Result of one repository scan.
 */
type BuiltOutputImportScan = {
  /**
   Every cross-package workspace import site the scan read, so an empty scan is visible.
   */
  readonly crossPackageSiteCount: number;
  /**
   One `file:line specifier resolves to target` entry per built-output site.
   */
  readonly builtOutputSites: readonly string[];
};

/**
 The relative imports from one package's `src` into another package that no exception names.
 */
type RelativeCrossPackageImportScan = {
  /**
   Every relative import site in package `src` that leaves its package, so an empty scan is visible.
   */
  readonly leavingPackageSiteCount: number;
  /**
   One `file:line specifier target` entry per site no exception names.
   */
  readonly unexplainedSites: readonly string[];
};

/**
 Whether a JSON value is an object with named members.

 @param value - decoded JSON value

 @returns whether member lookup is safe on the value

 @example
 ```ts
 isRecord({ '.': './dist/index.mjs' }); // true
 ```
 */
function isRecord(value: unknown,): value is Readonly<Record<string, unknown>> {
  return ((typeof value) === 'object') && (value !== null);
}

/**
 Whether a tracked path is a deliberately incomplete fixture.

 @param path - repository-relative path

 @returns whether the file sits in a fixture tree

 @example
 ```ts
 isFixturePath('package/rolldown-plugin/import-attributes/src/fixture/entry-external.ts'); // true
 ```
 */
function isFixturePath(path: string,): boolean {
  return path.startsWith('package/test-fixture/',)
    || path.split('/',)
      .some(function isFixtureSegment(segment,) {
        return (segment === 'fixture') || (segment === 'fixtures');
      },);
}

/**
 Every string leaf an export-map value can resolve to.

 @param value - one export map value

 @returns target paths in every condition branch

 @example
 ```ts
 exportTargetsOf({ default: './dist/final/node/index.mjs' });
 ```
 */
function exportTargetsOf(value: unknown,): readonly string[] {
  if ((typeof value) === 'string')
    return [value,];
  if (Array.isArray(value,)) {
    return value.flatMap(function targetsOfEntry(entry,) {
      return exportTargetsOf(entry,);
    },);
  }
  if (isRecord(value,)) {
    return Object.values(value,)
      .flatMap(function targetsOfEntry(entry,) {
        return exportTargetsOf(entry,);
      },);
  }
  return [];
}

/**
 Resolve a package specifier to the export-map targets its manifest names.

 @param manifest - manifest of the package the specifier names

 @param specifier - full specifier as written in source

 @param packageName - package name part of the specifier

 @returns target path strings the export map or main entries name, empty when unresolvable

 @example
 ```ts
 targetsForSpecifier({ manifest, specifier: '@scope/pkg', packageName: '@scope/pkg' });
 ```
 */
function targetsForSpecifier({
  manifest,
  specifier,
  packageName,
}: {
  readonly manifest: PackageManifest;
  readonly specifier: string;
  readonly packageName: string;
},): readonly string[] {
  /** Subpath after the package name, such as `/ts` or empty. */
  const subpath = specifier.slice(packageName.length,);
  /** Export map key the subpath addresses, such as `.` or `./ts`. */
  const exportKey = subpath === ''
    ? '.'
    : `.${subpath}`;
  /** Export field exactly as the manifest writes it. */
  const exportField = manifest.exports;
  if ((typeof exportField) === 'string')
    return exportKey === '.' ? [exportField,] : [];
  if (isRecord(exportField,)) {
    if (exportKey in exportField)
      return exportTargetsOf(exportField[exportKey],);
    for (const [pattern, value,] of Object.entries(exportField,)) {
      /** Offset of the wildcard in an export pattern, absent when it has none. */
      const star = pattern.indexOf('*',);
      if (star === (-1))
        continue;
      /** Literal part of the pattern before its wildcard. */
      const prefix = pattern.slice(0, star,);
      /** Literal part of the pattern after its wildcard. */
      const suffix = pattern.slice(star + 1,);
      if ((!exportKey.startsWith(prefix,)) || (!exportKey.endsWith(suffix,)))
        continue;
      return exportTargetsOf(value,);
    }
  }
  if (exportKey !== '.')
    return [];
  /** Main and module entries a bare specifier can resolve to. */
  const entries = [manifest.main, manifest.module,]
    .filter(function isEntry(entry,): entry is string {
      return entry !== undefined;
    },);
  return entries;
}

/**
 Whether an export-map target is built output under `dist/`.

 @param target - target path as the manifest writes it

 @returns whether the path names a file under `dist/`

 @example
 ```ts
 isBuiltOutputTarget('./dist/final/node/index.mjs'); // true
 ```
 */
function isBuiltOutputTarget(target: string,): boolean {
  /** Target path without a leading `./`. */
  const withoutDotSlash = target.startsWith('./',)
    ? target.slice(2,)
    : target;
  return (withoutDotSlash === 'dist')
    || withoutDotSlash.startsWith('dist/',)
    || withoutDotSlash.includes('/dist/',);
}

/**
 Find every tracked cross-package workspace import that resolves to built output.

 @returns cross-package site count and built-output sites

 @example
 ```ts
 await builtOutputImports();
 ```
 */
async function builtOutputImports(): Promise<BuiltOutputImportScan> {
  /** Built-output import entries gathered so far. */
  const builtOutputSites: string[] = [];
  /** Number of cross-package sites the scan has read, so an empty scan is visible. */
  const siteCounter = { count: 0, };
  /** Every manifest and the files it owns. */
  const fileSets = await trackedPackageFileSets({ repositoryRoot, },);
  /** Manifest of each named workspace package. */
  const manifestsByName = new Map<string, PackageManifest>();
  for (const { manifest, } of fileSets) {
    if (manifest.name !== undefined)
      manifestsByName.set(manifest.name, manifest,);
  }
  for (const { directory, manifest, files, } of fileSets) {
    if (directory.startsWith('package/test-fixture/',))
      continue;
    if (builtArtifactSidecarDirectories.has(directory,))
      continue;
    /**
     Text of each tracked source file this package owns.
     */
    // oxlint-disable-next-line eslint/no-await-in-loop -- each file of one package is read in parallel inside the outer package loop.
    const sources = await Promise.all(files.filter(function isSourceFile(file,) {
      if (isFixturePath(file,) || builtArtifactSiblingTestFiles.has(file,))
        return false;
      return sourceSuffixes.some(function matchesSuffix(suffix,) {
        return file.endsWith(suffix,);
      },);
    },)
      .map(async function sourceOf(file,) {
        return {
          file,
          /** Text of the tracked source file. */
          sourceText: await readFile(
            `${repositoryRoot}/${file}`,
            'utf8',
          ),
        };
      },),);
    for (const { file, sourceText, } of sources) {
      for (const { specifier, line, } of importedSpecifiers({ sourceText, },)) {
        /** Package the specifier names, absent for a relative or builtin specifier. */
        const { packageName, } = packageNameOfSpecifier({ specifier, },);
        if ((packageName === undefined) || (!packageName.startsWith(workspacePackagePrefix,)))
          continue;
        if (packageName === manifest.name)
          continue;
        siteCounter.count += 1;
        /** Manifest of the sibling package the specifier names. */
        const targetManifest = manifestsByName.get(packageName,);
        if (targetManifest === undefined)
          continue;
        /** Targets the sibling's export map names for this specifier. */
        const targets = targetsForSpecifier({
          manifest: targetManifest,
          specifier,
          packageName,
        },);
        for (const target of targets) {
          if (!isBuiltOutputTarget(target,))
            continue;
          builtOutputSites.push(`${file}:${String(line,)} ${specifier} resolves to ${target}`,);
          break;
        }
      }
    }
  }
  return {
    crossPackageSiteCount: siteCounter.count,
    builtOutputSites,
  };
}

/**
 Whether a file sits in a package's source folder.

 @param path - repository-relative path

 @returns whether the path lies under a `src` folder of a package

 @example
 ```ts
 isPackageSourceFile('package/a/core/src/index.ts'); // true
 ```
 */
function isPackageSourceFile(path: string,): boolean {
  return path.split('/',)
    .includes('src',);
}

/**
 Find every relative import in a package's `src` that resolves into another package, except the files that pass
 helpers on.

 @returns the site count and the unexplained sites

 @example
 ```ts
 await relativeCrossPackageImports();
 ```
 */
async function relativeCrossPackageImports(): Promise<RelativeCrossPackageImportScan> {
  /**
   Unexplained import entries gathered so far.
   */
  const unexplainedSites: string[] = [];
  /**
   Number of relative imports that leave their package, so an empty scan is visible.
   */
  const siteCounter = { count: 0, };
  /**
   Every manifest and the files it owns.
   */
  const fileSets = await trackedPackageFileSets({ repositoryRoot, },);
  /**
   Every package folder, longest first, so a package nested below another one is found by its own folder.
   */
  const packageFolders = fileSets.map(function folderOf(set,) {
    return set.directory;
  },)
    .toSorted(function longestFirst(left, right,) {
      return right.length - left.length;
    },);
  for (const { directory, files, } of fileSets) {
    if (directory.startsWith('package/test-fixture/',))
      continue;
    if (builtArtifactSidecarDirectories.has(directory,))
      continue;
    // oxlint-disable-next-line eslint/no-await-in-loop -- each file of one package is read in parallel inside the outer package loop.
    const sources = await Promise.all(files.filter(function isSourceFile(file,) {
      if (isFixturePath(file,))
        return false;
      return isPackageSourceFile(file,)
        && sourceSuffixes.some(function matchesSuffix(suffix,) {
          return file.endsWith(suffix,);
        },);
    },)
      .map(async function sourceOf(file,) {
        return {
          file,
          /** Text of the tracked source file. */
          sourceText: await readFile(
            `${repositoryRoot}/${file}`,
            'utf8',
          ),
        };
      },),);
    for (const { file, sourceText, } of sources) {
      for (const { specifier, line, } of importedSpecifiers({ sourceText, },)) {
        if (!specifier.startsWith('.',))
          continue;
        /**
         The repository-relative path the specifier names.
         */
        const target = posix.normalize(posix.join(
          posix.dirname(file,),
          specifier,
        ),);
        /**
         The folder of the package holding the target, empty when none does.
         */
        const targetFolder = packageFolders.find(function holds(folder: string,): boolean {
          return (target === folder) || target.startsWith(`${folder}/`,);
        },)
          ?? '';
        if ((targetFolder === '') || (targetFolder === directory))
          continue;
        siteCounter.count += 1;
        if (relativeCrossPackageImportExceptions.has(file,))
          continue;
        unexplainedSites.push(`${file}:${String(line,)} ${specifier} reaches ${target}`,);
      }
    }
  }
  return {
    leavingPackageSiteCount: siteCounter.count,
    unexplainedSites,
  };
}

//endregion

//region Tests

await describe({
  name: '',
  children: [
    describe({
      name: 'workspace import specifiers',
      children: [
        it({
          name: 'resolve cross-package imports to source rather than built output',
          fn: async () => {
            /** Result of scanning the repository's tracked sources. */
            const scan = await builtOutputImports();
            expect(scan.crossPackageSiteCount,)
              .toBeGreaterThan(0,);
            expect(scan.builtOutputSites,)
              .toEqual([],);
          },
        },),
        it({
          name: 'allow a relative import into another package only in the file that passes helpers on',
          fn: async () => {
            /** Result of scanning the repository's package sources. */
            const scan = await relativeCrossPackageImports();
            expect(scan.leavingPackageSiteCount,)
              .toBeGreaterThan(0,);
            expect(scan.unexplainedSites,)
              .toEqual([],);
          },
        },),
      ],
    },),
  ],
},);

//endregion
