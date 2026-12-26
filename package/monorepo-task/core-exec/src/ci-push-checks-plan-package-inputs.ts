/**
 What the checks that decide package by package read of a run beside its manifests: the packages and crates that can be
 tested, a reader of one file at one commit, and the checks a manual run names.

 @module
 */

import { readFile, } from 'node:fs/promises';
import { join, } from 'node:path';

import { ANDROID_APP_TASKS, } from './ci-push-checks-android-app-tasks.ts';
import { isPlaywrightTestPath, } from './ci-push-checks-browser-tests-kinds.ts';
import {
  browserSuitesOf,
  HARNESS_PAGE_PATH,
  HARNESS_ROUTES_PATH,
} from './ci-push-checks-browser-tests-suite-needs.ts';
import { CHECK_CATALOGUE, } from './ci-push-checks-catalogue.ts';
import { CONTAINER_TEST_EXEMPTIONS, } from './ci-push-checks-container-tests.data.ts';
import {
  testableContainerTasksOf,
  type TestableContainerTasks,
} from './ci-push-checks-container-tests-targets.ts';
import { FUZZ_TASK_EXEMPTIONS, } from './ci-push-checks-fuzz.data.ts';
import {
  testableFuzzTasksOf,
  type TestableFuzzTasks,
} from './ci-push-checks-fuzz-targets.ts';
import {
  fileTextOf,
  fileTextsOf,
} from './ci-push-checks-git-file-texts.ts';
import { checkoutDiffersUnder, treePathsOf, } from './ci-push-checks-git.ts';
import { importGraphOfCommit, type ImportGraph, } from './ci-push-checks-package-tests-import-graph.ts';
import { programStartsOf, } from './ci-push-checks-package-tests-import-selection.ts';
import {
  cargoFoldersOf,
  packageFilesOf,
} from './ci-push-checks-manifest-reads.ts';
import {
  manifestGraphOf,
  type ManifestFile,
} from './ci-push-checks-manifests.ts';
import {
  PACKAGE_TESTS_CHECK_ID,
  type CommitTextReader,
} from './ci-push-checks-package-tests-check.ts';
import type { JobFilesReader, } from './ci-push-checks-job-files-as-shared-inputs.ts';
import { jobFilesReadersOf, } from './ci-push-checks-job-files-of-the-other-checks.ts';
import { jobFilesOf, } from './ci-push-checks-package-tests-job-files.ts';
import { rootImpactReadersOf, } from './ci-push-checks-root-build-reading-of-each-check.ts';
import type { RootBuildImpactReader, } from './ci-push-checks-what-a-root-build-change-reaches.ts';
import {
  testedPackagesOf,
  type TestablePackages,
} from './ci-push-checks-package-tests-targets.ts';
import { folderOfPath, } from './ci-push-checks-paths.ts';
import { listedFoldersOf, } from './ci-push-checks-per-package-shards.ts';
import { PACKAGE_TSCONFIG_NAME, } from './ci-push-checks-package-type-checks.ts';
import { declaresOxlintTask, } from './ci-push-checks-oxlint-program.ts';
import { CRATE_TEST_EXEMPTIONS, } from './ci-push-checks-rust-tests-exemptions.data.ts';
import {
  testedCratesOf,
  type TestableCrates,
} from './ci-push-checks-rust-tests-targets.ts';
import { PACKAGE_TEST_EXEMPTIONS, } from './ci-push-checks-tested-package-exemptions.data.ts';
import type {
  ProgramRunner,
  PushCheck,
} from './ci-push-checks-types.ts';

/**
 The file that declares a package's tasks.
 */
const BUILD_FILE_NAME = 'BUILD';

/**
 The number of source paths one `git cat-file --batch` read carries. The repository's source files average about 8 KB,
 so a batch is about 16 MB and stays under the 64 MB the runner holds.
 */
const SOURCE_PATHS_PER_BATCH = 2000;

/**
 Whether one tracked path is a package's own `BUILD` file, which declares its tasks, or its own `tsconfig.json`, which
 says what its type check reads.

 @param path - repository-relative path

 @returns whether it is one of the two files of a `package/<category>/<name>` folder

 @example
 ```ts
 isPackageTaskFile('package/logger/core/BUILD'); // true
 ```
 */
function isPackageTaskFile(path: string,): boolean {
  /**
   The package folder the path sits in.
   */
  const folder = folderOfPath(path,);
  return folder.present
    && ((path === `${folder.value}/${BUILD_FILE_NAME}`) || (path === `${folder.value}/${PACKAGE_TSCONFIG_NAME}`));
}

