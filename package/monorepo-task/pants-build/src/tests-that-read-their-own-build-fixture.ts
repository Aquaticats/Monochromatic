/**
 Finds every package whose unit tests read a file of its own build without a step of its `test.unit` task writing it
 first, one sentence for each package, naming the package, the test file and the line to add.

 A test reads its package's build through a relative `dist/` path, or through an import of its own package name whose
 manifest export points into `dist/`. A task builds it first when any step it runs writes a glob that takes the read path
 in. A package that cannot run its full `build` target before its tests says why in
 {@link PACKAGES_THAT_CANNOT_BUILD_FIRST}.

 @module
 */

import { existsSync, } from 'node:fs';
import { readFile, } from 'node:fs/promises';
import {
  join,
  posix,
} from 'node:path';

import type { PantsTarget, } from './pants-build-file-targets-fixture.ts';
import type { Checkout, } from './what-each-pants-target-writes-and-runs-fixture.ts';

//region Exceptions

/**
 A package whose tests read its own build but whose `test.unit` task builds it another way or not at all.
 */
export type PackageThatCannotBuildFirst = {
  /**
   The package folder, relative to the repository root.
   */
  readonly folder: string;
  /**
   Why the package does not run its whole `build` target before its tests.
   */
  readonly reason: string;
};

/**
 Packages whose unit tests read their own build but that cannot run their whole `build` target before those tests,
 because that target also does work the tests do not read; each runs its own `dist` build step before its tests, or
 has no unit tests at all.
 */
export const PACKAGES_THAT_CANNOT_BUILD_FIRST: readonly PackageThatCannotBuildFirst[] = [
  {
    folder: 'package/config/pnpr',
    reason: 'its build target also builds a container image with podman, which its unit tests do not read; test.unit '
      + 'runs :build.js',
  },
  {
    folder: 'package/ssg/aquati.cat',
    reason: 'its build target also renders the whole site, which its unit tests do not read; test.unit runs :build.js.node '
      + 'and :build.js.client',
  },
  {
    folder: 'package/intellij-plugin/islands-black',
    reason: 'its build target also packs the plugin jar, which its unit tests do not read; test.unit runs :build.js.node',
  },
  {
    folder: 'package/kwin/key-helper',
    reason: 'its build target also generates the packaging files, which its unit tests do not read; test.unit runs '
      + ':build.js.node',
  },
  {
    folder: 'package/test-fixture/oxlint-test-import',
    reason: 'its .test.ts files are lint-rule fixture inputs under case/, not unit tests run by a task, and the package '
      + 'has neither a build nor a test.unit target',
  },
];

//endregion Exceptions

//region Reading what a test reads

/**
 One file of a package's own build that one of its tests reads.
 */
export type OwnBuildRead = {
  /**
   The test file, relative to the repository root.
   */
  readonly testFile: string;
  /**
   The built file the test reads, relative to the repository root.
   */
  readonly builtPath: string;
};

/**
 Every string value a manifest export entry names, with wildcard leaves left as written.

 @param entry - an `exports` map value

 @returns the target strings
 */
function exportTargetsOf(entry: unknown,): readonly string[] {
  if (typeof entry === 'string') return [entry,];
  if ((entry === null) || (typeof entry !== 'object')) return [];
  return Object.values(entry,)
    .flatMap(function targetsOf(value,) {
      return exportTargetsOf(value,);
    },);
}

/**
 Whether a package's export for one specifier points into its built `dist` folder.

 @param exports - the manifest's `exports` map

 @param packageName - the package's manifest name

 @param specifier - the bare import specifier

 @returns the built path the specifier names, or undefined when it names no built file
 */
function builtPathOfImport({
  exports,
  packageName,
  specifier,
}: {
  readonly exports: Record<string, unknown>;
  readonly packageName: string;
  readonly specifier: string;
}): string | undefined {
  if ((specifier !== packageName) && (!specifier.startsWith(`${packageName}/`,))) return undefined;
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
  if (entry === undefined) return undefined;
  /**
   Built target string, when the entry names one.
   */
  const target = exportTargetsOf(entry,)
    .find(function isBuilt(candidate,) {
      return candidate.includes('/dist/',);
    },);
  if (target === undefined) return undefined;
  if ((wildcard === undefined) || (!target.includes('*',))) return target;
  return target.replace(
    '*',
    subpath.slice(wildcard.length - '*'.length,),
  );
}

/**
 Reads the manifest name, exports and own built files one test file reads.

 @param root - checkout's folder

 @param testFile - test file, relative to the repository root

 @returns the built paths it reads, empty for a file outside a package or reading no built file
 */
