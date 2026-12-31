#!/usr/bin/env node

/**
 The closure rule check of `.github/workflows/push-checks.yml`: the Rust packages the check chooser selected, each
 fetched and checked with `rust/avoidable-closure` alone.

 This entry reads the plan's `PACKAGES` list and the matrix's `SHARD` value, warms the Dylint driver the rule loads with
 the same warm command `lint-monochromatic-lint.ts` runs, gives each family of packages the Cargo target folder
 `ci-push-checks-closure-build-folder.ts` names, checks them through `ci-push-checks-closure-package-pool.ts`, writes
 the state token the record step carries, and turns the check's status into the step's. Imports only `node:` modules and
 sibling files that do, because the job runs it with the runner's Node.

 @example
 ```bash
 PACKAGES='package/wg/cli-quicker-exempt' SHARD='1/1' node package/monorepo-task/core-exec/src/ci-push-checks-closure-changed.ts
 ```
 */

import {
  availableParallelism,
  totalmem,
} from 'node:os';

import {
  closureBuildEnvironmentOf,
  closureBuildFamilyOf,
  removeClosureBuildFolderOf,
} from './ci-push-checks-closure-build-folder.ts';
import { closureChangedPackages, } from './ci-push-checks-closure-package-pool.ts';
import { encodeClosureRecordState, } from './ci-push-checks-closure-record-state.ts';
import {
  closureFamilyOf,
  closureShardFoldersOf,
} from './ci-push-checks-closure-shards.ts';
import {
  parseOxlintShard,
  shardTokenOf,
} from './ci-push-checks-oxlint-shards.ts';
import { startDeadlineOf, } from './ci-push-checks-per-package-step.ts';
import { cratesAtOnceOf, } from './ci-push-checks-rust-crates-at-once.ts';
import {
  CLOSURE_LIBRARY_PATH,
  isProgramFile,
  warmClosureDriver,
} from './lint-monochromatic-lint-warm.ts';
import {
  appendToRunnerFile,
  runProgram,
  runStep,
  sayOnStandardError,
  StepExitError,
} from './github-actions-step-support.ts';

/**
 The environment variable holding the plan's package list.
 */
const PACKAGES_VARIABLE = 'PACKAGES';

/**
 The environment variable holding the matrix leg's shard value.
 */
const SHARD_VARIABLE = 'SHARD';

/**
 The environment variable the record state is written into.
 */
const OUTPUT_VARIABLE = 'GITHUB_OUTPUT';

/**
 Warms the Dylint driver and returns the environment every child of the check reads.

 @param cwd - the checkout root

 @param build - the variables that name the folder the job builds into

 @returns the environment with the lock's toolchain and the rustup proxies first on `PATH`

 @example
 ```ts
 const environment = await warmedEnvironment({ cwd: process.cwd(), build: {} });
 ```
 */
async function warmedEnvironment({
  cwd,
  build,
}: {
  readonly cwd: string;
  readonly build: Readonly<Record<string, string>>;
},): Promise<NodeJS.ProcessEnv> {
  /**
   The warm run's answer, with the environment the linter and Cargo must use.
   */
  const warm = await warmClosureDriver({
    cwd,
    baseEnvironment: {
      ...process.env,
      ...build,
    },
    holdsProgram: isProgramFile,
    library: CLOSURE_LIBRARY_PATH,
  },);
  if (!warm.proxiesPresent) {
    sayOnStandardError('::warning::No rustup proxy directory was found on PATH, so the closure rule may read the '
      + 'repository shadows and skip every package for a missing rustc-dev',);
  }
  if (warm.status !== 0) {
    sayOnStandardError(`::error::Warming the Dylint driver the closure rule loads ended with status ${String(warm.status,)}; no package could be checked`,);
    throw new StepExitError(1,);
  }
  return warm.environment;
}

/**
 Runs the closure rule check for this step.

 @throws {@link StepExitError} With status 1 when the driver warm failed or any selected package is red

 @example
 ```ts
 await runClosureCheck();
 ```
 */
async function runClosureCheck(): Promise<void> {
  /**
   The checkout root.
   */
  const cwd = process.cwd();
  /**
   The plan's package list, the matrix shard, the runner output file and the runner's temporary folder.
   */
  const {
    PACKAGES,
    SHARD,
    GITHUB_OUTPUT,
    RUNNER_TEMP,
  } = process.env;
  /**
   The shard this matrix leg checks, or the one only shard when the variable is unset.
   */
  const shard = parseOxlintShard({ text: SHARD ?? '', },);
  /**
   The record token that marks this shard's state.
   */
  const partToken = shardTokenOf({ shard, },);
  /**
   The moment this step started, from which its start limit counts.
   */
  const startedAt = Date.now();
  /**
   This leg's package folders, from which the first family's target folder warms the driver.
   */
  const folders = closureShardFoldersOf({
    packages: PACKAGES ?? '',
    shard,
  },);
  /**
   How many families this machine checks at once, as the pool counts them.
   */
  const atOnce = cratesAtOnceOf({
    processors: availableParallelism(),
    totalMemoryBytes: totalmem(),
  },);
  /**
   The family whose target folder the warm run builds into, empty when the leg has no package or checks one family at a
   time.
   */
  const warmFamily = folders[0] === undefined ? '' : closureBuildFamilyOf({
    family: closureFamilyOf(folders[0],),
    atOnce,
  },);
  /**
   The folder the warm run builds into.
   */
  const build = closureBuildEnvironmentOf({
    runnerTemp: RUNNER_TEMP ?? '',
    family: warmFamily,
  },);
  /**
   The environment every child of the check reads.
   */
  const environment = await warmedEnvironment({
    cwd,
    build,
  },);
  /**
   The status the check ended with.
   */
  const status = await closureChangedPackages({
    packages: PACKAGES ?? '',
    cwd,
    shard,
    deadline: startDeadlineOf(startedAt,),
    buildEnvironmentOf: function buildOfFamily(family: string,) {
      return closureBuildEnvironmentOf({
        runnerTemp: RUNNER_TEMP ?? '',
        family: closureBuildFamilyOf({
          family,
          atOnce,
        },),
      },);
    },
    afterFamily: async function removeFamilyBuildFolder(family: string,) {
      await removeClosureBuildFolderOf({
        runnerTemp: RUNNER_TEMP ?? '',
        family: closureBuildFamilyOf({
          family,
          atOnce,
        },),
      },);
    },
    run: async function runInToolchain(request,) {
      /**
       The request without the environment this step gives every program.
       */
      const {
        environment: requestEnvironment,
        ...program
      } = request;
      /**
       What the program left, with the toolchain and proxy path the warm step settled.
       */
      const result = await runProgram({
        ...program,
        captureStdout: true,
        captureStderr: true,
        env: {
          PATH: environment.PATH ?? '',
          RUSTUP_TOOLCHAIN: environment.RUSTUP_TOOLCHAIN ?? '',
          ...requestEnvironment,
        },
      },);
      return {
        status: result.status,
        stdout: result.stdout,
        stderr: result.stderr,
      };
    },
    onRecord: async function writeState({ redPackages, },): Promise<void> {
      if ((GITHUB_OUTPUT === undefined) || (GITHUB_OUTPUT === '')) return;
      await appendToRunnerFile({
        variable: OUTPUT_VARIABLE,
        text: `record-state=${encodeClosureRecordState(redPackages,)}${partToken === '' ? '' : ` ${partToken}`}\n`,
      },);
    },
  },);
  if (status !== 0) throw new StepExitError(status,);
}

await runStep(runClosureCheck,);