/**
 Whether one tracked path is a browser or end-to-end test file of a `package/<category>/<name>` folder, whose text says
 what its suite loads.

 @param path - repository-relative path

 @returns whether it is one

 @example
 ```ts
 isSuiteTestFile('package/wc/app/src/page.browser.test.ts'); // true
 ```
 */
function isSuiteTestFile(path: string,): boolean {
  return isPlaywrightTestPath(path,)
    && folderOfPath(path,)
      .present;
}

/**
 The task one catalogue check runs, or none for a check whose job runs its own steps.

 @param check - one check of the catalogue

 @returns its task, when it names one

 @example
 ```ts
 tasksOfCheck(check); // ['//package/logger/core:build']
 ```
 */
function tasksOfCheck(check: PushCheck,): readonly string[] {
  return check.task === undefined ? [] : [check.task,];
}

/**
/**
 The TypeScript type checks a job of the workflow runs among its own steps' `TASKS`, which the catalogue does not name,
 each with the check whose step runs it: the logger fuzz check and the toml-edit fuzz check. A publish to the private
 registry asks that check's record whether the type check passed.
 */
export const CHECK_OF_TYPE_CHECK_AMONG_OTHER_STEPS: ReadonlyMap<string, string> = new Map([
  [
    '//package/logger/core.fuzz:lint:types',
    'logger-fuzz',
  ],
  [
    '//package/toml-edit/core:lint:types',
    'toml-edit-fuzz',
  ],
  [
    '//package/toml-edit/core.conformance:lint:types',
    'toml-edit-fuzz',
  ],
  [
    '//package/toml-edit/core.fuzz:lint:types',
    'toml-edit-fuzz',
  ],
],);

/**
 The test tasks a job runs among its own steps, which the catalogue does not name: the logger and toml-edit fuzz checks
 and the host-evidence checks in the workflow, the Kotlin linter's publish workflow and the pnpr configuration drift
 check.
 */
const TEST_TASKS_RUN_AMONG_OTHER_STEPS: readonly string[] = [
  '//package/logger/core:test:burst-capacity',
  '//package/logger/core.fuzz:fuzz',
  '//package/logger/core.fuzz:fuzz:coverage',
  '//package/toml-edit/core.conformance:test:conformance',
  '//package/toml-edit/core.fuzz:fuzz:coverage',
  '//package/oxlint-plugin/prefer-readonly-parameter-type:test:external-consumer-host',
  '//package/test-harness/core-matrix:test',
  '//package/search-fetch/pi-plugin:verify:extension',
  '//package/linter/kotlin:verify:publication',
  '//package/config/pnpr:check:config',
];

/**
 The tasks other checks run, which the package tests check leaves to them: the ones the catalogue names, the ones other
 jobs' steps run, and the Android app's host checks, whose list is its own.
 */
export const OTHER_CHECKS_TASKS: readonly string[] = [
  ...CHECK_CATALOGUE.flatMap(tasksOfCheck,),
  ...CHECK_OF_TYPE_CHECK_AMONG_OTHER_STEPS.keys(),
  ...TEST_TASKS_RUN_AMONG_OTHER_STEPS,
  ...ANDROID_APP_TASKS.map(function taskOfHostCheck(hostCheck: { readonly task: string; },): string {
    return hostCheck.task;
  },),
];

/**
 What one run's package-by-package checks read beside its manifests.

 Every package's `BUILD` file, `tsconfig.json` and browser and end-to-end test files are read out of the commit under test, which is how
 the package tests, browser tests and Rust tests checks find what they can check without a list naming packages.

 @param manifests - every manifest the commit holds, whose `Cargo.toml` files name the crates

 @param commit - the commit under test

 @param runner - the program every read goes through

 @param namedChecks - the checks a manual run names, as the workflow's input gives them, or an empty text

 @param namedPackages - the package folders a manual run names, as the workflow's input gives them, or an empty text

 @returns the testable packages and crates, the browser suites, the file reader, the named checks and packages, the
   folders the Oxlint check lints, and a reader of the root `BUILD`'s changes for each check that reads it by content

 @example
 ```ts
 await packageInputsOf({ commit: head, runner, namedChecks: 'package-tests', manifests });
 ```
 */
