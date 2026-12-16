/**
 Holds every package whose unit tests read its own built copy to a task that builds before the tests run.

 A unit test imports its subject from the package's built output or its own package name, or spawns a path into that
 output (issues 1658 and 6637). The shared `test:unit` template builds nothing, and a child task that extends it cannot
 prepend a build to the inherited `run`; the ordering is declared as `depends` on the task that runs the unit files, and
 `package/config/pnpr` is the model. A package whose tests read only its sources (and a package with no build task)
 needs no build and is not held to this.

 Two controls keep the scan honest: it must find the model and the packages issue 6637 names, and it must stay silent
 about a package that ships its source.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  namesBuildTask,
  scanPackages,
  type PackageScan,
} from './package-unit-test-task-scan-fixture.ts';

//region The model, the named packages and the source-reading control

/**
 The model package the issue cites and the scan must find as a reader.
 */
const MODEL_DIST_READER = 'package/config/pnpr';

/**
 Packages issue 6637 names, which the scan must find as readers.
 */
const ISSUE_DIST_READERS = ['package/toml-edit/core', 'package/logger/core',] as const;

/**
 A package that builds font binaries while its unit tests read its shipped source; the scan must stay silent about it.
 */
const SOURCE_READING_PACKAGE = 'package/typeface/aquaticat';

/**
 One line naming a package that reads its own build without declaring a build dependency.

 @param scan - the offending package

 @returns a line naming the package, its task and its first reader file

 @example
 ```ts
 const line = offenderLineOf(scan);
 ```
 */
function offenderLineOf(scan: PackageScan,): string {
  return `${scan.path} (${String(scan.readerFiles.length,)} reader files, first ${scan.readerFiles[0] ?? scan.path}): `
    + `${scan.unitTask ?? 'no unit test task'} depends on nothing naming build`;
}

/**
 One line naming a package's build-reading unit tests.

 @param scan - the package whose build is read

 @returns a line naming the package, its task and its first reader file

 @example
 ```ts
 const line = readerLineOf(scan);
 ```
 */
function readerLineOf(scan: PackageScan,): string {
  return `${scan.path} (${String(scan.readerFiles.length,)} reader files, first ${scan.readerFiles[0] ?? scan.path})`;
}

//endregion

//region The scan and its checks

const scans = await scanPackages();
const buildPackages = scans.filter(function hasBuild(scan,) {
  return scan.hasBuildTask;
},);
const readerPackages = buildPackages.filter(function readsBuild(scan,) {
  return scan.readerFiles.length > 0;
},);
const offenders = readerPackages.filter(function lacksBuild(scan,) {
  return !scan.dependencies.some(namesBuildTask,);
},);
const offenderLines = offenders.map(offenderLineOf,);
const readerPaths = readerPackages.map(function pathOf(scan,) {
  return scan.path;
},);
const sourceReadingPaths = buildPackages.filter(function readsOnlySource(scan,) {
  return scan.readerFiles.length === 0;
},).map(function pathOf(scan,) {
  return scan.path;
},);

await describe({
  name: 'package unit tests that read the built copy',
  children: [
    it({
      name: 'every package whose unit tests reach its own build declares a build dependency on the task that runs them',
      fn: () => {
        expect(offenderLines,).toEqual([],);
      },
    },),
    it({
      name: `the scan finds the model package ${MODEL_DIST_READER}`,
      fn: () => {
        expect(readerPaths,).toContain(MODEL_DIST_READER,);
      },
    },),
    it({
      name: 'the scan finds both packages issue 6637 names',
      fn: () => {
        for (const packagePath of ISSUE_DIST_READERS) {
          expect(readerPaths,).toContain(packagePath,);
        }
      },
    },),
    it({
      name: `the scan stays silent about ${SOURCE_READING_PACKAGE}, whose unit tests read the source it ships`,
      fn: () => {
        expect(sourceReadingPaths,).toContain(SOURCE_READING_PACKAGE,);
      },
    },),
    it({
      name: 'the scan reports the reader files of each package it finds',
      fn: () => {
        for (const scan of readerPackages) {
          expect(readerLineOf(scan,),).toContain(scan.path,);
        }
      },
    },),
  ],
},);
