/**
 Every package declares the modules its tracked source imports.

 The workspace links packages with pnpm's isolated node linker and `hoist: false`,
 so an undeclared module resolves only by walking up past the package's own
 `node_modules` to the repository root or an enclosing package. That works while
 an ancestor happens to declare it and breaks when the root manifest changes or
 the package is consumed standalone.

 Lint fixture packages under `package/test-fixture/` and files under a `fixture`
 folder are deliberately incomplete samples and are left out. A test module's
 import of its own package name is the export-map self-reference the test-import
 rule requires, and a type-only import of a package whose `@types/` declarations
 the manifest declares is satisfied by those declarations.

 @module
 */

import { readFile, } from 'node:fs/promises';
import { builtinModules, } from 'node:module';
import { fileURLToPath, } from 'node:url';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  atTypesNameOfPackage,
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
 Module names Node provides without a package.
 */
const builtinPackageNames = new Set(builtinModules,);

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
 Fields that declare a package this package may import.
 */
const dependencyFields = [
  'dependencies',
  'devDependencies',
  'peerDependencies',
  'optionalDependencies',
] as const;

/**
 Result of one repository scan.
 */
type DeclaredImportScan = {
  /**
   Every import specifier site the scan read, as a count, so an empty scan is visible.
   */
  readonly importedSiteCount: number;
  /**
   One `file:line specifier says packageName` entry per undeclared import.
   */
  readonly undeclared: readonly string[];
};

/**
 Whether a tracked path is a deliberately incomplete fixture.

 @param path - repository-relative path

 @returns whether the file sits in a fixture tree

 @example
 ```ts
 isFixturePath('package/test-fixture/oxlint-stylistic/src/valid/x.ts'); // true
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
 Every module name a manifest declares in a dependency field.

 @param manifest - manifest fields of one package

 @returns declared module names

 @example
 ```ts
 declaredPackageNamesOf({ dependencies: { chalk: 'catalog:' } }).has('chalk'); // true
 ```
 */
function declaredPackageNamesOf(manifest: PackageManifest,): ReadonlySet<string> {
  /** Declared module names gathered so far. */
  const declared = new Set<string>();
  for (const field of dependencyFields) {
    for (const name of Object.keys(manifest[field],))
      declared.add(name,);
  }
  return declared;
}

/**
 Find every tracked source import whose package the importing manifest never declares.

 @returns site count and undeclared imports

 @example
 ```ts
 await undeclaredImports();
 ```
 */
async function undeclaredImports(): Promise<DeclaredImportScan> {
  /** Undeclared import entries gathered so far. */
  const undeclared: string[] = [];
  /** Number of import sites the scan has read, so an empty scan is visible. */
  const siteCounter = { count: 0, };
  for (const { directory, manifest, files, } of await trackedPackageFileSets({ repositoryRoot, },)) {
    if (directory.startsWith('package/test-fixture/',))
      continue;
    /** Module names this package declares. */
    const declared = declaredPackageNamesOf(manifest,);
    /**
     Text of each tracked source file this package owns.
     */
    // oxlint-disable-next-line eslint/no-await-in-loop -- each file of one package is read in parallel inside the outer package loop.
    const sources = await Promise.all(files.filter(function isSourceFile(file,) {
      if (isFixturePath(file,))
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
      for (const { specifier, line, typeOnly, } of importedSpecifiers({ sourceText, },)) {
        /** Package the specifier names, absent for a relative or builtin specifier. */
        const { packageName, } = packageNameOfSpecifier({ specifier, },);
        if (packageName === undefined)
          continue;
        if (builtinPackageNames.has(packageName,))
          continue;
        siteCounter.count += 1;
        if (packageName === manifest.name)
          continue;
        if (declared.has(packageName,))
          continue;
        if (typeOnly && declared.has(atTypesNameOfPackage({ packageName, },),))
          continue;
        undeclared.push(`${file}:${String(line,)} ${specifier} says ${packageName}`,);
      }
    }
  }
  return {
    importedSiteCount: siteCounter.count,
    undeclared,
  };
}

//endregion

//region Tests

await describe({
  name: '',
  children: [
    describe({
      name: 'workspace package manifests',
      children: [
        it({
          name: 'declare every package their tracked source imports',
          fn: async () => {
            /** Result of scanning the repository's tracked sources. */
            const scan = await undeclaredImports();
            expect(scan.importedSiteCount,)
              .toBeGreaterThan(0,);
            expect(scan.undeclared,)
              .toEqual([],);
          },
        },),
        it({
          name: 'read no module specifier out of a regular expression literal',
          fn: async () => {
            const sourceText = [
              "const pattern = /['\"]import['\"]/u;",
              "const quoted = /a'b/",
              "import { x, } from '@scope/pkg';",
            ].join('\n',);
            expect(importedSpecifiers({ sourceText, },),).toEqual([
              { specifier: '@scope/pkg', line: 3, typeOnly: false, },
            ],);
          },
        },),
        it({
          name: 'tell an import of types from a default import that is named type',
          fn: async () => {
            /**
             One import each, with whether Node leaves it out when it runs the source.
             */
            const cases: readonly (readonly [string, boolean])[] = [
              ["import type { A, } from './a.ts';", true,],
              ["import type A from './a.ts';", true,],
              ["export type { A, } from './a.ts';", true,],
              ["export type * from './a.ts';", true,],
              ["import { type A, } from './a.ts';", false,],
              ["import type from './a.ts';", false,],
              ["import type, { a, } from './a.ts';", false,],
            ];
            for (const [sourceText, typeOnly,] of cases) {
              expect({ sourceText, found: importedSpecifiers({ sourceText, },), },).toStrictEqual({
                sourceText,
                found: [{ specifier: './a.ts', line: 1, typeOnly, },],
              },);
            }
          },
        },),
      ],
    },),
  ],
},);

//endregion
