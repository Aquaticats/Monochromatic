/**
 The package tests of a publish to pnpr, for one shard: each planned package built, type checked and tested by the push
 checks' own code, then packed into the tarball the publish job uploads.

 A package is green when what a push runs for it passed and it could be packed. The tarball is packed once the package is
 built and before its tests start. A test task may build its package again before it runs, and not every build writes the
 same bytes twice (one records a live listing with the time), so the built files are compared after the tests, and a
 package whose run left other ones is packed again, from the files the tests loaded.

 Imports only `node:` modules and sibling files that do, because the job runs it with the runner's own Node.

 @module
 */

import { join, } from 'node:path';

import {
  packedDifferences,
  runPackProgram,
  tarballNameOf,
} from './ci-pnpr-publish-package-pack.ts';
import { ownBuildsOf, } from './ci-push-checks-package-tests-builds.ts';
import { packageTargetsOf, } from './ci-push-checks-package-tests-one-package.ts';
import {
  testPackages,
  type PackageTestOutcome,
} from './ci-push-checks-package-tests-run.ts';
import {
  leftOutAddressesOf,
  packageTasksOf,
  type PackageTasks,
} from './ci-push-checks-package-tests-targets.ts';
import {
  runPackageTest,
  type PackageTestRun,
  type PackageTestRunner,
} from './ci-push-checks-package-tests-task.ts';
import { PACKAGE_TEST_EXEMPTIONS, } from './ci-push-checks-tested-package-exemptions.data.ts';
import { PACKAGE_TEST_OWN_BUILDS, } from './ci-push-checks-tested-package-runner-needs.data.ts';
import {
  say,
  sayOnStandardError,
} from './github-actions-step-support.ts';

//region What the shard reports

/**
 What the shard found of one planned package, which the publish job reads.
 */
export type PublishTestResult = {
  /**
   The package folder.
   */
  readonly folder: string;
  /**
   Whether the publish job may upload it.
   */
  readonly verdict: 'green' | 'red';
  /**
   Why it is red, or an empty string.
   */
  readonly reason: string;
  /**
   The lines of its output that say what failed.
   */
  readonly failingLines: readonly string[];
  /**
   Name of its tarball in the output folder, or an empty string for a red package.
   */
  readonly tarball: string;
  /**
   Why no test of the package ran, or an empty string when its tests ran.
   */
  readonly untested: string;
};

/**
 Words the root discovery of unit tests prints when a test task succeeds without running one test file
 (`package/monorepo-task/core-exec/src/root-unit-test-discovery.ts`).
 */
const NO_TEST_FILE_MARKER = ' runs no file: ';

/**
 Why a package with a type check and no test is untested.
 */
const ONLY_TYPE_CHECKED = 'its BUILD declares no test.unit target, so only its type check ran';

/**
 Why a package with neither is untested.
 */
const NOTHING_TO_RUN = 'its BUILD declares no type check and no unit test target, so a push runs nothing of it either';

//endregion What the shard reports

//region Testing and packing one shard

/**
 Which tasks of one package a publish runs: what a push runs, plus what a push leaves to another of its checks.

 @param folder - the package folder

 @param cwd - the checkout root

 @param leftOutAddresses - the Pants addresses of the exempt tasks

 @returns the tasks

 @example
 ```ts
 await publishTasksOf({ folder: 'package/logger/core', cwd: process.cwd(), leftOutAddresses: new Set() });
 ```
 */
async function publishTasksOf({
  folder,
  cwd,
  leftOutAddresses,
}: {
  readonly folder: string;
  readonly cwd: string;
  readonly leftOutAddresses: ReadonlySet<string>;
},): Promise<PackageTasks> {
  return packageTasksOf({
    folder,
    targets: await packageTargetsOf({
      folder,
      cwd,
    },),
    leftOutAddresses,
  },);
}

/**
 Builds, type checks, tests and packs the planned packages of one shard.

 @param folders - the shard's package folders

 @param cwd - the checkout root

 @param outputDirectory - where the tarballs of green packages are left

 @param deadline - the moment after which no further package's tests start

 @param test - runs the package tests of several packages, as a push does

 @param runTest - runs one package's unit test task

 @param pack - packs one package

 @param differences - which built files are no longer the packed ones

 @returns what was found of each package, in the order given

 @example
 ```ts
 await testAndPackPackages({ folders: ['package/or-throw/core'], cwd: process.cwd(), outputDirectory: '/tmp/out' });
 ```
 */