export async function packageInputsOf({
  commit,
  runner,
  namedChecks,
  manifests,
  namedPackages = '',
}: {
  readonly commit: string;
  readonly runner: ProgramRunner;
  readonly namedChecks: string;
  readonly manifests: readonly ManifestFile[];
  readonly namedPackages?: string;
},): Promise<{
  readonly testablePackages: TestablePackages;
  readonly browserSuites: TestablePackages;
  readonly testableCrates: TestableCrates;
  readonly testableContainerTasks: TestableContainerTasks;
  readonly testableFuzzTasks: TestableFuzzTasks;
  readonly textAt: CommitTextReader;
  readonly namedChecks: readonly string[];
  readonly namedPackages: readonly string[];
  readonly lintedFolders: ReadonlySet<string>;
  readonly rootImpactReaders: ReadonlyMap<string, RootBuildImpactReader>;
  readonly jobFilesReaders: ReadonlyMap<string, JobFilesReader>;
}> {
  /**
   Every package's `BUILD` file, by its folder.
   */
  const buildFiles = new Map<string, string>();
  /**
   Every package's `tsconfig.json`, by its folder.
   */
  const tsconfigTexts = new Map<string, string>();
  /**
   Every browser and end-to-end test file's text, by its path.
   */
  const testTexts = new Map<string, string>();
  for (const read of await packageFilesOf({
    commit,
    runner,
    isWanted: function isRead(path: string,): boolean {
      return isPackageTaskFile(path,) || isSuiteTestFile(path,);
    },
  },)) {
    if (isSuiteTestFile(read.path,)) {
      testTexts.set(
        read.path,
        read.text,
      );
      continue;
    }
    /**
     Where the file's name begins.
     */
    const nameAt = read.path
      .lastIndexOf('/',);
    /**
     The map the file's text belongs in.
     */
    const texts = read.path
      .endsWith(`/${BUILD_FILE_NAME}`,)
      ? buildFiles
      : tsconfigTexts;
    texts.set(
      read.path
        .slice(
        0,
        nameAt,
        ),
      read.text,
    );
  }
  /**
   The root `BUILD` of the commit under test, which declares what tests read outside their packages, and the harness
   server's page and routes, which say what a browser suite's pages load.
   */
  const [rootBuildText = '', harnessPage = '', harnessRoutes = '',] = await Promise.all([
    BUILD_FILE_NAME,
    HARNESS_PAGE_PATH,
    HARNESS_ROUTES_PATH,
  ].map(async function textOfRootFile(path: string,): Promise<string> {
    /**
     The file as the commit holds it, empty when it holds none.
     */
    const read = await fileTextOf({
      runner,
      commit,
      path,
    },);
    return read.present ? read.value : '';
  },),);
  /**
   The `Cargo.toml` files, which make the crates' own dependency graph.
   */
  const cargoManifests = manifests.filter(function isCargoManifest(manifest: ManifestFile,): boolean {
    return manifest.path
      .endsWith('/Cargo.toml',);
  },);
  /**
   What the container tests check can run, which the package tests check leaves to it.
   */
  const containerTasks = testableContainerTasksOf({
    buildFiles,
    rootBuildText,
    otherChecksTasks: OTHER_CHECKS_TASKS,
    exemptions: CONTAINER_TEST_EXEMPTIONS,
  },);
  /**
   What the fuzz check can run, which the package tests check leaves to it.
   */
  const fuzzTasks = testableFuzzTasksOf({
    buildFiles,
    rootBuildText,
    otherChecksTasks: OTHER_CHECKS_TASKS,
    exemptions: FUZZ_TASK_EXEMPTIONS,
  },);
  /**
   What the package tests check can test.
   */
  const testable = testedPackagesOf({
    buildFiles,
    tsconfigTexts,
    rootBuildText,
    otherChecksTasks: OTHER_CHECKS_TASKS,
    exemptions: PACKAGE_TEST_EXEMPTIONS,
    containerTasks,
    fuzzTasks,
  },);
  /**
   Reads files of the commit under test.

   @param paths - the files

   @returns each file's text, leaving out what the commit does not hold

   @example
   ```ts
   await textsOf(['BUILD']);
   ```
   */
  async function textsOf(paths: readonly string[],): Promise<ReadonlyMap<string, string>> {
    return await fileTextsOf({
      runner,
      commit,
      paths,
    },);
  }
  /**
   The text of one folder's `BUILD` file, the root's under the empty folder.

   @param folder - the folder

   @returns the text, empty for a folder without one

   @example
   ```ts
   buildTextOf('package/a/b');
   ```
   */
  function buildTextOf(folder: string,): string {
    return folder === '' ? rootBuildText : buildFiles.get(folder,) ?? '';
  }
  /**
   Reads one file at one commit.

   @param commit - the commit

   @param path - the file

   @returns the file as that commit holds it, or an empty text when it holds no such file

   @example
   ```ts
   await textAt({ commit: head, path: 'BUILD' });
   ```
   */
  async function textAt({
    commit: at,
    path,
  }: {
    readonly commit: string;
    readonly path: string;
  },): Promise<string> {
    /**
     The file there, when there is one.
     */
    const text = await fileTextOf({
      runner,
      commit: at,
      path,
    },);
    return text.present ? text.value : '';
  }
  /**
   The folder of each workspace package by name, which the programs a job runs import some by.
   */
  const { folderOfName, } = manifestGraphOf(manifests,);
  /**
   The file import graph of one commit, read once per commit.
   */
  const importGraphs = new Map<string, Promise<ImportGraph>>();
  /**
   The file import graph of one commit, read from its own tree and blobs.

   @param at - the commit whose tree the graph follows

   @returns the graph

   @example
   ```ts
   await importGraphAt(head);
   ```
   */
  function importGraphAt(at: string,): Promise<ImportGraph> {
    /**
     The graph an earlier call read for this commit.
     */
    const held = importGraphs.get(at,);
    if (held !== undefined) return held;
    /**
     The graph this call reads.
     */
    const read = (async function readImportGraph(): Promise<ImportGraph> {
      /**
       Every path the commit's tree holds.
       */
      const paths = await treePathsOf({
        runner,
        commit: at,
      },);
      /**
       Whether the checkout differs from this commit under the package folder, which decides where texts are read.
       */
      const fromCommit = await checkoutDiffersUnder({
        runner,
        commit: at,
        folder: 'package/',
      },);
      return await importGraphOfCommit({
        paths,
        manifests,
        textsOf: async function textsOfCommit(sourcePaths: readonly string[],) {
          /**
           Each source file's text, by its path.
           */
          const texts = new Map<string, string>();
          if (!fromCommit) {
            /**
             Each file read from the checkout's disk in parallel.
             */
            const reads = await Promise.all(sourcePaths.map(async function readOne(path: string,) {
              try {
                return [path, await readFile(join(
                  process.cwd(),
                  path,
                ), 'utf8',),] as const;
              }
              catch (error) {
                // A file the checkout no longer holds is left out, which the graph marks unparseable.
                void String(error,);
                return undefined;
              }
            },),);
            for (const entry of reads) {
              if (entry !== undefined) texts.set(
                entry[0],
                entry[1],
              );
            }
            return texts;
          }
          for (let start = 0; start < sourcePaths.length; start += SOURCE_PATHS_PER_BATCH) {
            /**
             This batch's texts from the commit's own blobs.
             */
            const batch = await fileTextsOf({
              runner,
              commit: at,
              paths: sourcePaths.slice(
                start,
                start + SOURCE_PATHS_PER_BATCH,
              ),
            },);
            for (const [path, text,] of batch) texts.set(
              path,
              text,
            );
          }
          return texts;
        },
      },);
    })();
    importGraphs.set(
      at,
      read,
    );
    return read;
  }
  /**
   What the package tests check can test, with the files its job runs.
   */
  const testablePackages: TestablePackages = {
    ...testable,
    jobFiles: await jobFilesOf({
      job: PACKAGE_TESTS_CHECK_ID,
      testable,
      buildTextOf,
      textsOf,
      folderOfName,
    },),
    importGraphAt,
    programStarts: programStartsOf(buildFiles,),
  };
  return {
    testableContainerTasks: containerTasks,
    testableFuzzTasks: fuzzTasks,
    testableCrates: testedCratesOf({
      buildFiles,
      rootBuildText,
      cargoFolders: cargoFoldersOf(cargoManifests,),
      cargoGraph: manifestGraphOf(cargoManifests,),
      graph: manifestGraphOf(manifests,),
      otherChecks: CHECK_CATALOGUE,
      exemptions: CRATE_TEST_EXEMPTIONS,
    },),
    browserSuites: browserSuitesOf({
      testTexts,
      buildFiles,
      tsconfigTexts,
      rootBuildText,
      harness: {
        page: harnessPage,
        routes: harnessRoutes,
      },
    },),
    testablePackages,
    textAt,
    jobFilesReaders: jobFilesReadersOf({
      lintedFolders: [...buildFiles.keys(),].filter(function isLinted(folder: string,): boolean {
        return declaresOxlintTask(buildFiles.get(folder,) ?? '',);
      },),
      suiteFolders: [...testTexts.keys(),].flatMap(function folderOfSuite(path: string,): readonly string[] {
        /**
         The package folder the test file sits in.
         */
        const folder = folderOfPath(path,);
        return folder.present ? [folder.value,] : [];
      },),
      buildTextOf,
      textsOf,
      folderOfName,
    },),
    rootImpactReaders: rootImpactReadersOf({
      testable: testablePackages,
      folders: [...buildFiles.keys(),],
      buildTextOf,
      textsOf,
      textAt,
      folderOfName,
    },),
    namedChecks: listedFoldersOf({ packages: namedChecks, },),
    namedPackages: listedFoldersOf({ packages: namedPackages, },),
    lintedFolders: new Set([...buildFiles.keys(),].filter(function isLinted(folder: string,): boolean {
      return declaresOxlintTask(buildFiles.get(folder,) ?? '',);
    },),),
  };
}
