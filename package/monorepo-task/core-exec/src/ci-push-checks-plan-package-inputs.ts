/**
 What the checks that decide package by package read of a run beside its manifests: the packages and crates that can be
 tested, a reader of one file at one commit, and the checks a manual run names.

 @module
 */

import { ANDROID_APP_TASKS, } from './ci-push-checks-android-app-tasks.ts';
import { CHECK_CATALOGUE, } from './ci-push-checks-catalogue.ts';
import { fileTextOf, } from './ci-push-checks-git-file-texts.ts';
import {
  cargoFoldersOf,
  packageFilesOf,
} from './ci-push-checks-manifest-reads.ts';
import {
  manifestGraphOf,
  type ManifestFile,
} from './ci-push-checks-manifests.ts';
import type { CommitTextReader, } from './ci-push-checks-package-tests-check.ts';
import {
  testedPackagesOf,
  type TestablePackages,
} from './ci-push-checks-package-tests-targets.ts';
import { folderOfPath, } from './ci-push-checks-paths.ts';
import { listedFoldersOf, } from './ci-push-checks-per-package-shards.ts';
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
 Whether one tracked path is a package's own `BUILD` file, which is where its tasks are declared.

 @param path - repository-relative path

 @returns whether it is `package/<category>/<name>/BUILD`

 @example
 ```ts
 isPackageBuildFile('package/logger/core/BUILD'); // true
 ```
 */
function isPackageBuildFile(path: string,): boolean {
  /**
   The package folder the path sits in.
   */
  const folder = folderOfPath(path,);
  return folder.present && (path === `${folder.value}/${BUILD_FILE_NAME}`);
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
 The tasks other checks run, which the package tests check leaves to them: the ones the catalogue names, and the Android
 app's host checks, whose list is its own.
 */
export const OTHER_CHECKS_TASKS: readonly string[] = [
  ...CHECK_CATALOGUE.flatMap(tasksOfCheck,),
  ...ANDROID_APP_TASKS.map(function taskOfHostCheck(hostCheck: { readonly task: string; },): string {
    return hostCheck.task;
  },),
];

/**
 What one run's package-by-package checks read beside its manifests.

 Every package's `BUILD` file is read out of the commit under test, which is how the package tests check and the Rust
 tests check find what they can test without a list naming packages.

 @param manifests - every manifest the commit holds, whose `Cargo.toml` files name the crates

 @param commit - the commit under test

 @param runner - the program every read goes through

 @param namedChecks - the checks a manual run names, as the workflow's input gives them, or an empty text

 @returns the testable packages and crates, the file reader and the named checks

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
}: {
  readonly commit: string;
  readonly runner: ProgramRunner;
  readonly namedChecks: string;
  readonly manifests: readonly ManifestFile[];
},): Promise<{
  readonly testablePackages: TestablePackages;
  readonly testableCrates: TestableCrates;
  readonly textAt: CommitTextReader;
  readonly namedChecks: readonly string[];
}> {
  /**
   Every package's `BUILD` file, by its folder.
   */
  const buildFiles = new Map<string, string>();
  for (const build of await packageFilesOf({
    commit,
    runner,
    isWanted: isPackageBuildFile,
  },)) {
    buildFiles.set(
      build.path
        .slice(
        0,
        -(BUILD_FILE_NAME.length + 1),
        ),
      build.text,
    );
  }
  /**
   The root \`BUILD\` of the commit under test, which declares what tests read outside their packages.
   */
  const rootBuild = await fileTextOf({
    runner,
    commit,
    path: BUILD_FILE_NAME,
  },);
  /**
   The root `BUILD` file's text, or an empty text when the commit holds none.
   */
  const rootBuildText = rootBuild.present ? rootBuild.value : '';
  /**
   The `Cargo.toml` files, which make the crates' own dependency graph.
   */
  const cargoManifests = manifests.filter(function isCargoManifest(manifest: ManifestFile,): boolean {
    return manifest.path
      .endsWith('/Cargo.toml',);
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
    testablePackages: testedPackagesOf({
      buildFiles,
      rootBuildText,
      otherChecksTasks: OTHER_CHECKS_TASKS,
      exemptions: PACKAGE_TEST_EXEMPTIONS,
    },),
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
  };
}
