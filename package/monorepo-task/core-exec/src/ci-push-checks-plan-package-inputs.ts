/**
 What the checks that decide package by package read of a run beside its manifests: the packages and crates that can be
 tested, a reader of one file at one commit, and the checks a manual run names.

 @module
 */

import { ANDROID_APP_TASKS, } from './ci-push-checks-android-app-tasks.ts';
import {
  BROWSER_TEST_SUFFIX,
  browserSuitesOf,
  HARNESS_PAGE_PATH,
  HARNESS_ROUTES_PATH,
} from './ci-push-checks-browser-tests-suite-needs.ts';
import { CHECK_CATALOGUE, } from './ci-push-checks-catalogue.ts';
import {
  fileTextOf,
  fileTextsOf,
} from './ci-push-checks-git-file-texts.ts';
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
import { jobFilesOf, } from './ci-push-checks-package-tests-job-files.ts';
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
 Whether one tracked path is a browser test file of a `package/<category>/<name>` folder, whose text says what its
 suite loads.

 @param path - repository-relative path

 @returns whether it is one

 @example
 ```ts
 isBrowserTestFile('package/wc/app/src/page.browser.test.ts'); // true
 ```
 */
function isBrowserTestFile(path: string,): boolean {
  return path.endsWith(BROWSER_TEST_SUFFIX,)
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
 The type checks and test tasks a job runs among its own steps, which the catalogue does not name: in the workflow, the
 logger fuzz check, the toml-edit fuzz check and the host-evidence checks; the Kotlin linter's publish workflow; and the
 pnpr configuration drift check.
 */
const TASKS_RUN_AMONG_OTHER_STEPS: readonly string[] = [
  '//package/logger/core.fuzz:lint:types',
  '//package/toml-edit/core:lint:types',
  '//package/toml-edit/core.conformance:lint:types',
  '//package/toml-edit/core.fuzz:lint:types',
  '//package/logger/core:test:burst-capacity',
  '//package/toml-edit/core.conformance:test:conformance',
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
  ...TASKS_RUN_AMONG_OTHER_STEPS,
  ...ANDROID_APP_TASKS.map(function taskOfHostCheck(hostCheck: { readonly task: string; },): string {
    return hostCheck.task;
  },),
];

/**
 What one run's package-by-package checks read beside its manifests.

 Every package's `BUILD` file, `tsconfig.json` and browser test files are read out of the commit under test, which is how
 the package tests, browser tests and Rust tests checks find what they can check without a list naming packages.

 @param manifests - every manifest the commit holds, whose `Cargo.toml` files name the crates

 @param commit - the commit under test

 @param runner - the program every read goes through

 @param namedChecks - the checks a manual run names, as the workflow's input gives them, or an empty text

 @param namedPackages - the package folders a manual run names, as the workflow's input gives them, or an empty text

 @returns the testable packages and crates, the browser suites, the file reader, the named checks and packages and the
   folders the Oxlint check lints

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
  readonly textAt: CommitTextReader;
  readonly namedChecks: readonly string[];
  readonly namedPackages: readonly string[];
  readonly lintedFolders: ReadonlySet<string>;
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
   Every browser test file's text, by its path.
   */
  const testTexts = new Map<string, string>();
  for (const read of await packageFilesOf({
    commit,
    runner,
    isWanted: function isRead(path: string,): boolean {
      return isPackageTaskFile(path,) || isBrowserTestFile(path,);
    },
  },)) {
    if (isBrowserTestFile(read.path,)) {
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
   What the package tests check can test.
   */
  const testable = testedPackagesOf({
    buildFiles,
    tsconfigTexts,
    rootBuildText,
    otherChecksTasks: OTHER_CHECKS_TASKS,
    exemptions: PACKAGE_TEST_EXEMPTIONS,
  },);
  return {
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
    testablePackages: {
      ...testable,
      jobFiles: await jobFilesOf({
        job: PACKAGE_TESTS_CHECK_ID,
        testable,
        buildTextOf: function buildTextOf(folder: string,): string {
          return folder === '' ? rootBuildText : buildFiles.get(folder,) ?? '';
        },
        textsOf: async function textsOf(paths: readonly string[],): Promise<ReadonlyMap<string, string>> {
          return await fileTextsOf({
            runner,
            commit,
            paths,
          },);
        },
        folderOfName: manifestGraphOf(manifests,)
          .folderOfName,
      },),
    },
    textAt: async function textAt({
      commit: at,
      path,
    }: {
      readonly commit: string;
      readonly path: string;
    },): Promise<string> {
      /**
       The file as that commit holds it, or nothing when it holds no such file.
       */
      const text = await fileTextOf({
        runner,
        commit: at,
        path,
      },);
      return text.present ? text.value : '';
    },
    namedChecks: listedFoldersOf({ packages: namedChecks, },),
    namedPackages: listedFoldersOf({ packages: namedPackages, },),
    lintedFolders: new Set([...buildFiles.keys(),].filter(function isLinted(folder: string,): boolean {
      return declaresOxlintTask(buildFiles.get(folder,) ?? '',);
    },),),
  };
}
