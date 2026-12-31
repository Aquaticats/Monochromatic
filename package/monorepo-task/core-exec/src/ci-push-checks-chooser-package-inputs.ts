/**
 What the checks that decide package by package read of a run beside its manifests: the packages and crates that can be
 tested, a reader of one file at one commit, and the checks a manual run names.

 @module
 */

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
import { commitTextReadersOf, } from './ci-push-checks-commit-text-readers.ts';
import { importGraphReaderOf, } from './ci-push-checks-import-graph-reader.ts';
import { jobFileResolutionOf, } from './ci-push-checks-job-files-import-closure.ts';
import type { ImportGraph, } from './ci-push-checks-package-tests-import-graph.ts';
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
  type CommitTextsReader,
} from './ci-push-checks-package-tests-check.ts';
import type { SampleProfile, } from './ci-push-checks-package-tests-sample.ts';
import { declaresTarget, } from './ci-push-checks-oxlint-program-helpers.ts';
import type { JobFilesReader, } from './ci-push-checks-job-files-as-shared-inputs.ts';
import { fixedCheckJobFilesReadersOf, } from './ci-push-checks-job-files-of-the-fixed-checks.ts';
import { jobFilesReadersOf, } from './ci-push-checks-job-files-of-the-other-checks.ts';
import { jobFilesOf, } from './ci-push-checks-package-tests-job-files.ts';
import { OTHER_CHECKS_TASKS, } from './ci-push-checks-other-checks-tasks.ts';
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
import type { ProgramRunner, } from './ci-push-checks-types.ts';

/**
 The file that declares a package's tasks.
 */
const BUILD_FILE_NAME = 'BUILD';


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

export {
  CHECK_OF_TYPE_CHECK_AMONG_OTHER_STEPS,
  OTHER_CHECKS_TASKS,
} from './ci-push-checks-other-checks-tasks.ts';

/**
 What one run's package-by-package checks read beside its manifests.

 Every package's `BUILD` file, `tsconfig.json` and browser and end-to-end test files are read out of the commit under test, which is how
 the package tests, browser tests and Rust tests checks find what they can check without a list naming packages.

 @param manifests - every manifest the commit holds, whose `Cargo.toml` files name the crates

 @param commit - the commit under test

 @param runner - the program every read goes through

 @param namedChecks - the checks a manual run names, as the workflow's input gives them, or an empty text

 @param namedPackages - the package folders a manual run names, as the workflow's input gives them, or an empty text

 @param cwd - the checkout folder whose clean disk is read instead of the commit's blobs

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
  cwd,
}: {
  readonly commit: string;
  readonly runner: ProgramRunner;
  readonly namedChecks: string;
  readonly manifests: readonly ManifestFile[];
  readonly namedPackages?: string;
  readonly cwd?: string;
},): Promise<{
  readonly testablePackages: TestablePackages;
  readonly browserSuites: TestablePackages;
  readonly testableCrates: TestableCrates;
  readonly testableContainerTasks: TestableContainerTasks;
  readonly testableFuzzTasks: TestableFuzzTasks;
  readonly textAt: CommitTextReader;
  readonly textsAt: CommitTextsReader;
  readonly namedChecks: readonly string[];
  readonly namedPackages: readonly string[];
  readonly lintedFolders: ReadonlySet<string>;
  readonly rootImpactReaders: ReadonlyMap<string, RootBuildImpactReader>;
  readonly jobFilesReaders: ReadonlyMap<string, JobFilesReader>;
  readonly fixedJobFilesReaders: ReadonlyMap<string, JobFilesReader>;
  readonly buildTextOf: (folder: string,) => string;
  readonly oxlintSample: SampleProfile;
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
    ...(cwd === undefined ? {} : { cwd, }),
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
   The readers of one file or many files at one commit, which the checks compare ranges by.
   */
  /**
   The readers of one file and of many files at one commit.
   */
  const readers = commitTextReadersOf({ runner, },);
  /**
   The folder of each workspace package by name, which the programs a job runs import some by.
   */
  const { folderOfName, } = manifestGraphOf(manifests,);
  /**
   The file import graph of one commit, read once per commit.
   */
  const importGraphAt = importGraphReaderOf({
    runner,
    manifests,
  },);
  /**
   Every path the commit's tree holds and its workspace packages, which resolve the files a job's programs import.
   */
  const jobResolution = await jobFileResolutionOf({
    runner,
    commit,
    manifests,
  },);
  /**
   What following the programs of a job reads of the commit.
   */
  const commitReading = {
    buildTextOf,
    textsOf,
    folderOfName,
    resolution: jobResolution,
  };
  /**
   The tracked files of each package folder.
   */
  const fileCounts = new Map<string, number>();
  for (const path of jobResolution.paths) {
    /**
     The package folder the path sits in, when it sits in one.
     */
    const folder = folderOfPath(path,);
    if (folder.present) fileCounts.set(
      folder.value,
      (fileCounts.get(folder.value,) ?? 0) + 1,
    );
  }
  /**
   What the package tests check can test, with the files its job runs.
   */
  const testablePackages: TestablePackages = {
    ...testable,
    jobFiles: await jobFilesOf({
      job: PACKAGE_TESTS_CHECK_ID,
      testable,
      ...commitReading,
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
    ...readers,
    buildTextOf,
    fixedJobFilesReaders: fixedCheckJobFilesReadersOf(commitReading,),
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
      ...commitReading,
    },),
    rootImpactReaders: rootImpactReadersOf({
      testable: testablePackages,
      folders: [...buildFiles.keys(),],
      ...commitReading,
      textAt: readers.textAt,
    },),
    namedChecks: listedFoldersOf({ packages: namedChecks, },),
    namedPackages: listedFoldersOf({ packages: namedPackages, },),
    lintedFolders: new Set([...buildFiles.keys(),].filter(function isLinted(folder: string,): boolean {
      return declaresOxlintTask(buildFiles.get(folder,) ?? '',);
    },),),
    oxlintSample: {
      allWays: [
        'no-build',
        'build:js',
        'build',
      ],
      waysOf: function waysOfFolder(folder: string,): readonly string[] {
        if (!buildFiles.has(folder,)) return [];
        if (declaresTarget({
          buildText: buildFiles.get(folder,) ?? '',
          targetName: 'build.js',
        },)) return ['build:js',];
        return declaresTarget({
          buildText: buildFiles.get(folder,) ?? '',
          targetName: 'build',
        },)
          && (!cargoFoldersOf(cargoManifests,)
            .has(folder,))
          ? ['build',]
          : ['no-build',];
      },
      costOf: function fileCountOf(folder: string,): number {
        return fileCounts.get(folder,) ?? Number.POSITIVE_INFINITY;
      },
    },
  };
}
