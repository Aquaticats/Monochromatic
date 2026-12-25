/**
 Finds every package whose unit tests read a file of its own build without a step of its `test.unit` task writing it
 first, one sentence for each package, naming the package, the test file and the line to add.

 A test reads its package's build through a relative `dist/` path, or through an import of its own package name whose
 manifest export points into `dist/`. A task builds it first when any step it runs writes a glob that takes the read path
 in. A package that cannot run its full `build` target before its tests says why in
 {@link PACKAGES_THAT_CANNOT_BUILD_FIRST}.

 @module
 */

import { readFile, } from 'node:fs/promises';
import {
  join,
  posix,
} from 'node:path';

import { importedSpecifiersIn, } from './import-specifiers-in-a-test-file.ts';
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
 Number of leading path segments that name one package folder, as in `package/<category>/<name>`.
 */
const PACKAGE_FOLDER_SEGMENTS = 3;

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
  const manifestPath = join(root, folder, 'package.json',);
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
  const { name, exports: exportsField, } = parsed;
  if (((typeof name) !== 'string') || !isRecord(exportsField,)) return [];
  return [{ name, exports: exportsField, },];
}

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
  const packageManifest = manifest[0];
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
 Package folder of a repository-relative path, as in `package/<category>/<name>`.

 @param path - repository-relative path under `package/`

 @returns package folder
 */
function packageFolderOf(path: string,): string {
  /**
   Parts of the path.
   */
  const parts = path.split('/',);
  return parts.slice(
    0,
    PACKAGE_FOLDER_SEGMENTS,
  )
    .join('/',);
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
  if (
    (parts.length <= PACKAGE_FOLDER_SEGMENTS)
      || (parts[0] !== 'package')
      || (parts[2] === '')
  ) return [];
  /**
   The package folder holding the test file.
   */
  const folder = parts.slice(
    0,
    PACKAGE_FOLDER_SEGMENTS,
  )
    .join('/',);
  /**
   The test file's text.
   */
  const text = await readFile(
    join(
      root,
      testFile,
    ),
    'utf8',
  );
  /**
   Reads found so far.
   */
  const reads = new Map<string, OwnBuildRead>();
  /**
   The package manifest, when the package has one.
   */
  const manifest = await packageManifestOf({
    root,
    folder,
  },);
  for (const specifier of importedSpecifiersIn(text,)) {
    for (const builtPath of ownBuiltPathsOfSpecifier({
      folder,
      manifest,
      specifier,
      testFile,
    },)) {
      reads.set(builtPath, { testFile, builtPath, },);
    }
  }
  return [...reads.values(),];
}

/**
 Every built file the named tests read, grouped by package folder.

 @param root - checkout's folder

 @param testFiles - test files, relative to the repository root

 @returns the built files read by each package

 @example
 ```ts
 const readsByPackage = await ownBuildReadsOf({ root, testFiles: [], });
 ```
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
  /**
   Reads of each test file, in the order the files were named.
   */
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
    const folder = packageFolderOf(read.builtPath,);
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

 @param targets - every target of the checkout

 @param folder - package folder whose task lacks the dependency

 @returns the line to add
 */
function suggestedLineOf({
  targets,
  folder,
}: {
  readonly targets: ReadonlyMap<string, PantsTarget>;
  readonly folder: string;
},): string {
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
   Package folders with reads, in folder order.
   */
  const folders = [...reads.keys(),]
    .toSorted(function byFolder(one: string, another: string,) {
      return one.localeCompare(another,);
    },);
  /**
   Findings, one for each excused-less package with a read its task does not write.
   */
  const findings: string[] = [];
  for (const folder of folders) {
    /**
     Reads of the package's tests.
     */
    const ownReads = reads.get(folder,);
    if ((ownReads === undefined) || excused.has(folder,)) continue;
    /**
     The package's unit test task.
     */
    const task = checkout.targets.get(`${folder}:test.unit`,);
    if (task === undefined) {
      /**
       The first read found.
       */
      const [read,] = ownReads;
      if (read === undefined) continue;
      /**
       The line to add to the package's `BUILD` file.
       */
      const line = suggestedLineOf({
        targets: checkout.targets,
        folder,
      },);
      findings.push(`${folder} has no test.unit task, so ${read.testFile} reads ${read.builtPath} without a build; ${line}`,);
      continue;
    }
    /**
     Steps the task runs.
     */
    const steps = checkout.run.get(task.address,)
      ?? [];
    /**
     Every glob a step of the task writes.
     */
    const written = new Set(steps.flatMap(function writing(step,) {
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
    /**
     The line to add to the package's `BUILD` file.
     */
    const line = suggestedLineOf({
      targets: checkout.targets,
      folder,
    },);
    findings.push(`${task.address} does not build ${missing.builtPath} read by ${missing.testFile}; ${line}`,);
  }
  return findings;
}

//endregion Findings