async function readsOfTestFile({
  root,
  testFile,
}: {
  readonly root: string;
  readonly testFile: string;
}): Promise<readonly OwnBuildRead[]> {
  /**
   Parts of the test file's repository-relative path.
   */
  const parts = testFile.split('/',);
  if ((parts.length < 4) || (parts[0] !== 'package') || (parts[2] === '')) return [];
  /**
   The package folder holding the test file.
   */
  const folder = parts.slice(
    0,
    3,
  )
    .join('/',);
  /**
   The test file's text.
   */
  const text = await readFile(join(
    root,
    testFile,
  ), 'utf8',);
  /**
   Reads found so far.
   */
  const reads = new Map<string, OwnBuildRead>();
  /**
   The package manifest, when the package has one.
   */
  const manifestPath = join(
    root,
    folder,
    'package.json',
  );
  /**
   The package manifest as read.
   */
  const manifest = existsSync(manifestPath,)
    ? JSON.parse(await readFile(
      manifestPath,
      'utf8',
    ),) as {
      readonly name?: string;
      readonly exports?: Record<string, unknown>;
    }
    : undefined;
  for (const match of text.matchAll(/(?:from\s+|import\s*\(\s*|import\s+)['"]([^'"]+)['"]/g,)) {
    /**
     The specifier imported.
     */
    const specifier = match[1] ?? '';
    /**
     The built path relative to the repository root.
     */
    let builtPath: string | undefined;
    if (specifier.startsWith('.',)) {
      /**
       The path resolved against the test file's folder.
       */
      const resolved = posix.normalize(posix.join(
        posix.dirname(testFile,),
        specifier,
      ),);
      if (resolved.startsWith(`${folder}/dist/`,)) builtPath = resolved;
    } else if ((manifest?.name !== undefined) && (manifest.exports !== undefined)) {
      /**
       The built path the manifest exports it to.
       */
      const target = builtPathOfImport({
        exports: manifest.exports,
        packageName: manifest.name,
        specifier,
      },);
      if (target !== undefined) {
        /**
         The exported built path relative to the repository root.
         */
        const exported = posix.normalize(posix.join(
          folder,
          target,
        ),);
        if (exported.startsWith(`${folder}/dist/`,)) builtPath = exported;
      }
    }
    if (builtPath === undefined) continue;
    reads.set(
      builtPath,
      {
        testFile,
        builtPath,
      },
    );
  }
  return [...reads.values(),];
}

/**
 Every built file the named tests read, grouped by package folder.

 @param root - checkout's folder

 @param testFiles - test files, relative to the repository root

 @returns the built files read by each package
 */
export async function ownBuildReadsOf({
  root,
  testFiles,
}: {
  readonly root: string;
  readonly testFiles: readonly string[];
}): Promise<ReadonlyMap<string, readonly OwnBuildRead[]>> {
  /**
   Reads by package folder.
   */
  const byPackage = new Map<string, OwnBuildRead[]>();
  const perFile = await Promise.all(testFiles.map(async function readsOf(file,) {
    return await readsOfTestFile({
      root,
      testFile: file,
    },);
  },),);
  for (const read of perFile.flat()) {
    /**
     The package folder the read belongs to.
     */
    const folder = read.builtPath.split('/',)
      .slice(
        0,
        3,
      )
      .join('/',);
    byPackage.set(
      folder,
      [
        ...(byPackage.get(folder,) ?? []),
        read,
      ],
    );
  }
  return byPackage;
}

//endregion Reading what a test reads

//region Findings

/**
 One line to add to a package's `BUILD` file for the build dependency its `test.unit` task lacks.
 */
function suggestedLineOf(targets: ReadonlyMap<string, PantsTarget>, folder: string,): string {
  if (targets.has(`${folder}:build`,)) return 'add ":build", to its execution_dependencies';
  if (targets.has(`${folder}:build.js`,)) return 'add ":build.js", to its execution_dependencies';
  return 'add ":build", to its execution_dependencies';
}

/**
 Every package whose unit tests read its own build without its `test.unit` task writing that file first.

 @param checkout - checkout's targets with what each runs and writes

 @param root - checkout's folder

 @param testFiles - test files, relative to the repository root

 @param exceptions - packages that cannot run their whole build target before their tests, each with its reason

 @returns one sentence for each package, naming the package, the test file and the line to add

 @example
 ```ts
 await testsWhoseTaskDoesNotBuildThem({ checkout, root: process.cwd(), testFiles: [], exceptions: [] }); // []
 ```
 */
export async function testsWhoseTaskDoesNotBuildThem({
  checkout,
  root,
  testFiles,
  exceptions = PACKAGES_THAT_CANNOT_BUILD_FIRST,
}: {
  readonly checkout: Checkout;
  readonly root: string;
  readonly testFiles: readonly string[];
  readonly exceptions?: readonly PackageThatCannotBuildFirst[];
}): Promise<readonly string[]> {
  /**
   Reads by package folder.
   */
  const reads = await ownBuildReadsOf({
    root,
    testFiles,
  },);
  /**
   Folders whose tests are excused.
   */
  const excused = new Set(exceptions.map(function folderOf(entry,) {
    return entry.folder;
  },),);
  /**
   Findings, one for each excused-less package with a read its task does not write.
   */
  const findings: string[] = [];
  for (const [folder, ownReads] of [...reads.entries(),].toSorted(function byFolder([one,], [another,],) {
    return one.localeCompare(another,);
  },)) {
    if (excused.has(folder,)) continue;
    /**
     The package's unit test task.
     */
    const task = checkout.targets.get(`${folder}:test.unit`,);
    if (task === undefined) {
      /**
       The first read found.
       */
      const read = ownReads[0];
      if (read === undefined) continue;
      findings.push(`${folder} has no test.unit task, so ${read.testFile} reads ${read.builtPath} without a build; `
        + suggestedLineOf(
          checkout.targets,
          folder,
        ),);
      continue;
    }
    /**
     Every glob a step of the task writes.
     */
    const written = new Set((checkout.run.get(task.address,)
      ?? [])
      .flatMap(function writing(step,) {
        return checkout.written.get(step.address,)
          ?? [];
      },),);
    /**
     The first read no step writes.
     */
    const missing = ownReads.find(function notWritten(read,) {
      return ![...written,].some(function holds(glob,) {
        return posix.matchesGlob(
          read.builtPath,
          glob,
        );
      },);
    },);
    if (missing === undefined) continue;
    findings.push(`${task.address} does not build ${missing.builtPath} read by ${missing.testFile}; `
      + suggestedLineOf(
        checkout.targets,
        folder,
      ),);
  }
  return findings;
}

//endregion Findings
