/**
 The tests of every package the desktop player is built from, run after the app's own tests on Windows and macOS.

 The packages come from `cargo metadata` of the desktop app, filtered to the target of the run and walked from the app
 through the resolved graph, so a new path dependency joins by itself and development dependencies are included. Each
 package runs in its own folder with its locked manifest, into the app's target directory so the app's compiled
 dependencies are reused, and one failing package does not stop the ones after it. A package without a test for the
 system is a failure like a red test: its code for that system would otherwise go out with nobody having seen it work.
 Ignored tests stay ignored.

 Imports only `node:` modules and sibling files that do, because a step runs on the runner's own Node.

 @module
 */

import { join, } from 'node:path';

import {
  annotationDataOf,
  requiredEnvironment,
  runProgram,
  say,
  sayOnStandardError,
  StepExitError,
} from './github-actions-step-support.ts';
import {
  APP_TARGET_DIRECTORY,
  readAppCargoMetadata,
} from './music-player-app-packages-tests-metadata.ts';
import { appPathPackagesOf, } from './music-player-app-packages-tests-path-packages.ts';

/**
 The exit status cargo-nextest gives a run that found no test.
 */
const NEXTEST_NO_TESTS_STATUS = 4;

/**
 The arguments of cargo-nextest for one package: locked, every test whatever fails first, and a failure when the
 package has no test on this system. No option asks for ignored tests.
 */
const NEXTEST_ARGUMENTS = [
  'nextest',
  'run',
  '--locked',
  '--no-fail-fast',
  '--no-tests=fail',
] as const;

/**
 One package whose tests failed.
 */
type PackageTestFailure = {
  /**
   The package name.
   */
  readonly name: string;
  /**
   The package folder.
   */
  readonly folder: string;
  /**
   The status cargo-nextest ended with.
   */
  readonly status: number;
};

/**
 Runs cargo-nextest for every package the desktop app is built from, one after another in the app's target directory,
 and fails at the end naming every package that failed.

 @throws {@link StepExitError} With status 1 when any package failed

 @example
 ```ts
 await testAppPathPackages();
 ```
 */
export async function testAppPathPackages(): Promise<void> {
  /**
   The checkout root the step runs in.
   */
  const cwd = process.cwd();
  /**
   The target triple the app's tests ran for.
   */
  const target = requiredEnvironment('TARGET',);
  /**
   The app's Cargo metadata for this target.
   */
  const metadata = await readAppCargoMetadata({
    cwd,
    target,
  },);
  /**
   The packages the app is built from, the app itself left out.
   */
  const packages = appPathPackagesOf({
    metadata,
    repoRoot: cwd,
  },);
  if (packages.length === 0) {
    sayOnStandardError('::error::cargo metadata named no package the desktop app is built from besides the app itself. Check that the step runs from the repository root with the app\'s Cargo.lock present.',);
    throw new StepExitError(1,);
  }
  /**
   The app's target directory, shared by every package's tests so the app's compiled dependencies are reused.
   */
  const targetDirectory = join(
    cwd,
    APP_TARGET_DIRECTORY,
  );
  /**
   The packages whose tests failed.
   */
  const failures: PackageTestFailure[] = [];
  /* oxlint-disable eslint/no-await-in-loop -- packages share one target directory, so Cargo would serialize them anyway. */
  for (const [at, packageEntry] of packages.entries()) {
    say(`::group::${packageEntry.name} (${packageEntry.folder}): cargo nextest run (${String(at + 1,)} of ${String(packages.length,)})`,);
    /**
     What cargo-nextest left for this package.
     */
    const result = await runProgram({
      file: 'cargo',
      args: [
        ...NEXTEST_ARGUMENTS,
        '--target',
        target,
      ],
      cwd: join(
        cwd,
        packageEntry.folder,
      ),
      env: {
        CARGO_TARGET_DIR: targetDirectory,
      },
    },);
    say('::endgroup::',);
    if (result.status === 0)
      continue;
    failures.push({
      name: packageEntry.name,
      folder: packageEntry.folder,
      status: result.status,
    },);
    /**
     What is wrong with this package, for the annotation.
     */
    const problem = result.status === NEXTEST_NO_TESTS_STATUS
      ? `has no test for ${target}, so nothing says whether it works there: write one`
      : `failed: cargo nextest ended with status ${String(result.status,)}`;
    sayOnStandardError(`::error::${annotationDataOf({ text: `${packageEntry.name} (${packageEntry.folder}) ${problem}`, },)}`,);
  }
  /* oxlint-enable eslint/no-await-in-loop */
  if (failures.length > 0) {
    sayOnStandardError(`::error::${annotationDataOf({ text: `${String(failures.length,)} package test suites failed: ${failures.map(function labelOf(failure: PackageTestFailure,): string {
      return `${failure.name} (${failure.folder})`;
    },)
      .join(', ',)}`, },)}`,);
    throw new StepExitError(1,);
  }
  say(`every package the desktop app is built from passed its tests on ${target}`,);
}