export async function testAndPackPackages({
  folders,
  cwd,
  outputDirectory,
  deadline = Number.POSITIVE_INFINITY,
  test = testPackages,
  runTest = runPackageTest,
  pack = runPackProgram,
  differences = packedDifferences,
}: {
  readonly folders: readonly string[];
  readonly cwd: string;
  readonly outputDirectory: string;
  readonly deadline?: number;
  readonly test?: typeof testPackages;
  readonly runTest?: PackageTestRunner;
  readonly pack?: typeof runPackProgram;
  readonly differences?: typeof packedDifferences;
},): Promise<readonly PublishTestResult[]> {
  /**
   Only exemptions are left out: a push runs the tasks it leaves out of its package tests in other checks, and a publish
   has no other check.
   */
  const leftOutAddresses = leftOutAddressesOf({
    otherChecksTasks: [],
    exemptions: PACKAGE_TEST_EXEMPTIONS,
  },);
  /**
   Every package with its tasks.
   */
  const listed = await Promise.all(folders.map(async function tasksOfFolder(folder: string,) {
    return [
      folder,
      await publishTasksOf({
        folder,
        cwd,
        leftOutAddresses,
      },),
    ] as const;
  },),);
  /**
   The tasks of every package, by folder.
   */
  const tasks = new Map(listed,);
  /**
   How packing went, by folder: an empty string once packed, otherwise why not.
   */
  const packed = new Map<string, string>();
  /**
   Packages whose test task ran no test file.
   */
  const ranNothing = new Map<string, string>();

  /**
   Whether a package declares a unit test task the shard runs.

   @param folder - the package folder

   @returns whether it does
   */
  function runsUnitTests(folder: string,): boolean {
    return (tasks.get(folder,)
      ?.unitTestTask
      ?? '') !== '';
  }

  /**
   Packs one package once.

   @param folder - the package folder
   */
  async function packOnce(folder: string,): Promise<void> {
    if (packed.has(folder,)) return;
    /**
     The builds the package tests run of the package itself, none for a package they do not test.
     */
    const ownBuilds = ownBuildsOf({
      folder,
      targets: await packageTargetsOf({
        folder,
        cwd,
      },),
      exceptions: PACKAGE_TEST_OWN_BUILDS,
    },);
    /**
     Whether the package tests already built the package by its `build` target.
     */
    const built = runsUnitTests(folder,) && ownBuilds.includes('build',);
    await packTarball({
      folder,
      build: !built,
    },);
  }

  /**
   Writes one package's tarball and keeps how that went.

   @param folder - the package folder

   @param build - whether to build the package first
   */
  async function packTarball({
    folder,
    build,
  }: {
    readonly folder: string;
    readonly build: boolean;
  },): Promise<void> {
    /**
     How the packing program went.
     */
    const run = await pack({
      folder,
      tarball: join(
        outputDirectory,
        tarballNameOf(folder,),
      ),
      build,
      cwd,
    },);
    packed.set(
      folder,
      run.status === 0 ? '' : `it could not be built and packed (exit status ${String(run.status,)})`,
    );
  }

  /**
   Packs a package again when its test run left other built files than the ones its tarball holds, without building it,
   so the tarball holds what the tests loaded.

   @param folder - the package folder
   */
  async function packAgainIfRebuilt(folder: string,): Promise<void> {
    /**
     Built files that are no longer the packed ones.
     */
    const changed = await differences({
      folder,
      tarball: join(
        outputDirectory,
        tarballNameOf(folder,),
      ),
      cwd,
    },);
    if (changed.length === 0) return;
    say(`::warning::${folder}: its test run left other built files than the ones packed before it (${changed.join('; ',)}), so it is packed again from the files the tests left`,);
    await packTarball({
      folder,
      build: false,
    },);
  }

  /**
   Does one part of packing or comparing a package, keeping what it throws as that package's problem: an exception that
   left the shard would hold back every package of it.

   @param folder - the package folder

   @param step - what to do
   */
  async function forItsOwnSake({
    folder,
    step,
  }: {
    readonly folder: string;
    readonly step: () => Promise<void>;
  },): Promise<void> {
    try {
      await step();
    }
    catch (error) {
      sayOnStandardError(`::error::${folder}: ${String(error,)}`,);
      packed.set(
        folder,
        `it could not be packed or compared: ${String(error,)}`,
      );
    }
  }

  /**
   The packages a push runs something of.
   */
  const testedFolders = folders.filter(function hasTasks(folder: string,): boolean {
    return (tasks.get(folder,)
      ?.targetNames
      .length
      ?? 0) > 0;
  },);
  /**
   What the package tests found.
   */
  const outcomes = new Map((await test({
    folders: testedFolders,
    cwd,
    deadline,
    leftOutAddresses,
    runTest: async function packThenTest({
      folder,
    }: {
      readonly folder: string;
      readonly cwd: string;
    },): Promise<PackageTestRun> {
      // Every build the tests need is done by now, so the tarball is packed from the files they are about to load.
      await forItsOwnSake({
        folder,
        step: async function packBeforeTheTests(): Promise<void> {
          await packOnce(folder,);
        },
      },);
      /**
       The package's own unit tests.
       */
      const run = await runTest({
        folder,
        cwd,
      },);
      if (run.output
        .includes(NO_TEST_FILE_MARKER,))
        ranNothing.set(
          folder,
          'its test task ran no test file',
        );
      if (((packed.get(folder,) ?? '') === '') && (run.status === 0))
        await forItsOwnSake({
          folder,
          step: async function compareAfterTheTests(): Promise<void> {
            await packAgainIfRebuilt(folder,);
          },
        },);
      return run;
    },
  },)).map(function toPair(outcome: PackageTestOutcome,) {
    return [
      outcome.folder,
      outcome,
    ] as const;
  },),);
  /**
   What was found of each package.
   */
  const results: PublishTestResult[] = [];
  /* oxlint-disable eslint/no-await-in-loop -- builds write into one checkout, so packages are packed one after another. */
  for (const folder of folders) {
    /**
     What the package tests found, when a push runs something of the package.
     */
    const outcome = outcomes.get(folder,);
    if ((outcome !== undefined) && (outcome.verdict !== 'passed')) {
      results.push({
        folder,
        verdict: 'red',
        reason: outcome.reason,
        failingLines: outcome.failingLines,
        tarball: '',
        untested: '',
      },);
      continue;
    }
    await forItsOwnSake({
      folder,
      step: async function packWhatNoTestPacked(): Promise<void> {
        await packOnce(folder,);
      },
    },);
    /**
     Why packing failed, or an empty string.
     */
    const unpackable = packed.get(folder,) ?? '';
    if (unpackable !== '') {
      results.push({
        folder,
        verdict: 'red',
        reason: unpackable,
        failingLines: [],
        tarball: '',
        untested: '',
      },);
      continue;
    }
    /**
     Why no unit test of a package a push runs something of ran, or an empty string.
     */
    const noUnitTest = runsUnitTests(folder,) ? ranNothing.get(folder,) ?? '' : ONLY_TYPE_CHECKED;
    results.push({
      folder,
      verdict: 'green',
      reason: '',
      failingLines: [],
      tarball: tarballNameOf(folder,),
      untested: outcome === undefined ? NOTHING_TO_RUN : noUnitTest,
    },);
  }
  /* oxlint-enable eslint/no-await-in-loop */
  return results;
}

/**
 The shard's last lines: how many packages are green, and each red one with why and the lines that say what failed.

 @param results - what was found of each package

 @returns the lines

 @example
 ```ts
 publishTestSummaryOf([]); // ['0 package(s) green, 0 held back']
 ```
 */
export function publishTestSummaryOf(results: readonly PublishTestResult[],): readonly string[] {
  /**
   The packages that are red.
   */
  const red = results.filter(function isRed(result: PublishTestResult,): boolean {
    return result.verdict === 'red';
  },);
  return [
    `${String(results.length - red.length,)} package(s) green, ${String(red.length,)} held back`,
    ...red.flatMap(function linesOf(result: PublishTestResult,): readonly string[] {
      return [
        `held back ${result.folder}: ${result.reason}`,
        ...result.failingLines
          .map(function indented(line: string,): string {
            return `    ${line}`;
          },),
      ];
    },),
  ];
}

//endregion Testing and packing one shard
